# Записи 1017001–1018000

[По модулям](README.md) · [Предыдущий том](symbols-1017.md) · [Следующий том](symbols-1019.md)

<a id="sym-1017001"></a>

## SAssetView::CreateListView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3061 · function

```
TSharedRef<SAssetListView> SAssetView::CreateListView()
```

AST · строки 3061–3168

```
3063 Объявляет — TSharedRef<SLayeredImage> RevisionControlColumnIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon"));
3067 Вызывает RevisionControlColumnIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateSP(this, &SAssetView::GetRevisionControlColumnIconBadge))
3069 Объявляет — TSharedPtr<SAssetListView> NewListView = SNew(SAssetListView) .SelectionMode(SelectionMode) .ListItemsSource(&FilteredAssetItems) .OnGenerateRow(this, &SAssetView::MakeListViewWidget) .OnItemToString_Debug_Static(&FAssetViewItem::ItemToString_Debug) .OnItemScrolledIntoView(this, &SAssetView::ItemScrolledIntoView) .OnContextMenuOpening(this, &SAssetView::OnGetContextMenuContent) .OnMouseButtonDoubleClick(this, &SAssetView::OnListMouseButtonDoubleClick) .OnSelectionChanged(this, &SAssetView::AssetSelectionChanged) .ScrollbarVisibility(bForceHideScrollbar ? EVisibility::Collapsed : EVisibility::Visible) .HeaderRow ( SNew(SHeaderRow) .ResizeMode(UE::Editor::ContentBrowser::IsNewStyleEnabled() ? ESplitterResizeMode::Fill : ESplitterResizeMode::FixedSize) .CanSelectGeneratedColumn(UE::Editor::ContentBrowser::IsNewStyleEnabled()) .OnHiddenColumnsListChanged(this, &SAssetView::OnHiddenColumnsChanged) // Revision Control column, currently doesn't support sorting
			+ SHeaderRow::Column(SortManager->RevisionControlColumnId)
			.FixedWidth(30.f)
			.HAlignHeader(HAlign_Center)
			.VAlignHeader(VAlign_Center)
			.HAlignCell(HAlign_Center)
			.VAlignCell(VAlign_Center)
			.DefaultLabel( LOCTEXT("Column_RC", "Revision Control") )
			.DefaultTooltip(LOCTEXT("Column_RC_Tooltip", "Revision Control Status"))
			[
				RevisionControlColumnIcon
			]
			
			+ SHeaderRow::Column(SortManager->NameColumnId)
			.FillWidth(300)
			.SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->NameColumnId)))
			.SortPriority(TAttribute<EColumnSortPriority::Type>::Create(TAttribute<EColumnSortPriority::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->NameColumnId)))
			.OnSort( FOnSortModeChanged::CreateSP( this, &SAssetView::OnSortColumnHeader ) )
			.DefaultLabel( LOCTEXT("Column_Name", "Name") )
			.ShouldGenerateWidget(true) // Can't hide name column, so at least one column is visible );
3108 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
3110   Объявляет — const TArray<FString>& HiddenColumnsToUse = CurrentViewType == EAssetViewType::List ? ListHiddenColumnNames : HiddenColumnNames;
3113   Объявляет — const bool bIsColumnVisible = !HiddenColumnsToUse.Contains(SortManager->RevisionControlColumnId.ToString());
3114   Вызывает NewListView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->RevisionControlColumnId, bIsColumnVisible)
3117   Вызывает NewListView->GetHeaderRow()->SetOnGetMaxRowSizeForColumn(FOnGetMaxRowSizeForColumn::CreateRaw(NewListView.Get(), &SAssetColumnView::GetMaxRowSizeForColumn))
3119   Если (bShowTypeInColumnView || CurrentViewType == EAssetViewType::List)
3121     Вызывает NewListView->GetHeaderRow()->AddColumn( SHeaderRow::Column(SortManager->ClassColumnId) .FillWidth(160) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->ClassColumnId))) .SortPriority(TAttribute<EColumnSortPriority::Type>::Create(TAttribute<EColumnSortPriority::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->ClassColumnId))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(LOCTEXT("Column_Class", "Type")) )
3130     Объявляет — const bool bIsColumnVisible = !HiddenColumnsToUse.Contains(SortManager->ClassColumnId.ToString());
3132     Вызывает NewListView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->ClassColumnId, bIsColumnVisible)
3135   Если (bShowPathInColumnView && CurrentViewType == EAssetViewType::Column)
3137     Вызывает NewListView->GetHeaderRow()->AddColumn( SHeaderRow::Column(SortManager->PathColumnId) .FillWidth(160) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->PathColumnId))) .SortPriority(TAttribute<EColumnSortPriority::Type>::Create(TAttribute<EColumnSortPriority::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->PathColumnId))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(LOCTEXT("Column_Path", "Path")) )
3146     Объявляет — const bool bIsColumnVisible = !HiddenColumnsToUse.Contains(SortManager->PathColumnId.ToString());
3148     Вызывает NewListView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->PathColumnId, bIsColumnVisible)
3151   Если (bShowAssetAccessSpecifier)
3153     Вызывает NewListView->GetHeaderRow()->AddColumn( SHeaderRow::Column(SortManager->AssetAccessSpecifierColumnId) .FillWidth(160) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->AssetAccessSpecifierColumnId))) .SortPriority(TAttribute<EColumnSortPriority::Type>::Create(TAttribute<EColumnSortPriority::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->AssetAccessSpecifierColumnId))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(LOCTEXT("Column_AssetAccessSpecifier", "Asset Access Specifier")) )
3162     Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(SortManager->AssetAccessSpecifierColumnId.ToString());
3164     Вызывает NewListView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->AssetAccessSpecifierColumnId, bIsColumnVisible)
3167 Возвращает NewListView.ToSharedRef()
```

<a id="sym-1017002"></a>

## SAssetView::CreateColumnView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3170 · function

```
TSharedRef<SAssetColumnView> SAssetView::CreateColumnView()
```

AST · строки 3170–3273

```
3172 Объявляет — TSharedRef<SLayeredImage> RevisionControlColumnIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon"));
3176 Вызывает RevisionControlColumnIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateSP(this, &SAssetView::GetRevisionControlColumnIconBadge))
3178 Объявляет — TSharedPtr<SAssetColumnView> NewColumnView = SNew(SAssetColumnView) .SelectionMode( SelectionMode ) .ListItemsSource(&FilteredAssetItems) .OnGenerateRow(this, &SAssetView::MakeColumnViewWidget) .OnItemToString_Debug_Static(&FAssetViewItem::ItemToString_Debug) .OnItemScrolledIntoView(this, &SAssetView::ItemScrolledIntoView) .OnContextMenuOpening(this, &SAssetView::OnGetContextMenuContent) .OnMouseButtonDoubleClick(this, &SAssetView::OnListMouseButtonDoubleClick) .OnSelectionChanged(this, &SAssetView::AssetSelectionChanged) .Visibility(this, &SAssetView::GetColumnViewVisibility) .ScrollbarVisibility(bForceHideScrollbar ? EVisibility::Collapsed : EVisibility::Visible) .HeaderRow ( SNew(SHeaderRow) .ResizeMode(ESplitterResizeMode::Fill) .CanSelectGeneratedColumn(true) .OnHiddenColumnsListChanged(this, &SAssetView::OnHiddenColumnsChanged) // Revision Control column, currently doesn't support sorting
			+ SHeaderRow::Column(SortManager->RevisionControlColumnId)
			.FixedWidth(30.f)
			.HAlignHeader(HAlign_Center)
			.VAlignHeader(VAlign_Center)
			.HAlignCell(HAlign_Center)
			.VAlignCell(VAlign_Center)
			.DefaultLabel( LOCTEXT("Column_RC", "Revision Control") )
			[
				RevisionControlColumnIcon
			]
			
			+ SHeaderRow::Column(SortManager->NameColumnId)
			.FillWidth(300)
			.SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->NameColumnId)))
			.SortPriority(TAttribute<EColumnSortPriority::Type>::Create(TAttribute<EColumnSortPriority::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->NameColumnId)))
			.OnSort( FOnSortModeChanged::CreateSP( this, &SAssetView::OnSortColumnHeader ) )
			.DefaultLabel( LOCTEXT("Column_Name", "Name") )
			.ShouldGenerateWidget(true) // Can't hide name column, so at least one column is visible );
3218 Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(SortManager->RevisionControlColumnId.ToString());
3219 Вызывает NewColumnView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->RevisionControlColumnId, bIsColumnVisible)
3222 Вызывает NewColumnView->GetHeaderRow()->SetOnGetMaxRowSizeForColumn(FOnGetMaxRowSizeForColumn::CreateRaw(NewColumnView.Get(), &SAssetColumnView::GetMaxRowSizeForColumn))
3224 Если (bShowTypeInColumnView)
3226   Вызывает NewColumnView->GetHeaderRow()->AddColumn( SHeaderRow::Column(SortManager->ClassColumnId) .FillWidth(160) .SortMode(TAttribute< EColumnSortMode::Type >::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->ClassColumnId))) .SortPriority(TAttribute< EColumnSortPriority::Type >::Create(TAttribute< EColumnSortPriority::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->ClassColumnId))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(LOCTEXT("Column_Class", "Type")) )
3235   Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(SortManager->ClassColumnId.ToString());
3237   Вызывает NewColumnView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->ClassColumnId, bIsColumnVisible)
3240 Если (bShowPathInColumnView)
3242   Вызывает NewColumnView->GetHeaderRow()->AddColumn( SHeaderRow::Column(SortManager->PathColumnId) .FillWidth(160) .SortMode(TAttribute< EColumnSortMode::Type >::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->PathColumnId))) .SortPriority(TAttribute< EColumnSortPriority::Type >::Create(TAttribute< EColumnSortPriority::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->PathColumnId))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(LOCTEXT("Column_Path", "Path")) )
3251   Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(SortManager->PathColumnId.ToString());
3253   Вызывает NewColumnView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->PathColumnId, bIsColumnVisible)
3256 Если (bShowAssetAccessSpecifier)
3258   Вызывает NewColumnView->GetHeaderRow()->AddColumn( SHeaderRow::Column(SortManager->AssetAccessSpecifierColumnId) .FillWidth(160) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, SortManager->AssetAccessSpecifierColumnId))) .SortPriority(TAttribute<EColumnSortPriority::Type>::Create(TAttribute<EColumnSortPriority::Type>::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, SortManager->AssetAccessSpecifierColumnId))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(LOCTEXT("Column_AssetAccessSpecifier", "Asset Access Specifier")) )
3267   Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(SortManager->AssetAccessSpecifierColumnId.ToString());
3269   Вызывает NewColumnView->GetHeaderRow()->SetShowGeneratedColumn(SortManager->AssetAccessSpecifierColumnId, bIsColumnVisible)
3272 Возвращает NewColumnView.ToSharedRef()
```

<a id="sym-1017003"></a>

## SAssetView::GetRevisionControlColumnIconBadge

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3275 · function

```
const FSlateBrush * SAssetView::GetRevisionControlColumnIconBadge() const
```

AST · строки 3275–3285

```
3277 Если (ISourceControlModule::Get().IsEnabled())
3279   Возвращает FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon.ConnectedBadge")
3281 Иначе
3283   Возвращает nullptr
```

<a id="sym-1017004"></a>

## SAssetView::IsValidSearchToken

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3288 · function

```
bool SAssetView::IsValidSearchToken(const FString & Token) const
```

AST · строки 3288–3302

```
3290 Если ( Token.Len() == 0 )
3292   Возвращает false
3296 Если ( Token.Len() == 1 && Token[0] == '\'' )
3298   Возвращает false
3301 Возвращает true
```

<a id="sym-1017005"></a>

## SAssetView::DetermineItemCategoryFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3304 · function

```
EContentBrowserItemCategoryFilter SAssetView::DetermineItemCategoryFilter() const
```

AST · строки 3304–3333

```
3308 Объявляет — const bool bHasLegacyDelegateBindings = OnIsAssetValidForCustomToolTip.IsBound() || OnGetCustomAssetToolTip.IsBound() || OnVisualizeAssetToolTip.IsBound() || OnAssetToolTipClosing.IsBound() || OnShouldFilterAsset.IsBound();
3314 Объявляет — EContentBrowserItemCategoryFilter ItemCategoryFilter = bHasLegacyDelegateBindings ? EContentBrowserItemCategoryFilter::IncludeAssets : InitialCategoryFilter;
3315 Если (IsShowingCppContent())
3317   Обновляет ItemCategoryFilter операцией |= с EContentBrowserItemCategoryFilter::IncludeClasses
3319 Иначе
3321   Обновляет ItemCategoryFilter операцией &= с ~EContentBrowserItemCategoryFilter::IncludeClasses
3323 Обновляет ItemCategoryFilter операцией |= с EContentBrowserItemCategoryFilter::IncludeCollections
3324 Если (IsShowingRedirectors())
3326   Обновляет ItemCategoryFilter операцией |= с EContentBrowserItemCategoryFilter::IncludeRedirectors
3328 Иначе
3330   Обновляет ItemCategoryFilter операцией &= с ~EContentBrowserItemCategoryFilter::IncludeRedirectors
3332 Возвращает ItemCategoryFilter
```

<a id="sym-1017006"></a>

## SAssetView::CreateBackendDataFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3335 · function

```
FContentBrowserDataFilter SAssetView::CreateBackendDataFilter(bool bInvalidateCache) const
```

AST с фрагментами · строки 3335–3445

```
3339 Объявляет — const bool bHasCollections = ContentSources.HasCollections();
3340 Объявляет — const bool bRecurse = ShouldFilterRecursively();
3341 Объявляет — const bool bUsingFolders = IsShowingFolders() && !bRecurse;
3343 Объявляет — FContentBrowserDataFilter DataFilter;
3344 Записывает в DataFilter.bRecursivePaths значение bRecurse || !bUsingFolders || bHasCollections
3346 Записывает в DataFilter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFiles | ((bUsingFolders && !bHasCollections) ? EContentBrowserItemTypeFilter::IncludeFolders : EContentBrowserItemTypeFilter::IncludeNone)
3349 Записывает в DataFilter.ItemCategoryFilter значение DetermineItemCategoryFilter()
3351 Записывает в DataFilter.ItemAttributeFilter значение EContentBrowserItemAttributeFilter::IncludeProject | (IsShowingEngineContent() ? EContentBrowserItemAttributeFilter::IncludeEngine : EContentBrowserItemAttributeFilter::IncludeNone) | (IsShowingPluginContent() ? EContentBrowserItemAttributeFilter::IncludePlugins : EContentBrowserItemAttributeFilter::IncludeNone) | (IsShowingDevelopersContent() ? EContentBrowserItemAttributeFilter::IncludeDeveloper : EContentBrowserItemAttributeFilter::IncludeNone) | (IsShowingLocalizedContent() ? EContentBrowserItemAttributeFilter::IncludeLocalized : EContentBrowserItemAttributeFilter::IncludeNone)
3357 Объявляет — TSharedPtr<FPathPermissionList> CombinedFolderPermissionList = ContentBrowserUtils::GetCombinedFolderPermissionList(FolderPermissionList, IsShowingReadOnlyFolders() ? nullptr : WritableFolderPermissionList);
3359 Объявляет — UContentBrowserDataSubsystem* CBData = IContentBrowserDataModule::Get().GetSubsystem();
3360 Если (BackendCustomPathFilters.Num())
3362   Если (!CombinedFolderPermissionList.IsValid())
3364     Записывает в CombinedFolderPermissionList значение MakeShared<FPathPermissionList>()
3367   Если (!CombinedFolderPermissionList->HasAllowListEntries() && Algo::AnyOf(BackendCustomPathFilters, UE_PROJECTION_MEMBER(FPathPermissionList, HasAllowListEntries)))
3371     Вызывает CombinedFolderPermissionList->AddAllowListItem("AssetView", TEXTVIEW("/"))
3374   Объявляет — TArray<FName> SelectedPaths;
3375   Вызывает SelectedPaths.Reserve(ContentSources.GetVirtualPaths().Num())
3377   Перебор — for (FName VirtualPath : ContentSources.GetVirtualPaths())
3379     Объявляет — FName ConvertedPath;
3380     Вызывает CBData->TryConvertVirtualPath(VirtualPath, ConvertedPath)
3381     Вызывает SelectedPaths.Add(ConvertedPath)
3384   Перебор — for (const TSharedRef<const FPathPermissionList>& CustomList : BackendCustomPathFilters)
3386     Объявляет — const bool bFiltersExplicitSelection = !bRecurse && Algo::AnyOf(SelectedPaths, [&CustomList](FName SelectedPath) { return !CustomList->PassesStartsWithFilter(WriteToString<256>(SelectedPath)); });
3389     Если (!bFiltersExplicitSelection)
3391       Записывает в CombinedFolderPermissionList значение MakeShared<FPathPermissionList>(CombinedFolderPermissionList->CombinePathFilters(*CustomList))
3396 Если (bShowDisallowedAssetClassAsUnsupportedItems && AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
3399   Объявляет — FContentBrowserDataUnsupportedClassFilter& UnsupportedClassFilter = DataFilter.ExtraFilters.FindOrAddFilter<FContentBrowserDataUnsupportedClassFilter>();
3400   Записывает в UnsupportedClassFilter.ClassPermissionList значение AssetClassPermissionList
3401   Записывает в UnsupportedClassFilter.FolderPermissionList значение WritableFolderPermissionList
3404 Вызывает ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter(BackendFilter, AssetClassPermissionList, CombinedFolderPermissionList, DataFilter)
3406 Если (bHasCollections && !ContentSources.IsDynamicCollection())
3408   Объявляет — FContentBrowserDataCollectionFilter& CollectionFilter = DataFilter.ExtraFilters.FindOrAddFilter<FContentBrowserDataCollectionFilter>();
3409   Записывает в CollectionFilter.Collections значение ContentSources.GetCollections()
3410   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Fill out deprecated SelectedCollections with game project collections for backwards compatibility. Algo::TransformIf( CollectionFilter.Collections, CollectionFilter.SelectedCollections, [](const FCollectionRef& Collection) { return Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(); }, [](const FCollectionRef& Collection) { return FCollectionNameType(Collection.Name, Collection.Type); });
3417   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectionFilter.bIncludeChildCollections = !bUsingFolders;
3421 Если (OnGetCustomSourceAssets.IsBound())
3423   Объявляет — FContentBrowserDataLegacyFilter& LegacyFilter = DataFilter.ExtraFilters.FindOrAddFilter<FContentBrowserDataLegacyFilter>();
3424   Записывает в LegacyFilter.OnGetCustomSourceAssets значение OnGetCustomSourceAssets
3427 Записывает в DataFilter.CacheID значение FilterCacheID
3429 Если (bInvalidateCache)
3431   Если (ContentSources.IsIncludingVirtualPaths())
3433     Объявляет — static const FName RootPath = "/";
3434     Объявляет — const TArrayView<const FName> DataSourcePaths = ContentSources.HasVirtualPaths() ? MakeArrayView(ContentSources.GetVirtualPaths()) : MakeArrayView(&RootPath, 1);
3435     Вызывает FilterCacheID.RemoveUnusedCachedData(DataSourcePaths, DataFilter)
3437   Иначе
3440     Вызывает FilterCacheID.ClearCachedData()
3444 Возвращает DataFilter
```

<a id="sym-1017007"></a>

## SAssetView::CreateBackendDataFilter::__anon89cdee321602

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3386 · function

```
SAssetView::CreateBackendDataFilter::__anon89cdee321602(FName SelectedPath)
```

Лямбда AST · строки 3386–3388

```
3386 Захват лямбды — [&CustomList]
3387 Возвращает !CustomList->PassesStartsWithFilter(WriteToString<256>(SelectedPath))
```

<a id="sym-1017008"></a>

## SAssetView::CreateBackendDataFilter::__anon89cdee321702

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3415 · function

```
SAssetView::CreateBackendDataFilter::__anon89cdee321702(const FCollectionRef& Collection)
```

Лямбда AST · строки 3415–3415

```
3415 Захват лямбды — []
3415 Возвращает Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer()
```

<a id="sym-1017009"></a>

## SAssetView::CreateBackendDataFilter::__anon89cdee321802

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3416 · function

```
SAssetView::CreateBackendDataFilter::__anon89cdee321802(const FCollectionRef& Collection)
```

Лямбда AST · строки 3416–3416

```
3416 Захват лямбды — []
3416 Возвращает FCollectionNameType(Collection.Name, Collection.Type)
```

<a id="sym-1017010"></a>

## SAssetView::RefreshSourceItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3447 · function

```
void SAssetView::RefreshSourceItems()
```

AST · строки 3447–3477

```
3449 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SAssetView::RefreshSourceItems)
3450 Объявляет — const double RefreshSourceItemsStartTime = FPlatformTime::Seconds();
3452 Вызывает OnInterruptFiltering()
3454 Записывает в FilterSessionCorrelationGuid значение FGuid::NewGuid()
3455 Объявляет — UE::Telemetry::ContentBrowser::FBackendFilterTelemetry Telemetry(ViewCorrelationGuid, FilterSessionCorrelationGuid);
3456 Вызывает VisibleItems.Reset()
3457 Вызывает RelevantThumbnails.Reset()
3459 Если (ContentSources.OnEnumerateCustomSourceItemDatas.IsBound())
3461   Записывает в Telemetry.bHasCustomItemSources значение true
3464 Объявляет — const bool bInvalidateFilterCache = true;
3465 Объявляет — FContentBrowserDataFilter DataFilter = CreateBackendDataFilter(bInvalidateFilterCache);
3466 Записывает в Telemetry.DataFilter значение &DataFilter
3467 Объявляет — bool bChangedRecursiveness = bWereItemsRecursivelyFiltered != DataFilter.bRecursivePaths;
3468 Записывает в bWereItemsRecursivelyFiltered значение DataFilter.bRecursivePaths
3470 Вызывает Items->RefreshItemsFromBackend(ContentSources, DataFilter, !bChangedRecursiveness)
3472 Записывает в Telemetry.NumBackendItems значение Items->Num()
3473 Записывает в Telemetry.RefreshSourceItemsDurationSeconds значение FPlatformTime::Seconds() - RefreshSourceItemsStartTime
3474 Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
3475 Вызывает UE_LOGF(LogContentBrowser, VeryVerbose, "AssetView - RefreshSourceItems completed in %0.4f seconds", FPlatformTime::Seconds() - RefreshSourceItemsStartTime)
```

<a id="sym-1017011"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3479 · function

```
void FAssetViewItemCollection::RefreshItemsFromBackend(const FAssetViewContentSources & ContentSources,const FContentBrowserDataFilter & DataFilter,bool bAllowItemRecycling)
```

AST · строки 3479–3717

```
3481 Вызывает AbortTextFiltering()
3483 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
3484 Объявляет — TArray<FContentBrowserItemData> NewItemDatas;
3485 Если (DataFilter.bRecursivePaths)
3487   Вызывает NewItemDatas.Reserve(1024 * 1024)
3490 Если (ContentSources.OnEnumerateCustomSourceItemDatas.IsBound())
3492   Вызывает ContentSources.OnEnumerateCustomSourceItemDatas.Execute([&NewItemDatas](FContentBrowserItemData&& InItemData) { NewItemDatas.Add(MoveTemp(InItemData)); return true; })
3495 Если (ContentSources.IsIncludingVirtualPaths() || ContentSources.HasCollections())
3497   Если (ContentSources.HasCollections() && EnumHasAnyFlags(DataFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeCollections))
3502     Объявляет — const FContentBrowserDataCollectionFilter* CollectionFilter = DataFilter.ExtraFilters.FindFilter<FContentBrowserDataCollectionFilter>();
3503     Если (CollectionFilter && !CollectionFilter->bIncludeChildCollections)
3505       Объявляет — TArray<FCollectionNameType> ChildCollections;
3506       Перебор — for(const FCollectionRef& Collection : ContentSources.GetCollections())
3508         Вызывает ChildCollections.Reset()
3509         Вызывает Collection.Container->GetChildCollections(Collection.Name, Collection.Type, ChildCollections)
3511         Перебор — for (const FCollectionNameType& ChildCollection : ChildCollections)
3514           Объявляет — FContentBrowserItemData FolderItemData( nullptr, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Collection, *(TEXT("/Collections/") / Collection.Container->MakeCollectionPath(ChildCollection.Name, ChildCollection.Type)), ChildCollection.Name, FText::FromName(ChildCollection.Name), nullptr, FName() );
3524           Вызывает NewItemDatas.Add(MoveTemp(FolderItemData))
3530   Если (ContentSources.IsIncludingVirtualPaths())
3532     Вызывает SCOPED_NAMED_EVENT(FetchCBItems, FColor::White)
3533     Объявляет — static const FName RootPath = "/";
3534     Объявляет — const TArrayView<const FName> DataSourcePaths = ContentSources.HasVirtualPaths() ? MakeArrayView(ContentSources.GetVirtualPaths()) : MakeArrayView(&RootPath, 1);
3535     Перебор — for (const FName& DataSourcePath : DataSourcePaths)
3538       Вызывает ensure(DataSourcePath == RootPath || !FStringView(FNameBuilder(DataSourcePath)).EndsWith(TEXT('/')))
3539       Вызывает ContentBrowserData->EnumerateItemsUnderPath(DataSourcePath, DataFilter, [&NewItemDatas](FContentBrowserItemData&& Item) { NewItemDatas.Add(MoveTemp(Item)); return true; })
3544 Объявляет — TArray<TSharedPtr<FAssetViewItem>> OldItems = MoveTemp(Items);
3545 Объявляет — FHashTable OldLookup = MoveTemp(Lookup);
3546 Объявляет — TArray<FContentBrowserItemKey> OldItemKeys;
3547 Вызывает OldItemKeys.AddZeroed(OldItems.Num())
3548 Вызывает ParallelFor(TEXT("ExtractOldItemKeys"), OldItems.Num(), 16 * 1024, [&OldItems, &OldItemKeys](int32 Index) { if (OldItems[Index].IsValid()) { OldItemKeys[Index] = FContentBrowserItemKey(OldItems[Index]->GetItem()); } })
3556 Вызывает Items.Reset(NewItemDatas.Num())
3557 Вызывает Items.AddZeroed(NewItemDatas.Num())
3558 Записывает в bItemsPendingRemove значение false
3561 Объявляет — uint32 HashSize = FDefaultSparseSetAllocator::GetNumberOfHashBuckets(Items.Num());
3562 Объявляет — std::atomic<bool> bAnyFolders(false);
3563 Объявляет — std::atomic<bool> bAnyRecycled(false);
3564 Вызывает Lookup.Clear(HashSize, Items.Num())
3567 Объявляет — UE::FMutex OldItemMutex;
3568 Вызывает SCOPED_NAMED_EVENT(CreateItems, FColor::White)
3569 Вызывает ParallelFor(TEXT("CreateFAssetViewItem"), NewItemDatas.Num(), 16 * 1024, [&NewItemDatas, &OldItems, &OldLookup, &OldItemKeys, bAllowItemRecycling, &bAnyRecycled, &bAnyFolders, &OldItemMutex, this](int32 Index) { FContentBrowserItemData& ItemData = NewItemDatas[Index]; FName VirtualPath = ItemData.GetVirtualPath(); int32 OldItemIndex = INDEX_NONE; FContentBrowserItemKey ItemKey(ItemData); uint32 Hash = HashItem(ItemData); if (bAllowItemRecycling) { for (OldItemIndex = OldLookup.First(Hash); OldLookup.IsValid(OldItemIndex); OldItemIndex = OldLookup.Next(OldItemIndex)) { if (ItemKey == OldItemKeys[OldItemIndex]) { bAnyRecycled.store(true, std::memory_order_relaxed); break; } } } if (ItemData.IsFolder()) { bAnyFolders.store(true, std::memory_order_relaxed); } if (OldLookup.IsValid(OldItemIndex)) { TSharedPtr<FAssetViewItem> OldItem; // Try and acquire old item if another thread doesn't get there first (folder items share keys) { UE::TUniqueLock OldItemLock(OldItemMutex); OldItem = MoveTemp(OldItems[OldItemIndex]); OldItems[OldItemIndex].Reset(); } if (OldItem.IsValid()) { OldItem->ResetItemData(OldItemIndex, Index, MoveTemp(ItemData)); Items[Index] = MoveTemp(OldItem); Lookup.Add_Concurrent(Hash, Index); return; } } // Was not able to recycle an old item TSharedPtr<FAssetViewItem> NewItem = MakeShared<FAssetViewItem>(Index, MoveTemp(ItemData)); NewItem->ConfigureAssetPathText(bShowingContentVersePath); Items[Index] = MoveTemp(NewItem); Lookup.Add_Concurrent(Hash, Index); }, UE::AssetView::AllowParallelism ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
3622 Вызывает ResetFilterState()
3624 Записывает в NumValidItems значение Items.Num()
3625 Если (bAnyFolders.load())
3627   Вызывает SCOPED_NAMED_EVENT(MergeDuplicates, FColor::White)
3631   Вызывает ParallelFor(TEXT("MergeDuplicates"), HashSize, 8, [this](int32 JobIndex) { uint32 Bucket = *reinterpret_cast<uint32*>(&JobIndex); for (uint32 StartIndex = Lookup.First(Bucket); Lookup.IsValid(StartIndex); StartIndex = Lookup.Next(StartIndex)) { if (!Items[StartIndex]->IsFolder()) { continue; } TArray<uint32, TInlineAllocator<4>> ToMerge; FContentBrowserItemKey MergeWithKey(Items[StartIndex]->GetItem()); uint32 Other = Lookup.Next(StartIndex); while (Lookup.IsValid(Other)) { check(Items[Other].IsValid()); FContentBrowserItemKey OtherKey(Items[Other]->GetItem()); if (MergeWithKey == OtherKey) { uint32 ToRemove = Other; Other = Lookup.Next(Other); Lookup.Remove(Bucket, ToRemove); ToMerge.Add(ToRemove); } else { Other = Lookup.Next(Other); } } // For determinism, make sure we merge items preserving their original order. // Different items may have different display data, and Lookup.Add_Concurrent // could cause us to select different items to display each time we refresh. if (!ToMerge.IsEmpty()) { ToMerge.Add(StartIndex); ToMerge.Sort(); const uint32 MergeToIndex = ToMerge[0]; if (StartIndex != MergeToIndex) { checkf(Items[MergeToIndex]->GetItem().GetInternalItems().Num() == 1, TEXT("New items should only have a single internal item before merging.")); // Update the Item's index to StartIndex. Items[MergeToIndex]->ResetItemData(MergeToIndex, StartIndex, *Items[MergeToIndex]->GetItem().GetPrimaryInternalItem()); } for (uint32 ToRemove : MakeArrayView(ToMerge).RightChop(1)) { TSharedPtr<FAssetViewItem> RemovedItem = MarkItemRemoved(ToRemove); Items[MergeToIndex]->AppendItemData(RemovedItem->GetItem()); Items[ToRemove].Reset(); } // Make sure StartIndex still points to the merged item. if (StartIndex != MergeToIndex) { Swap(Items[StartIndex], Items[MergeToIndex]); Swap(FilterState[StartIndex], FilterState[MergeToIndex]); } } } }, EParallelForFlags::Unbalanced | (UE::AssetView::AllowParallelism ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread))
3699 Записывает в bItemsPendingRemove значение false
3702 Если (bAnyRecycled.load())
3704   Перебор — for (const TSharedPtr<FAssetViewItem>& Item : Items)
3706     Если (Item.IsValid())
3708       Вызывает Item->BroadcastItemDataChanged()
3714 Записывает в bAllItemsPassedTextFilter значение true
3715 Вызывает CompiledTextFilter.Reset()
3716 Записывает в bCompiledTextFilterRequiresVersePaths значение false
```

<a id="sym-1017012"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321902

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3492 · function

```
FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321902(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 3492–3492

```
3492 Захват лямбды — [&NewItemDatas]
3492 Вызывает NewItemDatas.Add(MoveTemp(InItemData))
3492 Возвращает true
```

<a id="sym-1017013"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321a02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3539 · function

```
FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321a02(FContentBrowserItemData&& Item)
```

Лямбда AST · строки 3539–3539

```
3539 Захват лямбды — [&NewItemDatas]
3539 Вызывает NewItemDatas.Add(MoveTemp(Item))
3539 Возвращает true
```

<a id="sym-1017014"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321b02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3549 · function

```
FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321b02(int32 Index)
```

Лямбда AST · строки 3549–3554

```
3549 Захват лямбды — [&OldItems, &OldItemKeys]
3550 Если (OldItems[Index].IsValid())
3552   Записывает в OldItemKeys[Index] значение FContentBrowserItemKey(OldItems[Index]->GetItem())
```

<a id="sym-1017015"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321c02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3570 · function

```
FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321c02(int32 Index)
```

Лямбда AST · строки 3570–3618

```
3570 Захват лямбды — [&NewItemDatas, &OldItems, &OldLookup, &OldItemKeys, bAllowItemRecycling, &bAnyRecycled, &bAnyFolders, &OldItemMutex, this]
3571 Объявляет — FContentBrowserItemData& ItemData = NewItemDatas[Index];
3572 Объявляет — FName VirtualPath = ItemData.GetVirtualPath();
3573 Объявляет — int32 OldItemIndex = INDEX_NONE;
3575 Объявляет — FContentBrowserItemKey ItemKey(ItemData);
3576 Объявляет — uint32 Hash = HashItem(ItemData);
3577 Если (bAllowItemRecycling)
3579   Цикл — for (OldItemIndex = OldLookup.First(Hash); OldLookup.IsValid(OldItemIndex); OldItemIndex = OldLookup.Next(OldItemIndex))
3581     Если (ItemKey == OldItemKeys[OldItemIndex])
3583       Вызывает bAnyRecycled.store(true, std::memory_order_relaxed)
3584       Выходит из ближайшего цикла или switch — break;
3589 Если (ItemData.IsFolder())
3591   Вызывает bAnyFolders.store(true, std::memory_order_relaxed)
3594 Если (OldLookup.IsValid(OldItemIndex))
3596   Объявляет — TSharedPtr<FAssetViewItem> OldItem;
3599   Объявляет — UE::TUniqueLock OldItemLock(OldItemMutex);
3600   Записывает в OldItem значение MoveTemp(OldItems[OldItemIndex])
3601   Вызывает OldItems[OldItemIndex].Reset()
3604   Если (OldItem.IsValid())
3606     Вызывает OldItem->ResetItemData(OldItemIndex, Index, MoveTemp(ItemData))
3607     Записывает в Items[Index] значение MoveTemp(OldItem)
3608     Вызывает Lookup.Add_Concurrent(Hash, Index)
3609     Завершает вызов без значения
3614 Объявляет — TSharedPtr<FAssetViewItem> NewItem = MakeShared<FAssetViewItem>(Index, MoveTemp(ItemData));
3615 Вызывает NewItem->ConfigureAssetPathText(bShowingContentVersePath)
3616 Записывает в Items[Index] значение MoveTemp(NewItem)
3617 Вызывает Lookup.Add_Concurrent(Hash, Index)
```

<a id="sym-1017016"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321d02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3631 · function

```
FAssetViewItemCollection::RefreshItemsFromBackend::__anon89cdee321d02(int32 JobIndex)
```

Лямбда AST · строки 3631–3695

```
3631 Захват лямбды — [this]
3632 Объявляет — uint32 Bucket = *reinterpret_cast<uint32*>(&JobIndex);
3633 Цикл — for (uint32 StartIndex = Lookup.First(Bucket); Lookup.IsValid(StartIndex); StartIndex = Lookup.Next(StartIndex))
3635   Если (!Items[StartIndex]->IsFolder())
3637     Переходит к следующей итерации — continue;
3640   Объявляет — TArray<uint32, TInlineAllocator<4>> ToMerge;
3642   Объявляет — FContentBrowserItemKey MergeWithKey(Items[StartIndex]->GetItem());
3643   Объявляет — uint32 Other = Lookup.Next(StartIndex);
3644   Цикл с условием — while (Lookup.IsValid(Other))
3646     Вызывает check(Items[Other].IsValid())
3647     Объявляет — FContentBrowserItemKey OtherKey(Items[Other]->GetItem());
3648     Если (MergeWithKey == OtherKey)
3650       Объявляет — uint32 ToRemove = Other;
3651       Записывает в Other значение Lookup.Next(Other)
3652       Вызывает Lookup.Remove(Bucket, ToRemove)
3653       Вызывает ToMerge.Add(ToRemove)
3655     Иначе
3657       Записывает в Other значение Lookup.Next(Other)
3664   Если (!ToMerge.IsEmpty())
3666     Вызывает ToMerge.Add(StartIndex)
3667     Вызывает ToMerge.Sort()
3669     Объявляет — const uint32 MergeToIndex = ToMerge[0];
3671     Если (StartIndex != MergeToIndex)
3673       Вызывает checkf(Items[MergeToIndex]->GetItem().GetInternalItems().Num() == 1, TEXT("New items should only have a single internal item before merging."))
3676       Вызывает Items[MergeToIndex]->ResetItemData(MergeToIndex, StartIndex, *Items[MergeToIndex]->GetItem().GetPrimaryInternalItem())
3679     Перебор — for (uint32 ToRemove : MakeArrayView(ToMerge).RightChop(1))
3681       Объявляет — TSharedPtr<FAssetViewItem> RemovedItem = MarkItemRemoved(ToRemove);
3682       Вызывает Items[MergeToIndex]->AppendItemData(RemovedItem->GetItem())
3683       Вызывает Items[ToRemove].Reset()
3687     Если (StartIndex != MergeToIndex)
3689       Вызывает Swap(Items[StartIndex], Items[MergeToIndex])
3690       Вызывает Swap(FilterState[StartIndex], FilterState[MergeToIndex])
```

<a id="sym-1017017"></a>

## SAssetView::IsFilteringRecursively

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3719 · function

```
bool SAssetView::IsFilteringRecursively() const
```

AST · строки 3719–3743

```
3721 Если (!bFilterRecursivelyWithBackendFilter)
3723   Возвращает false
3727 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
3729   Если (TSharedPtr<SFilterList> FilterBarPinned = FilterBar.Pin())
3731     Возвращает FilterBarPinned->IsFilteringPathsRecursively()
3737 Если (const FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
3739   Возвращает EditorConfig->bFilterRecursively
3742 Возвращает GetDefault<UContentBrowserSettings>()->FilterRecursively
```

<a id="sym-1017018"></a>

## SAssetView::IsToggleFilteringRecursivelyAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3745 · function

```
bool SAssetView::IsToggleFilteringRecursivelyAllowed() const
```

AST · строки 3745–3748

```
3747 Возвращает bFilterRecursivelyWithBackendFilter
```

<a id="sym-1017019"></a>

## SAssetView::ToggleFilteringRecursively

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3750 · function

```
void SAssetView::ToggleFilteringRecursively()
```

AST · строки 3750–3766

```
3752 Вызывает check(IsToggleFilteringRecursivelyAllowed())
3754 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->FilterRecursively;
3756 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
3758   Записывает в bNewState значение !EditorConfig->bFilterRecursively
3760   Записывает в EditorConfig->bFilterRecursively значение bNewState
3761   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
3764 Записывает в GetMutableDefault<UContentBrowserSettings>()->FilterRecursively значение bNewState
3765 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017020"></a>

## SAssetView::ShouldFilterRecursively

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3768 · function

```
bool SAssetView::ShouldFilterRecursively() const
```

AST · строки 3768–3807

```
3771 Если (bUserSearching)
3773   Возвращает true
3776 Если (IsFilteringRecursively())
3778   Если (!BackendFilter.IsEmpty() )
3780     Возвращает true
3784   Если (FrontendFilters.IsValid())
3786     Перебор — for (const TSharedPtr<IFilter<FAssetFilterType>>& Filter : *FrontendFilters.Get())
3788       Если (const auto* FrontendFilter = static_cast<FFrontendFilter*>(Filter.Get()))
3790         Если (!FrontendFilter->IsInverseFilter())
3792           Возвращает true
3800 Если (ContentSources.IsEmpty())
3802   Возвращает true
3806 Возвращает false
```

<a id="sym-1017021"></a>

## SAssetView::RefreshFilteredItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3809 · function

```
void SAssetView::RefreshFilteredItems()
```

AST с фрагментами · строки 3809–3862

```
3811 Объявляет — const double RefreshFilteredItemsStartTime = FPlatformTime::Seconds();
3813 Вызывает OnInterruptFiltering()
3815 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (AssetSearchOverride.IsValid() && AssetSearchOverride->IsOverrideActive())
3818 Объявляет — UE::Editor::ContentBrowser::Extension::FInternalApiWrapper& SearchOverrideApi = AssetSearchOverride->GetInternalApi();
3819 Вызывает SearchOverrideApi.OnFilteringReset()
3821 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS FilteredAssetItems.Reset();
3824 Вызывает AlreadyAddedOriginalAssets.Reset()
3825 Вызывает FilteredAssetItemTypeCounts.Reset()
3826 Вызывает RelevantThumbnails.Reset()
3828 Записывает в AmortizeStartTime значение 0
3829 Записывает в InitialNumAmortizedTasks значение 0
3831 Записывает в LastSortTime значение 0
3832 Записывает в bPendingSortFilteredItems значение true
3834 Вызывает Items->AbortTextFiltering()
3835 Вызывает Items->ResetFilterState()
3836 Если (TextFilter.IsValid())
3838   Вызывает Items->StartTextFiltering(TextFilter)
3842 Если (IsFrontendFilterActive() && FrontendFilters.IsValid())
3844   Объявляет — static const FName RootPath = "/";
3845   Объявляет — const TArrayView<const FName> DataSourcePaths = ContentSources.HasVirtualPaths() ? MakeArrayView(ContentSources.GetVirtualPaths()) : MakeArrayView(&RootPath, 1);
3847   Объявляет — const bool bInvalidateFilterCache = false;
3848   Объявляет — const FContentBrowserDataFilter DataFilter = CreateBackendDataFilter(bInvalidateFilterCache);
3850   Перебор — for (const TSharedPtr<IFilter<FAssetFilterType>>& Filter : *FrontendFilters.Get())
3853     Объявляет — const TSharedPtr<FFrontendFilter>& FrontendFilter = StaticCastSharedPtr<FFrontendFilter>(Filter);
3854     Если (FrontendFilter.IsValid())
3856       Вызывает FrontendFilter->SetCurrentFilter(DataSourcePaths, DataFilter)
3861 Вызывает UE_LOGF(LogContentBrowser, VeryVerbose, "AssetView - RefreshFilteredItems completed in %0.4f seconds", FPlatformTime::Seconds() - RefreshFilteredItemsStartTime)
```

<a id="sym-1017022"></a>

## SAssetView::GetContentBrowserConfig

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3864 · function

```
FContentBrowserInstanceConfig * SAssetView::GetContentBrowserConfig() const
```

AST · строки 3864–3874

```
3866 Если (TSharedPtr<SContentBrowser> ContentBrowser = OwningContentBrowser.Pin())
3868   Если (UContentBrowserConfig* EditorConfig = UContentBrowserConfig::Get())
3870     Возвращает UContentBrowserConfig::Get()->Instances.Find(ContentBrowser->GetInstanceName())
3873 Возвращает nullptr
```

<a id="sym-1017023"></a>

## SAssetView::GetAssetViewConfig

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3876 · function

```
FAssetViewInstanceConfig * SAssetView::GetAssetViewConfig() const
```

AST · строки 3876–3891

```
3878 Если (TSharedPtr<SContentBrowser> ContentBrowser = OwningContentBrowser.Pin())
3880   Объявляет — const FName InstanceName = ContentBrowser->GetInstanceName();
3881   Если (!InstanceName.IsNone())
3883     Если (UAssetViewConfig* Config = UAssetViewConfig::Get())
3885       Возвращает &Config->GetInstanceConfig(InstanceName)
3890 Возвращает nullptr
```

<a id="sym-1017024"></a>

## SAssetView::BindCommands

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3893 · function

```
void SAssetView::BindCommands()
```

AST · строки 3893–3936

```
3895 Записывает в Commands значение TSharedPtr<FUICommandList>(new FUICommandList)
3897 Вызывает Commands->MapAction(FGenericCommands::Get().Copy, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::ExecuteCopy, EAssetViewCopyType::ExportTextPath) ))
3901 Вызывает Commands->MapAction(FContentBrowserCommands::Get().AssetViewCopyObjectPath, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::ExecuteCopy, EAssetViewCopyType::ObjectPath) ))
3905 Вызывает Commands->MapAction(FContentBrowserCommands::Get().AssetViewCopyPackageName, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::ExecuteCopy, EAssetViewCopyType::PackageName) ))
3909 Вызывает Commands->MapAction(FGenericCommands::Get().Paste, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::ExecutePaste), FCanExecuteAction::CreateSP(this, &SAssetView::IsAssetPathSelected) ))
3914 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
3916   Вызывает Commands->MapAction(FContentBrowserCommands::Get().GridViewShortcut, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Tile), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAssetView::IsCurrentViewType, EAssetViewType::Tile) ))
3922   Вызывает Commands->MapAction(FContentBrowserCommands::Get().ListViewShortcut, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::List), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAssetView::IsCurrentViewType, EAssetViewType::List) ))
3928   Вызывает Commands->MapAction(FContentBrowserCommands::Get().ColumnViewShortcut, FUIAction( FExecuteAction::CreateSP(this, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Column), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAssetView::IsCurrentViewType, EAssetViewType::Column) ))
3935 Вызывает FInputBindingManager::Get().RegisterCommandList(FContentBrowserCommands::Get().GetContextName(), Commands.ToSharedRef())
```

<a id="sym-1017025"></a>

## SAssetView::PopulateSelectedFilesAndFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3938 · function

```
void SAssetView::PopulateSelectedFilesAndFolders(TArray<FContentBrowserItem> & OutSelectedFolders,TArray<FContentBrowserItem> & OutSelectedFiles) const
```

AST · строки 3938–3951

```
3940 Перебор — for (const FContentBrowserItem& SelectedItem : GetSelectedItems())
3942   Если (SelectedItem.IsFile())
3944     Вызывает OutSelectedFiles.Add(SelectedItem)
3946   Иначе
3946     Если (SelectedItem.IsFolder())
3948       Вызывает OutSelectedFolders.Add(SelectedItem)
```

<a id="sym-1017026"></a>

## SAssetView::ExecuteCopy

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3953 · function

```
void SAssetView::ExecuteCopy(EAssetViewCopyType InCopyType) const
```

AST · строки 3953–3985

```
3955 Объявляет — TArray<FContentBrowserItem> SelectedFiles;
3956 Объявляет — TArray<FContentBrowserItem> SelectedFolders;
3958 Вызывает PopulateSelectedFilesAndFolders(SelectedFolders, SelectedFiles)
3960 Объявляет — FString ClipboardText;
3961 Если (SelectedFiles.Num() > 0)
3963   Выбор ветви — switch (InCopyType)
3965     Ветка EAssetViewCopyType::ExportTextPath
3966       Обновляет ClipboardText операцией += с ContentBrowserUtils::GetItemReferencesText(SelectedFiles)
3967       Выходит из ближайшего цикла или switch — break;
3969     Ветка EAssetViewCopyType::ObjectPath
3970       Обновляет ClipboardText операцией += с ContentBrowserUtils::GetItemObjectPathText(SelectedFiles)
3971       Выходит из ближайшего цикла или switch — break;
3973     Ветка EAssetViewCopyType::PackageName
3974       Обновляет ClipboardText операцией += с ContentBrowserUtils::GetItemPackageNameText(SelectedFiles)
3975       Выходит из ближайшего цикла или switch — break;
3979 Вызывает ExecuteCopyFolders(SelectedFolders, ClipboardText)
3981 Если (!ClipboardText.IsEmpty())
3983   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-1017027"></a>

## SAssetView::ExecuteCopyFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3987 · function

```
void SAssetView::ExecuteCopyFolders(const TArray<FContentBrowserItem> & InSelectedFolders,FString & OutClipboardText) const
```

AST · строки 3987–3998

```
3989 Объявляет — const FString FolderReferencesText = ContentBrowserUtils::GetFolderReferencesText(InSelectedFolders);
3990 Если (!FolderReferencesText.IsEmpty())
3992   Если (!OutClipboardText.IsEmpty())
3994     Обновляет OutClipboardText операцией += с LINE_TERMINATOR
3996   Обновляет OutClipboardText операцией += с FolderReferencesText
```

<a id="sym-1017028"></a>

## IsValidObjectPath

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4000 · function

```
bool IsValidObjectPath(const FString & Path,FString & OutObjectClassName,FString & OutObjectPath,FString & OutPackageName)
```

AST · строки 4000–4015

```
4002 Если (FPackageName::ParseExportTextPath(Path, &OutObjectClassName, &OutObjectPath))
4004   Если (UClass* ObjectClass = UClass::TryFindTypeSlow<UClass>(OutObjectClassName, EFindFirstObjectOptions::ExactClass))
4006     Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(OutObjectPath)
4007     Если (FPackageName::IsValidLongPackageName(OutPackageName))
4009       Возвращает true
4014 Возвращает false
```

<a id="sym-1017029"></a>

## ContainsT3D

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4017 · function

```
bool ContainsT3D(const FString & ClipboardText)
```

AST · строки 4017–4021

```
4019 Возвращает (ClipboardText.StartsWith(TEXT("Begin Object")) && ClipboardText.EndsWith(TEXT("End Object"))) || (ClipboardText.StartsWith(TEXT("Begin Map")) && ClipboardText.EndsWith(TEXT("End Map")))
```

<a id="sym-1017030"></a>

## SAssetView::ExecutePaste

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4023 · function

```
void SAssetView::ExecutePaste()
```

AST · строки 4023–4082

```
4025 Объявляет — FString AssetPaths;
4026 Объявляет — TArray<FString> AssetPathsSplit;
4029 Вызывает FPlatformApplicationMisc::ClipboardPaste(AssetPaths)
4032 Вызывает AssetPaths.TrimEndInline()
4033 Если (!ContainsT3D(AssetPaths))
4035   Вызывает AssetPaths.ParseIntoArrayLines(AssetPathsSplit)
4038   Объявляет — TArray<UObject*> AssetsToCopy;
4039   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
4040   Перебор — for (const FString& AssetPath : AssetPathsSplit)
4043     Объявляет — FString ObjectClassName;
4044     Объявляет — FString ObjectPath;
4045     Объявляет — FString PackageName;
4046     Если (IsValidObjectPath(AssetPath, ObjectClassName, ObjectPath, PackageName))
4049       Если (AssetToolsModule.Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesStartsWithFilter(ObjectClassName))
4051         Объявляет — FLinkerInstancingContext InstancingContext({ ULevel::LoadAllExternalObjectsTag });
4052         Объявляет — UObject* ObjectToCopy = LoadObject<UObject>(nullptr, *ObjectPath, nullptr, LOAD_None, nullptr, &InstancingContext);
4053         Если (ObjectToCopy && !ObjectToCopy->IsA(UClass::StaticClass()))
4055           Вызывает AssetsToCopy.Add(ObjectToCopy)
4061   Если (AssetsToCopy.Num())
4063     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
4064     Если (ensure(ContentBrowserData))
4066       Перебор — for (const FName& SelectedVirtualPath : ContentSources.GetVirtualPaths())
4068         Объявляет — const FContentBrowserItem SelectedItem = ContentBrowserData->GetItemAtPath(SelectedVirtualPath, EContentBrowserItemTypeFilter::IncludeFolders);
4069         Если (SelectedItem.IsValid())
4071           Объявляет — FName PackagePath;
4072           Если (SelectedItem.Legacy_TryGetPackagePath(PackagePath))
4074             Вызывает ContentBrowserUtils::CopyAssets(AssetsToCopy, PackagePath.ToString())
4075             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017031"></a>

## SAssetView::IsCustomViewSet

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4084 · function

```
bool SAssetView::IsCustomViewSet() const
```

Возвращает результат ViewExtender.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4084–4087

```
4086 Возвращает ViewExtender.IsValid()
```

<a id="sym-1017032"></a>

## SAssetView::CreateCustomView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4089 · function

```
TSharedRef<SWidget> SAssetView::CreateCustomView()
```

AST · строки 4089–4092

```
4091 Возвращает IsCustomViewSet() ? ViewExtender->CreateView(&FilteredAssetItems) : SNullWidget::NullWidget
```

<a id="sym-1017033"></a>

## SAssetView::ToggleShowAllFolder

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4094 · function

```
void SAssetView::ToggleShowAllFolder()
```

AST · строки 4094–4099

```
4096 Объявляет — const bool bNewValue = !IsShowingAllFolder();
4097 Записывает в GetMutableDefault<UContentBrowserSettings>()->bShowAllFolder значение bNewValue
4098 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017034"></a>

## SAssetView::IsShowingAllFolder

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4101 · function

```
bool SAssetView::IsShowingAllFolder() const
```

AST · строки 4101–4104

```
4103 Возвращает GetDefault<UContentBrowserSettings>()->bShowAllFolder
```

<a id="sym-1017035"></a>

## SAssetView::ToggleOrganizeFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4106 · function

```
void SAssetView::ToggleOrganizeFolders()
```

AST · строки 4106–4111

```
4108 Объявляет — const bool bNewValue = !IsOrganizingFolders();
4109 Записывает в GetMutableDefault<UContentBrowserSettings>()->bOrganizeFolders значение bNewValue
4110 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017036"></a>

## SAssetView::IsOrganizingFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4113 · function

```
bool SAssetView::IsOrganizingFolders() const
```

AST · строки 4113–4116

```
4115 Возвращает GetDefault<UContentBrowserSettings>()->bOrganizeFolders
```

<a id="sym-1017037"></a>

## SAssetView::SetMajorityAssetType

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4118 · function

```
void SAssetView::SetMajorityAssetType(FName NewMajorityAssetType)
```

AST · строки 4118–4334

```
4120 Если (CurrentViewType != EAssetViewType::Column)
4122   Завершает вызов без значения
4125 Объявляет — auto IsFixedColumn = [this](FName InColumnId) { const bool bIsFixedNameColumn = InColumnId == SortManager->NameColumnId; const bool bIsFixedRevisionControlColumn = InColumnId == SortManager->RevisionControlColumnId; const bool bIsFixedClassColumn = bShowTypeInColumnView && InColumnId == SortManager->ClassColumnId; const bool bIsFixedPathColumn = bShowPathInColumnView && InColumnId == SortManager->PathColumnId; const bool bIsFixedAssetAccessSpecifierColumn = bShowAssetAccessSpecifier && InColumnId == SortManager->AssetAccessSpecifierColumnId; return bIsFixedNameColumn || bIsFixedRevisionControlColumn || bIsFixedClassColumn || bIsFixedPathColumn || bIsFixedAssetAccessSpecifierColumn; };
4136 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
4138 Объявляет — bool bHasDynamicColumns = ContentBrowserModule.IsDynamicTagAssetClass(FTopLevelAssetPath(NewMajorityAssetType.ToString()));
4140 Если ( NewMajorityAssetType != MajorityAssetType || bHasDynamicColumns)
4142   Вызывает UE_LOGF(LogContentBrowser, Verbose, "The majority of assets in the view are of type: %ls", *NewMajorityAssetType.ToString())
4144   Записывает в MajorityAssetType значение NewMajorityAssetType
4145   Записывает в MajorityAssetTypeText значение FText::GetEmpty()
4147   Объявляет — TArray<FName> AddedColumns;
4148   Объявляет — TSharedPtr<SListView<TSharedPtr<FAssetViewItem>>> ViewToUse = ColumnView;
4151   Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ViewToUse->GetHeaderRow()->GetColumns();
4153   Цикл — for ( int32 ColumnIdx = Columns.Num() - 1; ColumnIdx >= 0; --ColumnIdx )
4155     Объявляет — const FName ColumnId = Columns[ColumnIdx].ColumnId;
4157     Если ( ColumnId != NAME_None && !IsFixedColumn(ColumnId) )
4159       Вызывает ViewToUse->GetHeaderRow()->RemoveColumn(ColumnId)
4165   Операция — struct FSortOrder { bool bSortRelevant; FName SortColumn; FSortOrder(bool bInSortRelevant, const FName& InSortColumn) : bSortRelevant(bInSortRelevant), SortColumn(InSortColumn) {} }
4171   Объявляет — TArray<FSortOrder> CurrentSortOrder;
4172   Цикл — for (int32 PriorityIdx = 0; PriorityIdx < EColumnSortPriority::Max; PriorityIdx++)
4174     Объявляет — const FName SortColumn = SortManager->GetSortColumnId(static_cast<EColumnSortPriority::Type>(PriorityIdx));
4175     Если (SortColumn != NAME_None)
4177       Объявляет — const bool bSortRelevant = SortColumn == FAssetViewSortManager::NameColumnId || SortColumn == FAssetViewSortManager::ClassColumnId || SortColumn == FAssetViewSortManager::PathColumnId || SortColumn == FAssetViewSortManager::AssetAccessSpecifierColumnId;
4181       Вызывает CurrentSortOrder.Add(FSortOrder(bSortRelevant, SortColumn))
4186   Перебор — for (const FAssetViewCustomColumn& Column : CustomColumns)
4188     Объявляет — FName TagName = Column.ColumnName;
4190     Если (AddedColumns.Contains(TagName))
4192       Переходит к следующей итерации — continue;
4194     Вызывает AddedColumns.Add(TagName)
4196     Вызывает ViewToUse->GetHeaderRow()->AddColumn( SHeaderRow::Column(TagName) .SortMode(TAttribute< EColumnSortMode::Type >::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, TagName))) .SortPriority(TAttribute< EColumnSortPriority::Type >::Create(TAttribute< EColumnSortPriority::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, TagName))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(Column.DisplayName) .DefaultTooltip(Column.TooltipText) .FillWidth(180))
4205     Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(TagName.ToString());
4207     Вызывает ViewToUse->GetHeaderRow()->SetShowGeneratedColumn(TagName, bIsColumnVisible)
4210     Цикл — for (int32 SortIdx = 0; SortIdx < CurrentSortOrder.Num(); SortIdx++)
4212       Если (TagName == CurrentSortOrder[SortIdx].SortColumn)
4214         Записывает в CurrentSortOrder[SortIdx].bSortRelevant значение true
4220   Если (NewMajorityAssetType != NAME_None)
4222     Объявляет — FContentBrowserItemDataAttributeValues UnionedItemAttributes;
4225     Объявляет — TSharedPtr<FAssetViewItem> MajorityAssetItem;
4226     Перебор — for (const TSharedPtr<FAssetViewItem>& FilteredAssetItem : FilteredAssetItems)
4228       Объявляет — const FContentBrowserItemDataAttributeValue ClassValue = FilteredAssetItem->GetItem().GetItemAttribute(ContentBrowserItemAttributes::ItemTypeName);
4229       Если (ClassValue.IsValid() && ClassValue.GetValue<FName>() == NewMajorityAssetType)
4231         Если (bHasDynamicColumns)
4233           Объявляет — const FContentBrowserItemDataAttributeValues ItemAttributes = FilteredAssetItem->GetItem().GetItemAttributes(/*bIncludeMetaData*/true);
4234           Вызывает UnionedItemAttributes.Append(ItemAttributes)
4235           Записывает в MajorityAssetItem значение FilteredAssetItem
4237         Иначе
4239           Записывает в MajorityAssetItem значение FilteredAssetItem
4240           Выходит из ближайшего цикла или switch — break;
4245     Записывает в MajorityAssetTypeText значение MajorityAssetItem ? MajorityAssetItem->GetAssetClassText() : FText::GetEmpty()
4248     Если (MajorityAssetItem)
4250       Объявляет — FContentBrowserItemDataAttributeValues ItemAttributes = bHasDynamicColumns ? UnionedItemAttributes : MajorityAssetItem->GetItem().GetItemAttributes(/*bIncludeMetaData*/true);
4253       Перебор — for (const auto& TagPair : ItemAttributes)
4255         Если (IsFixedColumn(TagPair.Key))
4258           Переходит к следующей итерации — continue;
4261         Если (TagPair.Value.GetMetaData().AttributeType == UObject::FAssetRegistryTag::TT_Hidden)
4264           Переходит к следующей итерации — continue;
4267         Если (!OnAssetTagWantsToBeDisplayed.IsBound() || OnAssetTagWantsToBeDisplayed.Execute(NewMajorityAssetType, TagPair.Key))
4269           Если (AddedColumns.Contains(TagPair.Key))
4271             Переходит к следующей итерации — continue;
4273           Вызывает AddedColumns.Add(TagPair.Key)
4275           Вызывает ViewToUse->GetHeaderRow()->AddColumn( SHeaderRow::Column(TagPair.Key) .SortMode(TAttribute< EColumnSortMode::Type >::Create(TAttribute< EColumnSortMode::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortMode, TagPair.Key))) .SortPriority(TAttribute< EColumnSortPriority::Type >::Create(TAttribute< EColumnSortPriority::Type >::FGetter::CreateSP(this, &SAssetView::GetColumnSortPriority, TagPair.Key))) .OnSort(FOnSortModeChanged::CreateSP(this, &SAssetView::OnSortColumnHeader)) .DefaultLabel(TagPair.Value.GetMetaData().DisplayName) .DefaultTooltip(TagPair.Value.GetMetaData().TooltipText) .FillWidth(180))
4284           Объявляет — const bool bIsColumnVisible = !HiddenColumnNames.Contains(TagPair.Key.ToString());
4286           Вызывает ViewToUse->GetHeaderRow()->SetShowGeneratedColumn(TagPair.Key, bIsColumnVisible)
4289           Цикл — for (int32 SortIdx = 0; SortIdx < CurrentSortOrder.Num(); SortIdx++)
4291             Если (TagPair.Key == CurrentSortOrder[SortIdx].SortColumn)
4293               Записывает в CurrentSortOrder[SortIdx].bSortRelevant значение true
4302   Объявляет — bool CurrentSortChanged = false;
4303   Цикл — for (int32 SortIdx = CurrentSortOrder.Num() - 1; SortIdx >= 0; SortIdx--)
4305     Если (!CurrentSortOrder[SortIdx].bSortRelevant)
4307       Вызывает CurrentSortOrder.RemoveAt(SortIdx)
4308       Записывает в CurrentSortChanged значение true
4311   Если (CurrentSortOrder.Num() > 0 && CurrentSortChanged)
4314     Объявляет — int32 PriorityNum = EColumnSortPriority::Primary;
4315     Цикл — for (int32 SortIdx = 0; SortIdx < CurrentSortOrder.Num(); SortIdx++)
4317       Вызывает check(CurrentSortOrder[SortIdx].bSortRelevant)
4318       Если (!SortManager->SetOrToggleSortColumn(static_cast<EColumnSortPriority::Type>(PriorityNum), CurrentSortOrder[SortIdx].SortColumn))
4321         Вызывает SortManager->SetOrToggleSortColumn(static_cast<EColumnSortPriority::Type>(PriorityNum), CurrentSortOrder[SortIdx].SortColumn)
4323       Записывает в bPendingSortFilteredItems значение true
4324       Операция — PriorityNum++
4327   Иначе
4327     Если (CurrentSortOrder.Num() == 0)
4330       Вызывает SortManager->ResetSort()
4331       Записывает в bPendingSortFilteredItems значение true
```

<a id="sym-1017038"></a>

## SAssetView::SetMajorityAssetType::__anon89cdee321e02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4126 · function

```
SAssetView::SetMajorityAssetType::__anon89cdee321e02(FName InColumnId)
```

Лямбда AST · строки 4126–4133

```
4125 Захват лямбды — [this]
4127 Объявляет — const bool bIsFixedNameColumn = InColumnId == SortManager->NameColumnId;
4128 Объявляет — const bool bIsFixedRevisionControlColumn = InColumnId == SortManager->RevisionControlColumnId;
4129 Объявляет — const bool bIsFixedClassColumn = bShowTypeInColumnView && InColumnId == SortManager->ClassColumnId;
4130 Объявляет — const bool bIsFixedPathColumn = bShowPathInColumnView && InColumnId == SortManager->PathColumnId;
4131 Объявляет — const bool bIsFixedAssetAccessSpecifierColumn = bShowAssetAccessSpecifier && InColumnId == SortManager->AssetAccessSpecifierColumnId;
4132 Возвращает bIsFixedNameColumn || bIsFixedRevisionControlColumn || bIsFixedClassColumn || bIsFixedPathColumn || bIsFixedAssetAccessSpecifierColumn
```

<a id="sym-1017039"></a>

## SAssetView::SetMajorityAssetType::FSortOrder::FSortOrder

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4169 · function

```
SAssetView::SetMajorityAssetType::FSortOrder::FSortOrder(bool bInSortRelevant,const FName & InSortColumn)
```

AST · строки 4169–4169

```
4169 Инициализирует — : bSortRelevant(bInSortRelevant), SortColumn(InSortColumn)
4169 Пустое тело функции.
```

<a id="sym-1017040"></a>

## SAssetView::OnAssetsAddedToCollection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4336 · function

```
void SAssetView::OnAssetsAddedToCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> ObjectPaths)
```

AST · строки 4336–4349

```
4338 Если (!ContentSources.GetCollections().ContainsByPredicate([&CollectionContainer, &Collection](const FCollectionRef& CollectionRef) { return &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type; }))
4345   Завершает вызов без значения
4348 Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1017041"></a>

## SAssetView::OnAssetsAddedToCollection::__anon89cdee321f02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4339 · function

```
SAssetView::OnAssetsAddedToCollection::__anon89cdee321f02(const FCollectionRef& CollectionRef)
```

Лямбда AST · строки 4339–4343

```
4338 Захват лямбды — [&CollectionContainer, &Collection]
4340 Возвращает &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type
```

<a id="sym-1017042"></a>

## SAssetView::OnAssetsRemovedFromCollection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4351 · function

```
void SAssetView::OnAssetsRemovedFromCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> ObjectPaths)
```

AST · строки 4351–4364

```
4353 Если (!ContentSources.GetCollections().ContainsByPredicate([&CollectionContainer, &Collection](const FCollectionRef& CollectionRef) { return &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type; }))
4360   Завершает вызов без значения
4363 Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1017043"></a>

## SAssetView::OnAssetsRemovedFromCollection::__anon89cdee322002

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4354 · function

```
SAssetView::OnAssetsRemovedFromCollection::__anon89cdee322002(const FCollectionRef& CollectionRef)
```

Лямбда AST · строки 4354–4358

```
4353 Захват лямбды — [&CollectionContainer, &Collection]
4355 Возвращает &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type
```

<a id="sym-1017044"></a>

## SAssetView::OnCollectionRenamed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4366 · function

```
void SAssetView::OnCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

AST · строки 4366–4380

```
4368 Объявляет — const int32 FoundIndex = ContentSources.GetCollections().IndexOfByPredicate([&CollectionContainer, &OriginalCollection](const FCollectionRef& Collection) { return &CollectionContainer == Collection.Container.Get() && OriginalCollection.Name == Collection.Name && OriginalCollection.Type == Collection.Type; });
4374 Если (FoundIndex != INDEX_NONE)
4376   Объявляет — TArray<FCollectionRef> Collections = ContentSources.GetCollections();
4377   Записывает в Collections[ FoundIndex ] значение FCollectionRef(CollectionContainer.AsShared(), NewCollection)
4378   Вызывает ContentSources.SetCollections(Collections)
```

<a id="sym-1017045"></a>

## SAssetView::OnCollectionRenamed::__anon89cdee322102

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4369 · function

```
SAssetView::OnCollectionRenamed::__anon89cdee322102(const FCollectionRef& Collection)
```

Лямбда AST · строки 4369–4373

```
4368 Захват лямбды — [&CollectionContainer, &OriginalCollection]
4370 Возвращает &CollectionContainer == Collection.Container.Get() && OriginalCollection.Name == Collection.Name && OriginalCollection.Type == Collection.Type
```

<a id="sym-1017046"></a>

## SAssetView::OnCollectionUpdated

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4382 · function

```
void SAssetView::OnCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

Передаёт управление RequestSlowFullListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4382–4386

```
4385 Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1017047"></a>

## SAssetView::OnFrontendFiltersChanged

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4388 · function

```
void SAssetView::OnFrontendFiltersChanged()
```

AST · строки 4388–4421

```
4392 Записывает в bLastShowRedirectors значение bShowRedirectors.Get(false)
4394 Вызывает RequestQuickFrontendListRefresh()
4397 Если (TextFilter.IsValid() && FrontendFilters.IsValid())
4399   Объявляет — TArray<FText> CustomTextFilters;
4400   Перебор — for (const TSharedPtr<IFilter<FAssetFilterType>>& Filter : *FrontendFilters.Get())
4402     Объявляет — const TSharedPtr<FFrontendFilter> FrontendFilter = StaticCastSharedPtr<FFrontendFilter>(Filter);
4403     Если (Filter.IsValid())
4405       Объявляет — TOptional<FText> Text = FrontendFilter->GetAsCustomTextFilter();
4406       Если (Text.IsSet())
4408         Вызывает CustomTextFilters.Add(Text.GetValue())
4412   Вызывает TextFilter->SetCustomTextFilters(MoveTemp(CustomTextFilters))
4417 Если (ShouldFilterRecursively() != bWereItemsRecursivelyFiltered)
4419   Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1017048"></a>

## SAssetView::IsFrontendFilterActive

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4423 · function

```
bool SAssetView::IsFrontendFilterActive() const
```

AST · строки 4423–4426

```
4425 Возвращает ( FrontendFilters.IsValid() && FrontendFilters->Num() > 0 )
```

<a id="sym-1017049"></a>

## SAssetView::PassesCurrentFrontendFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4428 · function

```
bool SAssetView::PassesCurrentFrontendFilter(const FContentBrowserItem & Item) const
```

AST · строки 4428–4431

```
4430 Возвращает !FrontendFilters.IsValid() || FrontendFilters->PassesAllFilters(Item)
```

<a id="sym-1017050"></a>

## SAssetView::SortList

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4433 · function

```
void SAssetView::SortList(bool bSyncToSelection)
```

AST с фрагментами · строки 4433–4468

```
4435 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SAssetView::SortList)
4437 Если ( !IsRenamingAsset() )
4439   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (AssetSearchOverride.IsValid() && AssetSearchOverride->IsOverrideActive() && AssetSearchOverride->IsSortOverridden())
4442   Вызывает AssetSearchOverride->SortItemList(FilteredAssetItems)
4444   Вложенное определение — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
4451   Записывает в bPendingUpdateThumbnails значение true
4453   Если ( bSyncToSelection )
4456     Объявляет — const bool bFocusOnSync = false;
4457     Вызывает SyncToSelection(bFocusOnSync)
4460   Вызывает RefreshList()
4461   Записывает в bPendingSortFilteredItems значение false
4462   Записывает в LastSortTime значение CurrentTime
4464 Иначе
4466   Записывает в bPendingSortFilteredItems значение true
```

<a id="sym-1017051"></a>

## SAssetView::GetThumbnailHintColorAndOpacity

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4470 · function

```
FLinearColor SAssetView::GetThumbnailHintColorAndOpacity() const
```

AST · строки 4470–4474

```
4473 Возвращает ThumbnailHintColorAndOpacity
```

<a id="sym-1017052"></a>

## SAssetView::GetViewButtonContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4476 · function

```
TSharedRef<SWidget> SAssetView::GetViewButtonContent()
```

AST · строки 4476–4511

```
4479 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
4480 Объявляет — const TArray<FContentBrowserMenuExtender>& MenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewViewMenuExtenders();
4482 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
4483 Перебор — for (const FContentBrowserMenuExtender& Extender : MenuExtenderDelegates)
4485   Если (Extender.IsBound())
4487     Вызывает Extenders.Add(Extender.Execute())
4491 Объявляет — UContentBrowserAssetViewContextMenuContext* Context = NewObject<UContentBrowserAssetViewContextMenuContext>();
4492 Записывает в Context->AssetView значение SharedThis(this)
4493 Записывает в Context->OwningContentBrowser значение OwningContentBrowser
4495 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
4496 Объявляет — FToolMenuContext MenuContext(nullptr, MenuExtender, Context);
4498 Если (AssetViewOptionsProfile.IsSet())
4500   Объявляет — UToolMenuProfileContext* ProfileContext = NewObject<UToolMenuProfileContext>();
4501   Вызывает ProfileContext->ActiveProfiles.Add(AssetViewOptionsProfile.GetValue())
4502   Вызывает MenuContext.AddObject(ProfileContext)
4505 Если (OnExtendAssetViewOptionsMenuContext.IsBound())
4507   Вызывает OnExtendAssetViewOptionsMenuContext.Execute(MenuContext)
4510 Возвращает UToolMenus::Get()->GenerateWidget("ContentBrowser.AssetViewOptions", MenuContext)
```

<a id="sym-1017053"></a>

## SAssetView::PopulateFilterAdditionalParams

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4513 · function

```
void SAssetView::PopulateFilterAdditionalParams(FFiltersAdditionalParams & OutParams)
```

AST · строки 4513–4520

```
4515 Записывает в OutParams.CanShowCPPClasses значение FCanExecuteAction::CreateSP(this, &SAssetView::IsToggleShowCppContentAllowed)
4516 Записывает в OutParams.CanShowDevelopersContent значение FCanExecuteAction::CreateSP(this, &SAssetView::IsToggleShowDevelopersContentAllowed)
4517 Записывает в OutParams.CanShowEngineFolder значение FCanExecuteAction::CreateSP(this, &SAssetView::IsToggleShowEngineContentAllowed)
4518 Записывает в OutParams.CanShowPluginFolder значение FCanExecuteAction::CreateSP(this, &SAssetView::IsToggleShowPluginContentAllowed)
4519 Записывает в OutParams.CanShowLocalizedContent значение FCanExecuteAction::CreateSP(this, &SAssetView::IsToggleShowLocalizedContentAllowed)
```

<a id="sym-1017054"></a>

## SAssetView::OnSetSortParameters

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4522 · function

```
void SAssetView::OnSetSortParameters(const FToolMenuContext & InMenuContext,const TOptional<const EColumnSortPriority::Type> InSortPriority,const TOptional<const FName> InColumnId,const TOptional<const EColumnSortMode::Type> InNewSortMode)
```

AST · строки 4522–4537

```
4528 Объявляет — TOptional<const EColumnSortMode::Type> NewSortMode = InNewSortMode;
4531 Если (!InNewSortMode.IsSet())
4533   Вызывает NewSortMode.Emplace(GetSortManager().Pin()->GetSortMode(EColumnSortPriority::Primary))
4536 Вызывает SetSortParameters(InSortPriority, InColumnId, NewSortMode)
```

<a id="sym-1017055"></a>

## SAssetView::PopulateSortingButtonMenu

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4539 · function

```
void SAssetView::PopulateSortingButtonMenu(UToolMenu * InToolMenu)
```

AST · строки 4539–4672

```
4541 Объявляет — UContentBrowserAssetSortingContextMenuContext* SortingContext = NewObject<UContentBrowserAssetSortingContextMenuContext>();
4542 Записывает в SortingContext->OwningContentBrowser значение OwningContentBrowser
4543 Записывает в SortingContext->AssetView значение SharedThis(this)
4544 Записывает в SortingContext->AssetViewSortManager значение GetSortManager()
4546 Вызывает InToolMenu->Context.AddObject(SortingContext)
4548 Объявляет — FToolMenuSection& SortBySection = InToolMenu->AddSection("SortBy", LOCTEXT("SortByHeading", "Sort By"));
4550 Объявляет — static const TOptional<const EColumnSortPriority::Type> UnsetSortPriority;
4551 Объявляет — static const TOptional<const EColumnSortMode::Type> UnsetSortMode;
4553 Объявляет — static const TPair<FName, FText> SortableColumnIds[] = { { FAssetViewSortManager::NameColumnId, LOCTEXT("SortByOptionLabel_Name", "Name") }, { FAssetViewSortManager::DiskSizeColumnId, LOCTEXT("SortByOptionLabel_Size", "Size") } };
4558 Перебор — for (const TPair<FName, FText>& SortableColumnId : SortableColumnIds)
4560   Объявляет — const TOptional<const FName> ColumnId = SortableColumnId.Key;
4562   Объявляет — FToolUIAction SortByAction;
4563   Записывает в SortByAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP( this, &SAssetView::OnSetSortParameters, UnsetSortPriority, ColumnId, UnsetSortMode)
4571   Записывает в SortByAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSPLambda( this, [](const FToolMenuContext& InMenuContext, const FName InId) { if (const UContentBrowserAssetSortingContextMenuContext* SortingContext = InMenuContext.FindContext<UContentBrowserAssetSortingContextMenuContext>()) { if (const TSharedPtr<FAssetViewSortManager> StrongSortManager = SortingContext->AssetViewSortManager.Pin()) { return StrongSortManager->GetSortColumnId(EColumnSortPriority::Primary) == InId ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } } return ECheckBoxState::Unchecked; }, *ColumnId)
4590   Объявляет — const FText& SortableColumnLabel = SortableColumnId.Value;
4592   Вызывает SortBySection.AddMenuEntry( *ColumnId, SortableColumnLabel, FText::Format(LOCTEXT("SortByOptionToolTip", "Sorts the items by {0}"), SortableColumnLabel), FSlateIcon(), SortByAction, EUserInterfaceActionType::RadioButton)
4602 Объявляет — FToolMenuSection& SortTypeSection = InToolMenu->AddSection("SortType", LOCTEXT("SortTypeHeading", "Sort Type"));
4604 Объявляет — auto SetSortMode = [](const FToolMenuContext& InMenuContext, const EColumnSortMode::Type InMode) { if (UContentBrowserAssetSortingContextMenuContext* SortingContext = InMenuContext.FindContext<UContentBrowserAssetSortingContextMenuContext>()) { if (TSharedPtr<SAssetView> StrongAssetView = SortingContext->AssetView.Pin()) { StrongAssetView->SetSortParameters(EColumnSortPriority::Primary, { }, InMode); } } };
4615 Объявляет — auto IsSortMode = [](const FToolMenuContext& InMenuContext, const EColumnSortMode::Type InMode) { if (const UContentBrowserAssetSortingContextMenuContext* SortingContext = InMenuContext.FindContext<UContentBrowserAssetSortingContextMenuContext>()) { if (const TSharedPtr<FAssetViewSortManager> StrongSortManager = SortingContext->AssetViewSortManager.Pin()) { return StrongSortManager->GetSortMode(EColumnSortPriority::Primary) == InMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } } return ECheckBoxState::Unchecked; };
4630 Объявляет — FToolUIAction SortAscendingAction;
4631 Записывает в SortAscendingAction.ExecuteAction значение FToolMenuExecuteAction::CreateSPLambda( this, SetSortMode, EColumnSortMode::Ascending)
4637 Записывает в SortAscendingAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSPLambda( this, IsSortMode, EColumnSortMode::Ascending)
4643 Вызывает SortTypeSection.AddMenuEntry( "Ascending", LOCTEXT("AscendingOrder", "Ascending"), LOCTEXT("AscendingOrderToolTip", "Sort the items in Ascending order"), FSlateIcon(), SortAscendingAction, EUserInterfaceActionType::RadioButton)
4651 Объявляет — FToolUIAction SortDescendingAction;
4652 Записывает в SortDescendingAction.ExecuteAction значение FToolMenuExecuteAction::CreateSPLambda( this, SetSortMode, EColumnSortMode::Descending)
4658 Записывает в SortDescendingAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateSPLambda( this, IsSortMode, EColumnSortMode::Descending)
4664 Вызывает SortTypeSection.AddMenuEntry( "Descending", LOCTEXT("DescendingOrder", "Descending"), LOCTEXT("DescendingOrderToolTip", "Sort the items in Descending order"), FSlateIcon(), SortDescendingAction, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1017056"></a>

## SAssetView::PopulateSortingButtonMenu::__anon89cdee322202

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4575 · function

```
SAssetView::PopulateSortingButtonMenu::__anon89cdee322202(const FToolMenuContext& InMenuContext, const FName InId)
```

Лямбда AST · строки 4575–4587

```
4574 Захват лямбды — []
4576 Если (const UContentBrowserAssetSortingContextMenuContext* SortingContext = InMenuContext.FindContext<UContentBrowserAssetSortingContextMenuContext>())
4578   Если (const TSharedPtr<FAssetViewSortManager> StrongSortManager = SortingContext->AssetViewSortManager.Pin())
4580     Возвращает StrongSortManager->GetSortColumnId(EColumnSortPriority::Primary) == InId ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
4586 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1017057"></a>

## SAssetView::PopulateSortingButtonMenu::__anon89cdee322302

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4605 · function

```
SAssetView::PopulateSortingButtonMenu::__anon89cdee322302(const FToolMenuContext& InMenuContext, const EColumnSortMode::Type InMode)
```

Лямбда AST · строки 4605–4613

```
4604 Захват лямбды — []
4606 Если (UContentBrowserAssetSortingContextMenuContext* SortingContext = InMenuContext.FindContext<UContentBrowserAssetSortingContextMenuContext>())
4608   Если (TSharedPtr<SAssetView> StrongAssetView = SortingContext->AssetView.Pin())
4610     Вызывает StrongAssetView->SetSortParameters(EColumnSortPriority::Primary, { }, InMode)
```

<a id="sym-1017058"></a>

## SAssetView::PopulateSortingButtonMenu::__anon89cdee322402

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4616 · function

```
SAssetView::PopulateSortingButtonMenu::__anon89cdee322402(const FToolMenuContext& InMenuContext, const EColumnSortMode::Type InMode)
```

Лямбда AST · строки 4616–4628

```
4615 Захват лямбды — []
4617 Если (const UContentBrowserAssetSortingContextMenuContext* SortingContext = InMenuContext.FindContext<UContentBrowserAssetSortingContextMenuContext>())
4619   Если (const TSharedPtr<FAssetViewSortManager> StrongSortManager = SortingContext->AssetViewSortManager.Pin())
4621     Возвращает StrongSortManager->GetSortMode(EColumnSortPriority::Primary) == InMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
4627 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1017059"></a>

## SAssetView::ToggleShowFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4674 · function

```
void SAssetView::ToggleShowFolders()
```

AST · строки 4674–4689

```
4676 Вызывает check(IsToggleShowFoldersAllowed())
4678 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->DisplayFolders;
4680 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4682   Записывает в bNewState значение !Config->bShowFolders
4683   Записывает в Config->bShowFolders значение bNewState
4684   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4687 Записывает в GetMutableDefault<UContentBrowserSettings>()->DisplayFolders значение bNewState
4688 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017060"></a>

## SAssetView::IsToggleShowFoldersAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4691 · function

```
bool SAssetView::IsToggleShowFoldersAllowed() const
```

AST · строки 4691–4694

```
4693 Возвращает bCanShowFolders
```

<a id="sym-1017061"></a>

## SAssetView::IsShowingFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4696 · function

```
bool SAssetView::IsShowingFolders() const
```

AST · строки 4696–4709

```
4698 Если (!IsToggleShowFoldersAllowed())
4700   Возвращает false
4703 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4705   Возвращает Config->bShowFolders
4708 Возвращает GetDefault<UContentBrowserSettings>()->DisplayFolders
```

<a id="sym-1017062"></a>

## SAssetView::IsShowingReadOnlyFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4711 · function

```
bool SAssetView::IsShowingReadOnlyFolders() const
```

AST · строки 4711–4714

```
4713 Возвращает bCanShowReadOnlyFolders
```

<a id="sym-1017063"></a>

## SAssetView::ToggleShowEmptyFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4716 · function

```
void SAssetView::ToggleShowEmptyFolders()
```

AST · строки 4716–4731

```
4718 Вызывает check(IsToggleShowEmptyFoldersAllowed())
4720 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->DisplayEmptyFolders;
4722 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4724   Записывает в bNewState значение !Config->bShowEmptyFolders
4725   Записывает в Config->bShowEmptyFolders значение bNewState
4726   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4729 Записывает в GetMutableDefault<UContentBrowserSettings>()->DisplayEmptyFolders значение !GetDefault<UContentBrowserSettings>()->DisplayEmptyFolders
4730 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017064"></a>

## SAssetView::IsToggleShowEmptyFoldersAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4733 · function

```
bool SAssetView::IsToggleShowEmptyFoldersAllowed() const
```

AST · строки 4733–4736

```
4735 Возвращает bCanShowFolders
```

<a id="sym-1017065"></a>

## SAssetView::IsShowingEmptyFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4738 · function

```
bool SAssetView::IsShowingEmptyFolders() const
```

AST · строки 4738–4751

```
4740 Если (!IsToggleShowEmptyFoldersAllowed())
4742   Возвращает false
4745 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4747   Возвращает Config->bShowEmptyFolders
4750 Возвращает GetDefault<UContentBrowserSettings>()->DisplayEmptyFolders
```

<a id="sym-1017066"></a>

## SAssetView::IsShowingRedirectors

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4753 · function

```
bool SAssetView::IsShowingRedirectors() const
```

Возвращает результат bShowRedirectors.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4753–4756

```
4755 Возвращает bShowRedirectors.Get(false)
```

<a id="sym-1017067"></a>

## SAssetView::ToggleRealTimeThumbnails

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4758 · function

```
void SAssetView::ToggleRealTimeThumbnails()
```

AST · строки 4758–4766

```
4760 Вызывает check(CanShowRealTimeThumbnails())
4762 Объявляет — bool bNewState = !IsShowingRealTimeThumbnails();
4764 Записывает в GetMutableDefault<UContentBrowserSettings>()->RealTimeThumbnails значение bNewState
4765 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017068"></a>

## SAssetView::CanShowRealTimeThumbnails

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4768 · function

```
bool SAssetView::CanShowRealTimeThumbnails() const
```

AST · строки 4768–4771

```
4770 Возвращает bCanShowRealTimeThumbnails
```

<a id="sym-1017069"></a>

## SAssetView::IsShowingRealTimeThumbnails

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4773 · function

```
bool SAssetView::IsShowingRealTimeThumbnails() const
```

AST · строки 4773–4781

```
4775 Если (!CanShowRealTimeThumbnails())
4777   Возвращает false
4780 Возвращает GetDefault<UContentBrowserSettings>()->RealTimeThumbnails
```

<a id="sym-1017070"></a>

## SAssetView::ToggleShowPluginContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4783 · function

```
void SAssetView::ToggleShowPluginContent()
```

AST · строки 4783–4798

```
4785 Вызывает check(IsToggleShowPluginContentAllowed())
4787 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetDisplayPluginFolders();
4789 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
4791   Записывает в bNewState значение !EditorConfig->bShowPluginContent
4792   Записывает в EditorConfig->bShowPluginContent значение bNewState
4793   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4796 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayPluginFolders(bNewState)
4797 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017071"></a>

## SAssetView::IsShowingPluginContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4800 · function

```
bool SAssetView::IsShowingPluginContent() const
```

AST · строки 4800–4813

```
4802 Если (bForceShowPluginContent)
4804   Возвращает true
4807 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4809   Возвращает Config->bShowPluginContent
4812 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayPluginFolders()
```

<a id="sym-1017072"></a>

## SAssetView::ToggleShowEngineContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4815 · function

```
void SAssetView::ToggleShowEngineContent()
```

AST · строки 4815–4830

```
4817 Вызывает check(IsToggleShowEngineContentAllowed())
4819 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetDisplayEngineFolder();
4821 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
4823   Записывает в bNewState значение !EditorConfig->bShowEngineContent
4824   Записывает в EditorConfig->bShowEngineContent значение bNewState
4825   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4828 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayEngineFolder(bNewState)
4829 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017073"></a>

## SAssetView::IsShowingEngineContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4832 · function

```
bool SAssetView::IsShowingEngineContent() const
```

AST · строки 4832–4845

```
4834 Если (bForceShowEngineContent)
4836   Возвращает true
4839 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4841   Возвращает Config->bShowEngineContent
4844 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayEngineFolder()
```

<a id="sym-1017074"></a>

## SAssetView::ToggleShowDevelopersContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4847 · function

```
void SAssetView::ToggleShowDevelopersContent()
```

AST · строки 4847–4862

```
4849 Вызывает check(IsToggleShowDevelopersContentAllowed())
4851 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetDisplayDevelopersFolder();
4853 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
4855   Записывает в bNewState значение !EditorConfig->bShowDeveloperContent
4856   Записывает в EditorConfig->bShowDeveloperContent значение bNewState
4857   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4860 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayDevelopersFolder(bNewState)
4861 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017075"></a>

## SAssetView::IsToggleShowDevelopersContentAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4864 · function

```
bool SAssetView::IsToggleShowDevelopersContentAllowed() const
```

AST · строки 4864–4867

```
4866 Возвращает bCanShowDevelopersFolder
```

<a id="sym-1017076"></a>

## SAssetView::IsToggleShowEngineContentAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4869 · function

```
bool SAssetView::IsToggleShowEngineContentAllowed() const
```

Возвращает результат применения оператора ! к bForceShowEngineContent.

AST · строки 4869–4872

```
4871 Возвращает !bForceShowEngineContent
```

<a id="sym-1017077"></a>

## SAssetView::IsToggleShowPluginContentAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4874 · function

```
bool SAssetView::IsToggleShowPluginContentAllowed() const
```

Возвращает результат применения оператора ! к bForceShowPluginContent.

AST · строки 4874–4877

```
4876 Возвращает !bForceShowPluginContent
```

<a id="sym-1017078"></a>

## SAssetView::IsShowingDevelopersContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4879 · function

```
bool SAssetView::IsShowingDevelopersContent() const
```

AST · строки 4879–4892

```
4881 Если (!IsToggleShowDevelopersContentAllowed())
4883   Возвращает false
4886 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4888   Возвращает Config->bShowDeveloperContent
4891 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayDevelopersFolder()
```

<a id="sym-1017079"></a>

## SAssetView::ToggleShowLocalizedContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4894 · function

```
void SAssetView::ToggleShowLocalizedContent()
```

AST · строки 4894–4909

```
4896 Вызывает check(IsToggleShowLocalizedContentAllowed())
4898 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetDisplayL10NFolder();
4900 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4902   Записывает в bNewState значение !Config->bShowLocalizedContent
4903   Записывает в Config->bShowLocalizedContent значение bNewState
4904   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4907 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayL10NFolder(bNewState)
4908 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017080"></a>

## SAssetView::IsToggleShowLocalizedContentAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4911 · function

```
bool SAssetView::IsToggleShowLocalizedContentAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4911–4914

```
4913 Возвращает true
```

<a id="sym-1017081"></a>

## SAssetView::IsShowingLocalizedContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4916 · function

```
bool SAssetView::IsShowingLocalizedContent() const
```

AST · строки 4916–4929

```
4918 Если (!IsToggleShowLocalizedContentAllowed())
4920   Возвращает false
4923 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4925   Возвращает Config->bShowLocalizedContent
4928 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayL10NFolder()
```

<a id="sym-1017082"></a>

## SAssetView::ToggleShowFavorites

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4931 · function

```
void SAssetView::ToggleShowFavorites()
```

AST · строки 4931–4946

```
4933 Вызывает check(IsToggleShowFavoritesAllowed())
4935 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetDisplayFavorites();
4937 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4939   Записывает в bNewState значение !Config->bShowFavorites
4940   Записывает в Config->bShowFavorites значение bNewState
4941   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
4944 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetDisplayFavorites(bNewState)
4945 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017083"></a>

## SAssetView::IsToggleShowFavoritesAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4948 · function

```
bool SAssetView::IsToggleShowFavoritesAllowed() const
```

AST · строки 4948–4951

```
4950 Возвращает bCanShowFavorites
```

<a id="sym-1017084"></a>

## SAssetView::IsShowingFavorites

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4953 · function

```
bool SAssetView::IsShowingFavorites() const
```

AST · строки 4953–4966

```
4955 Если (!IsToggleShowFavoritesAllowed())
4957   Возвращает false
4960 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4962   Возвращает Config->bShowFavorites
4965 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayFavorites()
```

<a id="sym-1017085"></a>

## SAssetView::IsToggleShowCppContentAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4968 · function

```
bool SAssetView::IsToggleShowCppContentAllowed() const
```

AST · строки 4968–4971

```
4970 Возвращает bCanShowClasses
```

<a id="sym-1017086"></a>

## SAssetView::IsShowingCppContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4973 · function

```
bool SAssetView::IsShowingCppContent() const
```

AST · строки 4973–4986

```
4975 Если (!IsToggleShowCppContentAllowed())
4977   Возвращает false
4980 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4982   Возвращает Config->bShowCppFolders
4985 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayCppFolders()
```

<a id="sym-1017087"></a>

## SAssetView::ToggleIncludeClassNames

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 4988 · function

```
void SAssetView::ToggleIncludeClassNames()
```

AST · строки 4988–5005

```
4990 Вызывает check(IsToggleIncludeClassNamesAllowed())
4992 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetIncludeClassNames();
4994 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
4996   Записывает в bNewState значение !Config->bSearchClasses
4997   Записывает в Config->bSearchClasses значение bNewState
4998   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
5001 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetIncludeClassNames(bNewState)
5002 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
5004 Вызывает OnSearchOptionsChanged.ExecuteIfBound()
```

<a id="sym-1017088"></a>

## SAssetView::IsToggleIncludeClassNamesAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5007 · function

```
bool SAssetView::IsToggleIncludeClassNamesAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5007–5010

```
5009 Возвращает true
```

<a id="sym-1017089"></a>

## SAssetView::IsIncludingClassNames

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5012 · function

```
bool SAssetView::IsIncludingClassNames() const
```

AST · строки 5012–5025

```
5014 Если (!IsToggleIncludeClassNamesAllowed())
5016   Возвращает false
5019 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
5021   Возвращает Config->bSearchClasses
5024 Возвращает GetDefault<UContentBrowserSettings>()->GetIncludeClassNames()
```

<a id="sym-1017090"></a>

## SAssetView::ToggleIncludeAssetPaths

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5027 · function

```
void SAssetView::ToggleIncludeAssetPaths()
```

AST · строки 5027–5044

```
5029 Вызывает check(IsToggleIncludeAssetPathsAllowed())
5031 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetIncludeAssetPaths();
5033 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
5035   Записывает в bNewState значение !Config->bSearchAssetPaths
5036   Записывает в Config->bSearchAssetPaths значение bNewState
5037   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
5040 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetIncludeAssetPaths(bNewState)
5041 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
5043 Вызывает OnSearchOptionsChanged.ExecuteIfBound()
```

<a id="sym-1017091"></a>

## SAssetView::IsToggleIncludeAssetPathsAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5046 · function

```
bool SAssetView::IsToggleIncludeAssetPathsAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5046–5049

```
5048 Возвращает true
```

<a id="sym-1017092"></a>

## SAssetView::IsIncludingAssetPaths

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5051 · function

```
bool SAssetView::IsIncludingAssetPaths() const
```

AST · строки 5051–5064

```
5053 Если (!IsToggleIncludeAssetPathsAllowed())
5055   Возвращает false
5058 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
5060   Возвращает Config->bSearchAssetPaths
5063 Возвращает GetDefault<UContentBrowserSettings>()->GetIncludeAssetPaths()
```

<a id="sym-1017093"></a>

## SAssetView::ToggleIncludeCollectionNames

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5066 · function

```
void SAssetView::ToggleIncludeCollectionNames()
```

AST · строки 5066–5083

```
5068 Вызывает check(IsToggleIncludeCollectionNamesAllowed())
5070 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetIncludeCollectionNames();
5072 Если (FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
5074   Записывает в bNewState значение !Config->bSearchCollections
5075   Записывает в Config->bSearchCollections значение bNewState
5076   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
5079 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetIncludeCollectionNames(bNewState)
5080 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
5082 Вызывает OnSearchOptionsChanged.ExecuteIfBound()
```

<a id="sym-1017094"></a>

## SAssetView::IsToggleIncludeCollectionNamesAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5085 · function

```
bool SAssetView::IsToggleIncludeCollectionNamesAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5085–5088

```
5087 Возвращает true
```

<a id="sym-1017095"></a>

## SAssetView::IsIncludingCollectionNames

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5090 · function

```
bool SAssetView::IsIncludingCollectionNames() const
```

AST · строки 5090–5103

```
5092 Если (!IsToggleIncludeCollectionNamesAllowed())
5094   Возвращает false
5097 Если (const FContentBrowserInstanceConfig* Config = GetContentBrowserConfig())
5099   Возвращает Config->bSearchCollections
5102 Возвращает GetDefault<UContentBrowserSettings>()->GetIncludeCollectionNames()
```

<a id="sym-1017096"></a>

## SAssetView::SetCurrentViewType

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5105 · function

```
void SAssetView::SetCurrentViewType(EAssetViewType::Type NewType)
```

AST · строки 5105–5175

```
5107 Если ( ensure(NewType != EAssetViewType::MAX) && NewType != CurrentViewType )
5110   Если (NewType == EAssetViewType::Custom)
5112     Если (!IsCustomViewSet())
5114       Записывает в NewType значение EAssetViewType::Tile
5118   Вызывает ResetQuickJump()
5120   Записывает в CurrentViewType значение NewType
5121   Вызывает CreateCurrentView()
5123   Вызывает SyncToSelection()
5126   Вызывает RelevantThumbnails.Reset()
5127   Вызывает VisibleItems.Reset()
5129   Если ( NewType == EAssetViewType::Tile )
5131     Записывает в CurrentThumbnailSize значение TileViewThumbnailSize
5132     Записывает в bPendingUpdateThumbnails значение true
5134   Иначе
5134     Если ( NewType == EAssetViewType::List )
5136       Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
5138         Если (ThumbnailSizes[CurrentViewType] >= EThumbnailSize::Small)
5140           Записывает в CurrentThumbnailSize значение ListViewThumbnailSize
5141           Записывает в bPendingUpdateThumbnails значение true
5144       Иначе
5146         Записывает в CurrentThumbnailSize значение ListViewThumbnailSize
5147         Записывает в bPendingUpdateThumbnails значение true
5150     Иначе
5150       Если ( NewType == EAssetViewType::Column )
5152         Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
5154           Если (ThumbnailSizes[CurrentViewType] >= EThumbnailSize::Small)
5156             Записывает в CurrentThumbnailSize значение ListViewThumbnailSize
5157             Записывает в bPendingUpdateThumbnails значение true
5161         Записывает в MajorityAssetType значение NAME_None
5162         Вызывает RefreshFilteredItems()
5163         Вызывает SortList()
5167   Вызывает UpdateThumbnailSizeValue()
5169   Если (FAssetViewInstanceConfig* Config = GetAssetViewConfig())
5171     Записывает в Config->ViewType значение (uint8) NewType
5172     Вызывает UAssetViewConfig::Get()->SaveEditorConfig()
```

<a id="sym-1017097"></a>

## SAssetView::SetCurrentThumbnailSize

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5177 · function

```
void SAssetView::SetCurrentThumbnailSize(EThumbnailSize NewThumbnailSize)
```

AST · строки 5177–5183

```
5179 Если (ThumbnailSizes[CurrentViewType] != NewThumbnailSize)
5181   Вызывает OnThumbnailSizeChanged(NewThumbnailSize)
```

<a id="sym-1017098"></a>

## SAssetView::SetCurrentViewTypeFromMenu

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5185 · function

```
void SAssetView::SetCurrentViewTypeFromMenu(EAssetViewType::Type NewType)
```

AST · строки 5185–5191

```
5187 Если (NewType != CurrentViewType)
5189   Вызывает SetCurrentViewType(NewType)
```

<a id="sym-1017099"></a>

## SAssetView::CreateCurrentView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5193 · function

```
void SAssetView::CreateCurrentView()
```

AST · строки 5193–5229

```
5195 Вызывает TileView.Reset()
5196 Вызывает ListView.Reset()
5197 Вызывает ColumnView.Reset()
5199 Объявляет — TSharedRef<SWidget> NewView = SNullWidget::NullWidget;
5200 Выбор ветви — switch (CurrentViewType)
5202   Ветка EAssetViewType::Tile
5203     Записывает в TileView значение CreateTileView()
5204     Записывает в NewView значение CreateShadowOverlay(TileView.ToSharedRef())
5205     Выходит из ближайшего цикла или switch — break;
5206   Ветка EAssetViewType::List
5207     Записывает в ListView значение CreateListView()
5208     Записывает в NewView значение CreateShadowOverlay(ListView.ToSharedRef())
5209     Выходит из ближайшего цикла или switch — break;
5210   Ветка EAssetViewType::Column
5211     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
5213       Записывает в ColumnView значение CreateListView()
5215     Иначе
5217       Записывает в ColumnView значение CreateColumnView()
5219     Записывает в NewView значение CreateShadowOverlay(ColumnView.ToSharedRef())
5220     Выходит из ближайшего цикла или switch — break;
5221   Ветка EAssetViewType::Custom
5223     Записывает в CustomView значение CreateCustomView()
5224     Записывает в NewView значение CustomView.ToSharedRef()
5225     Выходит из ближайшего цикла или switch — break;
5228 Вызывает ViewContainer->SetContent( NewView )
```

<a id="sym-1017100"></a>

## SAssetView::CreateShadowOverlay

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5231 · function

```
TSharedRef<SWidget> SAssetView::CreateShadowOverlay(TSharedRef<STableViewBase> Table)
```

AST · строки 5231–5242

```
5233 Если (bForceHideScrollbar)
5235   Возвращает Table
5238 Возвращает SNew(SScrollBorder, Table) [ Table ]
```

<a id="sym-1017101"></a>

## SAssetView::GetCurrentViewType

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5244 · function

```
EAssetViewType::Type SAssetView::GetCurrentViewType() const
```

AST · строки 5244–5247

```
5246 Возвращает CurrentViewType
```

<a id="sym-1017102"></a>

## SAssetView::IsCurrentViewType

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5249 · function

```
bool SAssetView::IsCurrentViewType(EAssetViewType::Type ViewType) const
```

AST · строки 5249–5252

```
5251 Возвращает GetCurrentViewType() == ViewType
```

<a id="sym-1017103"></a>

## SAssetView::FocusList

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5254 · function

```
void SAssetView::FocusList() const
```

AST · строки 5254–5262

```
5256 Выбор ветви — switch ( GetCurrentViewType() )
5258   Ветка EAssetViewType::List
5258     Вызывает FSlateApplication::Get().SetKeyboardFocus(ListView, EFocusCause::SetDirectly)
5258     Выходит из ближайшего цикла или switch — break;
5259   Ветка EAssetViewType::Tile
5259     Вызывает FSlateApplication::Get().SetKeyboardFocus(TileView, EFocusCause::SetDirectly)
5259     Выходит из ближайшего цикла или switch — break;
5260   Ветка EAssetViewType::Column
5260     Вызывает FSlateApplication::Get().SetKeyboardFocus(ColumnView, EFocusCause::SetDirectly)
5260     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017104"></a>

## SAssetView::IsPendingRefresh

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5264 · function

```
bool SAssetView::IsPendingRefresh()
```

AST · строки 5264–5277

```
5266 Выбор ветви — switch (GetCurrentViewType())
5268   Ветка EAssetViewType::List
5269     Возвращает ListView->IsPendingRefresh()
5270   Ветка EAssetViewType::Tile
5271     Возвращает TileView->IsPendingRefresh()
5272   Ветка EAssetViewType::Column
5273     Возвращает ColumnView->IsPendingRefresh()
5274   Ветка default
5275     Возвращает false
```

<a id="sym-1017105"></a>

## SAssetView::RefreshList

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5279 · function

```
void SAssetView::RefreshList()
```

AST · строки 5279–5288

```
5281 Выбор ветви — switch ( GetCurrentViewType() )
5283   Ветка EAssetViewType::List
5283     Вызывает ListView->RequestListRefresh()
5283     Выходит из ближайшего цикла или switch — break;
5284   Ветка EAssetViewType::Tile
5284     Вызывает TileView->RequestListRefresh()
5284     Выходит из ближайшего цикла или switch — break;
5285   Ветка EAssetViewType::Column
5285     Вызывает ColumnView->RequestListRefresh()
5285     Выходит из ближайшего цикла или switch — break;
5286   Ветка EAssetViewType::Custom
5286     Вызывает ViewExtender->OnItemListChanged(&FilteredAssetItems)
5286     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017106"></a>

## SAssetView::SetSelection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5290 · function

```
void SAssetView::SetSelection(const TSharedPtr<FAssetViewItem> & Item)
```

AST · строки 5290–5299

```
5292 Выбор ветви — switch ( GetCurrentViewType() )
5294   Ветка EAssetViewType::List
5294     Вызывает ListView->SetSelection(Item)
5294     Выходит из ближайшего цикла или switch — break;
5295   Ветка EAssetViewType::Tile
5295     Вызывает TileView->SetSelection(Item)
5295     Выходит из ближайшего цикла или switch — break;
5296   Ветка EAssetViewType::Column
5296     Вызывает ColumnView->SetSelection(Item)
5296     Выходит из ближайшего цикла или switch — break;
5297   Ветка EAssetViewType::Custom
5297     Вызывает ViewExtender->SetSelection(Item, true, ESelectInfo::Direct)
5297     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017107"></a>

## SAssetView::SetItemSelection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5301 · function

```
void SAssetView::SetItemSelection(const TSharedPtr<FAssetViewItem> & Item,bool bSelected,const ESelectInfo::Type SelectInfo)
```

AST · строки 5301–5310

```
5303 Выбор ветви — switch ( GetCurrentViewType() )
5305   Ветка EAssetViewType::List
5305     Вызывает ListView->SetItemSelection(Item, bSelected, SelectInfo)
5305     Выходит из ближайшего цикла или switch — break;
5306   Ветка EAssetViewType::Tile
5306     Вызывает TileView->SetItemSelection(Item, bSelected, SelectInfo)
5306     Выходит из ближайшего цикла или switch — break;
5307   Ветка EAssetViewType::Column
5307     Вызывает ColumnView->SetItemSelection(Item, bSelected, SelectInfo)
5307     Выходит из ближайшего цикла или switch — break;
5308   Ветка EAssetViewType::Custom
5308     Вызывает ViewExtender->SetSelection(Item, bSelected, SelectInfo)
5308     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017108"></a>

## SAssetView::RequestScrollIntoView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5312 · function

```
void SAssetView::RequestScrollIntoView(const TSharedPtr<FAssetViewItem> & Item)
```

AST · строки 5312–5321

```
5314 Выбор ветви — switch ( GetCurrentViewType() )
5316   Ветка EAssetViewType::List
5316     Вызывает ListView->RequestScrollIntoView(Item)
5316     Выходит из ближайшего цикла или switch — break;
5317   Ветка EAssetViewType::Tile
5317     Вызывает TileView->RequestScrollIntoView(Item)
5317     Выходит из ближайшего цикла или switch — break;
5318   Ветка EAssetViewType::Column
5318     Вызывает ColumnView->RequestScrollIntoView(Item)
5318     Выходит из ближайшего цикла или switch — break;
5319   Ветка EAssetViewType::Custom
5319     Вызывает ViewExtender->RequestScrollIntoView(Item)
5319     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017109"></a>

## SAssetView::OnOpenAssetsOrFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5323 · function

```
void SAssetView::OnOpenAssetsOrFolders()
```

AST · строки 5323–5331

```
5325 Если (OnItemsActivated.IsBound())
5327   Вызывает OnInteractDuringFiltering()
5328   Объявляет — const TArray<FContentBrowserItem> SelectedItems = GetSelectedItems();
5329   Вызывает OnItemsActivated.Execute(SelectedItems, EAssetTypeActivationMethod::Opened)
```

<a id="sym-1017110"></a>

## SAssetView::OnPreviewAssets

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5333 · function

```
void SAssetView::OnPreviewAssets()
```

AST · строки 5333–5341

```
5335 Если (OnItemsActivated.IsBound())
5337   Вызывает OnInteractDuringFiltering()
5338   Объявляет — const TArray<FContentBrowserItem> SelectedItems = GetSelectedItems();
5339   Вызывает OnItemsActivated.Execute(SelectedItems, EAssetTypeActivationMethod::Previewed)
```

<a id="sym-1017111"></a>

## SAssetView::ClearSelection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5343 · function

```
void SAssetView::ClearSelection(bool bForceSilent)
```

AST · строки 5343–5354

```
5345 Объявляет — const bool bTempBulkSelectingValue = bForceSilent ? true : bBulkSelecting;
5346 Объявляет — TGuardValue<bool> Guard(bBulkSelecting, bTempBulkSelectingValue);
5347 Выбор ветви — switch ( GetCurrentViewType() )
5349   Ветка EAssetViewType::List
5349     Вызывает ListView->ClearSelection()
5349     Выходит из ближайшего цикла или switch — break;
5350   Ветка EAssetViewType::Tile
5350     Вызывает TileView->ClearSelection()
5350     Выходит из ближайшего цикла или switch — break;
5351   Ветка EAssetViewType::Column
5351     Вызывает ColumnView->ClearSelection()
5351     Выходит из ближайшего цикла или switch — break;
5352   Ветка EAssetViewType::Custom
5352     Вызывает ViewExtender->ClearSelection()
5352     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017112"></a>

## SAssetView::MakeListViewWidget

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5356 · function

```
TSharedRef<ITableRow> SAssetView::MakeListViewWidget(TSharedPtr<FAssetViewItem> AssetItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 5356–5436

```
5358 Если ( !ensure(AssetItem.IsValid()) )
5360   Возвращает SNew( STableRow<TSharedPtr<FAssetViewItem>>, OwnerTable )
5363 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled() && CurrentViewType == EAssetViewType::Column)
5366   Вызывает AssetItem->CacheCustomColumns(CustomColumns, /* bUpdateSortData */ false, /* bUpdateDisplayText */ true, /* bUpdateExisting */ false)
5369 Вызывает VisibleItems.Add(AssetItem)
5370 Записывает в bPendingUpdateThumbnails значение true
5371 Объявляет — const FTableRowStyle& ListViewStyle = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetWidgetStyle<FTableRowStyle>("ContentBrowser.AssetListView.ColumnListTableRow") : FAppStyle::GetWidgetStyle<FTableRowStyle>("ContentBrowser.AssetListView.ColumnListTableRow");
5374 Если (AssetItem->IsFolder())
5376   Возвращает SNew(SAssetListViewRow, OwnerTable) .Style(&ListViewStyle) .OnDragDetected(this, &SAssetView::OnDraggingAssetItem) .Cursor(bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default) .Padding(this, &SAssetView::GetListViewItemPadding) .AssetListItem( SNew(SAssetListItem) .AssetItem(AssetItem) .ItemHeight(this, &SAssetView::GetListViewItemHeight) .CurrentThumbnailSize(this, &SAssetView::GetThumbnailSize) .OnRenameBegin(this, &SAssetView::AssetRenameBegin) .OnRenameCommit(this, &SAssetView::AssetRenameCommit) .OnVerifyRenameCommit(this, &SAssetView::AssetVerifyRenameCommit) .OnItemDestroyed(this, &SAssetView::AssetItemWidgetDestroyed) .ShouldAllowToolTip(this, &SAssetView::ShouldAllowToolTips) .HighlightText(HighlightedText) .ShowAssetAccessSpecifier(bShowAssetAccessSpecifier) )
5396 Иначе
5398   Объявляет — TSharedPtr<FAssetThumbnail>& AssetThumbnail = RelevantThumbnails.FindOrAdd(AssetItem);
5399   Если (!AssetThumbnail)
5401     Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), ListViewThumbnailResolution, ListViewThumbnailResolution, AssetThumbnailPool)
5402     Вызывает AssetItem->GetItem().UpdateThumbnail(*AssetThumbnail)
5403     Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
5406   Возвращает SNew(SAssetListViewRow, OwnerTable) .Style(&ListViewStyle) .OnDragDetected(this, &SAssetView::OnDraggingAssetItem) .Cursor(bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default) .Padding(this, &SAssetView::GetListViewItemPadding) .AssetListItem( SNew(SAssetListItem) .AssetThumbnail(AssetThumbnail) .AssetItem(AssetItem) .ThumbnailPadding((float)ListViewThumbnailPadding) .ItemHeight(this, &SAssetView::GetListViewItemHeight) .CurrentThumbnailSize(this, &SAssetView::GetThumbnailSize) .OnRenameBegin(this, &SAssetView::AssetRenameBegin) .OnRenameCommit(this, &SAssetView::AssetRenameCommit) .OnVerifyRenameCommit(this, &SAssetView::AssetVerifyRenameCommit) .OnItemDestroyed(this, &SAssetView::AssetItemWidgetDestroyed) .ShouldAllowToolTip(this, &SAssetView::ShouldAllowToolTips) .HighlightText(HighlightedText) .ThumbnailEditMode(this, &SAssetView::IsThumbnailEditMode) .ThumbnailLabel(ThumbnailLabel) .ThumbnailHintColorAndOpacity( this, &SAssetView::GetThumbnailHintColorAndOpacity ) .AllowThumbnailHintLabel(AllowThumbnailHintLabel) .OnIsAssetValidForCustomToolTip(OnIsAssetValidForCustomToolTip) .OnGetCustomAssetToolTip(OnGetCustomAssetToolTip) .OnVisualizeAssetToolTip(OnVisualizeAssetToolTip) .OnAssetToolTipClosing(OnAssetToolTipClosing) .ShowAssetAccessSpecifier(bShowAssetAccessSpecifier) )
```

<a id="sym-1017113"></a>

## SAssetView::MakeTileViewWidget

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5438 · function

```
TSharedRef<ITableRow> SAssetView::MakeTileViewWidget(TSharedPtr<FAssetViewItem> AssetItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 5438–5526

```
5440 Если ( !ensure(AssetItem.IsValid()) )
5442   Возвращает SNew( STableRow<TSharedPtr<FAssetViewItem>>, OwnerTable )
5445 Вызывает VisibleItems.Add(AssetItem)
5446 Записывает в bPendingUpdateThumbnails значение true
5448 Если (AssetItem->IsFolder())
5450   Объявляет — TSharedPtr< STableRow<TSharedPtr<FAssetViewItem>> > TableRowWidget;
5451   Вызывает SAssignNew( TableRowWidget, STableRow<TSharedPtr<FAssetViewItem>>, OwnerTable ) .Style(UE::ContentBrowser::Private::FContentBrowserStyle::Get(), "ContentBrowser.AssetListView.TileTableRow" ) .Cursor( bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default ) .OnDragDetected( this, &SAssetView::OnDraggingAssetItem )
5456   Объявляет — TSharedRef<SAssetTileItem> Item = SNew(SAssetTileItem) .AssetItem(AssetItem) .CurrentThumbnailSize(this, &SAssetView::GetThumbnailSize) .ThumbnailDimension(this, &SAssetView::GetTileViewThumbnailDimension) .ThumbnailPadding((float)TileViewThumbnailPadding) .ItemWidth(this, &SAssetView::GetTileViewItemWidth) .OnRenameBegin(this, &SAssetView::AssetRenameBegin) .OnRenameCommit(this, &SAssetView::AssetRenameCommit) .OnVerifyRenameCommit(this, &SAssetView::AssetVerifyRenameCommit) .OnItemDestroyed(this, &SAssetView::AssetItemWidgetDestroyed) .ShouldAllowToolTip(this, &SAssetView::ShouldAllowToolTips) .HighlightText( HighlightedText ) .IsSelected(FIsSelected::CreateSP(TableRowWidget.Get(), &STableRow<TSharedPtr<FAssetViewItem>>::IsSelected)) .IsSelectedExclusively(FIsSelected::CreateSP(TableRowWidget.Get(), &STableRow<TSharedPtr<FAssetViewItem>>::IsSelectedExclusively)) .AddMetaData<FTagMetaData>(AssetItem->GetItem().GetItemName()) .ShowAssetAccessSpecifier(bShowAssetAccessSpecifier);
5474   Вызывает TableRowWidget->SetContent(Item)
5476   Возвращает TableRowWidget.ToSharedRef()
5478 Иначе
5480   Объявляет — TSharedPtr<FAssetThumbnail>& AssetThumbnail = RelevantThumbnails.FindOrAdd(AssetItem);
5481   Если (!AssetThumbnail)
5483     Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), CurrentThumbnailSize, CurrentThumbnailSize, AssetThumbnailPool)
5484     Вызывает AssetItem->GetItem().UpdateThumbnail(*AssetThumbnail)
5485     Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
5488   Объявляет — TSharedPtr< STableRow<TSharedPtr<FAssetViewItem>> > TableRowWidget;
5489   Вызывает SAssignNew( TableRowWidget, STableRow<TSharedPtr<FAssetViewItem>>, OwnerTable ) .Style(UE::ContentBrowser::Private::FContentBrowserStyle::Get(), "ContentBrowser.AssetListView.TileTableRow") .Cursor( bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default ) .OnDragDetected( this, &SAssetView::OnDraggingAssetItem )
5494   Объявляет — TSharedRef<SAssetTileItem> Item = SNew(SAssetTileItem) .AssetThumbnail(AssetThumbnail) .AssetItem(AssetItem) .ThumbnailPadding((float)TileViewThumbnailPadding) .CurrentThumbnailSize(this, &SAssetView::GetThumbnailSize) .ThumbnailDimension(this, &SAssetView::GetTileViewThumbnailDimension) .ItemWidth(this, &SAssetView::GetTileViewItemWidth) .OnRenameBegin(this, &SAssetView::AssetRenameBegin) .OnRenameCommit(this, &SAssetView::AssetRenameCommit) .OnVerifyRenameCommit(this, &SAssetView::AssetVerifyRenameCommit) .OnItemDestroyed(this, &SAssetView::AssetItemWidgetDestroyed) .ShouldAllowToolTip(this, &SAssetView::ShouldAllowToolTips) .HighlightText( HighlightedText ) .ThumbnailEditMode(this, &SAssetView::IsThumbnailEditMode) .ThumbnailLabel( ThumbnailLabel ) .ThumbnailHintColorAndOpacity( this, &SAssetView::GetThumbnailHintColorAndOpacity ) .AllowThumbnailHintLabel( AllowThumbnailHintLabel ) .IsSelected(FIsSelected::CreateSP(TableRowWidget.Get(), &STableRow<TSharedPtr<FAssetViewItem>>::IsSelected)) .IsSelectedExclusively( FIsSelected::CreateSP(TableRowWidget.Get(), &STableRow<TSharedPtr<FAssetViewItem>>::IsSelectedExclusively) ) .OnIsAssetValidForCustomToolTip(OnIsAssetValidForCustomToolTip) .OnGetCustomAssetToolTip(OnGetCustomAssetToolTip) .OnVisualizeAssetToolTip( OnVisualizeAssetToolTip ) .OnAssetToolTipClosing( OnAssetToolTipClosing ) .ShowType(bShowTypeInTileView) .ShowAssetAccessSpecifier(bShowAssetAccessSpecifier) .AddMetaData<FTagMetaData>(AssetItem->GetItem().GetItemName());
5522   Вызывает TableRowWidget->SetContent(Item)
5524   Возвращает TableRowWidget.ToSharedRef()
```

<a id="sym-1017114"></a>

## SAssetView::MakeColumnViewWidget

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5528 · function

```
TSharedRef<ITableRow> SAssetView::MakeColumnViewWidget(TSharedPtr<FAssetViewItem> AssetItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 5528–5557

```
5530 Если ( !ensure(AssetItem.IsValid()) )
5532   Возвращает SNew( STableRow<TSharedPtr<FAssetViewItem>>, OwnerTable ) .Style(UE::ContentBrowser::Private::FContentBrowserStyle::Get(), "ContentBrowser.AssetListView.ColumnListTableRow")
5537 Вызывает AssetItem->CacheCustomColumns(CustomColumns, /* bUpdateSortData */ false, /* bUpdateDisplayText */ true, /* bUpdateExisting */ false)
5539 Возвращает SNew( SAssetColumnViewRow, OwnerTable ) .OnDragDetected( this, &SAssetView::OnDraggingAssetItem ) .Cursor( bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default ) .AssetColumnItem( SNew(SAssetColumnItem) .AssetItem(AssetItem) .OnRenameBegin(this, &SAssetView::AssetRenameBegin) .OnRenameCommit(this, &SAssetView::AssetRenameCommit) .OnVerifyRenameCommit(this, &SAssetView::AssetVerifyRenameCommit) .OnItemDestroyed(this, &SAssetView::AssetItemWidgetDestroyed) .HighlightText( HighlightedText ) .OnIsAssetValidForCustomToolTip(OnIsAssetValidForCustomToolTip) .OnGetCustomAssetToolTip(OnGetCustomAssetToolTip) .OnVisualizeAssetToolTip( OnVisualizeAssetToolTip ) .OnAssetToolTipClosing( OnAssetToolTipClosing ) .ShowAssetAccessSpecifier(bShowAssetAccessSpecifier) )
```

<a id="sym-1017115"></a>

## SAssetView::AssetItemWidgetDestroyed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5560 · function

```
void SAssetView::AssetItemWidgetDestroyed(const TSharedPtr<FAssetViewItem> & Item)
```

AST · строки 5560–5571

```
5562 Если (RenamingAsset.Pin().Get() == Item.Get())
5564   Вызывает CancelPendingRename()
5567 Если ( VisibleItems.Remove(Item) != INDEX_NONE )
5569   Записывает в bPendingUpdateThumbnails значение true
```

<a id="sym-1017116"></a>

## SAssetView::UpdateThumbnails

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5573 · function

```
void SAssetView::UpdateThumbnails()
```

AST · строки 5573–5660

```
5575 Объявляет — int32 MinItemIdx = INDEX_NONE;
5576 Объявляет — int32 MaxItemIdx = INDEX_NONE;
5577 Объявляет — int32 MinVisibleItemIdx = INDEX_NONE;
5578 Объявляет — int32 MaxVisibleItemIdx = INDEX_NONE;
5580 Объявляет — const int32 HalfNumOffscreenThumbnails = NumOffscreenThumbnails / 2;
5581 Цикл — for ( auto ItemIt = VisibleItems.CreateConstIterator(); ItemIt; ++ItemIt )
5583   Объявляет — int32 ItemIdx = FilteredAssetItems.Find(*ItemIt);
5584   Если ( ItemIdx != INDEX_NONE )
5586     Объявляет — const int32 ItemIdxLow = FMath::Max<int32>(0, ItemIdx - HalfNumOffscreenThumbnails);
5587     Объявляет — const int32 ItemIdxHigh = FMath::Min<int32>(FilteredAssetItems.Num() - 1, ItemIdx + HalfNumOffscreenThumbnails);
5588     Если ( MinItemIdx == INDEX_NONE || ItemIdxLow < MinItemIdx )
5590       Записывает в MinItemIdx значение ItemIdxLow
5592     Если ( MaxItemIdx == INDEX_NONE || ItemIdxHigh > MaxItemIdx )
5594       Записывает в MaxItemIdx значение ItemIdxHigh
5596     Если ( MinVisibleItemIdx == INDEX_NONE || ItemIdx < MinVisibleItemIdx )
5598       Записывает в MinVisibleItemIdx значение ItemIdx
5600     Если ( MaxVisibleItemIdx == INDEX_NONE || ItemIdx > MaxVisibleItemIdx )
5602       Записывает в MaxVisibleItemIdx значение ItemIdx
5607 Если ( MinItemIdx != INDEX_NONE && MaxItemIdx != INDEX_NONE && MinVisibleItemIdx != INDEX_NONE && MaxVisibleItemIdx != INDEX_NONE )
5611   Объявляет — TMap< TSharedPtr<FAssetViewItem>, TSharedPtr<FAssetThumbnail> > NewRelevantThumbnails;
5614   Цикл с условием — while (MinItemIdx < MinVisibleItemIdx || MaxItemIdx > MaxVisibleItemIdx)
5616     Объявляет — const int32 LowEndDistance = MinVisibleItemIdx - MinItemIdx;
5617     Объявляет — const int32 HighEndDistance = MaxItemIdx - MaxVisibleItemIdx;
5619     Если ( HighEndDistance > LowEndDistance )
5621       Если (FilteredAssetItems.IsValidIndex(MaxItemIdx) && FilteredAssetItems[MaxItemIdx]->IsFile())
5623         Вызывает AddItemToNewThumbnailRelevancyMap(FilteredAssetItems[MaxItemIdx], NewRelevantThumbnails)
5625       Операция — MaxItemIdx--
5627     Иначе
5629       Если (FilteredAssetItems.IsValidIndex(MinItemIdx) && FilteredAssetItems[MinItemIdx]->IsFile())
5631         Вызывает AddItemToNewThumbnailRelevancyMap(FilteredAssetItems[MinItemIdx], NewRelevantThumbnails)
5633       Операция — MinItemIdx++
5638   Объявляет — TArray< TSharedPtr<FAssetThumbnail> > ThumbnailsToPrioritize;
5639   Цикл — for ( int32 ItemIdx = MinVisibleItemIdx; ItemIdx <= MaxVisibleItemIdx; ++ItemIdx )
5641     Если (FilteredAssetItems.IsValidIndex(ItemIdx) && FilteredAssetItems[ItemIdx]->IsFile())
5643       Объявляет — TSharedPtr<FAssetThumbnail> Thumbnail = AddItemToNewThumbnailRelevancyMap( FilteredAssetItems[ItemIdx], NewRelevantThumbnails );
5644       Если ( Thumbnail.IsValid() )
5646         Вызывает ThumbnailsToPrioritize.Add(Thumbnail)
5652   Если ( ThumbnailsToPrioritize.Num() > 0 )
5654     Вызывает AssetThumbnailPool->PrioritizeThumbnails(ThumbnailsToPrioritize, CurrentThumbnailSize, CurrentThumbnailSize)
5658   Записывает в RelevantThumbnails значение NewRelevantThumbnails
```

<a id="sym-1017117"></a>

## SAssetView::AddItemToNewThumbnailRelevancyMap

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5662 · function

```
TSharedPtr<FAssetThumbnail> SAssetView::AddItemToNewThumbnailRelevancyMap(const TSharedPtr<FAssetViewItem> & Item,TMap<TSharedPtr<FAssetViewItem>,TSharedPtr<FAssetThumbnail>> & NewRelevantThumbnails)
```

AST · строки 5662–5691

```
5664 Вызывает checkf(Item->IsFile(), TEXT("Only files can have thumbnails!"))
5666 Объявляет — TSharedPtr<FAssetThumbnail> Thumbnail = RelevantThumbnails.FindRef(Item);
5667 Если (!Thumbnail)
5669   Если (!ensure(CurrentThumbnailSize > 0 && CurrentThumbnailSize <= MAX_THUMBNAIL_SIZE))
5672     Записывает в CurrentThumbnailSize значение 64
5676   Объявляет — int32 ThumbnailResolution = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? CurrentThumbnailSize : FMath::TruncToInt((float)CurrentThumbnailSize * MaxThumbnailScale);
5680   Записывает в Thumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), ThumbnailResolution, ThumbnailResolution, AssetThumbnailPool)
5681   Вызывает Item->GetItem().UpdateThumbnail(*Thumbnail)
5682   Вызывает Thumbnail->GetViewportRenderTargetTexture()
5685 Если (Thumbnail)
5687   Вызывает NewRelevantThumbnails.Add(Item, Thumbnail)
5690 Возвращает Thumbnail
```

<a id="sym-1017118"></a>

## SAssetView::AssetSelectionChanged

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5693 · function

```
void SAssetView::AssetSelectionChanged(TSharedPtr<FAssetViewItem> AssetItem,ESelectInfo::Type SelectInfo)
```

AST · строки 5693–5706

```
5695 Если (!bBulkSelecting)
5697   Если (AssetItem)
5699     Вызывает OnItemSelectionChanged.ExecuteIfBound(AssetItem->GetItem(), SelectInfo)
5701   Иначе
5703     Вызывает OnItemSelectionChanged.ExecuteIfBound(FContentBrowserItem(), SelectInfo)
```

<a id="sym-1017119"></a>

## SAssetView::ItemScrolledIntoView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5708 · function

```
void SAssetView::ItemScrolledIntoView(TSharedPtr<FAssetViewItem> AssetItem,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 5708–5725

```
5710 Если (AssetItem == AwaitingScrollIntoViewForRename)
5712   Вызывает AwaitingScrollIntoViewForRename.Reset()
5717   Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
5718   Если (OwnerWindow.IsValid())
5720     Вызывает OwnerWindow->BringToFront()
5723   Записывает в AwaitingRename значение AssetItem
```

<a id="sym-1017120"></a>

## SAssetView::OnGetContextMenuContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5727 · function

```
TSharedPtr<SWidget> SAssetView::OnGetContextMenuContent()
```

AST · строки 5727–5739

```
5729 Если (CanOpenContextMenu())
5731   Вызывает CancelPendingRename()
5733   Вызывает OnInteractDuringFiltering()
5734   Объявляет — const TArray<FContentBrowserItem> SelectedItems = GetSelectedItems();
5735   Возвращает OnGetItemContextMenu.Execute(SelectedItems)
5738 Возвращает nullptr
```

<a id="sym-1017121"></a>

## SAssetView::CanOpenContextMenu

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5741 · function

```
bool SAssetView::CanOpenContextMenu() const
```

AST · строки 5741–5786

```
5743 Если (!OnGetItemContextMenu.IsBound())
5746   Возвращает false
5749 Если (IsThumbnailEditMode())
5752   Возвращает false
5755 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedItems = GetSelectedViewItems();
5758 Объявляет — int32 NumTemporaryItemsSelected = 0;
5759 Объявляет — int32 NumCollectionFoldersSelected = 0;
5760 Перебор — for (const TSharedPtr<FAssetViewItem>& Item : SelectedItems)
5762   Если (Item->IsTemporary())
5764     Операция — ++NumTemporaryItemsSelected
5767   Если (Item->IsFolder() && EnumHasAnyFlags(Item->GetItem().GetItemCategory(), EContentBrowserItemFlags::Category_Collection))
5769     Операция — ++NumCollectionFoldersSelected
5774 Если (SelectedItems.Num() > 0 && SelectedItems.Num() == NumTemporaryItemsSelected)
5776   Возвращает false
5780 Если (NumCollectionFoldersSelected > 0)
5782   Возвращает false
5785 Возвращает true
```

<a id="sym-1017122"></a>

## SAssetView::OnListMouseButtonDoubleClick

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5788 · function

```
void SAssetView::OnListMouseButtonDoubleClick(TSharedPtr<FAssetViewItem> AssetItem)
```

AST · строки 5788–5812

```
5790 Если ( !ensure(AssetItem.IsValid()) )
5792   Завершает вызов без значения
5795 Если ( IsThumbnailEditMode() )
5798   Завершает вызов без значения
5801 Если ( AssetItem->IsTemporary() )
5804   Завершает вызов без значения
5807 Если (OnItemsActivated.IsBound())
5809   Вызывает OnInteractDuringFiltering()
5810   Вызывает OnItemsActivated.Execute(MakeArrayView(&AssetItem->GetItem(), 1), EAssetTypeActivationMethod::DoubleClicked)
```

<a id="sym-1017123"></a>

## SAssetView::OnDraggingAssetItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5814 · function

```
FReply SAssetView::OnDraggingAssetItem(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 5814–5853

```
5816 Если (bAllowDragging)
5818   Вызывает OnInteractDuringFiltering()
5820   Если (FEditorDelegates::OnAssetDragStarted.IsBound())
5822     Объявляет — TArray<FAssetData> SelectedAssets = GetSelectedAssets();
5823     Вызывает SelectedAssets.RemoveAll([](const FAssetData& InAssetData) { return InAssetData.IsRedirector(); })
5828     Если (SelectedAssets.Num() > 0)
5830       Вызывает FEditorDelegates::OnAssetDragStarted.Broadcast(SelectedAssets, nullptr)
5831       Возвращает FReply::Handled()
5836   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
5838     Объявляет — TArray<FContentBrowserItem> SelectedItems = GetSelectedItems();
5839     Вызывает SelectedItems.RemoveAll([](const FContentBrowserItem& InItem) { return InItem.IsFolder() && EnumHasAnyFlags(InItem.GetItemCategory(), EContentBrowserItemFlags::Category_Collection); })
5844     Если (TSharedPtr<FDragDropOperation> DragDropOp = DragDropHandler::CreateDragOperation(SelectedItems))
5846       Вызывает OnItemsDragged.ExecuteIfBound(SelectedItems)
5847       Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
5852 Возвращает FReply::Unhandled()
```

<a id="sym-1017124"></a>

## SAssetView::OnDraggingAssetItem::__anon89cdee322502

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5824 · function

```
SAssetView::OnDraggingAssetItem::__anon89cdee322502(const FAssetData& InAssetData)
```

Лямбда AST · строки 5824–5826

```
5823 Захват лямбды — []
5825 Возвращает InAssetData.IsRedirector()
```

<a id="sym-1017125"></a>

## SAssetView::OnDraggingAssetItem::__anon89cdee322602

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5840 · function

```
SAssetView::OnDraggingAssetItem::__anon89cdee322602(const FContentBrowserItem& InItem)
```

Лямбда AST · строки 5840–5842

```
5839 Захват лямбды — []
5841 Возвращает InItem.IsFolder() && EnumHasAnyFlags(InItem.GetItemCategory(), EContentBrowserItemFlags::Category_Collection)
```

<a id="sym-1017126"></a>

## SAssetView::AssetVerifyRenameCommit

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5855 · function

```
bool SAssetView::AssetVerifyRenameCommit(const TSharedPtr<FAssetViewItem> & Item,const FText & NewName,const FSlateRect & MessageAnchor,FText & OutErrorMessage)
```

AST · строки 5855–5873

```
5857 Объявляет — const FString& NewItemName = NewName.ToString();
5859 Если (DeferredItemToCreate.IsValid() && DeferredItemToCreate->bWasAddedToView)
5861   Вызывает checkf(FContentBrowserItemKey(Item->GetItem()) == FContentBrowserItemKey(DeferredItemToCreate->ItemContext.GetItem()), TEXT("DeferredItemToCreate was still set when attempting to rename a different item!"))
5863   Возвращает DeferredItemToCreate->ItemContext.ValidateItem(NewItemName, &OutErrorMessage)
5865 Иначе
5865   Если (!Item->GetItem().GetItemName().ToString().Equals(NewItemName))
5867     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
5869     Возвращает Item->GetItem().CanRename(&NewItemName, ContentBrowserData ->CreateHideFolderIfEmptyFilter().Get(), &OutErrorMessage)
5872 Возвращает true
```

<a id="sym-1017127"></a>

## SAssetView::AssetRenameBegin

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5875 · function

```
void SAssetView::AssetRenameBegin(const TSharedPtr<FAssetViewItem> & Item,const FString & NewName,const FSlateRect & MessageAnchor)
```

AST · строки 5875–5886

```
5877 Вызывает check(!RenamingAsset.IsValid())
5878 Записывает в RenamingAsset значение Item
5880 Вызывает OnInteractDuringFiltering()
5882 Если (DeferredItemToCreate.IsValid())
5884   Вызывает UE_LOGF(LogContentBrowser, Log, "Renaming the item being created (Deferred Item: %ls).", *Item->GetItem().GetItemName().ToString())
```

<a id="sym-1017128"></a>

## SAssetView::AssetRenameCommit

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5888 · function

```
void SAssetView::AssetRenameCommit(const TSharedPtr<FAssetViewItem> & Item,const FString & NewName,const FSlateRect & MessageAnchor,const ETextCommit::Type CommitType)
```

AST · строки 5888–5967

```
5890 Объявляет — FText ErrorMessage;
5891 Объявляет — TSharedPtr<FAssetViewItem> UpdatedItem;
5893 Вызывает UE_LOGF(LogContentBrowser, Log, "Attempting asset rename: %ls -> %ls", *Item->GetItem().GetItemName().ToString(), *NewName)
5895 Если (DeferredItemToCreate.IsValid() && DeferredItemToCreate->bWasAddedToView)
5897   Объявляет — const bool bFinalize = CommitType != ETextCommit::OnCleared;
5899   Объявляет — FContentBrowserItem NewItem = EndCreateDeferredItem(Item, NewName, bFinalize, ErrorMessage);
5900   Если (NewItem.IsValid())
5903     Записывает в UpdatedItem значение Items->CreateItemFromUser(MoveTemp(NewItem), FilteredAssetItems)
5906 Иначе
5906   Если (CommitType != ETextCommit::OnCleared && !Item->GetItem().GetItemName().ToString().Equals(NewName))
5908     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
5909     Объявляет — FScopedSuppressContentBrowserDataTick TickSuppression(ContentBrowserData);
5911     Объявляет — FContentBrowserItem NewItem;
5912     Если (Item->GetItem().CanRename(&NewName, ContentBrowserData->CreateHideFolderIfEmptyFilter().Get(), &ErrorMessage) && Item->GetItem().Rename(NewName, &NewItem))
5915       Записывает в UpdatedItem значение Items->CreateItemFromUser(MoveTemp(NewItem), FilteredAssetItems)
5919 Если (UpdatedItem)
5922   Записывает в bPendingSortFilteredItems значение true
5924   Если (UpdatedItem->IsFile())
5927     Если (TSharedPtr<FAssetThumbnail> AssetThumbnail = RelevantThumbnails.FindRef(Item))
5929       Если (UpdatedItem != Item)
5932         Вызывает RelevantThumbnails.Remove(Item)
5933         Вызывает RelevantThumbnails.Add(UpdatedItem, AssetThumbnail)
5934         Вызывает UpdatedItem->GetItem().UpdateThumbnail(*AssetThumbnail)
5936       Если (AssetThumbnail->GetAssetData().IsValid())
5938         Вызывает AssetThumbnailPool->RefreshThumbnail(AssetThumbnail)
5945   Объявляет — TArray<FContentBrowserItem> ItemsToSync;
5946   Вызывает ItemsToSync.Add(UpdatedItem->GetItem())
5948   Если (OnItemRenameCommitted.IsBound() && !bUserSearching)
5951     Вызывает OnItemRenameCommitted.Execute(ItemsToSync)
5953   Иначе
5956     Вызывает SyncToItems(ItemsToSync)
5960 Иначе
5960   Если (!ErrorMessage.IsEmpty())
5963     Вызывает ContentBrowserUtils::DisplayMessage(ErrorMessage, MessageAnchor, SharedThis(this), ContentBrowserUtils::EDisplayMessageType::Error)
5966 Вызывает RenamingAsset.Reset()
```

<a id="sym-1017129"></a>

## SAssetView::IsRenamingAsset

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5969 · function

```
bool SAssetView::IsRenamingAsset() const
```

Возвращает результат RenamingAsset.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5969–5972

```
5971 Возвращает RenamingAsset.IsValid()
```

<a id="sym-1017130"></a>

## SAssetView::ShouldAllowToolTips

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 5974 · function

```
bool SAssetView::ShouldAllowToolTips() const
```

AST · строки 5974–6001

```
5976 Объявляет — bool bIsRightClickScrolling = false;
5977 Выбор ветви — switch( CurrentViewType )
5979   Ветка EAssetViewType::List
5980     Записывает в bIsRightClickScrolling значение ListView->IsRightClickScrolling()
5981     Выходит из ближайшего цикла или switch — break;
5983   Ветка EAssetViewType::Tile
5984     Записывает в bIsRightClickScrolling значение TileView->IsRightClickScrolling()
5985     Выходит из ближайшего цикла или switch — break;
5987   Ветка EAssetViewType::Column
5988     Записывает в bIsRightClickScrolling значение ColumnView->IsRightClickScrolling()
5989     Выходит из ближайшего цикла или switch — break;
5991   Ветка EAssetViewType::Custom
5992     Записывает в bIsRightClickScrolling значение ViewExtender->IsRightClickScrolling()
5993     Выходит из ближайшего цикла или switch — break;
5995   Ветка default
5996     Записывает в bIsRightClickScrolling значение false
5997     Выходит из ближайшего цикла или switch — break;
6000 Возвращает !bIsRightClickScrolling && !IsThumbnailEditMode() && !IsRenamingAsset()
```

<a id="sym-1017131"></a>

## SAssetView::IsThumbnailEditMode

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6003 · function

```
bool SAssetView::IsThumbnailEditMode() const
```

AST · строки 6003–6006

```
6005 Возвращает IsThumbnailEditModeAllowed() && bThumbnailEditMode
```

<a id="sym-1017132"></a>

## SAssetView::IsThumbnailEditModeAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6008 · function

```
bool SAssetView::IsThumbnailEditModeAllowed() const
```

AST · строки 6008–6011

```
6010 Возвращает bAllowThumbnailEditMode && (UE::Editor::ContentBrowser::IsNewStyleEnabled() || GetCurrentViewType() != EAssetViewType::Column)
```

<a id="sym-1017133"></a>

## SAssetView::EndThumbnailEditModeClicked

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6013 · function

```
FReply SAssetView::EndThumbnailEditModeClicked()
```

AST · строки 6013–6018

```
6015 Записывает в bThumbnailEditMode значение false
6017 Возвращает FReply::Handled()
```

<a id="sym-1017134"></a>

## SAssetView::GetAssetCountText

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6020 · function

```
FText SAssetView::GetAssetCountText() const
```

AST · строки 6020–6050

```
6022 Объявляет — const int32 NumAssets = FilteredAssetItems.Num();
6023 Объявляет — const int32 NumSelectedAssets = GetSelectedViewItems().Num();
6025 Объявляет — FText AssetCount = FText::GetEmpty();
6026 Если ( NumSelectedAssets == 0 )
6028   Если ( NumAssets == 1 )
6030     Записывает в AssetCount значение LOCTEXT("AssetCountLabelSingular", "1 item")
6032   Иначе
6034     Записывает в AssetCount значение FText::Format( LOCTEXT("AssetCountLabelPlural", "{0} items"), FText::AsNumber(NumAssets) )
6037 Иначе
6039   Если ( NumAssets == 1 )
6041     Записывает в AssetCount значение FText::Format( LOCTEXT("AssetCountLabelSingularPlusSelection", "1 item ({0} selected)"), FText::AsNumber(NumSelectedAssets) )
6043   Иначе
6045     Записывает в AssetCount значение FText::Format( LOCTEXT("AssetCountLabelPluralPlusSelection", "{0} items ({1} selected)"), FText::AsNumber(NumAssets), FText::AsNumber(NumSelectedAssets) )
6049 Возвращает AssetCount
```

<a id="sym-1017135"></a>

## SAssetView::GetMajorityAssetTypeTextVisibility

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6052 · function

```
EVisibility SAssetView::GetMajorityAssetTypeTextVisibility() const
```

AST · строки 6052–6055

```
6054 Возвращает (CurrentViewType == EAssetViewType::Column) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017136"></a>

## SAssetView::GetMajorityAssetTypeText

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6057 · function

```
FText SAssetView::GetMajorityAssetTypeText() const
```

AST · строки 6057–6068

```
6059 Если ((CurrentViewType != EAssetViewType::Column) || MajorityAssetType.IsNone() || MajorityAssetTypeText.IsEmpty())
6061   Возвращает FText::GetEmpty()
6064 Объявляет — const uint32 NumVisibleColumns = IntCastChecked<uint32>(Algo::CountBy(ColumnView->GetHeaderRow()->GetColumns(), /*InValue = */true, &SHeaderRow::FColumn::bIsVisible));
6066 Возвращает FText::Format(LOCTEXT("MajorityAssetTypeText", "Showing {0} {0}|plural(one=column,other=columns) for asset type \"{1}\""), FText::AsNumber(NumVisibleColumns), MajorityAssetTypeText)
```

<a id="sym-1017137"></a>

## SAssetView::GetMajorityAssetTypeToolTipText

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6070 · function

```
FText SAssetView::GetMajorityAssetTypeToolTipText() const
```

AST · строки 6070–6080

```
6072 Если ((CurrentViewType != EAssetViewType::Column) || MajorityAssetType.IsNone() || MajorityAssetTypeText.IsEmpty())
6074   Возвращает FText::GetEmpty()
6077 Возвращает LOCTEXT("MajorityAssetTypeTooltip", "This view shows columns for the asset type with the most occurrences. \n\r" "\n\r" "If you need to see data for a different asset type, try filtering the view to show only assets of that type.")
```

<a id="sym-1017138"></a>

## SAssetView::GetEditModeLabelVisibility

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6082 · function

```
EVisibility SAssetView::GetEditModeLabelVisibility() const
```

AST · строки 6082–6085

```
6084 Возвращает IsThumbnailEditMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017139"></a>

## SAssetView::GetListViewVisibility

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6087 · function

```
EVisibility SAssetView::GetListViewVisibility() const
```

AST · строки 6087–6090

```
6089 Возвращает GetCurrentViewType() == EAssetViewType::List ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017140"></a>

## SAssetView::GetTileViewVisibility

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6092 · function

```
EVisibility SAssetView::GetTileViewVisibility() const
```

AST · строки 6092–6095

```
6094 Возвращает GetCurrentViewType() == EAssetViewType::Tile ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017141"></a>

## SAssetView::GetColumnViewVisibility

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6097 · function

```
EVisibility SAssetView::GetColumnViewVisibility() const
```

AST · строки 6097–6100

```
6099 Возвращает GetCurrentViewType() == EAssetViewType::Column ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017142"></a>

## SAssetView::ToggleTooltipExpandedState

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6102 · function

```
void SAssetView::ToggleTooltipExpandedState()
```

AST · строки 6102–6108

```
6104 Объявляет — bool bNewState = !GetDefault<UContentBrowserSettings>()->GetAlwaysExpandTooltips();
6106 Вызывает GetMutableDefault<UContentBrowserSettings>()->SetAlwaysExpandTooltips(bNewState)
6107 Вызывает GetMutableDefault<UContentBrowserSettings>()->PostEditChange()
```

<a id="sym-1017143"></a>

## SAssetView::IsTooltipExpandedByDefault

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6110 · function

```
bool SAssetView::IsTooltipExpandedByDefault()
```

AST · строки 6110–6113

```
6112 Возвращает GetDefault<UContentBrowserSettings>()->GetAlwaysExpandTooltips()
```

<a id="sym-1017144"></a>

## SAssetView::ToggleThumbnailEditMode

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6115 · function

```
void SAssetView::ToggleThumbnailEditMode()
```

AST · строки 6115–6118

```
6117 Записывает в bThumbnailEditMode значение !bThumbnailEditMode
```

<a id="sym-1017145"></a>

## SAssetView::OnThumbnailSizeChanged

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6120 · function

```
void SAssetView::OnThumbnailSizeChanged(EThumbnailSize NewThumbnailSize)
```

AST · строки 6120–6132

```
6122 Записывает в ThumbnailSizes[CurrentViewType] значение NewThumbnailSize
6123 Вызывает UpdateThumbnailSizeValue()
6125 Если (FAssetViewInstanceConfig* Config = GetAssetViewConfig())
6127   Записывает в Config->ThumbnailSize значение (uint8) NewThumbnailSize
6128   Вызывает UAssetViewConfig::Get()->SaveEditorConfig()
6131 Вызывает RefreshList()
```

<a id="sym-1017146"></a>

## SAssetView::IsThumbnailSizeChecked

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6134 · function

```
bool SAssetView::IsThumbnailSizeChecked(EThumbnailSize InThumbnailSize) const
```

AST · строки 6134–6137

```
6136 Возвращает ThumbnailSizes[CurrentViewType] == InThumbnailSize
```

<a id="sym-1017147"></a>

## SAssetView::GetThumbnailScale

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6139 · function

```
float SAssetView::GetThumbnailScale() const
```

AST · строки 6139–6168

```
6141 Объявляет — float BaseScale;
6142 Выбор ветви — switch (ThumbnailSizes[CurrentViewType])
6144   Ветка EThumbnailSize::Tiny
6145     Записывает в BaseScale значение 0.1f
6146     Выходит из ближайшего цикла или switch — break;
6147   Ветка EThumbnailSize::Small
6148     Записывает в BaseScale значение 0.25f
6149     Выходит из ближайшего цикла или switch — break;
6150   Ветка EThumbnailSize::Medium
6151     Записывает в BaseScale значение 0.5f
6152     Выходит из ближайшего цикла или switch — break;
6153   Ветка EThumbnailSize::Large
6154     Записывает в BaseScale значение 0.75f
6155     Выходит из ближайшего цикла или switch — break;
6156   Ветка EThumbnailSize::XLarge
6157     Записывает в BaseScale значение 0.9f
6158     Выходит из ближайшего цикла или switch — break;
6159   Ветка EThumbnailSize::Huge
6160     Записывает в BaseScale значение 1.0f
6161     Выходит из ближайшего цикла или switch — break;
6162   Ветка default
6163     Записывает в BaseScale значение 0.5f
6164     Выходит из ближайшего цикла или switch — break;
6167 Возвращает BaseScale * GetTickSpaceGeometry().Scale
```

<a id="sym-1017148"></a>

## SAssetView::GetThumbnailSizeValue

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6170 · function

```
float SAssetView::GetThumbnailSizeValue() const
```

Возвращает результат FMath::Lerp с аргументами MinThumbnailSize, MaxThumbnailSize, ZoomScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6170–6173

```
6172 Возвращает FMath::Lerp(MinThumbnailSize, MaxThumbnailSize, ZoomScale)
```

<a id="sym-1017149"></a>

## SAssetView::UpdateThumbnailSizeValue

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6175 · function

```
void SAssetView::UpdateThumbnailSizeValue()
```

AST · строки 6175–6215

```
6177 Выбор ветви — switch (ThumbnailSizes[CurrentViewType])
6179   Ветка EThumbnailSize::Tiny
6180     Записывает в MinThumbnailSize значение 64.f
6181     Записывает в MaxThumbnailSize значение 80.f
6182     Записывает в ListViewItemHeight значение 16.f
6183     Выходит из ближайшего цикла или switch — break;
6184   Ветка EThumbnailSize::Small
6185     Записывает в MinThumbnailSize значение 80.f
6186     Записывает в MaxThumbnailSize значение 96.f
6187     Записывает в ListViewItemHeight значение 24.f
6188     Выходит из ближайшего цикла или switch — break;
6189   Ветка EThumbnailSize::Medium
6190     Записывает в MinThumbnailSize значение 96.f
6191     Записывает в MaxThumbnailSize значение 112.f
6192     Записывает в ListViewItemHeight значение 32.f
6193     Выходит из ближайшего цикла или switch — break;
6194   Ветка EThumbnailSize::Large
6195     Записывает в MinThumbnailSize значение 112.f
6196     Записывает в MaxThumbnailSize значение 128.f
6197     Записывает в ListViewItemHeight значение 48.f
6198     Выходит из ближайшего цикла или switch — break;
6199   Ветка EThumbnailSize::XLarge
6200     Записывает в MinThumbnailSize значение 128.f
6201     Записывает в MaxThumbnailSize значение 136.f
6202     Записывает в ListViewItemHeight значение 64.f
6203     Выходит из ближайшего цикла или switch — break;
6204   Ветка EThumbnailSize::Huge
6205     Записывает в MinThumbnailSize значение 136.f
6206     Записывает в MaxThumbnailSize значение 160.f
6207     Записывает в ListViewItemHeight значение 80.f
6208     Выходит из ближайшего цикла или switch — break;
6209   Ветка default
6210     Записывает в MinThumbnailSize значение 64.f
6211     Записывает в MaxThumbnailSize значение 80.f
6212     Записывает в ListViewItemHeight значение 22.f
6213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017150"></a>

## SAssetView::IsThumbnailScalingAllowed

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6217 · function

```
bool SAssetView::IsThumbnailScalingAllowed() const
```

AST · строки 6217–6220

```
6219 Возвращает (UE::Editor::ContentBrowser::IsNewStyleEnabled() || GetCurrentViewType() != EAssetViewType::Column) && GetCurrentViewType() != EAssetViewType::Custom
```

<a id="sym-1017151"></a>

## SAssetView::GetTileViewTypeNameHeight

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6222 · function

```
float SAssetView::GetTileViewTypeNameHeight() const
```

AST · строки 6222–6260

```
6224 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
6226   Если (ThumbnailSizes[CurrentViewType] == EThumbnailSize::Tiny)
6228     Возвращает 0
6230   Возвращает 67.f
6232 Иначе
6234   Объявляет — float TypeNameHeight = 0;
6235   Если (bShowTypeInTileView)
6237     Записывает в TypeNameHeight значение 50
6239   Иначе
6241     Если (ThumbnailSizes[CurrentViewType] == EThumbnailSize::Small)
6243       Записывает в TypeNameHeight значение 25
6245     Иначе
6245       Если (ThumbnailSizes[CurrentViewType] == EThumbnailSize::Medium)
6247         Записывает в TypeNameHeight значение -5
6249       Иначе
6249         Если (ThumbnailSizes[CurrentViewType] > EThumbnailSize::Medium)
6251           Записывает в TypeNameHeight значение -25
6253         Иначе
6255           Записывает в TypeNameHeight значение -40
6258   Возвращает TypeNameHeight
```

<a id="sym-1017152"></a>

## SAssetView::GetSourceControlIconHeight

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6262 · function

```
float SAssetView::GetSourceControlIconHeight() const
```

AST · строки 6262–6265

```
6264 Возвращает (float)(ThumbnailSizes[CurrentViewType] != EThumbnailSize::Tiny && ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable() && !bShowTypeInTileView ? 17.0 : 0.0)
```

<a id="sym-1017153"></a>

## SAssetView::GetListViewItemHeight

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6267 · function

```
float SAssetView::GetListViewItemHeight() const
```

AST · строки 6267–6272

```
6269 Возвращает UE::Editor::ContentBrowser::IsNewStyleEnabled() ? ListViewItemHeight : (float)(ListViewThumbnailSize + ListViewThumbnailPadding * 2) * FMath::Lerp(MinThumbnailScale, MaxThumbnailScale, GetThumbnailScale())
```

<a id="sym-1017154"></a>

## SAssetView::GetListViewItemPadding

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6274 · function

```
FMargin SAssetView::GetListViewItemPadding() const
```

AST · строки 6274–6279

```
6276 Возвращает UE::Editor::ContentBrowser::IsNewStyleEnabled() ? ThumbnailSizes[CurrentViewType] == EThumbnailSize::Tiny ? FMargin(0.f) : FMargin(0.f, (float)ListViewThumbnailPadding) : FMargin(0.f)
```

<a id="sym-1017155"></a>

## SAssetView::GetTileViewItemHeight

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6281 · function

```
float SAssetView::GetTileViewItemHeight() const
```

AST · строки 6281–6286

```
6283 Возвращает UE::Editor::ContentBrowser::IsNewStyleEnabled() ? GetTileViewItemBaseWidth() + GetTileViewTypeNameHeight() + TileViewHeightPadding : (((float)TileViewNameHeight + GetTileViewTypeNameHeight()) * FMath::Lerp(MinThumbnailScale, MaxThumbnailScale, GetThumbnailScale())) + GetTileViewItemBaseHeight() * FillScale + GetSourceControlIconHeight()
```

<a id="sym-1017156"></a>

## SAssetView::GetTileViewItemBaseHeight

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6288 · function

```
float SAssetView::GetTileViewItemBaseHeight() const
```

AST · строки 6288–6294

```
6291 Возвращает UE::Editor::ContentBrowser::IsNewStyleEnabled() ? GetTileViewItemBaseWidth() : (float)(TileViewThumbnailSize + TileViewThumbnailPadding * 2) * FMath::Lerp(MinThumbnailScale, MaxThumbnailScale, GetThumbnailScale())
```

<a id="sym-1017157"></a>

## SAssetView::GetTileViewItemWidth

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6296 · function

```
float SAssetView::GetTileViewItemWidth() const
```

AST · строки 6296–6301

```
6298 Возвращает UE::Editor::ContentBrowser::IsNewStyleEnabled() ? GetTileViewItemBaseWidth() + TileViewWidthPadding : GetTileViewItemBaseWidth() * FillScale
```

<a id="sym-1017158"></a>

## SAssetView::GetTileViewThumbnailDimension

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6303 · function

```
float SAssetView::GetTileViewThumbnailDimension() const
```

Возвращает результат GetThumbnailSizeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6303–6306

```
6305 Возвращает GetThumbnailSizeValue()
```

<a id="sym-1017159"></a>

## SAssetView::GetTileViewItemBaseWidth

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6308 · function

```
float SAssetView::GetTileViewItemBaseWidth() const
```

AST · строки 6308–6313

```
6310 Возвращает UE::Editor::ContentBrowser::IsNewStyleEnabled() ? GetTileViewThumbnailDimension() : (float)( TileViewThumbnailSize + TileViewThumbnailPadding * 2 ) * FMath::Lerp( MinThumbnailScale, MaxThumbnailScale, GetThumbnailScale() )
```

<a id="sym-1017160"></a>

## SAssetView::GetColumnSortMode

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6315 · function

```
EColumnSortMode::Type SAssetView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 6315–6328

```
6317 Цикл — for (int32 PriorityIdx = 0; PriorityIdx < EColumnSortPriority::Max; PriorityIdx++)
6319   Объявляет — const EColumnSortPriority::Type SortPriority = static_cast<EColumnSortPriority::Type>(PriorityIdx);
6320   Если (ColumnId == SortManager->GetSortColumnId(SortPriority))
6322     Возвращает SortManager->GetSortMode(SortPriority)
6326 Объявляет — static constexpr EColumnSortMode::Type DefaultSortMode = EColumnSortMode::None;
6327 Возвращает DefaultSortMode
```

<a id="sym-1017161"></a>

## SAssetView::GetColumnSortPriority

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6330 · function

```
EColumnSortPriority::Type SAssetView::GetColumnSortPriority(const FName ColumnId) const
```

AST · строки 6330–6343

```
6332 Цикл — for (int32 PriorityIdx = 0; PriorityIdx < EColumnSortPriority::Max; PriorityIdx++)
6334   Объявляет — const EColumnSortPriority::Type SortPriority = static_cast<EColumnSortPriority::Type>(PriorityIdx);
6335   Если (ColumnId == SortManager->GetSortColumnId(SortPriority))
6337     Возвращает SortPriority
6341 Объявляет — static constexpr EColumnSortPriority::Type DefaultSortPriority = EColumnSortPriority::Primary;
6342 Возвращает DefaultSortPriority
```

<a id="sym-1017162"></a>

## SAssetView::OnSortColumnHeader

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6345 · function

```
void SAssetView::OnSortColumnHeader(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 6345–6350

```
6347 Вызывает SortManager->SetSortColumnId(SortPriority, ColumnId)
6348 Вызывает SortManager->SetSortMode(SortPriority, NewSortMode)
6349 Вызывает SortList()
```

<a id="sym-1017163"></a>

## SAssetView::SetSortParameters

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6352 · function

```
void SAssetView::SetSortParameters(const TOptional<const EColumnSortPriority::Type> & InSortPriority,const TOptional<const FName> & InColumnId,const TOptional<const EColumnSortMode::Type> & InNewSortMode)
```

AST · строки 6352–6384

```
6357 Объявляет — FName ColumnId = InColumnId.Get(NAME_None);
6359 Объявляет — static constexpr EColumnSortPriority::Type DefaultSortPriority = EColumnSortPriority::Primary;
6362 Объявляет — EColumnSortPriority::Type SortPriority = InSortPriority.Get(DefaultSortPriority);
6365 Если (InColumnId.IsSet() && !InSortPriority.IsSet())
6367   Записывает в SortPriority значение GetColumnSortPriority(ColumnId)
6370 Если (!InColumnId.IsSet())
6372   Записывает в ColumnId значение SortManager->GetSortColumnId(SortPriority)
6376 Объявляет — EColumnSortMode::Type DefaultSortMode = GetColumnSortMode(ColumnId);
6377 Если (DefaultSortMode == EColumnSortMode::None)
6379   Записывает в DefaultSortMode значение EColumnSortMode::Ascending
6381 Объявляет — const EColumnSortMode::Type SortMode = InNewSortMode.Get(DefaultSortMode);
6383 Вызывает OnSortColumnHeader(SortPriority, ColumnId, SortMode)
```

<a id="sym-1017164"></a>

## SAssetView::IsAssetShowWarningTextVisible

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6386 · function

```
EVisibility SAssetView::IsAssetShowWarningTextVisible() const
```

AST · строки 6386–6390

```
6388 Объявляет — const bool bTextSelectable = AssetShowWarningTextSelectable.Get(/* Default **/false);
6389 Возвращает (FilteredAssetItems.Num() > 0 || bQuickFrontendListRefreshRequested) ? EVisibility::Collapsed : (bTextSelectable ? EVisibility::SelfHitTestInvisible : EVisibility::HitTestInvisible)
```

<a id="sym-1017165"></a>

## SAssetView::GetAssetShowWarningText

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6392 · function

```
FText SAssetView::GetAssetShowWarningText() const
```

AST · строки 6392–6427

```
6394 Если (AssetShowWarningText.IsSet())
6396   Возвращает AssetShowWarningText.Get()
6399 Если (InitialNumAmortizedTasks > 0)
6401   Возвращает LOCTEXT("ApplyingFilter", "Applying filter...")
6404 Объявляет — FText NothingToShowText, DropText;
6405 Если (ShouldFilterRecursively())
6407   Записывает в NothingToShowText значение LOCTEXT( "NothingToShowCheckFilter", "No results, check your filter." )
6410 Если (ContentSources.HasCollections() && !ContentSources.IsDynamicCollection() )
6412   Если (ContentSources.GetCollections()[0].Name.IsNone())
6414     Записывает в DropText значение LOCTEXT("NoCollectionSelected", "No collection selected.")
6416   Иначе
6418     Записывает в DropText значение LOCTEXT("DragAssetsHere", "Drag and drop assets here to add them to the collection.")
6421 Иначе
6421   Если ( OnGetItemContextMenu.IsBound() )
6423     Записывает в DropText значение LOCTEXT( "DropFilesOrRightClick", "Drop files here or right click to create content." )
6426 Возвращает NothingToShowText.IsEmpty() ? DropText : FText::Format(LOCTEXT("NothingToShowPattern", "{0}\n{1}"), NothingToShowText, DropText)
```

<a id="sym-1017166"></a>

## SAssetView::HasSingleCollectionSource

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6429 · function

```
bool SAssetView::HasSingleCollectionSource() const
```

AST · строки 6429–6432

```
6431 Возвращает ContentSources.GetCollections().Num() == 1
```

<a id="sym-1017167"></a>

## SAssetView::SetUserSearching

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6434 · function

```
void SAssetView::SetUserSearching(bool bInSearching)
```

AST · строки 6434–6443

```
6436 Записывает в bUserSearching значение bInSearching
6439 Если (ShouldFilterRecursively() != bWereItemsRecursivelyFiltered)
6441   Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1017168"></a>

## SAssetView::HandleSettingChanged

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6445 · function

```
void SAssetView::HandleSettingChanged(FName PropertyName)
```

AST · строки 6445–6457

```
6447 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, DisplayFolders)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, DisplayEmptyFolders)) || (PropertyName == "DisplayDevelopersFolder") || (PropertyName == "DisplayEngineFolder") || (PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, bDisplayContentFolderSuffix)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, bDisplayFriendlyNameForPluginFolders)) || (PropertyName == NAME_None))
6455   Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1017169"></a>

## SAssetView::GetQuickJumpTerm

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6459 · function

```
FText SAssetView::GetQuickJumpTerm() const
```

Возвращает результат FText::FromString с аргументами QuickJumpData.JumpTerm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6459–6462

```
6461 Возвращает FText::FromString(QuickJumpData.JumpTerm)
```

<a id="sym-1017170"></a>

## SAssetView::IsQuickJumpVisible

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6464 · function

```
EVisibility SAssetView::IsQuickJumpVisible() const
```

AST · строки 6464–6475

```
6466 Если (const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>())
6468   Если (!ContentBrowserSettings->bDisplayQuickJumpText)
6470     Возвращает EVisibility::Collapsed
6474 Возвращает (QuickJumpData.JumpTerm.IsEmpty()) ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-1017171"></a>

## SAssetView::GetQuickJumpColor

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6477 · function

```
FSlateColor SAssetView::GetQuickJumpColor() const
```

AST · строки 6477–6480

```
6479 Возвращает FAppStyle::GetColor((QuickJumpData.bHasValidMatch) ? "InfoReporting.BackgroundColor" : "ErrorReporting.BackgroundColor")
```

<a id="sym-1017172"></a>

## SAssetView::ResetQuickJump

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6482 · function

```
void SAssetView::ResetQuickJump()
```

AST · строки 6482–6488

```
6484 Вызывает QuickJumpData.JumpTerm.Empty()
6485 Записывает в QuickJumpData.bIsJumping значение false
6486 Записывает в QuickJumpData.bHasChangedSinceLastTick значение false
6487 Записывает в QuickJumpData.bHasValidMatch значение false
```

<a id="sym-1017173"></a>

## SAssetView::HandleQuickJumpKeyDown

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6490 · function

```
FReply SAssetView::HandleQuickJumpKeyDown(const TCHAR InCharacter,const bool bIsControlDown,const bool bIsAltDown,const bool bTestOnly)
```

AST · строки 6490–6530

```
6493 Если (bIsControlDown || bIsAltDown)
6495   Возвращает FReply::Unhandled()
6499 Цикл — for(int InvalidCharIndex = 0; InvalidCharIndex < UE_ARRAY_COUNT(INVALID_OBJECTNAME_CHARACTERS) - 1; ++InvalidCharIndex)
6501   Если (InCharacter == INVALID_OBJECTNAME_CHARACTERS[InvalidCharIndex])
6503     Возвращает FReply::Unhandled()
6507 Выбор ветви — switch(InCharacter)
6510   Ветка 0
6513   Ветка 8
6514   Ветка 13
6515   Ветка 27
6516     Возвращает FReply::Unhandled()
6518   Ветка default
6519     Выходит из ближайшего цикла или switch — break;
6523 Если (!bTestOnly)
6525   Вызывает QuickJumpData.JumpTerm.AppendChar(InCharacter)
6526   Записывает в QuickJumpData.bHasChangedSinceLastTick значение true
6529 Возвращает FReply::Handled()
```

<a id="sym-1017174"></a>

## SAssetView::PerformQuickJump

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6532 · function

```
bool SAssetView::PerformQuickJump(const bool bWasJumping)
```

AST · строки 6532–6583

```
6534 Объявляет — auto JumpToNextMatch = [this](const int StartIndex, const int EndIndex) -> bool { check(StartIndex >= 0); check(EndIndex <= FilteredAssetItems.Num()); for(int NewSelectedItemIndex = StartIndex; NewSelectedItemIndex < EndIndex; ++NewSelectedItemIndex) { TSharedPtr<FAssetViewItem>& NewSelectedItem = FilteredAssetItems[NewSelectedItemIndex]; const FString& NewSelectedItemName = NewSelectedItem->GetItem().GetDisplayName().ToString(); if(NewSelectedItemName.StartsWith(QuickJumpData.JumpTerm, ESearchCase::IgnoreCase)) { ClearSelection(true); RequestScrollIntoView(NewSelectedItem); ClearSelection(); // Consider it derived from a keypress because otherwise it won't update the navigation selector SetItemSelection(NewSelectedItem, true, ESelectInfo::Type::OnKeyPress); return true; } } return false; };
6557 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedItems = GetSelectedViewItems();
6558 Объявляет — TSharedPtr<FAssetViewItem> SelectedItem = (SelectedItems.Num()) ? SelectedItems[0] : nullptr;
6562 Если (bWasJumping && SelectedItem.IsValid())
6564   Объявляет — const FString& SelectedItemName = SelectedItem->GetItem().GetDisplayName().ToString();
6565   Если (SelectedItemName.StartsWith(QuickJumpData.JumpTerm, ESearchCase::IgnoreCase))
6567     Возвращает true
6572 Объявляет — const int SelectedItemIndex = (SelectedItem.IsValid()) ? FilteredAssetItems.Find(SelectedItem) : INDEX_NONE;
6573 Объявляет — const int StartIndex = (SelectedItemIndex == INDEX_NONE) ? 0 : SelectedItemIndex + 1;
6575 Объявляет — bool ValidMatch = JumpToNextMatch(StartIndex, FilteredAssetItems.Num());
6576 Если (!ValidMatch && StartIndex > 0)
6579   Возвращает JumpToNextMatch(0, StartIndex)
6582 Возвращает ValidMatch
```

<a id="sym-1017175"></a>

## SAssetView::PerformQuickJump::__anon89cdee322702

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6535 · function

```
bool SAssetView::PerformQuickJump::__anon89cdee322702(const int StartIndex, const int EndIndex)
```

Лямбда AST · строки 6535–6555

```
6534 Захват лямбды — [this]
6536 Вызывает check(StartIndex >= 0)
6537 Вызывает check(EndIndex <= FilteredAssetItems.Num())
6539 Цикл — for(int NewSelectedItemIndex = StartIndex; NewSelectedItemIndex < EndIndex; ++NewSelectedItemIndex)
6541   Объявляет — TSharedPtr<FAssetViewItem>& NewSelectedItem = FilteredAssetItems[NewSelectedItemIndex];
6542   Объявляет — const FString& NewSelectedItemName = NewSelectedItem->GetItem().GetDisplayName().ToString();
6543   Если (NewSelectedItemName.StartsWith(QuickJumpData.JumpTerm, ESearchCase::IgnoreCase))
6545     Вызывает ClearSelection(true)
6546     Вызывает RequestScrollIntoView(NewSelectedItem)
6547     Вызывает ClearSelection()
6549     Вызывает SetItemSelection(NewSelectedItem, true, ESelectInfo::Type::OnKeyPress)
6550     Возвращает true
6554 Возвращает false
```

<a id="sym-1017176"></a>

## SAssetView::ResetColumns

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6585 · function

```
void SAssetView::ResetColumns()
```

AST · строки 6585–6617

```
6587 Объявляет — TSharedPtr<SListView<TSharedPtr<FAssetViewItem>>> ViewToUse = ColumnView;
6588 Объявляет — TArray<FString>* HiddenColumnsToUse = &HiddenColumnNames;
6589 Объявляет — TArray<FString> DefaultHiddenColumnToUse = DefaultHiddenColumnNames;
6590 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
6592   Если (CurrentViewType == EAssetViewType::List)
6594     Записывает в ViewToUse значение ListView
6595     Записывает в HiddenColumnsToUse значение &ListHiddenColumnNames
6596     Записывает в DefaultHiddenColumnToUse значение DefaultListHiddenColumnNames
6598     Записывает в bListViewColumnsManuallyChangedOnce значение false
6600   Иначе
6603     Записывает в bColumnViewColumnsManuallyChangedOnce значение false
6607 Перебор — for (const SHeaderRow::FColumn &Column : ViewToUse->GetHeaderRow()->GetColumns())
6609   Вызывает ViewToUse->GetHeaderRow()->SetShowGeneratedColumn(Column.ColumnId, !DefaultHiddenColumnToUse.Contains(Column.ColumnId.ToString()))
6613 Вызывает HiddenColumnsToUse->Reset(DefaultHiddenColumnToUse.Num())
6614 Вызывает HiddenColumnsToUse->Append(DefaultHiddenColumnToUse)
6615 Вызывает ViewToUse->GetHeaderRow()->RefreshColumns()
6616 Вызывает ViewToUse->RebuildList()
```

<a id="sym-1017177"></a>

## SAssetView::ExportColumns

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6619 · function

```
void SAssetView::ExportColumns()
```

AST · строки 6619–6654

```
6621 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
6623 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
6625 Объявляет — const FText Title = LOCTEXT("ExportToCSV", "Export columns as CSV...");
6626 Объявляет — const FString FileTypes = TEXT("Data Table CSV (*.csv)|*.csv");
6628 Объявляет — TArray<FString> OutFilenames;
6629 Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), TEXT(""), TEXT("Report.csv"), FileTypes, EFileDialogFlags::None, OutFilenames )
6639 Если (OutFilenames.Num() > 0)
6641   Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ColumnView->GetHeaderRow()->GetColumns();
6643   Объявляет — TArray<FName> ColumnNames;
6644   Перебор — for (const SHeaderRow::FColumn& Column : Columns)
6646     Вызывает ColumnNames.Add(Column.ColumnId)
6649   Объявляет — FString SaveString;
6650   Вызывает SortManager->ExportColumnsToCSV(FilteredAssetItems, ColumnNames, CustomColumns, SaveString)
6652   Вызывает FFileHelper::SaveStringToFile(SaveString, *OutFilenames[0])
```

<a id="sym-1017178"></a>

## SAssetView::OnHiddenColumnsChanged

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6656 · function

```
void SAssetView::OnHiddenColumnsChanged()
```

AST · строки 6656–6732

```
6658 Объявляет — const bool bIsUsingNewStyle = UE::Editor::ContentBrowser::IsNewStyleEnabled();
6661 Если (bIsUsingNewStyle && bLoadingSettings)
6663   Завершает вызов без значения
6667 Объявляет — TSharedPtr<SListView<TSharedPtr<FAssetViewItem>>> ViewToUse = ColumnView;
6668 Объявляет — TArray<FString>* HiddenColumnsToUse = &HiddenColumnNames;
6669 Если (bIsUsingNewStyle)
6671   Если (CurrentViewType == EAssetViewType::List)
6673     Записывает в ViewToUse значение ListView
6674     Записывает в HiddenColumnsToUse значение &ListHiddenColumnNames
6678 Если (!ViewToUse.IsValid())
6680   Завершает вызов без значения
6683 Если (bIsUsingNewStyle)
6685   Если (CurrentViewType == EAssetViewType::List)
6688     Записывает в bListViewColumnsManuallyChangedOnce значение true
6690   Иначе
6693     Записывает в bColumnViewColumnsManuallyChangedOnce значение true
6698 Объявляет — TArray<FName> NewHiddenColumns = ViewToUse->GetHeaderRow()->GetHiddenColumnIds();
6701 Перебор — for (const SHeaderRow::FColumn& Column : ViewToUse->GetHeaderRow()->GetColumns())
6703   Объявляет — const bool bIsColumnVisible = NewHiddenColumns.Contains(Column.ColumnId);
6705   Если (bIsColumnVisible)
6707     Вызывает HiddenColumnsToUse->AddUnique(Column.ColumnId.ToString())
6709   Иначе
6711     Вызывает HiddenColumnsToUse->Remove(Column.ColumnId.ToString())
6715 Если (FAssetViewInstanceConfig* Config = GetAssetViewConfig())
6717   Если (CurrentViewType == EAssetViewType::List)
6719     Вызывает Config->ListHiddenColumns.Reset()
6720     Вызывает Algo::Transform(*HiddenColumnsToUse, Config->ListHiddenColumns, [](const FString& Str) { return FName(*Str); })
6722   Иначе
6724     Вызывает Config->HiddenColumns.Reset()
6725     Вызывает Algo::Transform(*HiddenColumnsToUse, Config->HiddenColumns, [](const FString& Str) { return FName(*Str); })
6728   Вызывает UAssetViewConfig::Get()->SaveEditorConfig()
6731 Вызывает OnColumnVisibilityChanged.ExecuteIfBound(*HiddenColumnsToUse)
```

<a id="sym-1017179"></a>

## SAssetView::OnHiddenColumnsChanged::__anon89cdee322802

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6720 · function

```
SAssetView::OnHiddenColumnsChanged::__anon89cdee322802(const FString& Str)
```

Лямбда AST · строки 6720–6720

```
6720 Захват лямбды — []
6720 Возвращает FName(*Str)
```

<a id="sym-1017180"></a>

## SAssetView::OnHiddenColumnsChanged::__anon89cdee322902

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6725 · function

```
SAssetView::OnHiddenColumnsChanged::__anon89cdee322902(const FString& Str)
```

Лямбда AST · строки 6725–6725

```
6725 Захват лямбды — []
6725 Возвращает FName(*Str)
```

<a id="sym-1017181"></a>

## SAssetView::ShouldColumnGenerateWidget

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6734 · function

```
bool SAssetView::ShouldColumnGenerateWidget(const FString ColumnName) const
```

AST · строки 6734–6737

```
6736 Возвращает !HiddenColumnNames.Contains(ColumnName)
```

<a id="sym-1017182"></a>

## SAssetView::ForceShowPluginFolder

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6739 · function

```
void SAssetView::ForceShowPluginFolder(bool bEnginePlugin)
```

AST · строки 6739–6750

```
6741 Если (bEnginePlugin && !IsShowingEngineContent())
6743   Вызывает ToggleShowEngineContent()
6746 Если (!IsShowingPluginContent())
6748   Вызывает ToggleShowPluginContent()
```

<a id="sym-1017183"></a>

## SAssetView::OverrideShowEngineContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6752 · function

```
void SAssetView::OverrideShowEngineContent()
```

AST · строки 6752–6759

```
6754 Если (!IsShowingEngineContent())
6756   Вызывает ToggleShowEngineContent()
```

<a id="sym-1017184"></a>

## SAssetView::OverrideShowDeveloperContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6761 · function

```
void SAssetView::OverrideShowDeveloperContent()
```

AST · строки 6761–6767

```
6763 Если (!IsShowingDevelopersContent())
6765   Вызывает ToggleShowDevelopersContent()
```

<a id="sym-1017185"></a>

## SAssetView::OverrideShowPluginContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6769 · function

```
void SAssetView::OverrideShowPluginContent()
```

AST · строки 6769–6775

```
6771 Если (!IsShowingPluginContent())
6773   Вызывает ToggleShowPluginContent()
```

<a id="sym-1017186"></a>

## SAssetView::OverrideShowLocalizedContent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6777 · function

```
void SAssetView::OverrideShowLocalizedContent()
```

AST · строки 6777–6783

```
6779 Если (!IsShowingLocalizedContent())
6781   Вызывает ToggleShowLocalizedContent()
```

<a id="sym-1017187"></a>

## SAssetView::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6785 · function

```
void SAssetView::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

AST · строки 6785–6926

```
6787 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SAssetView::HandleItemDataUpdated)
6789 Если (InUpdatedItems.Num() == 0)
6791   Завершает вызов без значения
6794 Объявляет — const double HandleItemDataUpdatedStartTime = FPlatformTime::Seconds();
6796 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
6798 Объявляет — TArray<FContentBrowserDataCompiledFilter> CompiledDataFilters;
6799 Если (ContentSources.IsIncludingVirtualPaths())
6801   Объявляет — const bool bInvalidateFilterCache = false;
6802   Объявляет — const FContentBrowserDataFilter DataFilter = CreateBackendDataFilter(bInvalidateFilterCache);
6804   Объявляет — static const FName RootPath = "/";
6805   Объявляет — const TArrayView<const FName> DataSourcePaths = ContentSources.HasVirtualPaths() ? MakeArrayView(ContentSources.GetVirtualPaths()) : MakeArrayView(&RootPath, 1);
6806   Перебор — for (const FName& DataSourcePath : DataSourcePaths)
6808     Объявляет — FContentBrowserDataCompiledFilter& CompiledDataFilter = CompiledDataFilters.AddDefaulted_GetRef();
6809     Вызывает ContentBrowserData->CompileFilter(DataSourcePath, DataFilter, CompiledDataFilter)
6813 Объявляет — bool bRefreshView = false;
6814 Объявляет — TSet<TSharedPtr<FAssetViewItem>> ItemsPendingInplaceFrontendFilter;
6816 Объявляет — auto AddItem = [this, &ItemsPendingInplaceFrontendFilter](FContentBrowserItemData&& InItemData) { TSharedPtr<FAssetViewItem> ItemToUpdate = Items->UpdateData(MoveTemp(InItemData)); // Update the custom column data if it exists ItemToUpdate->CacheCustomColumns(CustomColumns, /* bUpdateSortData */ true, /* bUpdateDisplayText */ true, /* bUpdateExisting */ true); };
6823 Объявляет — auto RemoveItem = [this, &bRefreshView, &ItemsPendingInplaceFrontendFilter](const FContentBrowserMinimalItemData& ItemDataKey) { TSharedPtr<FAssetViewItem> RemovedItem = Items->RemoveItemData(ItemDataKey); if (RemovedItem.IsValid()) { // Need to refresh manually after removing items, as adding relies on the pending filter lists to trigger this bRefreshView = true; } };
6833 Объявляет — auto GetBackendFilterCompliantItem = [this, &CompiledDataFilters](const FContentBrowserItemData& InItemData, bool& bOutPassFilter) { UContentBrowserDataSource* ItemDataSource = InItemData.GetOwnerDataSource(); FContentBrowserItemData ItemData = InItemData; for (const FContentBrowserDataCompiledFilter& DataFilter : CompiledDataFilters) { // We only convert the item if this is the right filter for the data source if (ItemDataSource->ConvertItemForFilter(ItemData, DataFilter)) { bOutPassFilter = ItemDataSource->DoesItemPassFilter(ItemData, DataFilter); return ItemData; } if (ItemDataSource->DoesItemPassFilter(ItemData, DataFilter)) { bOutPassFilter = true; return ItemData; } } bOutPassFilter = false; return ItemData; };
6859 Перебор — for (const FContentBrowserItemDataUpdate& ItemDataUpdate : InUpdatedItems)
6861   Объявляет — bool bItemPassFilter = false;
6862   Объявляет — FContentBrowserItemData ItemData = GetBackendFilterCompliantItem(ItemDataUpdate.GetItemData(), bItemPassFilter);
6864   Выбор ветви — switch (ItemDataUpdate.GetUpdateType())
6866     Ветка EContentBrowserItemUpdateType::Added
6867       Если (bItemPassFilter)
6869         Вызывает AddItem(MoveTemp(ItemData))
6871       Выходит из ближайшего цикла или switch — break;
6873     Ветка EContentBrowserItemUpdateType::Modified
6874       Если (bItemPassFilter)
6876         Вызывает AddItem(MoveTemp(ItemData))
6878       Иначе
6880         Вызывает RemoveItem(FContentBrowserMinimalItemData(ItemData))
6882       Выходит из ближайшего цикла или switch — break;
6884     Ветка EContentBrowserItemUpdateType::Moved
6886       Объявляет — const FContentBrowserMinimalItemData OldItemDataKey(ItemData.GetItemType(), ItemDataUpdate.GetPreviousVirtualPath(), ItemData.GetOwnerDataSource());
6887       Вызывает RemoveItem(OldItemDataKey)
6888       Если (bItemPassFilter)
6890         Вызывает AddItem(MoveTemp(ItemData))
6892       Иначе
6894         Вызывает checkAssetList(!AvailableBackendItems.Contains(ItemDataKey))
6897       Выходит из ближайшего цикла или switch — break;
6899     Ветка EContentBrowserItemUpdateType::Removed
6900       Вызывает RemoveItem(FContentBrowserMinimalItemData(ItemData))
6901       Выходит из ближайшего цикла или switch — break;
6903     Ветка EContentBrowserItemUpdateType::Unmounted
6904       Вызывает RemoveItem(FContentBrowserMinimalItemData(ItemData))
6905       Выходит из ближайшего цикла или switch — break;
6907     Ветка default
6908       Вызывает checkf(false, TEXT("Unexpected EContentBrowserItemUpdateType!"))
6909       Выходит из ближайшего цикла или switch — break;
6913 Объявляет — FAssetViewFrontendFilterHelper FrontendFilterHelper(this);
6914 Если (Items->PerformPriorityFiltering(FrontendFilterHelper, FilteredAssetItems))
6916   Записывает в bRefreshView значение true
6919 Если (bRefreshView)
6921   Вызывает RefreshList()
6924 Вызывает UE_LOGF(LogContentBrowser, VeryVerbose, "AssetView - HandleItemDataUpdated completed in %0.4f seconds for %d items (%d available items)", FPlatformTime::Seconds() - HandleItemDataUpdatedStartTime, InUpdatedItems.Num(), Items->Num())
```

<a id="sym-1017188"></a>

## SAssetView::HandleItemDataUpdated::__anon89cdee322a02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6817 · function

```
SAssetView::HandleItemDataUpdated::__anon89cdee322a02(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 6817–6821

```
6816 Захват лямбды — [this, &ItemsPendingInplaceFrontendFilter]
6818 Объявляет — TSharedPtr<FAssetViewItem> ItemToUpdate = Items->UpdateData(MoveTemp(InItemData));
6820 Вызывает ItemToUpdate->CacheCustomColumns(CustomColumns, /* bUpdateSortData */ true, /* bUpdateDisplayText */ true, /* bUpdateExisting */ true)
```

<a id="sym-1017189"></a>

## SAssetView::HandleItemDataUpdated::__anon89cdee322b02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6824 · function

```
SAssetView::HandleItemDataUpdated::__anon89cdee322b02(const FContentBrowserMinimalItemData& ItemDataKey)
```

Лямбда AST · строки 6824–6831

```
6823 Захват лямбды — [this, &bRefreshView, &ItemsPendingInplaceFrontendFilter]
6825 Объявляет — TSharedPtr<FAssetViewItem> RemovedItem = Items->RemoveItemData(ItemDataKey);
6826 Если (RemovedItem.IsValid())
6829   Записывает в bRefreshView значение true
```

<a id="sym-1017190"></a>

## SAssetView::HandleItemDataUpdated::__anon89cdee322c02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6834 · function

```
SAssetView::HandleItemDataUpdated::__anon89cdee322c02(const FContentBrowserItemData& InItemData, bool& bOutPassFilter)
```

Лямбда AST · строки 6834–6856

```
6833 Захват лямбды — [this, &CompiledDataFilters]
6835 Объявляет — UContentBrowserDataSource* ItemDataSource = InItemData.GetOwnerDataSource();
6836 Объявляет — FContentBrowserItemData ItemData = InItemData;
6837 Перебор — for (const FContentBrowserDataCompiledFilter& DataFilter : CompiledDataFilters)
6840   Если (ItemDataSource->ConvertItemForFilter(ItemData, DataFilter))
6842     Записывает в bOutPassFilter значение ItemDataSource->DoesItemPassFilter(ItemData, DataFilter)
6844     Возвращает ItemData
6847   Если (ItemDataSource->DoesItemPassFilter(ItemData, DataFilter))
6849     Записывает в bOutPassFilter значение true
6850     Возвращает ItemData
6854 Записывает в bOutPassFilter значение false
6855 Возвращает ItemData
```

<a id="sym-1017191"></a>

## SAssetView::HandleItemDataDiscoveryComplete

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6928 · function

```
void SAssetView::HandleItemDataDiscoveryComplete()
```

AST · строки 6928–6935

```
6930 Если (bPendingSortFilteredItems)
6933   Записывает в LastSortTime значение 0
```

<a id="sym-1017192"></a>

## SAssetView::SetFilterBar

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6937 · function

```
void SAssetView::SetFilterBar(TSharedPtr<SFilterList> InFilterBar)
```

Выполняет присваивание FilterBar из InFilterBar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6937–6940

```
6939 Записывает в FilterBar значение InFilterBar
```

<a id="sym-1017193"></a>

## SAssetView::SetShouldFilterItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6942 · function

```
void SAssetView::SetShouldFilterItem(FOnShouldFilterItem InCallback)
```

AST · строки 6942–6946

```
6944 Записывает в OnShouldFilterItem значение MoveTemp(InCallback)
6945 Вызывает RequestQuickFrontendListRefresh()
```

<a id="sym-1017194"></a>

## SAssetView::SetAssetSearchOverride

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6948 · function

```
void SAssetView::SetAssetSearchOverride(TSharedPtr<UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance> InOverride)
```

AST · строки 6948–6957

```
6950 Записывает в AssetSearchOverride значение MoveTemp(InOverride)
6951 Если (AssetSearchOverride.IsValid())
6953   Вызывает AssetSearchOverride->GetInternalApi().OnRequestSetUserSearching.BindSP(this, &SAssetView::SetUserSearching)
6954   Вызывает AssetSearchOverride->GetInternalApi().OnRequestQuickFrontendListRefresh.BindSP(this, &SAssetView::RequestQuickFrontendListRefresh)
6956 Вызывает RequestQuickFrontendListRefresh()
```

<a id="sym-1017195"></a>

## SAssetView::GetSortManager

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6959 · function

```
TWeakPtr<FAssetViewSortManager> SAssetView::GetSortManager() const
```

AST · строки 6959–6962

```
6961 Возвращает SortManager
```

<a id="sym-1017196"></a>

## SAssetView::OnCompleteFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6964 · function

```
void SAssetView::OnCompleteFiltering(double InAmortizeDuration)
```

AST · строки 6964–6970

```
6966 Записывает в CurrentFrontendFilterTelemetry.AmortizeDuration значение InAmortizeDuration
6967 Записывает в CurrentFrontendFilterTelemetry.bCompleted значение true
6968 Вызывает FTelemetryRouter::Get().ProvideTelemetry(CurrentFrontendFilterTelemetry)
6969 Записывает в CurrentFrontendFilterTelemetry значение {}
```

<a id="sym-1017197"></a>

## SAssetView::OnInterruptFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6972 · function

```
void SAssetView::OnInterruptFiltering()
```

AST · строки 6972–6981

```
6974 Если (CurrentFrontendFilterTelemetry.FilterSessionCorrelationGuid.IsValid())
6976   Записывает в CurrentFrontendFilterTelemetry.AmortizeDuration значение FPlatformTime::Seconds() - AmortizeStartTime
6977   Записывает в CurrentFrontendFilterTelemetry.bCompleted значение false
6978   Вызывает FTelemetryRouter::Get().ProvideTelemetry(CurrentFrontendFilterTelemetry)
6979   Записывает в CurrentFrontendFilterTelemetry значение {}
```

<a id="sym-1017198"></a>

## SAssetView::OnInteractDuringFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6983 · function

```
void SAssetView::OnInteractDuringFiltering()
```

AST · строки 6983–6989

```
6985 Если (CurrentFrontendFilterTelemetry.FilterSessionCorrelationGuid.IsValid() && !CurrentFrontendFilterTelemetry.TimeUntilInteraction.IsSet())
6987   Записывает в CurrentFrontendFilterTelemetry.TimeUntilInteraction значение FPlatformTime::Seconds() - AmortizeStartTime
```

<a id="sym-1017199"></a>

## SAssetView::CancelPendingRename

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 6991 · function

```
void SAssetView::CancelPendingRename()
```

AST · строки 6991–7023

```
6993 Если (IsRenamingAsset())
6995   Если (TSharedPtr<FAssetViewItem> Item = RenamingAsset.Pin())
7002     Если (Item && Item->IsTemporary())
7004       Если (Item->IsFile())
7006         Объявляет — FText OutErrorText;
7007         Вызывает EndCreateDeferredItem(Item, Item->GetItem().GetItemName().ToString(), /*bFinalize*/true, OutErrorText)
7009       Иначе
7011         Вызывает DeferredItemToCreate.Reset()
7012         Вызывает Item->OnRenameCanceled().ExecuteIfBound()
7015     Иначе
7017       Вызывает Item->OnRenameCanceled().ExecuteIfBound()
7020     Вызывает RenamingAsset.Reset()
```

<a id="sym-1017200"></a>

## SCollectionPicker::Construct

Source/Editor/ContentBrowser/Private/SCollectionPicker.cpp, строка 10 · function

```
void SCollectionPicker::Construct(const FArguments & InArgs)
```

AST · строки 10–20

```
12 Операция — ChildSlot [ SNew(SCollectionView) .AllowCollectionButtons(InArgs._CollectionPickerConfig.AllowCollectionButtons) .OnCollectionSelected(InArgs._CollectionPickerConfig.OnCollectionSelected) .AllowContextMenu( InArgs._CollectionPickerConfig.AllowRightClickMenu ) .CollectionContainer(InArgs._CollectionPickerConfig.CollectionContainer) ]
```

<a id="sym-1017201"></a>

## SCollectionPicker::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SCollectionPicker.h, строка 15 · function

```
SCollectionPicker::SLATE_BEGIN_ARGS(SCollectionPicker)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1017202"></a>

## SCollectionPicker::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SCollectionPicker.h, строка 18 · prototype

```
SCollectionPicker::SLATE_ARGUMENT(FCollectionPickerConfig,CollectionPickerConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A struct containing details about how the collection picker should behave
```

<a id="sym-1017203"></a>

## CollectionViewFilter::GetBasicStrings

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 82 · function

```
void CollectionViewFilter::GetBasicStrings(const FCollectionItem & InCollection,TArray<FString> & OutBasicStrings)
```

AST · строки 82–85

```
84 Вызывает OutBasicStrings.Add(InCollection.CollectionName.ToString())
```

<a id="sym-1017204"></a>

## CollectionViewFilter::TestComplexExpression

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 87 · function

```
bool CollectionViewFilter::TestComplexExpression(const FCollectionItem & InCollection,const FName & InKey,const FTextFilterString & InValue,ETextFilterComparisonOperation InComparisonOperation,ETextFilterTextComparisonMode InTextComparisonMode)
```

AST · строки 87–119

```
89 Объявляет — static const FName NameKeyName = "Name";
90 Объявляет — static const FName TypeKeyName = "Type";
93 Если (InKey == NameKeyName)
96   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
98     Возвращает false
101   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(InCollection.CollectionName.ToString(), InValue, InTextComparisonMode);
102   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
106 Если (InKey == TypeKeyName)
109   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
111     Возвращает false
114   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(ECollectionShareType::ToString(InCollection.CollectionType), InValue, InTextComparisonMode);
115   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
118 Возвращает false
```

<a id="sym-1017205"></a>

## SCollectionView::~SCollectionView

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 123 · function

```
SCollectionView::~SCollectionView()
```

AST · строки 123–148

```
125 Если (CollectionContainer)
127   Вызывает CollectionContainer->OnCollectionCreated().RemoveAll(this)
128   Вызывает CollectionContainer->OnCollectionRenamed().RemoveAll(this)
129   Вызывает CollectionContainer->OnCollectionReparented().RemoveAll(this)
130   Вызывает CollectionContainer->OnCollectionDestroyed().RemoveAll(this)
131   Вызывает CollectionContainer->OnCollectionUpdated().RemoveAll(this)
132   Вызывает CollectionContainer->OnAssetsAddedToCollection().RemoveAll(this)
133   Вызывает CollectionContainer->OnAssetsRemovedFromCollection().RemoveAll(this)
136 Если (ISourceControlModule* SourceControlModule = ISourceControlModule::GetPtr())
138   Вызывает SourceControlModule->UnregisterProviderChanged(SourceControlProviderChangedHandle)
139   Вызывает SourceControlModule->GetProvider().UnregisterSourceControlStateChanged_Handle(SourceControlStateChangedDelegateHandle)
142 Если (ExternalSearchPtr)
144   Вызывает ExternalSearchPtr->OnSearchChanged().RemoveAll(this)
147 Вызывает UContentBrowserSettings::OnSettingChanged().RemoveAll(this)
```

<a id="sym-1017206"></a>

## SCollectionView::Construct

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 150 · function

```
void SCollectionView::Construct(const FArguments & InArgs)
```

AST · строки 150–298

```
152 Записывает в OnCollectionSelected значение InArgs._OnCollectionSelected
153 Записывает в bAllowCollectionButtons значение InArgs._AllowCollectionButtons
154 Записывает в bAllowRightClickMenu значение InArgs._AllowRightClickMenu
155 Записывает в bAllowCollectionDrag значение InArgs._AllowCollectionDrag
156 Записывает в bAllowExternalSearch значение false
157 Записывает в bDraggedOver значение false
159 Записывает в bQueueCollectionItemsUpdate значение false
160 Записывает в bQueueSCCRefresh значение true
162 Записывает в IsDocked значение InArgs._IsDocked
163 Записывает в CollectionContainer значение InArgs._CollectionContainer
165 Если (CollectionContainer)
167   Вызывает CollectionContainer->OnCollectionCreated().AddSP(this, &SCollectionView::HandleCollectionCreated)
168   Вызывает CollectionContainer->OnCollectionRenamed().AddSP(this, &SCollectionView::HandleCollectionRenamed)
169   Вызывает CollectionContainer->OnCollectionReparented().AddSP(this, &SCollectionView::HandleCollectionReparented)
170   Вызывает CollectionContainer->OnCollectionDestroyed().AddSP(this, &SCollectionView::HandleCollectionDestroyed)
171   Вызывает CollectionContainer->OnCollectionUpdated().AddSP(this, &SCollectionView::HandleCollectionUpdated)
172   Вызывает CollectionContainer->OnAssetsAddedToCollection().AddSP(this, &SCollectionView::HandleAssetsAddedToCollection)
173   Вызывает CollectionContainer->OnAssetsRemovedFromCollection().AddSP(this, &SCollectionView::HandleAssetsRemovedFromCollection)
176 Записывает в SourceControlProviderChangedHandle значение ISourceControlModule::Get().RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateSP(this, &SCollectionView::HandleSourceControlProviderChanged))
177 Записывает в SourceControlStateChangedDelegateHandle значение ISourceControlModule::Get().GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SCollectionView::HandleSourceControlStateChanged))
179 Записывает в Commands значение TSharedPtr< FUICommandList >(new FUICommandList)
180 Записывает в CollectionContextMenu значение MakeShareable(new FCollectionContextMenu( SharedThis(this) ))
181 Вызывает CollectionContextMenu->BindCommands(Commands)
183 Записывает в CollectionItemTextFilter значение MakeShareable(new FCollectionItemTextFilter( FCollectionItemTextFilter::FItemToStringArray::CreateStatic(&CollectionViewFilter::GetBasicStrings), FCollectionItemTextFilter::FItemTestComplexExpression::CreateStatic(&CollectionViewFilter::TestComplexExpression) ))
187 Вызывает CollectionItemTextFilter->OnChanged().AddSP(this, &SCollectionView::UpdateFilteredCollectionItems)
189 Если ( CollectionContainer && InArgs._AllowQuickAssetManagement )
191   Записывает в QuickAssetManagement значение MakeShareable(new FCollectionAssetManagement(CollectionContainer.ToSharedRef()))
194 Объявляет — FOnContextMenuOpening CollectionListContextMenuOpening;
195 Если ( InArgs._AllowContextMenu )
197   Записывает в CollectionListContextMenuOpening значение FOnContextMenuOpening::CreateSP( this, &SCollectionView::MakeCollectionTreeContextMenu )
200 Записывает в ExternalSearchPtr значение InArgs._ExternalSearch
201 Если (ExternalSearchPtr)
203   Вызывает ExternalSearchPtr->OnSearchChanged().AddSP(this, &SCollectionView::SetCollectionsSearchFilterText)
206 Записывает в TitleContent значение SNew(SHorizontalBox)
208 Объявляет — UContentBrowserCollectionProjectSettings* CollectionProjectSettings = GetMutableDefault<UContentBrowserCollectionProjectSettings>();
209 Если (CollectionProjectSettings)
211   Вызывает CollectionProjectSettings->OnSettingChanged().AddSPLambda(this, [this](UObject* CollectionProjectSettings_, struct FPropertyChangedEvent&) { UpdateFilteredCollectionItems(); })
217 Записывает в PreventSelectionChangedDelegateCount значение 0
219 Объявляет — TSharedRef< SWidget > HeaderContent = SNew(SHorizontalBox) .Visibility(this, &SCollectionView::GetHeaderVisibility) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ TitleContent.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddCollectionButtonTooltip", "Add a collection.")) .OnClicked(this, &SCollectionView::OnAddCollectionClicked) .ContentPadding( FMargin(2, 2) ) .Visibility(this, &SCollectionView::GetAddCollectionButtonVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ];
245 Объявляет — TSharedRef< SWidget > BodyContent = SNew(SVerticalBox) // Collections tree +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(CollectionTreePtr, STreeView< TSharedPtr<FCollectionItem> >) .TreeItemsSource(&VisibleRootCollectionItems) .OnGenerateRow(this, &SCollectionView::GenerateCollectionRow) .OnGetChildren(this, &SCollectionView::GetCollectionItemChildren) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SCollectionView::CollectionSelectionChanged) .OnContextMenuOpening(CollectionListContextMenuOpening) .OnItemScrolledIntoView(this, &SCollectionView::CollectionItemScrolledIntoView) .ClearSelectionOnClick(false) .Visibility(this, &SCollectionView::GetCollectionTreeVisibility) ];
262 Операция — ChildSlot [ SNew(SOverlay) // Main content +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(12.0f, 0.0f, 0.0f, 0.0f)) [ HeaderContent ] + SVerticalBox::Slot() [ BodyContent ] ] // Drop target overlay +SOverlay::Slot() [ SNew(SBorder) .Padding(0) .Visibility(EVisibility::HitTestInvisible) .BorderImage(this, &SCollectionView::GetCollectionViewDropTargetBorder) .BorderBackgroundColor(FLinearColor::Yellow) [ SNullWidget::NullWidget ] ] ]
295 Вызывает UContentBrowserSettings::OnSettingChanged().AddSP(this, &SCollectionView::HandleSettingChanged)
297 Вызывает UpdateCollectionItems()
```

<a id="sym-1017207"></a>

## SCollectionView::Construct::__anon9705151e0102

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 212 · function

```
SCollectionView::Construct::__anon9705151e0102(UObject* CollectionProjectSettings_, struct FPropertyChangedEvent&)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this]
213 Вызывает UpdateFilteredCollectionItems()
```

<a id="sym-1017208"></a>

## SCollectionView::IsEmpty

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 300 · function

```
bool SCollectionView::IsEmpty()
```

AST · строки 300–310

```
303 Если (bQueueCollectionItemsUpdate)
305   Записывает в bQueueCollectionItemsUpdate значение false
306   Вызывает UpdateCollectionItems()
309 Возвращает AvailableCollections.IsEmpty()
```

<a id="sym-1017209"></a>

## SCollectionView::HandleCollectionCreated

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 312 · function

```
void SCollectionView::HandleCollectionCreated(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection)
```

Выполняет присваивание bQueueCollectionItemsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в bQueueCollectionItemsUpdate значение true
```

<a id="sym-1017210"></a>

## SCollectionView::HandleCollectionRenamed

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 317 · function

```
void SCollectionView::HandleCollectionRenamed(ICollectionContainer & InCollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

AST · строки 317–331

```
319 Записывает в bQueueCollectionItemsUpdate значение true
322 Объявляет — TSharedPtr<FCollectionItem> CollectionItem = AvailableCollections.FindRef(OriginalCollection);
323 Если (CollectionItem.IsValid())
325   Записывает в CollectionItem->CollectionName значение NewCollection.Name
326   Записывает в CollectionItem->CollectionType значение NewCollection.Type
328   Вызывает AvailableCollections.Remove(OriginalCollection)
329   Вызывает AvailableCollections.Add(NewCollection, CollectionItem)
```

<a id="sym-1017211"></a>

## SCollectionView::HandleCollectionReparented

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 333 · function

```
void SCollectionView::HandleCollectionReparented(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection,const TOptional<FCollectionNameType> & OldParent,const TOptional<FCollectionNameType> & NewParent)
```

Выполняет присваивание bQueueCollectionItemsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в bQueueCollectionItemsUpdate значение true
```

<a id="sym-1017212"></a>

## SCollectionView::HandleCollectionDestroyed

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 338 · function

```
void SCollectionView::HandleCollectionDestroyed(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection)
```

Выполняет присваивание bQueueCollectionItemsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–341

```
340 Записывает в bQueueCollectionItemsUpdate значение true
```

<a id="sym-1017213"></a>

## SCollectionView::HandleCollectionUpdated

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 343 · function

```
void SCollectionView::HandleCollectionUpdated(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 343–352

```
345 Объявляет — TSharedPtr<FCollectionItem> CollectionItemToUpdate = AvailableCollections.FindRef(Collection);
346 Если (CollectionItemToUpdate.IsValid())
348   Записывает в bQueueSCCRefresh значение true
349   Записывает в CollectionItemToUpdate->CollectionColor значение CollectionViewUtils::ResolveColor(InCollectionContainer, Collection.Name, Collection.Type)
350   Вызывает UpdateCollectionItemStatus(CollectionItemToUpdate.ToSharedRef())
```

<a id="sym-1017214"></a>

## SCollectionView::HandleAssetsAddedToCollection

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 354 · function

```
void SCollectionView::HandleAssetsAddedToCollection(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsAdded)
```

Передаёт управление HandleCollectionUpdated с аргументами InCollectionContainer, Collection. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает HandleCollectionUpdated(InCollectionContainer, Collection)
```

<a id="sym-1017215"></a>

## SCollectionView::HandleAssetsRemovedFromCollection

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 359 · function

```
void SCollectionView::HandleAssetsRemovedFromCollection(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsRemoved)
```

Передаёт управление HandleCollectionUpdated с аргументами InCollectionContainer, Collection. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает HandleCollectionUpdated(InCollectionContainer, Collection)
```

<a id="sym-1017216"></a>

## SCollectionView::HandleSourceControlProviderChanged

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 364 · function

```
void SCollectionView::HandleSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 364–371

```
366 Вызывает OldProvider.UnregisterSourceControlStateChanged_Handle(SourceControlStateChangedDelegateHandle)
367 Записывает в SourceControlStateChangedDelegateHandle значение NewProvider.RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SCollectionView::HandleSourceControlStateChanged))
369 Записывает в bQueueSCCRefresh значение true
370 Вызывает HandleSourceControlStateChanged()
```

<a id="sym-1017217"></a>

## SCollectionView::HandleSourceControlStateChanged

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 373 · function

```
void SCollectionView::HandleSourceControlStateChanged()
```

Выполняет присваивание bQueueItemStatusUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 373–376

```
375 Записывает в bQueueItemStatusUpdate значение true
```

<a id="sym-1017218"></a>

## SCollectionView::UpdateCollectionItemStatus

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 378 · function

```
void SCollectionView::UpdateCollectionItemStatus(const TSharedRef<FCollectionItem> & CollectionItem)
```

AST · строки 378–442

```
380 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SCollectionView::UpdateCollectionItemStatus)
382 Объявляет — int32 NewObjectCount = 0;
383 Объявляет — TOptional<ECollectionItemStatus> NewStatus;
386 Если (ensure(CollectionItem->CollectionContainer))
388   Объявляет — FCollectionStatusInfo StatusInfo;
389   Если (CollectionItem->CollectionContainer->GetCollectionStatusInfo(CollectionItem->CollectionName, CollectionItem->CollectionType, StatusInfo))
391     Записывает в NewObjectCount значение StatusInfo.NumObjects
394     Если (StatusInfo.bUseSCC)
396       Если (StatusInfo.SCCState.IsValid() && StatusInfo.SCCState->IsSourceControlled())
398         Если (StatusInfo.SCCState->IsCheckedOutOther())
400           Записывает в NewStatus значение ECollectionItemStatus::IsCheckedOutByAnotherUser
402         Иначе
402           Если (StatusInfo.SCCState->IsConflicted())
404             Записывает в NewStatus значение ECollectionItemStatus::IsConflicted
406           Иначе
406             Если (!StatusInfo.SCCState->IsCurrent())
408               Записывает в NewStatus значение ECollectionItemStatus::IsOutOfDate
410             Иначе
410               Если (StatusInfo.SCCState->IsModified())
412                 Записывает в NewStatus значение ECollectionItemStatus::HasLocalChanges
415       Иначе
417         Записывает в NewStatus значение ECollectionItemStatus::IsMissingSCCProvider
422     Если (!NewStatus.IsSet())
424       Если (StatusInfo.bIsDirty)
426         Записывает в NewStatus значение ECollectionItemStatus::HasLocalChanges
428       Иначе
428         Если (StatusInfo.bIsEmpty)
430           Записывает в NewStatus значение ECollectionItemStatus::IsUpToDateAndEmpty
432         Иначе
434           Записывает в NewStatus значение ECollectionItemStatus::IsUpToDateAndPopulated
440 Записывает в CollectionItem->NumObjects значение NewObjectCount
441 Записывает в CollectionItem->CurrentStatus значение NewStatus.Get(ECollectionItemStatus::IsUpToDateAndEmpty)
```

<a id="sym-1017219"></a>

## SCollectionView::UpdateCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 444 · function

```
void SCollectionView::UpdateCollectionItems()
```

AST · строки 444–532

```
446 Операция — struct FGatherCollectionItems { static void GatherCollectionItems(const TSharedRef<ICollectionContainer>& InCollectionContainer, FAvailableCollectionsMap& OutAvailableCollections) { TArray<FCollectionNameType> RootCollections; InCollectionContainer->GetRootCollections(RootCollections); ProcessGatheredCollectionsAndRecurse(InCollectionContainer, RootCollections, nullptr, OutAvailableCollections); } private: static void GatherChildCollectionItems(const TSharedRef<ICollectionContainer>& InCollectionContainer, const TSharedPtr<FCollectionItem>& InParentCollectionItem, FAvailableCollectionsMap& OutAvailableCollections) { TArray<FCollectionNameType> ChildCollections; InCollectionContainer->GetChildCollections(InParentCollectionItem->CollectionName, InParentCollectionItem->CollectionType, ChildCollections); ProcessGatheredCollectionsAndRecurse(InCollectionContainer, ChildCollections, InParentCollectionItem, OutAvailableCollections); } static void ProcessGatheredCollectionsAndRecurse(const TSharedRef<ICollectionContainer>& InCollectionContainer, const TArray<FCollectionNameType>& InCollections, const TSharedPtr<FCollectionItem>& InParentCollectionItem, FAvailableCollectionsMap& OutAvailableCollections) { for (const FCollectionNameType& Collection : InCollections) { // Never display system collections if (Collection.Type == ECollectionShareType::CST_System) { continue; } TSharedRef<FCollectionItem> CollectionItem = MakeShareable(new FCollectionItem(InCollectionContainer, Collection.Name, Collection.Type)); OutAvailableCollections.Add(Collection, CollectionItem); InCollectionContainer->GetCollectionStorageMode(Collection.Name, Collection.Type, CollectionItem->StorageMode); CollectionItem->CollectionColor = CollectionViewUtils::ResolveColor(*InCollectionContainer, Collection.Name, Collection.Type); SCollectionView::UpdateCollectionItemStatus(CollectionItem); if (InParentCollectionItem.IsValid()) { // Fixup the parent and child pointers InParentCollectionItem->ChildCollections.Add(CollectionItem); CollectionItem->ParentCollection = InParentCollectionItem; } // Recurse GatherChildCollectionItems(InCollectionContainer, CollectionItem, OutAvailableCollections); } } }
498 Объявляет — TArray<FCollectionNameType> SelectedCollections;
499 Объявляет — TArray<FCollectionNameType> ExpandedCollections;
501 Объявляет — const auto SelectedCollectionItems = CollectionTreePtr->GetSelectedItems();
502 Вызывает SelectedCollections.Reserve(SelectedCollectionItems.Num())
503 Перебор — for (const TSharedPtr<FCollectionItem>& SelectedCollectionItem : SelectedCollectionItems)
505   Вызывает SelectedCollections.Add(FCollectionNameType(SelectedCollectionItem->CollectionName, SelectedCollectionItem->CollectionType))
509 Объявляет — TSet<TSharedPtr<FCollectionItem>> ExpandedCollectionItems;
510 Вызывает CollectionTreePtr->GetExpandedItems(ExpandedCollectionItems)
511 Вызывает ExpandedCollections.Reserve(ExpandedCollectionItems.Num())
512 Перебор — for (const TSharedPtr<FCollectionItem>& ExpandedCollectionItem : ExpandedCollectionItems)
514   Вызывает ExpandedCollections.Add(FCollectionNameType(ExpandedCollectionItem->CollectionName, ExpandedCollectionItem->CollectionType))
518 Вызывает AvailableCollections.Reset()
520 Если (CollectionContainer)
522   Вызывает FGatherCollectionItems::GatherCollectionItems(CollectionContainer.ToSharedRef(), AvailableCollections)
525 Вызывает UpdateFilteredCollectionItems()
528 Вызывает SetSelectedCollections(SelectedCollections, false)
529 Вызывает SetExpandedCollections(ExpandedCollections)
531 Записывает в bQueueSCCRefresh значение true
```

<a id="sym-1017220"></a>

## SCollectionView::UpdateCollectionItems::FGatherCollectionItems::GatherCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 448 · function

```
void SCollectionView::UpdateCollectionItems::FGatherCollectionItems::GatherCollectionItems(const TSharedRef<ICollectionContainer> & InCollectionContainer,FAvailableCollectionsMap & OutAvailableCollections)
```

AST · строки 448–454

```
450 Объявляет — TArray<FCollectionNameType> RootCollections;
451 Вызывает InCollectionContainer->GetRootCollections(RootCollections)
453 Вызывает ProcessGatheredCollectionsAndRecurse(InCollectionContainer, RootCollections, nullptr, OutAvailableCollections)
```

<a id="sym-1017221"></a>

## SCollectionView::UpdateCollectionItems::FGatherCollectionItems::GatherChildCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 457 · function

```
void SCollectionView::UpdateCollectionItems::FGatherCollectionItems::GatherChildCollectionItems(const TSharedRef<ICollectionContainer> & InCollectionContainer,const TSharedPtr<FCollectionItem> & InParentCollectionItem,FAvailableCollectionsMap & OutAvailableCollections)
```

AST · строки 457–463

```
459 Объявляет — TArray<FCollectionNameType> ChildCollections;
460 Вызывает InCollectionContainer->GetChildCollections(InParentCollectionItem->CollectionName, InParentCollectionItem->CollectionType, ChildCollections)
462 Вызывает ProcessGatheredCollectionsAndRecurse(InCollectionContainer, ChildCollections, InParentCollectionItem, OutAvailableCollections)
```

<a id="sym-1017222"></a>

## SCollectionView::UpdateCollectionItems::FGatherCollectionItems::ProcessGatheredCollectionsAndRecurse

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 465 · function

```
void SCollectionView::UpdateCollectionItems::FGatherCollectionItems::ProcessGatheredCollectionsAndRecurse(const TSharedRef<ICollectionContainer> & InCollectionContainer,const TArray<FCollectionNameType> & InCollections,const TSharedPtr<FCollectionItem> & InParentCollectionItem,FAvailableCollectionsMap & OutAvailableCollections)
```

AST · строки 465–493

```
467 Перебор — for (const FCollectionNameType& Collection : InCollections)
470   Если (Collection.Type == ECollectionShareType::CST_System)
472     Переходит к следующей итерации — continue;
475   Объявляет — TSharedRef<FCollectionItem> CollectionItem = MakeShareable(new FCollectionItem(InCollectionContainer, Collection.Name, Collection.Type));
476   Вызывает OutAvailableCollections.Add(Collection, CollectionItem)
478   Вызывает InCollectionContainer->GetCollectionStorageMode(Collection.Name, Collection.Type, CollectionItem->StorageMode)
479   Записывает в CollectionItem->CollectionColor значение CollectionViewUtils::ResolveColor(*InCollectionContainer, Collection.Name, Collection.Type)
481   Вызывает SCollectionView::UpdateCollectionItemStatus(CollectionItem)
483   Если (InParentCollectionItem.IsValid())
486     Вызывает InParentCollectionItem->ChildCollections.Add(CollectionItem)
487     Записывает в CollectionItem->ParentCollection значение InParentCollectionItem
491   Вызывает GatherChildCollectionItems(InCollectionContainer, CollectionItem, OutAvailableCollections)
```

<a id="sym-1017223"></a>

## SCollectionView::UpdateFilteredCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 534 · function

```
void SCollectionView::UpdateFilteredCollectionItems()
```

AST · строки 534–604

```
536 Вызывает VisibleCollections.Reset()
537 Вызывает VisibleRootCollectionItems.Reset()
539 Объявляет — const UContentBrowserCollectionProjectSettings* CollectionProjectSettings = GetDefault<UContentBrowserCollectionProjectSettings>();
540 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
542 Объявляет — auto AddVisibleCollection = [&](const FCollectionNameType& NameTypePair, const TSharedPtr<FCollectionItem>& InCollectionItem) { if (!ContentBrowserSettings->bDisplayExcludedCollections) { const int32 FoundIndex = CollectionProjectSettings->ExcludedCollectionsFromView.Find(NameTypePair.Name); if (FoundIndex != INDEX_NONE) { return; } } VisibleCollections.Add(FCollectionNameType(InCollectionItem->CollectionName, InCollectionItem->CollectionType)); if (!InCollectionItem->ParentCollection.IsValid()) { VisibleRootCollectionItems.AddUnique(InCollectionItem); } };
560 Объявляет — auto AddVisibleCollectionRecursive = [&](const FCollectionNameType& NameTypePair, const TSharedPtr<FCollectionItem>& InCollectionItem) { TSharedPtr<FCollectionItem> CollectionItemToAdd = InCollectionItem; do { AddVisibleCollection(NameTypePair, CollectionItemToAdd); CollectionItemToAdd = CollectionItemToAdd->ParentCollection.Pin(); } while(CollectionItemToAdd.IsValid()); };
572 Если (CollectionItemTextFilter->GetRawFilterText().IsEmpty())
575   Перебор — for (const auto& AvailableCollectionInfo : AvailableCollections)
577     Вызывает AddVisibleCollection(AvailableCollectionInfo.Key, AvailableCollectionInfo.Value)
580 Иначе
582   Объявляет — TArray<TSharedRef<FCollectionItem>> CollectionsToExpandTo;
585   Перебор — for (const auto& AvailableCollectionInfo : AvailableCollections)
587     Объявляет — const TSharedPtr<FCollectionItem>& CollectionItem = AvailableCollectionInfo.Value;
588     Если (CollectionItemTextFilter->PassesFilter(*CollectionItem))
590       Вызывает AddVisibleCollectionRecursive(AvailableCollectionInfo.Key, CollectionItem)
591       Вызывает CollectionsToExpandTo.Add(CollectionItem.ToSharedRef())
596   Перебор — for (const TSharedRef<FCollectionItem>& CollectionItem : CollectionsToExpandTo)
598     Вызывает ExpandParentItems(CollectionItem)
602 Вызывает VisibleRootCollectionItems.Sort(FCollectionItem::FCompareFCollectionItemByName())
603 Вызывает CollectionTreePtr->RequestTreeRefresh()
```

<a id="sym-1017224"></a>

## SCollectionView::UpdateFilteredCollectionItems::__anon9705151e0202

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 543 · function

```
SCollectionView::UpdateFilteredCollectionItems::__anon9705151e0202(const FCollectionNameType& NameTypePair, const TSharedPtr<FCollectionItem>& InCollectionItem)
```

Лямбда AST · строки 543–558

```
542 Захват лямбды — [&]
544 Если (!ContentBrowserSettings->bDisplayExcludedCollections)
546   Объявляет — const int32 FoundIndex = CollectionProjectSettings->ExcludedCollectionsFromView.Find(NameTypePair.Name);
547   Если (FoundIndex != INDEX_NONE)
549     Завершает вызов без значения
553 Вызывает VisibleCollections.Add(FCollectionNameType(InCollectionItem->CollectionName, InCollectionItem->CollectionType))
554 Если (!InCollectionItem->ParentCollection.IsValid())
556   Вызывает VisibleRootCollectionItems.AddUnique(InCollectionItem)
```

<a id="sym-1017225"></a>

## SCollectionView::UpdateFilteredCollectionItems::__anon9705151e0302

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 561 · function

```
SCollectionView::UpdateFilteredCollectionItems::__anon9705151e0302(const FCollectionNameType& NameTypePair, const TSharedPtr<FCollectionItem>& InCollectionItem)
```

Лямбда AST · строки 561–569

```
560 Захват лямбды — [&]
562 Объявляет — TSharedPtr<FCollectionItem> CollectionItemToAdd = InCollectionItem;
563 Тело цикла — do
565   Вызывает AddVisibleCollection(NameTypePair, CollectionItemToAdd)
566   Записывает в CollectionItemToAdd значение CollectionItemToAdd->ParentCollection.Pin()
563 Условие продолжения — (CollectionItemToAdd.IsValid())
```

<a id="sym-1017226"></a>

## SCollectionView::SetCollectionsSearchFilterText

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 606 · function

```
void SCollectionView::SetCollectionsSearchFilterText(const FText & InSearchText,TArray<FText> & OutErrors)
```

AST · строки 606–615

```
608 Вызывает CollectionItemTextFilter->SetRawFilterText( InSearchText )
610 Объявляет — const FText ErrorText = CollectionItemTextFilter->GetFilterErrorText();
611 Если (!ErrorText.IsEmpty())
613   Вызывает OutErrors.Add(ErrorText)
```

<a id="sym-1017227"></a>

## SCollectionView::GetCollectionsSearchFilterText

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 617 · function

```
FText SCollectionView::GetCollectionsSearchFilterText() const
```

Возвращает результат CollectionItemTextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает CollectionItemTextFilter->GetRawFilterText()
```

<a id="sym-1017228"></a>

## SCollectionView::SetSelectedCollections

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 622 · function

```
void SCollectionView::SetSelectedCollections(const TArray<FCollectionNameType> & CollectionsToSelect,const bool bEnsureVisible)
```

AST · строки 622–661

```
625 Объявляет — FScopedPreventSelectionChangedDelegate DelegatePrevention( SharedThis(this) );
628 Вызывает CollectionTreePtr->ClearSelection()
630 Если (CollectionsToSelect.IsEmpty())
632   Завершает вызов без значения
635 Если (bQueueCollectionItemsUpdate)
637   Записывает в bQueueCollectionItemsUpdate значение false
638   Вызывает UpdateCollectionItems()
641 Перебор — for (const FCollectionNameType& CollectionToSelect : CollectionsToSelect)
643   Объявляет — TSharedPtr<FCollectionItem> CollectionItemToSelect = AvailableCollections.FindRef(CollectionToSelect);
644   Если (CollectionItemToSelect.IsValid())
646     Если (bEnsureVisible)
648       Вызывает ExpandParentItems(CollectionItemToSelect.ToSharedRef())
649       Вызывает CollectionTreePtr->RequestScrollIntoView(CollectionItemToSelect)
652     Вызывает CollectionTreePtr->SetItemSelection(CollectionItemToSelect, true)
655     Если (bEnsureVisible && ExternalSearchPtr.IsValid() && !CollectionItemTextFilter->PassesFilter(*CollectionItemToSelect))
657       Вызывает ExternalSearchPtr->ClearSearch()
```

<a id="sym-1017229"></a>

## SCollectionView::SetExpandedCollections

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 663 · function

```
void SCollectionView::SetExpandedCollections(const TArray<FCollectionNameType> & CollectionsToExpand)
```

AST · строки 663–676

```
666 Вызывает CollectionTreePtr->ClearExpandedItems()
668 Перебор — for (const FCollectionNameType& CollectionToExpand : CollectionsToExpand)
670   Объявляет — TSharedPtr<FCollectionItem> CollectionItemToExpand = AvailableCollections.FindRef(CollectionToExpand);
671   Если (CollectionItemToExpand.IsValid())
673     Вызывает CollectionTreePtr->SetItemExpansion(CollectionItemToExpand, true)
```

<a id="sym-1017230"></a>

## SCollectionView::ClearSelection

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 678 · function

```
void SCollectionView::ClearSelection()
```

AST · строки 678–685

```
681 Объявляет — FScopedPreventSelectionChangedDelegate DelegatePrevention( SharedThis(this) );
684 Вызывает CollectionTreePtr->ClearSelection()
```

<a id="sym-1017231"></a>

## SCollectionView::GetCollectionContainer

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 687 · function

```
const TSharedPtr<ICollectionContainer> & SCollectionView::GetCollectionContainer() const
```

Границы Ctags · строки 687–690

```
689 Возвращает CollectionContainer
```

<a id="sym-1017232"></a>

## SCollectionView::GetSelectedCollections

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 692 · function

```
TArray<FCollectionNameType> SCollectionView::GetSelectedCollections() const
```

AST · строки 692–704

```
694 Объявляет — TArray<FCollectionNameType> RetArray;
696 Объявляет — TArray<TSharedPtr<FCollectionItem>> Items = CollectionTreePtr->GetSelectedItems();
697 Цикл — for ( int32 ItemIdx = 0; ItemIdx < Items.Num(); ++ItemIdx )
699   Объявляет — const TSharedPtr<FCollectionItem>& Item = Items[ItemIdx];
700   Вызывает RetArray.Add(FCollectionNameType(Item->CollectionName, Item->CollectionType))
703 Возвращает RetArray
```

<a id="sym-1017233"></a>

## SCollectionView::SetSelectedAssetPaths

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 706 · function

```
void SCollectionView::SetSelectedAssetPaths(const TArray<FSoftObjectPath> & SelectedAssets)
```

AST · строки 706–712

```
708 Если ( QuickAssetManagement.IsValid() )
710   Вызывает QuickAssetManagement->SetCurrentAssetPaths(SelectedAssets)
```

<a id="sym-1017234"></a>

## SCollectionView::ApplyHistoryData

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 714 · function

```
void SCollectionView::ApplyHistoryData(const FHistoryData & History)
```

AST · строки 714–733

```
717 Объявляет — FScopedPreventSelectionChangedDelegate DelegatePrevention( SharedThis(this) );
719 Вызывает CollectionTreePtr->ClearSelection()
720 Перебор — for (const FCollectionRef& HistoryCollection : History.ContentSources.GetCollections())
722   Если (CollectionContainer == HistoryCollection.Container)
724     Объявляет — TSharedPtr<FCollectionItem> CollectionHistoryItem = AvailableCollections.FindRef(FCollectionNameType(HistoryCollection.Name, HistoryCollection.Type));
725     Если (CollectionHistoryItem.IsValid())
727       Вызывает ExpandParentItems(CollectionHistoryItem.ToSharedRef())
728       Вызывает CollectionTreePtr->RequestScrollIntoView(CollectionHistoryItem)
729       Вызывает CollectionTreePtr->SetItemSelection(CollectionHistoryItem, true)
```

<a id="sym-1017235"></a>

## SCollectionView::SaveSettings

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 735 · function

```
void SCollectionView::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 735–762

```
737 Объявляет — auto SaveCollectionsArrayToIni = [&](const FString& InSubKey, const TArray<TSharedPtr<FCollectionItem>>& InCollectionItems) { FString CollectionsString; for (const TSharedPtr<FCollectionItem>& CollectionItem : InCollectionItems) { if (CollectionsString.Len() > 0) { CollectionsString += TEXT(","); } CollectionsString += CollectionItem->CollectionName.ToString(); CollectionsString += TEXT("?"); CollectionsString += FString::FromInt(CollectionItem->CollectionType); } GConfig->SetString(*IniSection, *(SettingsString + InSubKey), *CollectionsString, IniFilename); };
756 Вызывает SaveCollectionsArrayToIni(TEXT(".SelectedCollections"), CollectionTreePtr->GetSelectedItems())
758 Объявляет — TSet<TSharedPtr<FCollectionItem>> ExpandedCollectionItems;
759 Вызывает CollectionTreePtr->GetExpandedItems(ExpandedCollectionItems)
760 Вызывает SaveCollectionsArrayToIni(TEXT(".ExpandedCollections"), ExpandedCollectionItems.Array())
```

<a id="sym-1017236"></a>

## SCollectionView::SaveSettings::__anon9705151e0402

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 738 · function

```
SCollectionView::SaveSettings::__anon9705151e0402(const FString& InSubKey, const TArray<TSharedPtr<FCollectionItem>>& InCollectionItems)
```

Лямбда AST · строки 738–754

```
737 Захват лямбды — [&]
739 Объявляет — FString CollectionsString;
741 Перебор — for (const TSharedPtr<FCollectionItem>& CollectionItem : InCollectionItems)
743   Если (CollectionsString.Len() > 0)
745     Обновляет CollectionsString операцией += с TEXT(",")
748   Обновляет CollectionsString операцией += с CollectionItem->CollectionName.ToString()
749   Обновляет CollectionsString операцией += с TEXT("?")
750   Обновляет CollectionsString операцией += с FString::FromInt(CollectionItem->CollectionType)
753 Вызывает GConfig->SetString(*IniSection, *(SettingsString + InSubKey), *CollectionsString, IniFilename)
```

<a id="sym-1017237"></a>

## SCollectionView::LoadSettings

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 764 · function

```
void SCollectionView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 764–813

```
766 Объявляет — auto LoadCollectionsArrayFromIni = [&](const FString& InSubKey) -> TArray<FCollectionNameType> { TArray<FCollectionNameType> RetCollectionsArray; FString CollectionsArrayString; if (GConfig->GetString(*IniSection, *(SettingsString + InSubKey), CollectionsArrayString, IniFilename)) { TArray<FString> CollectionStrings; CollectionsArrayString.ParseIntoArray(CollectionStrings, TEXT(","), /*bCullEmpty*/true); for (const FString& CollectionString : CollectionStrings) { FString CollectionName; FString CollectionTypeString; if (CollectionString.Split(TEXT("?"), &CollectionName, &CollectionTypeString)) { const int32 CollectionType = FCString::Atoi(*CollectionTypeString); if (CollectionType >= 0 && CollectionType < ECollectionShareType::CST_All) { RetCollectionsArray.Add(FCollectionNameType(FName(*CollectionName), ECollectionShareType::Type(CollectionType))); } } } } return RetCollectionsArray; };
795 Объявляет — TArray<FCollectionNameType> NewSelectedCollections = LoadCollectionsArrayFromIni(TEXT(".SelectedCollections"));
796 Если (NewSelectedCollections.Num() > 0)
798   Вызывает SetSelectedCollections(NewSelectedCollections)
800   Объявляет — const TArray<TSharedPtr<FCollectionItem>> SelectedCollectionItems = CollectionTreePtr->GetSelectedItems();
801   Если (SelectedCollectionItems.Num() > 0)
803     Вызывает CollectionSelectionChanged(SelectedCollectionItems[0], ESelectInfo::Direct)
808 Объявляет — TArray<FCollectionNameType> NewExpandedCollections = LoadCollectionsArrayFromIni(TEXT(".ExpandedCollections"));
809 Если (NewExpandedCollections.Num() > 0)
811   Вызывает SetExpandedCollections(NewExpandedCollections)
```

<a id="sym-1017238"></a>

## SCollectionView::LoadSettings::__anon9705151e0502

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 767 · function

```
TArray<FCollectionNameType> SCollectionView::LoadSettings::__anon9705151e0502(const FString& InSubKey)
```

Лямбда AST · строки 767–792

```
766 Захват лямбды — [&]
768 Объявляет — TArray<FCollectionNameType> RetCollectionsArray;
770 Объявляет — FString CollectionsArrayString;
771 Если (GConfig->GetString(*IniSection, *(SettingsString + InSubKey), CollectionsArrayString, IniFilename))
773   Объявляет — TArray<FString> CollectionStrings;
774   Вызывает CollectionsArrayString.ParseIntoArray(CollectionStrings, TEXT(","), /*bCullEmpty*/true)
776   Перебор — for (const FString& CollectionString : CollectionStrings)
778     Объявляет — FString CollectionName;
779     Объявляет — FString CollectionTypeString;
780     Если (CollectionString.Split(TEXT("?"), &CollectionName, &CollectionTypeString))
782       Объявляет — const int32 CollectionType = FCString::Atoi(*CollectionTypeString);
783       Если (CollectionType >= 0 && CollectionType < ECollectionShareType::CST_All)
785         Вызывает RetCollectionsArray.Add(FCollectionNameType(FName(*CollectionName), ECollectionShareType::Type(CollectionType)))
791 Возвращает RetCollectionsArray
```

<a id="sym-1017239"></a>

## SCollectionView::Tick

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 815 · function

```
void SCollectionView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 815–859

```
817 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
819 Если (bQueueCollectionItemsUpdate)
821   Записывает в bQueueCollectionItemsUpdate значение false
822   Вызывает UpdateCollectionItems()
825 Если (bQueueSCCRefresh && CollectionContainer && ISourceControlModule::Get().IsEnabled())
827   Записывает в bQueueSCCRefresh значение false
829   Объявляет — TArray<FString> CollectionFilesToRefresh;
830   Перебор — for (const auto& AvailableCollectionInfo : AvailableCollections)
832     Объявляет — FCollectionStatusInfo StatusInfo;
833     Если (CollectionContainer->GetCollectionStatusInfo(AvailableCollectionInfo.Value->CollectionName, AvailableCollectionInfo.Value->CollectionType, StatusInfo))
835       Если (StatusInfo.bUseSCC && StatusInfo.SCCState.IsValid() && StatusInfo.SCCState->IsSourceControlled())
837         Вызывает CollectionFilesToRefresh.Add(StatusInfo.SCCState->GetFilename())
842   Если (CollectionFilesToRefresh.Num() > 0)
844     Вызывает ISourceControlModule::Get().QueueStatusUpdate(CollectionFilesToRefresh)
848 Если (bQueueItemStatusUpdate)
850   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("CollectionView Update Collection Items Status")
852   Записывает в bQueueItemStatusUpdate значение false
854   Перебор — for (const TPair<FCollectionNameType, TSharedPtr<FCollectionItem>>& AvailableCollectionInfo : AvailableCollections)
856     Вызывает UpdateCollectionItemStatus(AvailableCollectionInfo.Value.ToSharedRef())
```

<a id="sym-1017240"></a>

## SCollectionView::OnKeyDown

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 861 · function

```
FReply SCollectionView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 861–868

```
863 Если ( Commands->ProcessCommandBindings( InKeyEvent ) )
865   Возвращает FReply::Handled()
867 Возвращает FReply::Unhandled()
```

<a id="sym-1017241"></a>

## SCollectionView::OnDragEnter

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 870 · function

```
void SCollectionView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление ValidateDragDropOnCollectionTree с аргументами MyGeometry, DragDropEvent, bDraggedOver. Сам вызов записан как отдельная инструкция.

AST · строки 870–873

```
872 Вызывает ValidateDragDropOnCollectionTree(MyGeometry, DragDropEvent, bDraggedOver)
```

<a id="sym-1017242"></a>

## SCollectionView::OnDragLeave

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 875 · function

```
void SCollectionView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDraggedOver из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 875–878

```
877 Записывает в bDraggedOver значение false
```

<a id="sym-1017243"></a>

## SCollectionView::OnDragOver

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 880 · function

```
FReply SCollectionView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 880–884

```
882 Вызывает ValidateDragDropOnCollectionTree(MyGeometry, DragDropEvent, bDraggedOver)
883 Возвращает (bDraggedOver) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1017244"></a>

## SCollectionView::OnDrop

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 886 · function

```
FReply SCollectionView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 886–902

```
888 Если (ValidateDragDropOnCollectionTree(MyGeometry, DragDropEvent, bDraggedOver))
890   Записывает в bDraggedOver значение false
891   Возвращает HandleDragDropOnCollectionTree(MyGeometry, DragDropEvent)
894 Если (bDraggedOver)
897   Записывает в bDraggedOver значение false
898   Возвращает FReply::Handled()
901 Возвращает FReply::Unhandled()
```

<a id="sym-1017245"></a>

## SCollectionView::MakeSaveDynamicCollectionMenu

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 904 · function

```
void SCollectionView::MakeSaveDynamicCollectionMenu(FMenuBuilder & InMenuBuilder,FText InQueryString)
```

AST · строки 904–908

```
906 Вызывает CollectionContextMenu->UpdateProjectSourceControl()
907 Вызывает CollectionContextMenu->MakeSaveDynamicCollectionSubMenu(InMenuBuilder, InQueryString)
```

<a id="sym-1017246"></a>

## SCollectionView::OnAddCollectionClicked

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 910 · function

```
FReply SCollectionView::OnAddCollectionClicked()
```

AST · строки 910–914

```
912 Вызывает MakeAddCollectionMenu(AsShared())
913 Возвращает FReply::Handled()
```

<a id="sym-1017247"></a>

## SCollectionView::ShouldAllowSelectionChangedDelegate

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 916 · function

```
bool SCollectionView::ShouldAllowSelectionChangedDelegate() const
```

Результат определяет оператор == для левого операнда PreventSelectionChangedDelegateCount и правого операнда 0.

AST · строки 916–919

```
918 Возвращает PreventSelectionChangedDelegateCount == 0
```

<a id="sym-1017248"></a>

## SCollectionView::MakeAddCollectionMenu

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 921 · function

```
void SCollectionView::MakeAddCollectionMenu(TSharedRef<SWidget> MenuParent)
```

AST · строки 921–950

```
924 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
925 Объявляет — TArray<FContentBrowserMenuExtender> MenuExtenderDelegates = ContentBrowserModule.GetAllCollectionViewContextMenuExtenders();
927 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
928 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
930   Если (MenuExtenderDelegates[i].IsBound())
932     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute())
935 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
937 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, NULL, MenuExtender, true);
939 Вызывает CollectionContextMenu->UpdateProjectSourceControl()
941 Вызывает CollectionContextMenu->MakeNewCollectionSubMenu(MenuBuilder, ECollectionStorageMode::Static, SCollectionView::FCreateCollectionPayload())
943 Вызывает FSlateApplication::Get().PushMenu( MenuParent, FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TopMenu ) )
```

<a id="sym-1017249"></a>

## SCollectionView::GetScrollDistance

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 952 · function

```
FVector2D SCollectionView::GetScrollDistance()
```

AST · строки 952–960

```
954 Если (!CollectionTreePtr.IsValid())
956   Возвращает FVector2D::ZeroVector
959 Возвращает CollectionTreePtr->GetScrollDistance()
```

<a id="sym-1017250"></a>

## SCollectionView::GetScrollDistanceRemaining

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 962 · function

```
FVector2D SCollectionView::GetScrollDistanceRemaining()
```

AST · строки 962–970

```
964 Если (!CollectionTreePtr.IsValid())
966   Возвращает FVector2D::ZeroVector
969 Возвращает CollectionTreePtr->GetScrollDistanceRemaining()
```

<a id="sym-1017251"></a>

## SCollectionView::GetScrollWidget

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 972 · function

```
TSharedRef<SWidget> SCollectionView::GetScrollWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–975

```
974 Возвращает SharedThis(this)
```

<a id="sym-1017252"></a>

## SCollectionView::CreateCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 977 · function

```
void SCollectionView::CreateCollectionItem(ECollectionShareType::Type CollectionType,ECollectionStorageMode::Type StorageMode,const FCreateCollectionPayload & InCreationPayload)
```

AST · строки 977–1016

```
979 Если ( ensure(CollectionContainer && CollectionType != ECollectionShareType::CST_All) )
981   Объявляет — const FName BaseCollectionName = *LOCTEXT("NewCollectionName", "NewCollection").ToString();
982   Объявляет — FName CollectionName;
983   Вызывает CollectionContainer->CreateUniqueCollectionName(BaseCollectionName, ECollectionShareType::CST_All, CollectionName)
984   Объявляет — TSharedPtr<FCollectionItem> NewItem = MakeShareable(new FCollectionItem(CollectionContainer.ToSharedRef(), CollectionName, CollectionType));
985   Записывает в NewItem->StorageMode значение StorageMode
988   Если (ExternalSearchPtr)
990     Вызывает ExternalSearchPtr->ClearSearch()
993   Если ( InCreationPayload.ParentCollection.IsSet() )
995     Объявляет — TSharedPtr<FCollectionItem> ParentCollectionItem = AvailableCollections.FindRef(InCreationPayload.ParentCollection.GetValue());
996     Если ( ParentCollectionItem.IsValid() )
998       Вызывает ParentCollectionItem->ChildCollections.Add(NewItem)
999       Записывает в NewItem->ParentCollection значение ParentCollectionItem
1002       Вызывает CollectionTreePtr->SetItemExpansion(ParentCollectionItem, true)
1007   Записывает в NewItem->bRenaming значение true
1008   Записывает в NewItem->bNewCollection значение true
1009   Записывает в NewItem->OnCollectionCreatedEvent значение InCreationPayload.OnCollectionCreatedEvent
1011   Вызывает AvailableCollections.Add( FCollectionNameType(NewItem->CollectionName, NewItem->CollectionType), NewItem )
1012   Вызывает UpdateFilteredCollectionItems()
1013   Вызывает CollectionTreePtr->RequestScrollIntoView(NewItem)
1014   Вызывает CollectionTreePtr->SetSelection( NewItem )
```

<a id="sym-1017253"></a>

## SCollectionView::RenameCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1018 · function

```
void SCollectionView::RenameCollectionItem(const TSharedPtr<FCollectionItem> & ItemToRename)
```

AST · строки 1018–1025

```
1020 Если ( ensure(ItemToRename.IsValid()) )
1022   Записывает в ItemToRename->bRenaming значение true
1023   Вызывает CollectionTreePtr->RequestScrollIntoView(ItemToRename)
```

<a id="sym-1017254"></a>

## SCollectionView::DeleteCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1027 · function

```
void SCollectionView::DeleteCollectionItems(const TArray<TSharedPtr<FCollectionItem>> & ItemsToDelete)
```

AST · строки 1027–1162

```
1029 Если (ItemsToDelete.Num() == 0)
1031   Завершает вызов без значения
1036 Объявляет — const TArray<TSharedPtr<FCollectionItem>> PreviouslySelectedItems = CollectionTreePtr->GetSelectedItems();
1039 Объявляет — TSharedPtr<FCollectionItem> FirstSelectedItemDeleted;
1040 Перебор — for (const auto& ItemToDelete : ItemsToDelete)
1042   Если (PreviouslySelectedItems.Contains(ItemToDelete))
1044     Записывает в FirstSelectedItemDeleted значение ItemToDelete
1045     Выходит из ближайшего цикла или switch — break;
1051 Объявляет — TArray<FCollectionNameType> PotentialNewSelections;
1052 Если (FirstSelectedItemDeleted.IsValid())
1054   Объявляет — TSharedPtr<FCollectionItem> RootSelectedItemDeleted = FirstSelectedItemDeleted;
1055   Объявляет — TSharedPtr<FCollectionItem> ParentCollectionItem = FirstSelectedItemDeleted->ParentCollection.Pin();
1057   Если (ParentCollectionItem.IsValid())
1060     Перебор — for (const auto& ChildItemWeakPtr : ParentCollectionItem->ChildCollections)
1062       Объявляет — TSharedPtr<FCollectionItem> ChildItem = ChildItemWeakPtr.Pin();
1063       Если (ChildItem.IsValid())
1065         Если (ChildItem == FirstSelectedItemDeleted)
1067           Выходит из ближайшего цикла или switch — break;
1071         Вызывает PotentialNewSelections.Insert(FCollectionNameType(ChildItem->CollectionName, ChildItem->CollectionType), 0)
1076     Тело цикла — do
1078       Вызывает PotentialNewSelections.Add(FCollectionNameType(ParentCollectionItem->CollectionName, ParentCollectionItem->CollectionType))
1079       Записывает в RootSelectedItemDeleted значение ParentCollectionItem
1080       Записывает в ParentCollectionItem значение ParentCollectionItem->ParentCollection.Pin()
1076     Условие продолжения — (ParentCollectionItem.IsValid())
1085   Если (RootSelectedItemDeleted.IsValid())
1088     Объявляет — const int32 InsertionPoint = PotentialNewSelections.Num();
1089     Перебор — for (const auto& RootItem : VisibleRootCollectionItems)
1091       Если (RootItem == RootSelectedItemDeleted)
1093         Выходит из ближайшего цикла или switch — break;
1097       Вызывает PotentialNewSelections.Insert(FCollectionNameType(RootItem->CollectionName, RootItem->CollectionType), InsertionPoint)
1103 Объявляет — int32 NumSelectedItemsDeleted = 0;
1104 Перебор — for (const TSharedPtr<FCollectionItem>& ItemToDelete : ItemsToDelete)
1106   Если (!ensure(ItemToDelete->CollectionContainer))
1108     Переходит к следующей итерации — continue;
1111   Объявляет — FText Error;
1112   Если (ItemToDelete->CollectionContainer->DestroyCollection(ItemToDelete->CollectionName, ItemToDelete->CollectionType, &Error))
1114     Если (PreviouslySelectedItems.Contains(ItemToDelete))
1116       Операция — ++NumSelectedItemsDeleted
1119   Иначе
1122     Объявляет — const FVector2f& CursorPos = FSlateApplication::Get().GetCursorPos();
1123     Объявляет — FSlateRect MessageAnchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
1124     Вызывает ContentBrowserUtils::DisplayMessage( FText::Format( LOCTEXT("CollectionDestroyFailed", "Failed to destroy collection. {0}"), Error), MessageAnchor, CollectionTreePtr.ToSharedRef(), ContentBrowserUtils::EDisplayMessageType::Error )
1136 Если (NumSelectedItemsDeleted > 0 || PreviouslySelectedItems.Num() == 0)
1139   Если (NumSelectedItemsDeleted >= PreviouslySelectedItems.Num() && VisibleCollections.Num() > 1)
1142     Вызывает PotentialNewSelections.Add(*VisibleCollections.CreateConstIterator())
1145     Объявляет — TArray<FCollectionNameType> NewItemSelection;
1146     Перебор — for (const FCollectionNameType& PotentialNewSelection : PotentialNewSelections)
1148       Если (VisibleCollections.Contains(PotentialNewSelection))
1150         Вызывает NewItemSelection.Add(PotentialNewSelection)
1151         Выходит из ближайшего цикла или switch — break;
1155     Вызывает SetSelectedCollections(NewItemSelection, true)
1159   Объявляет — const TArray<TSharedPtr<FCollectionItem>> UpdatedSelectedItems = CollectionTreePtr->GetSelectedItems();
1160   Вызывает CollectionSelectionChanged((UpdatedSelectedItems.Num() > 0) ? UpdatedSelectedItems[0] : nullptr, ESelectInfo::Direct)
```

<a id="sym-1017255"></a>

## SCollectionView::GetCollectionTreeVisibility

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1164 · function

```
EVisibility SCollectionView::GetCollectionTreeVisibility() const
```

AST · строки 1164–1167

```
1166 Возвращает AvailableCollections.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017256"></a>

## SCollectionView::GetHeaderVisibility

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1169 · function

```
EVisibility SCollectionView::GetHeaderVisibility() const
```

AST · строки 1169–1172

```
1171 Возвращает IsDocked.Get() ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible
```

<a id="sym-1017257"></a>

## SCollectionView::GetAddCollectionButtonVisibility

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1174 · function

```
EVisibility SCollectionView::GetAddCollectionButtonVisibility() const
```

AST · строки 1174–1177

```
1176 Возвращает bAllowCollectionButtons && CollectionContainer.IsValid() && !CollectionContainer->IsReadOnly(ECollectionShareType::CST_All) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017258"></a>

## SCollectionView::GetCollectionViewDropTargetBorder

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1179 · function

```
const FSlateBrush * SCollectionView::GetCollectionViewDropTargetBorder() const
```

AST · строки 1179–1182

```
1181 Возвращает bDraggedOver ? UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetBrush("ContentBrowser.CollectionTreeDragDropBorder") : FAppStyle::GetBrush("NoBorder")
```

<a id="sym-1017259"></a>

## SCollectionView::GenerateCollectionRow

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1184 · function

```
TSharedRef<ITableRow> SCollectionView::GenerateCollectionRow(TSharedPtr<FCollectionItem> CollectionItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1184–1233

```
1186 Вызывает check(CollectionItem.IsValid())
1189 Объявляет — TAttribute<bool> IsCollectionCheckBoxEnabledAttribute;
1190 Объявляет — TAttribute<ECheckBoxState> IsCollectionCheckedAttribute;
1191 Объявляет — FOnCheckStateChanged OnCollectionCheckStateChangedDelegate;
1192 Если ( QuickAssetManagement.IsValid() )
1195   Если (CollectionItem->StorageMode == ECollectionStorageMode::Static)
1197     Вызывает IsCollectionCheckBoxEnabledAttribute.Bind(TAttribute<bool>::FGetter::CreateSP(this, &SCollectionView::IsCollectionCheckBoxEnabled, CollectionItem))
1198     Вызывает IsCollectionCheckedAttribute.Bind(TAttribute<ECheckBoxState>::FGetter::CreateSP(this, &SCollectionView::IsCollectionChecked, CollectionItem))
1199     Вызывает OnCollectionCheckStateChangedDelegate.BindSP(this, &SCollectionView::OnCollectionCheckStateChanged, CollectionItem)
1201   Иначе
1203     Вызывает IsCollectionCheckBoxEnabledAttribute.Bind(TAttribute<bool>::FGetter::CreateLambda([]{ return false; }))
1204     Вызывает IsCollectionCheckedAttribute.Bind(TAttribute<ECheckBoxState>::FGetter::CreateLambda([]{ return ECheckBoxState::Unchecked; }))
1208 Объявляет — TSharedPtr< SAssetTagItemTableRow< TSharedPtr<FCollectionItem> > > TableRow = SNew( SAssetTagItemTableRow< TSharedPtr<FCollectionItem> >, OwnerTable ) .OnDragDetected(this, &SCollectionView::OnCollectionDragDetected);
1211 Объявляет — TSharedPtr<SCollectionTreeItem> CollectionTreeItem;
1213 Вызывает TableRow->SetContent ( SAssignNew(CollectionTreeItem, SCollectionTreeItem) .ParentWidget(SharedThis(this)) .CollectionItem(CollectionItem) .OnNameChangeCommit(this, &SCollectionView::CollectionNameChangeCommit) .OnVerifyRenameCommit(this, &SCollectionView::CollectionVerifyRenameCommit) .OnValidateDragDrop(this, &SCollectionView::ValidateDragDropOnCollectionItem) .OnHandleDragDrop(this, &SCollectionView::HandleDragDropOnCollectionItem) .IsSelected(TableRow.Get(), &STableRow< TSharedPtr<FCollectionItem> >::IsSelectedExclusively) .IsReadOnly(this, &SCollectionView::IsCollectionNameReadOnly) .HighlightText(this, &SCollectionView::GetCollectionsSearchFilterText) .IsCheckBoxEnabled(IsCollectionCheckBoxEnabledAttribute) .IsCollectionChecked(IsCollectionCheckedAttribute) .OnCollectionCheckStateChanged(OnCollectionCheckStateChangedDelegate) )
1230 Вызывает TableRow->SetIsDropTarget(MakeAttributeSP(CollectionTreeItem.Get(), &SCollectionTreeItem::IsDraggedOver))
1232 Возвращает TableRow.ToSharedRef()
```

<a id="sym-1017260"></a>

## SCollectionView::GenerateCollectionRow::__anon9705151e0602

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1203 · function

```
SCollectionView::GenerateCollectionRow::__anon9705151e0602
```

Лямбда AST · строки 1203–1203

```
1203 Захват лямбды — []
1203 Возвращает false
```

<a id="sym-1017261"></a>

## SCollectionView::GenerateCollectionRow::__anon9705151e0702

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1204 · function

```
SCollectionView::GenerateCollectionRow::__anon9705151e0702
```

Лямбда AST · строки 1204–1204

```
1204 Захват лямбды — []
1204 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1017262"></a>

## SCollectionView::GetCollectionItemChildren

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1235 · function

```
void SCollectionView::GetCollectionItemChildren(TSharedPtr<FCollectionItem> InParentItem,TArray<TSharedPtr<FCollectionItem>> & OutChildItems) const
```

AST · строки 1235–1246

```
1237 Перебор — for (const auto& ChildItemWeakPtr : InParentItem->ChildCollections)
1239   Объявляет — TSharedPtr<FCollectionItem> ChildItem = ChildItemWeakPtr.Pin();
1240   Если (ChildItem.IsValid() && VisibleCollections.Contains(FCollectionNameType(ChildItem->CollectionName, ChildItem->CollectionType)))
1242     Вызывает OutChildItems.Add(ChildItem)
1245 Вызывает OutChildItems.Sort(FCollectionItem::FCompareFCollectionItemByName())
```

<a id="sym-1017263"></a>

## SCollectionView::OnCollectionDragDetected

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1248 · function

```
FReply SCollectionView::OnCollectionDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 1248–1269

```
1250 Если (bAllowCollectionDrag && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1252   Объявляет — const TArray<FCollectionNameType> SelectedCollections = GetSelectedCollections();
1253   Если (SelectedCollections.Num() > 0)
1255     Объявляет — TArray<FCollectionRef> CollectionRefs;
1256     Вызывает CollectionRefs.Reserve(SelectedCollections.Num())
1257     Вызывает Algo::Transform( SelectedCollections, CollectionRefs, [this](const FCollectionNameType& Collection) { return FCollectionRef(CollectionContainer, Collection); })
1262     Объявляет — TSharedRef<FCollectionDragDropOp> DragDropOp = FCollectionDragDropOp::New(CollectionRefs);
1263     Записывает в CurrentCollectionDragDropOp значение DragDropOp
1264     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1268 Возвращает FReply::Unhandled()
```

<a id="sym-1017264"></a>

## SCollectionView::OnCollectionDragDetected::__anon9705151e0802

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1260 · function

```
SCollectionView::OnCollectionDragDetected::__anon9705151e0802(const FCollectionNameType& Collection)
```

Лямбда AST · строки 1260–1260

```
1260 Захват лямбды — [this]
1260 Возвращает FCollectionRef(CollectionContainer, Collection)
```

<a id="sym-1017265"></a>

## SCollectionView::ValidateDragDropOnCollectionTree

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1271 · function

```
bool SCollectionView::ValidateDragDropOnCollectionTree(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,bool & OutIsKnownDragOperation)
```

AST · строки 1271–1331

```
1273 Записывает в OutIsKnownDragOperation значение false
1275 Если (!CollectionContainer.IsValid())
1277   Возвращает false
1280 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1281 Если (!Operation.IsValid())
1283   Возвращает false
1286 Если (Operation->IsOfType<FCollectionDragDropOp>())
1288   Объявляет — TSharedPtr<FCollectionDragDropOp> DragDropOp = StaticCastSharedPtr<FCollectionDragDropOp>(Operation);
1290   Записывает в OutIsKnownDragOperation значение true
1292   Если (Algo::AllOf(DragDropOp->CollectionRefs, [this](const FCollectionRef& Collection) { return CollectionContainer == Collection.Container; }))
1297     Возвращает true
1299   Иначе
1301     Вызывает DragDropOp->SetToolTip( LOCTEXT("InvalidParentCollectionContainer", "A collection cannot be parented to a different collection container"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1305     Вызывает Operation->SetCursorOverride(EMouseCursor::SlashedCircle)
1308 Иначе
1308   Если (Operation->IsOfType<FAssetDragDropOp>())
1310     Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
1312     Если (!DragDropOp->HasAssets())
1314       Вызывает DragDropOp->SetCursorOverride(EMouseCursor::SlashedCircle)
1315       Вызывает DragDropOp->SetToolTip(LOCTEXT("CollectionView_DragDrop_NoAsset", "There is no asset being dragged"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1316       Возвращает false
1319     Объявляет — const int32 NumDraggedItems = DragDropOp->GetAssets().Num();
1320     Объявляет — const FText FirstItemText = FText::FromName(DragDropOp->GetAssets()[0].AssetName);
1321     Объявляет — const FText AddToCollectionText = (NumDraggedItems > 1) ? FText::Format(LOCTEXT("CollectionView_DragDrop_MultipleItems", "Add '{0}' and {1} {1}|plural(one=other,other=others)"), FirstItemText, NumDraggedItems - 1) : FText::Format(LOCTEXT("CollectionView_DragDrop_SingularItems", "Add '{0}'"), FirstItemText);
1325     Вызывает DragDropOp->SetToolTip(AddToCollectionText, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
1326     Возвращает true
1330 Возвращает false
```

<a id="sym-1017266"></a>

## SCollectionView::ValidateDragDropOnCollectionTree::__anon9705151e0902

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1293 · function

```
SCollectionView::ValidateDragDropOnCollectionTree::__anon9705151e0902(const FCollectionRef& Collection)
```

Лямбда AST · строки 1293–1295

```
1292 Захват лямбды — [this]
1294 Возвращает CollectionContainer == Collection.Container
```

<a id="sym-1017267"></a>

## SCollectionView::HandleDragDropOnCollectionTree

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1333 · function

```
FReply SCollectionView::HandleDragDropOnCollectionTree(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1333–1362

```
1336 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1337 Вызывает check(Operation.IsValid())
1339 Если (Operation->IsOfType<FCollectionDragDropOp>())
1341   Объявляет — TSharedPtr<FCollectionDragDropOp> DragDropOp = StaticCastSharedPtr<FCollectionDragDropOp>(Operation);
1344   Перебор — for (const FCollectionRef& NewChildCollection : DragDropOp->CollectionRefs)
1346     Вызывает check(CollectionContainer == NewChildCollection.Container)
1348     Объявляет — FText Error;
1349     Если (!CollectionContainer->ReparentCollection( NewChildCollection.Name, NewChildCollection.Type, NAME_None, ECollectionShareType::CST_All, &Error ))
1354       Вызывает ContentBrowserUtils::DisplayMessage(Error, Geometry.GetLayoutBoundingRect(), SharedThis(this), ContentBrowserUtils::EDisplayMessageType::Error)
1358   Возвращает FReply::Handled()
1361 Возвращает FReply::Unhandled()
```

<a id="sym-1017268"></a>

## SCollectionView::ValidateDragDropOnCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1364 · function

```
bool SCollectionView::ValidateDragDropOnCollectionItem(TSharedRef<FCollectionItem> CollectionItem,const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,bool & OutIsKnownDragOperation)
```

AST · строки 1364–1444

```
1366 Записывает в OutIsKnownDragOperation значение false
1368 Если (!ensure(CollectionItem->CollectionContainer))
1370   Возвращает false
1373 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1374 Если (!Operation.IsValid())
1376   Возвращает false
1379 Объявляет — bool bIsValidDrag = false;
1380 Объявляет — TOptional<EMouseCursor::Type> NewDragCursor;
1382 Если (Operation->IsOfType<FCollectionDragDropOp>())
1384   Объявляет — TSharedPtr<FCollectionDragDropOp> DragDropOp = StaticCastSharedPtr<FCollectionDragDropOp>(Operation);
1386   Записывает в OutIsKnownDragOperation значение true
1388   Записывает в bIsValidDrag значение true
1389   Перебор — for (const FCollectionRef& PotentialChildCollection : DragDropOp->CollectionRefs)
1391     Объявляет — FText Error;
1392     Если (CollectionItem->CollectionContainer == PotentialChildCollection.Container)
1394       Записывает в bIsValidDrag значение CollectionItem->CollectionContainer->IsValidParentCollection( PotentialChildCollection.Name, PotentialChildCollection.Type, CollectionItem->CollectionName, CollectionItem->CollectionType, &Error)
1398     Иначе
1400       Записывает в bIsValidDrag значение false
1401       Записывает в Error значение LOCTEXT("InvalidParentCollectionContainer", "A collection cannot be parented to a different collection container")
1404     Если (!bIsValidDrag)
1406       Вызывает DragDropOp->SetToolTip(Error, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1407       Выходит из ближайшего цикла или switch — break;
1412   Записывает в bDraggedOver значение false
1414 Иначе
1414   Если (Operation->IsOfType<FAssetDragDropOp>())
1416     Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
1417     Записывает в OutIsKnownDragOperation значение true
1418     Записывает в bIsValidDrag значение DragDropOp->HasAssets()
1420     Если (!bIsValidDrag)
1422       Вызывает DragDropOp->SetToolTip(LOCTEXT("CollectionViewItem_DragDrop_NoAsset", "There is no asset being dragged"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1424     Иначе
1426       Объявляет — const int32 NumDraggedItems = DragDropOp->GetAssets().Num();
1427       Объявляет — const FText FirstItemText = FText::FromName(DragDropOp->GetAssets()[0].AssetName);
1428       Объявляет — const FText AddToCollectionText = (NumDraggedItems > 1) ? FText::Format(LOCTEXT("CollectionViewItem_DragDrop_MultipleItems", "Add '{0}' and {1} {1}|plural(one=other,other=others)"), FirstItemText, NumDraggedItems - 1) : FText::Format(LOCTEXT("CollectionViewItem_DragDrop_SingularItems", "Add '{0}'"), FirstItemText);
1432       Вызывает DragDropOp->SetToolTip(AddToCollectionText, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
1437 Если (!bIsValidDrag && !NewDragCursor.IsSet())
1439   Записывает в NewDragCursor значение EMouseCursor::SlashedCircle
1441 Вызывает Operation->SetCursorOverride(NewDragCursor)
1443 Возвращает bIsValidDrag
```

<a id="sym-1017269"></a>

## SCollectionView::HandleDragDropOnCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1446 · function

```
FReply SCollectionView::HandleDragDropOnCollectionItem(TSharedRef<FCollectionItem> CollectionItem,const FGeometry & Geometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1446–1538

```
1449 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1450 Вызывает check(Operation.IsValid())
1452 Если (Operation->IsOfType<FCollectionDragDropOp>())
1454   Объявляет — TSharedPtr<FCollectionDragDropOp> DragDropOp = StaticCastSharedPtr<FCollectionDragDropOp>(Operation);
1457   Вызывает CollectionTreePtr->SetItemExpansion(CollectionItem, true)
1460   Перебор — for (const FCollectionRef& NewChildCollection : DragDropOp->CollectionRefs)
1462     Вызывает check(CollectionItem->CollectionContainer == NewChildCollection.Container)
1464     Объявляет — FText Error;
1465     Если (!CollectionItem->CollectionContainer->ReparentCollection( NewChildCollection.Name, NewChildCollection.Type, CollectionItem->CollectionName, CollectionItem->CollectionType, &Error ))
1470       Вызывает ContentBrowserUtils::DisplayMessage(Error, Geometry.GetLayoutBoundingRect(), SharedThis(this), ContentBrowserUtils::EDisplayMessageType::Error)
1474   Возвращает FReply::Handled()
1476 Иначе
1476   Если (Operation->IsOfType<FAssetDragDropOp>())
1478     Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
1479     Объявляет — const TArray<FAssetData>& DroppedAssets = DragDropOp->GetAssets();
1481     Объявляет — TArray<FSoftObjectPath> ObjectPaths;
1482     Вызывает ObjectPaths.Reserve(DroppedAssets.Num())
1483     Перебор — for (const FAssetData& AssetData : DroppedAssets)
1485       Вызывает ObjectPaths.Add(AssetData.GetSoftObjectPath())
1488     Объявляет — const double BeginTimeSec = FPlatformTime::Seconds();
1489     Объявляет — int32 NumAdded = 0;
1490     Объявляет — FText Message;
1491     Объявляет — ContentBrowserUtils::EDisplayMessageType MessageType = ContentBrowserUtils::EDisplayMessageType::Info;
1492     Если (CollectionItem->CollectionContainer->AddToCollection( CollectionItem->CollectionName, CollectionItem->CollectionType, ObjectPaths, &NumAdded, &Message))
1495       Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1497         Записывает в Message значение FText::Format(LOCTEXT("AddingToCollection", "{0} {0}|plural(one=item,other=items) added to '{1}'"), NumAdded, FText::FromName(CollectionItem->CollectionName))
1498         Записывает в MessageType значение ContentBrowserUtils::EDisplayMessageType::Successful
1500       Иначе
1502         Если (DroppedAssets.Num() == 1)
1504           Объявляет — FFormatNamedArguments Args;
1505           Вызывает Args.Add(TEXT("AssetName"), FText::FromName(DroppedAssets[0].AssetName))
1506           Вызывает Args.Add(TEXT("CollectionName"), FText::FromName(CollectionItem->CollectionName))
1507           Записывает в Message значение FText::Format(LOCTEXT("CollectionAssetAdded", "Added {AssetName} to {CollectionName}"), Args)
1509         Иначе
1511           Объявляет — FFormatNamedArguments Args;
1512           Вызывает Args.Add(TEXT("Number"), NumAdded)
1513           Вызывает Args.Add(TEXT("CollectionName"), FText::FromName(CollectionItem->CollectionName))
1514           Записывает в Message значение FText::Format(LOCTEXT("CollectionAssetsAdded", "Added {Number} asset(s) to {CollectionName}"), Args)
1516         Записывает в MessageType значение ContentBrowserUtils::EDisplayMessageType::Info
1519       Объявляет — const double DurationSec = FPlatformTime::Seconds() - BeginTimeSec;
1522       Объявляет — FAssetAddedToCollectionTelemetryEvent AssetAdded;
1523       Записывает в AssetAdded.DurationSec значение DurationSec
1524       Записывает в AssetAdded.NumAdded значение NumAdded
1525       Записывает в AssetAdded.CollectionShareType значение CollectionItem->CollectionType
1526       Записывает в AssetAdded.Workflow значение ECollectionTelemetryAssetAddedWorkflow::DragAndDrop
1527       Вызывает FTelemetryRouter::Get().ProvideTelemetry(AssetAdded)
1532     Вызывает ContentBrowserUtils::DisplayMessage(Message, Geometry.GetLayoutBoundingRect(), SharedThis(this), MessageType)
1534     Возвращает FReply::Handled()
1537 Возвращает FReply::Unhandled()
```

<a id="sym-1017270"></a>

## SCollectionView::HandleSettingChanged

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1540 · function

```
void SCollectionView::HandleSettingChanged(FName PropertyName)
```

AST · строки 1540–1546

```
1542 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, bDisplayExcludedCollections))
1544   Вызывает UpdateFilteredCollectionItems()
```

<a id="sym-1017271"></a>

## SCollectionView::ExpandParentItems

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1548 · function

```
void SCollectionView::ExpandParentItems(const TSharedRef<FCollectionItem> & InCollectionItem)
```

AST · строки 1548–1557

```
1550 Цикл — for (TSharedPtr<FCollectionItem> CollectionItemToExpand = InCollectionItem->ParentCollection.Pin(); CollectionItemToExpand.IsValid(); CollectionItemToExpand = CollectionItemToExpand->ParentCollection.Pin() )
1555   Вызывает CollectionTreePtr->SetItemExpansion(CollectionItemToExpand, true)
```

<a id="sym-1017272"></a>

## SCollectionView::MakeCollectionTreeContextMenu

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1559 · function

```
TSharedPtr<SWidget> SCollectionView::MakeCollectionTreeContextMenu()
```

AST · строки 1559–1567

```
1561 Если ( !bAllowRightClickMenu )
1563   Возвращает NULL
1566 Возвращает CollectionContextMenu->MakeCollectionTreeContextMenu(Commands)
```

<a id="sym-1017273"></a>

## SCollectionView::IsCollectionCheckBoxEnabled

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1569 · function

```
bool SCollectionView::IsCollectionCheckBoxEnabled(TSharedPtr<FCollectionItem> CollectionItem) const
```

AST · строки 1569–1572

```
1571 Возвращает QuickAssetManagement.IsValid() && QuickAssetManagement->IsCollectionEnabled(FCollectionNameType(CollectionItem->CollectionName, CollectionItem->CollectionType))
```

<a id="sym-1017274"></a>

## SCollectionView::IsCollectionChecked

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1574 · function

```
ECheckBoxState SCollectionView::IsCollectionChecked(TSharedPtr<FCollectionItem> CollectionItem) const
```

AST · строки 1574–1581

```
1576 Если ( QuickAssetManagement.IsValid() )
1578   Возвращает QuickAssetManagement->GetCollectionCheckState(FCollectionNameType(CollectionItem->CollectionName, CollectionItem->CollectionType))
1580 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1017275"></a>

## SCollectionView::OnCollectionCheckStateChanged

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1583 · function

```
void SCollectionView::OnCollectionCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FCollectionItem> CollectionItem)
```

AST · строки 1583–1597

```
1585 Если ( QuickAssetManagement.IsValid() )
1587   Объявляет — FCollectionNameType CollectionKey(CollectionItem->CollectionName, CollectionItem->CollectionType);
1588   Если (QuickAssetManagement->GetCollectionCheckState(CollectionKey) == ECheckBoxState::Checked)
1590     Вызывает QuickAssetManagement->RemoveCurrentAssetsFromCollection(CollectionKey)
1592   Иначе
1594     Вызывает QuickAssetManagement->AddCurrentAssetsToCollection(CollectionKey)
```

<a id="sym-1017276"></a>

## SCollectionView::CollectionSelectionChanged

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1599 · function

```
void SCollectionView::CollectionSelectionChanged(TSharedPtr<FCollectionItem> CollectionItem,ESelectInfo::Type)
```

AST · строки 1599–1612

```
1601 Если ( ShouldAllowSelectionChangedDelegate() && OnCollectionSelected.IsBound() )
1603   Если ( CollectionItem.IsValid() )
1605     Вызывает OnCollectionSelected.Execute(FCollectionNameType(CollectionItem->CollectionName, CollectionItem->CollectionType))
1607   Иначе
1609     Вызывает OnCollectionSelected.Execute(FCollectionNameType(NAME_None, ECollectionShareType::CST_All))
```

<a id="sym-1017277"></a>

## SCollectionView::CollectionItemScrolledIntoView

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1614 · function

```
void SCollectionView::CollectionItemScrolledIntoView(TSharedPtr<FCollectionItem> CollectionItem,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 1614–1620

```
1616 Если ( CollectionItem->bRenaming && Widget.IsValid() && Widget->GetContent().IsValid() )
1618   Вызывает CollectionItem->OnRenamedRequestEvent.Broadcast()
```

<a id="sym-1017278"></a>

## SCollectionView::IsCollectionNameReadOnly

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1622 · function

```
bool SCollectionView::IsCollectionNameReadOnly() const
```

AST · строки 1622–1645

```
1625 Объявляет — TSharedPtr<FCollectionDragDropOp> DragDropOp = CurrentCollectionDragDropOp.Pin();
1626 Если (DragDropOp.IsValid())
1628   Объявляет — TArray<TSharedPtr<FCollectionItem>> SelectedCollectionItems = CollectionTreePtr->GetSelectedItems();
1629   Перебор — for (const auto& SelectedCollectionItem : SelectedCollectionItems)
1631     Если (DragDropOp->CollectionRefs.ContainsByPredicate([&SelectedCollectionItem](const FCollectionRef& Collection) { return SelectedCollectionItem->CollectionContainer == Collection.Container && SelectedCollectionItem->CollectionName == Collection.Name && SelectedCollectionItem->CollectionType == Collection.Type; }))
1638       Возвращает true
1643 Вызывает CollectionContextMenu->UpdateProjectSourceControl()
1644 Возвращает !CollectionContextMenu->CanRenameSelectedCollections()
```

<a id="sym-1017279"></a>

## SCollectionView::IsCollectionNameReadOnly::__anon9705151e0a02

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1632 · function

```
SCollectionView::IsCollectionNameReadOnly::__anon9705151e0a02(const FCollectionRef& Collection)
```

Лямбда AST · строки 1632–1636

```
1631 Захват лямбды — [&SelectedCollectionItem]
1633 Возвращает SelectedCollectionItem->CollectionContainer == Collection.Container && SelectedCollectionItem->CollectionName == Collection.Name && SelectedCollectionItem->CollectionType == Collection.Type
```

<a id="sym-1017280"></a>

## SCollectionView::CollectionNameChangeCommit

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1647 · function

```
bool SCollectionView::CollectionNameChangeCommit(const TSharedPtr<FCollectionItem> & CollectionItem,const FString & NewName,bool bChangeConfirmed,FText & OutWarningMessage)
```

AST · строки 1647–1762

```
1649 Если (!ensure(CollectionItem->CollectionContainer))
1651   Возвращает false
1655 Объявляет — const FName NewNameFinal( NewName.IsEmpty() ? CollectionItem->CollectionName : FName(*NewName) );
1657 Если ( CollectionItem->bNewCollection )
1659   Записывает в CollectionItem->bNewCollection значение false
1662   Объявляет — TOptional<FCollectionNameType> NewCollectionParentKey;
1663   Объявляет — TSharedPtr<FCollectionItem> ParentCollectionItem = CollectionItem->ParentCollection.Pin();
1664   Если ( ParentCollectionItem.IsValid() )
1666     Записывает в NewCollectionParentKey значение FCollectionNameType(ParentCollectionItem->CollectionName, ParentCollectionItem->CollectionType)
1669   Объявляет — double BeginTimeSec = FPlatformTime::Seconds();
1672   Если ( !bChangeConfirmed )
1674     Вызывает AvailableCollections.Remove(FCollectionNameType(CollectionItem->CollectionName, CollectionItem->CollectionType))
1675     Вызывает UpdateFilteredCollectionItems()
1676     Возвращает false
1679   Объявляет — FText Error;
1680   Если ( !CollectionItem->CollectionContainer->CreateCollection(NewNameFinal, CollectionItem->CollectionType, CollectionItem->StorageMode, &Error) )
1683     Вызывает AvailableCollections.Remove(FCollectionNameType(CollectionItem->CollectionName, CollectionItem->CollectionType))
1684     Вызывает UpdateFilteredCollectionItems()
1686     Записывает в OutWarningMessage значение FText::Format( LOCTEXT("CreateCollectionFailed", "Failed to create the collection. {0}"), Error)
1687     Возвращает false
1692   Вызывает HandleCollectionRenamed( *CollectionItem->CollectionContainer, FCollectionNameType(CollectionItem->CollectionName, CollectionItem->CollectionType), FCollectionNameType(NewNameFinal, CollectionItem->CollectionType) )
1698   Если ( NewCollectionParentKey.IsSet() )
1701     Вызывает CollectionItem->CollectionContainer->ReparentCollection(NewNameFinal, CollectionItem->CollectionType, NewCollectionParentKey->Name, NewCollectionParentKey->Type)
1705   Если ( CollectionItem->OnCollectionCreatedEvent.IsBound())
1707     Вызывает CollectionItem->OnCollectionCreatedEvent.Execute(FCollectionNameType(NewNameFinal, CollectionItem->CollectionType))
1708     Вызывает CollectionItem->OnCollectionCreatedEvent.Unbind()
1712   Объявляет — FCollectionCreatedTelemetryEvent CollectionCreatedEvent;
1713   Записывает в CollectionCreatedEvent.DurationSec значение FPlatformTime::Seconds() - BeginTimeSec
1714   Записывает в CollectionCreatedEvent.CollectionShareType значение CollectionItem->CollectionType
1715   Вызывает FTelemetryRouter::Get().ProvideTelemetry(CollectionCreatedEvent)
1718 Иначе
1721   Если ( CollectionItem->CollectionName == NewNameFinal )
1723     Возвращает true
1727   Если (ExternalSearchPtr.IsValid() && !CollectionItemTextFilter->PassesFilter(FCollectionItem(CollectionItem->CollectionContainer.ToSharedRef(), NewNameFinal, CollectionItem->CollectionType)))
1729     Вызывает ExternalSearchPtr->ClearSearch()
1733   Объявляет — FText Error;
1734   Если ( !CollectionItem->CollectionContainer->RenameCollection(CollectionItem->CollectionName, CollectionItem->CollectionType, NewNameFinal, CollectionItem->CollectionType, &Error) )
1737     Записывает в OutWarningMessage значение FText::Format( LOCTEXT("RenameCollectionFailed", "Failed to rename the collection. {0}"), Error)
1738     Возвращает false
1745 Объявляет — auto NewCollectionItemPtr = AvailableCollections.Find( FCollectionNameType(NewNameFinal, CollectionItem->CollectionType) );
1749 Объявляет — FScopedPreventSelectionChangedDelegate DelegatePrevention( SharedThis(this) );
1750 Вызывает CollectionTreePtr->ClearSelection()
1754 Если (NewCollectionItemPtr)
1756   Объявляет — const auto& NewCollectionItem = *NewCollectionItemPtr;
1757   Вызывает CollectionTreePtr->RequestScrollIntoView(NewCollectionItem)
1758   Вызывает CollectionTreePtr->SetItemSelection(NewCollectionItem, true)
1761 Возвращает true
```

<a id="sym-1017281"></a>

## SCollectionView::CollectionVerifyRenameCommit

Source/Editor/ContentBrowser/Private/SCollectionView.cpp, строка 1764 · function

```
bool SCollectionView::CollectionVerifyRenameCommit(const TSharedPtr<FCollectionItem> & CollectionItem,const FString & NewName,const FSlateRect & MessageAnchor,FText & OutErrorMessage)
```

AST · строки 1764–1778

```
1767 Если (CollectionItem->CollectionName.ToString() == NewName)
1769   Возвращает true
1772 Если (!ensure(CollectionItem->CollectionContainer) || !CollectionItem->CollectionContainer->IsValidCollectionName(NewName, ECollectionShareType::CST_All, &OutErrorMessage))
1774   Возвращает false
1777 Возвращает true
```

<a id="sym-1017282"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 54 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1017283"></a>

## SCollectionView::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 66 · prototype

```
SCollectionView::DECLARE_DELEGATE_OneParam(FOnCollectionSelected,const FCollectionNameType &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectionSelected,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1017284"></a>

## SCollectionView::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 68 · function

```
SCollectionView::SLATE_BEGIN_ARGS(SCollectionView)
```

AST · строки 68–76

```
69 Инициализирует — : _AllowCollectionButtons(true) , _AllowRightClickMenu(true) , _AllowContextMenu(true) , _IsDocked(false) , _AllowCollectionDrag(false) , _AllowQuickAssetManagement(false) , _ShowSeparator(true)
76 Пустое тело функции.
```

<a id="sym-1017285"></a>

## SCollectionView::SLATE_EVENT

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 79 · prototype

```
SCollectionView::SLATE_EVENT(FOnCollectionSelected,OnCollectionSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when a collection was selected
```

<a id="sym-1017286"></a>

## SCollectionView::Construct

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 107 · prototype

```
void SCollectionView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017206)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1017287"></a>

## SCollectionView::IsEmpty

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 110 · prototype

```
bool SCollectionView::IsEmpty()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017208)

Комментарий исходника

```
Returns true if there are no collections being presented in this widget.
```

<a id="sym-1017288"></a>

## SCollectionView::SetSelectedCollections

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 113 · prototype

```
void SCollectionView::SetSelectedCollections(const TArray<FCollectionNameType> & CollectionsToSelect,const bool bEnsureVisible=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017228)

Комментарий исходника

```
Selects the specified collections
```

<a id="sym-1017289"></a>

## SCollectionView::SetExpandedCollections

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 116 · prototype

```
void SCollectionView::SetExpandedCollections(const TArray<FCollectionNameType> & CollectionsToExpand)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017229)

Комментарий исходника

```
Expands the specified collections
```

<a id="sym-1017290"></a>

## SCollectionView::ClearSelection

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 119 · prototype

```
void SCollectionView::ClearSelection()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017230)

Комментарий исходника

```
Clears selection of all collections
```

<a id="sym-1017291"></a>

## SCollectionView::GetCollectionContainer

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 122 · prototype

```
const TSharedPtr<ICollectionContainer> & SCollectionView::GetCollectionContainer() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017231)

Комментарий исходника

```
Gets all the collection container this widget was constructed with
```

<a id="sym-1017292"></a>

## SCollectionView::GetSelectedCollections

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 125 · prototype

```
TArray<FCollectionNameType> SCollectionView::GetSelectedCollections() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017232)

Комментарий исходника

```
Gets all the currently selected collections
```

<a id="sym-1017293"></a>

## SCollectionView::SetSelectedAssetPaths

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 128 · prototype

```
void SCollectionView::SetSelectedAssetPaths(const TArray<FSoftObjectPath> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017233)

Комментарий исходника

```
Let the collections view know that the list of selected assets has changed, so that it can update the quick asset management check boxes
```

<a id="sym-1017294"></a>

## SCollectionView::ApplyHistoryData

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 131 · prototype

```
void SCollectionView::ApplyHistoryData(const FHistoryData & History)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017234)

Комментарий исходника

```
Sets the state of the collection view to the one described by the history data
```

<a id="sym-1017295"></a>

## SCollectionView::SaveSettings

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 134 · prototype

```
void SCollectionView::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017235)

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-1017296"></a>

## SCollectionView::LoadSettings

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 137 · prototype

```
void SCollectionView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017237)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-1017297"></a>

## SCollectionView::Tick

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 139 · prototype

```
void SCollectionView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017239)

<a id="sym-1017298"></a>

## SCollectionView::OnKeyDown

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 140 · prototype

```
FReply SCollectionView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017240)

<a id="sym-1017299"></a>

## SCollectionView::OnDragEnter

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 141 · prototype

```
void SCollectionView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017241)

<a id="sym-1017300"></a>

## SCollectionView::OnDragLeave

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 142 · prototype

```
void SCollectionView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017242)

<a id="sym-1017301"></a>

## SCollectionView::OnDragOver

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 143 · prototype

```
FReply SCollectionView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017243)

<a id="sym-1017302"></a>

## SCollectionView::OnDrop

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 144 · prototype

```
FReply SCollectionView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017244)

<a id="sym-1017303"></a>

## SCollectionView::MakeSaveDynamicCollectionMenu

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 147 · prototype

```
void SCollectionView::MakeSaveDynamicCollectionMenu(FMenuBuilder & InMenuBuilder,FText InQueryString)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017245)

Комментарий исходника

```
Creates the menu for the save dynamic collection button
```

<a id="sym-1017304"></a>

## SCollectionView::OnAddCollectionClicked

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 150 · prototype

```
FReply SCollectionView::OnAddCollectionClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017246)

Комментарий исходника

```
Creates the menu for the add collection button
```

<a id="sym-1017305"></a>

## SCollectionView::MakeAddCollectionMenu

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 151 · prototype

```
void SCollectionView::MakeAddCollectionMenu(TSharedRef<SWidget> MenuParent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017248)

<a id="sym-1017306"></a>

## SCollectionView::GetScrollDistance

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 154 · prototype

```
FVector2D SCollectionView::GetScrollDistance()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017249)

Комментарий исходника

```
~ Begin IScrollableWidget
```

<a id="sym-1017307"></a>

## SCollectionView::GetScrollDistanceRemaining

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 155 · prototype

```
FVector2D SCollectionView::GetScrollDistanceRemaining()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017250)

<a id="sym-1017308"></a>

## SCollectionView::GetScrollWidget

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 156 · prototype

```
TSharedRef<SWidget> SCollectionView::GetScrollWidget()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017251)

<a id="sym-1017309"></a>

## SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 164 · function

```
SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload()
```

AST · строки 164–168

```
165 Инициализирует — : ParentCollection() , OnCollectionCreatedEvent()
167 Пустое тело функции.
```

<a id="sym-1017310"></a>

## SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 170 · function

```
SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload(TOptional<FCollectionNameType> InParentCollection)
```

AST · строки 170–174

```
171 Инициализирует — : ParentCollection(InParentCollection) , OnCollectionCreatedEvent()
173 Пустое тело функции.
```

<a id="sym-1017311"></a>

## SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 176 · function

```
SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload(FCollectionItem::FCollectionCreatedEvent InCollectionCreatedEvent)
```

AST · строки 176–180

```
177 Инициализирует — : ParentCollection() , OnCollectionCreatedEvent(InCollectionCreatedEvent)
179 Пустое тело функции.
```

<a id="sym-1017312"></a>

## SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 182 · function

```
SCollectionView::FCreateCollectionPayload::FCreateCollectionPayload(TOptional<FCollectionNameType> InParentCollection,FCollectionItem::FCollectionCreatedEvent InCollectionCreatedEvent)
```

AST · строки 182–186

```
183 Инициализирует — : ParentCollection(InParentCollection) , OnCollectionCreatedEvent(InCollectionCreatedEvent)
185 Пустое тело функции.
```

<a id="sym-1017313"></a>

## SCollectionView::ShouldAllowSelectionChangedDelegate

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 196 · prototype

```
bool SCollectionView::ShouldAllowSelectionChangedDelegate() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017247)

Комментарий исходника

```
True if the selection changed delegate is allowed at the moment
```

<a id="sym-1017314"></a>

## SCollectionView::CreateCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 199 · prototype

```
void SCollectionView::CreateCollectionItem(ECollectionShareType::Type CollectionType,ECollectionStorageMode::Type StorageMode,const FCreateCollectionPayload & InCreationPayload)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017252)

Комментарий исходника

```
Sets up an inline creation process for a new collection of the specified type
```

<a id="sym-1017315"></a>

## SCollectionView::RenameCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 202 · prototype

```
void SCollectionView::RenameCollectionItem(const TSharedPtr<FCollectionItem> & ItemToRename)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017253)

Комментарий исходника

```
Sets up an inline rename for the specified collection
```

<a id="sym-1017316"></a>

## SCollectionView::DeleteCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 205 · prototype

```
void SCollectionView::DeleteCollectionItems(const TArray<TSharedPtr<FCollectionItem>> & ItemsToDelete)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017254)

Комментарий исходника

```
Delete the given collections
```

<a id="sym-1017317"></a>

## SCollectionView::GetCollectionTreeVisibility

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 208 · prototype

```
EVisibility SCollectionView::GetCollectionTreeVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017255)

Комментарий исходника

```
Returns the visibility of the collection tree
```

<a id="sym-1017318"></a>

## SCollectionView::GetHeaderVisibility

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 211 · prototype

```
EVisibility SCollectionView::GetHeaderVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017256)

Комментарий исходника

```
Returns the visibility of the collection tree header. Collapsed if the collection tree is docked
```

<a id="sym-1017319"></a>

## SCollectionView::GetAddCollectionButtonVisibility

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 214 · prototype

```
EVisibility SCollectionView::GetAddCollectionButtonVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017257)

Комментарий исходника

```
Returns the visibility of the add collection button
```

<a id="sym-1017320"></a>

## SCollectionView::GetCollectionViewDropTargetBorder

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 217 · prototype

```
const FSlateBrush * SCollectionView::GetCollectionViewDropTargetBorder() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017258)

Комментарий исходника

```
Get the border of the collection tree
```

<a id="sym-1017321"></a>

## SCollectionView::GenerateCollectionRow

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 220 · prototype

```
TSharedRef<ITableRow> SCollectionView::GenerateCollectionRow(TSharedPtr<FCollectionItem> CollectionItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017259)

Комментарий исходника

```
Creates a list item for the collection tree
```

<a id="sym-1017322"></a>

## SCollectionView::GetCollectionItemChildren

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 223 · prototype

```
void SCollectionView::GetCollectionItemChildren(TSharedPtr<FCollectionItem> InParentItem,TArray<TSharedPtr<FCollectionItem>> & OutChildItems) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017262)

Комментарий исходника

```
Get the tree view children for the given item
```

<a id="sym-1017323"></a>

## SCollectionView::OnCollectionDragDetected

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 226 · prototype

```
FReply SCollectionView::OnCollectionDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017263)

Комментарий исходника

```
Handle starting a drag and drop operation for the currently selected collections
```

<a id="sym-1017324"></a>

## SCollectionView::ValidateDragDropOnCollectionTree

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 229 · prototype

```
bool SCollectionView::ValidateDragDropOnCollectionTree(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,bool & OutIsKnownDragOperation)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017265)

Комментарий исходника

```
Validate a drag drop operation on our collection tree
```

<a id="sym-1017325"></a>

## SCollectionView::HandleDragDropOnCollectionTree

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 232 · prototype

```
FReply SCollectionView::HandleDragDropOnCollectionTree(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017267)

Комментарий исходника

```
Handle dropping something on collection tree
```

<a id="sym-1017326"></a>

## SCollectionView::ValidateDragDropOnCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 235 · prototype

```
bool SCollectionView::ValidateDragDropOnCollectionItem(TSharedRef<FCollectionItem> CollectionItem,const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,bool & OutIsKnownDragOperation)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017268)

Комментарий исходника

```
Validate a drag drop operation on one of our collection items
```

<a id="sym-1017327"></a>

## SCollectionView::HandleDragDropOnCollectionItem

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 238 · prototype

```
FReply SCollectionView::HandleDragDropOnCollectionItem(TSharedRef<FCollectionItem> CollectionItem,const FGeometry & Geometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017269)

Комментарий исходника

```
Handle dropping something on one of our collections
```

<a id="sym-1017328"></a>

## SCollectionView::HandleSettingChanged

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 240 · prototype

```
void SCollectionView::HandleSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017270)

<a id="sym-1017329"></a>

## SCollectionView::ExpandParentItems

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 243 · prototype

```
void SCollectionView::ExpandParentItems(const TSharedRef<FCollectionItem> & InCollectionItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017271)

Комментарий исходника

```
Recursively expand the parent items of this collection to ensure that it is visible
```

<a id="sym-1017330"></a>

## SCollectionView::MakeCollectionTreeContextMenu

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 246 · prototype

```
TSharedPtr<SWidget> SCollectionView::MakeCollectionTreeContextMenu()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017272)

Комментарий исходника

```
Makes the context menu for the collection tree
```

<a id="sym-1017331"></a>

## SCollectionView::IsCollectionCheckBoxEnabled

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 249 · prototype

```
bool SCollectionView::IsCollectionCheckBoxEnabled(TSharedPtr<FCollectionItem> CollectionItem) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017273)

Комментарий исходника

```
Whether the check box of the given collection item is currently enabled
```

<a id="sym-1017332"></a>

## SCollectionView::IsCollectionChecked

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 252 · prototype

```
ECheckBoxState SCollectionView::IsCollectionChecked(TSharedPtr<FCollectionItem> CollectionItem) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017274)

Комментарий исходника

```
Whether the check box of the given collection item is currently in a checked state
```

<a id="sym-1017333"></a>

## SCollectionView::OnCollectionCheckStateChanged

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 255 · prototype

```
void SCollectionView::OnCollectionCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FCollectionItem> CollectionItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017275)

Комментарий исходника

```
Handler for when the checked state of the given collection item check box is changed
```

<a id="sym-1017334"></a>

## SCollectionView::CollectionSelectionChanged

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 258 · prototype

```
void SCollectionView::CollectionSelectionChanged(TSharedPtr<FCollectionItem> CollectionItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017276)

Комментарий исходника

```
Handler for collection list selection changes
```

<a id="sym-1017335"></a>

## SCollectionView::CollectionItemScrolledIntoView

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 261 · prototype

```
void SCollectionView::CollectionItemScrolledIntoView(TSharedPtr<FCollectionItem> CollectionItem,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017277)

Комментарий исходника

```
Handles focusing a collection item widget after it has been created with the intent to rename
```

<a id="sym-1017336"></a>

## SCollectionView::IsCollectionNameReadOnly

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 264 · prototype

```
bool SCollectionView::IsCollectionNameReadOnly() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017278)

Комментарий исходника

```
Checks whether the selected collection is not allowed to be renamed
```

<a id="sym-1017337"></a>

## SCollectionView::CollectionNameChangeCommit

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 267 · prototype

```
bool SCollectionView::CollectionNameChangeCommit(const TSharedPtr<FCollectionItem> & CollectionItem,const FString & NewName,bool bChangeConfirmed,FText & OutWarningMessage)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017280)

Комментарий исходника

```
Handler for when a name was given to a collection. Returns false if the rename or create failed and sets OutWarningMessage depicting what happened.
```

<a id="sym-1017338"></a>

## SCollectionView::CollectionVerifyRenameCommit

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 270 · prototype

```
bool SCollectionView::CollectionVerifyRenameCommit(const TSharedPtr<FCollectionItem> & CollectionItem,const FString & NewName,const FSlateRect & MessageAnchor,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017281)

Комментарий исходника

```
Checks if the collection name being committed is valid
```

<a id="sym-1017339"></a>

## SCollectionView::HandleCollectionCreated

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 273 · prototype

```
void SCollectionView::HandleCollectionCreated(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017209)

Комментарий исходника

```
Handles an on collection created event
```

<a id="sym-1017340"></a>

## SCollectionView::HandleCollectionRenamed

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 276 · prototype

```
void SCollectionView::HandleCollectionRenamed(ICollectionContainer & InCollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017210)

Комментарий исходника

```
Handles an on collection renamed event
```

<a id="sym-1017341"></a>

## SCollectionView::HandleCollectionReparented

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 279 · prototype

```
void SCollectionView::HandleCollectionReparented(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection,const TOptional<FCollectionNameType> & OldParent,const TOptional<FCollectionNameType> & NewParent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017211)

Комментарий исходника

```
Handles an on collection reparented event
```

<a id="sym-1017342"></a>

## SCollectionView::HandleCollectionDestroyed

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 282 · prototype

```
void SCollectionView::HandleCollectionDestroyed(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017212)

Комментарий исходника

```
Handles an on collection destroyed event
```

<a id="sym-1017343"></a>

## SCollectionView::HandleCollectionUpdated

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 285 · prototype

```
void SCollectionView::HandleCollectionUpdated(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017213)

Комментарий исходника

```
Handles an on collection updated event
```

<a id="sym-1017344"></a>

## SCollectionView::HandleAssetsAddedToCollection

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 288 · prototype

```
void SCollectionView::HandleAssetsAddedToCollection(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsAdded)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017214)

Комментарий исходника

```
Handles assets being added to a collection
```

<a id="sym-1017345"></a>

## SCollectionView::HandleAssetsRemovedFromCollection

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 291 · prototype

```
void SCollectionView::HandleAssetsRemovedFromCollection(ICollectionContainer & InCollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsRemoved)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017215)

Комментарий исходника

```
Handles assets being removed from a collection
```

<a id="sym-1017346"></a>

## SCollectionView::HandleSourceControlProviderChanged

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 294 · prototype

```
void SCollectionView::HandleSourceControlProviderChanged(class ISourceControlProvider & OldProvider,class ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017216)

Комментарий исходника

```
Handles the source control provider changing
```

<a id="sym-1017347"></a>

## SCollectionView::HandleSourceControlStateChanged

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 297 · prototype

```
void SCollectionView::HandleSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017217)

Комментарий исходника

```
Handles the source control state changing
```

<a id="sym-1017348"></a>

## SCollectionView::UpdateCollectionItemStatus

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 300 · prototype

```
void SCollectionView::UpdateCollectionItemStatus(const TSharedRef<FCollectionItem> & CollectionItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017218)

Комментарий исходника

```
Handles updating the status of the given collection item
```

<a id="sym-1017349"></a>

## SCollectionView::UpdateCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 303 · prototype

```
void SCollectionView::UpdateCollectionItems()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017219)

Комментарий исходника

```
Updates the collections shown in the tree view
```

<a id="sym-1017350"></a>

## SCollectionView::UpdateFilteredCollectionItems

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 306 · prototype

```
void SCollectionView::UpdateFilteredCollectionItems()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017223)

Комментарий исходника

```
Update the visible collections based on the active filter text
```

<a id="sym-1017351"></a>

## SCollectionView::SetCollectionsSearchFilterText

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 309 · prototype

```
void SCollectionView::SetCollectionsSearchFilterText(const FText & InSearchText,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017226)

Комментарий исходника

```
Set the active filter text
```

<a id="sym-1017352"></a>

## SCollectionView::GetCollectionsSearchFilterText

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 312 · prototype

```
FText SCollectionView::GetCollectionsSearchFilterText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017227)

Комментарий исходника

```
Get the active filter text
```

<a id="sym-1017353"></a>

## SCollectionView::FScopedPreventSelectionChangedDelegate::FScopedPreventSelectionChangedDelegate

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 320 · function

```
SCollectionView::FScopedPreventSelectionChangedDelegate::FScopedPreventSelectionChangedDelegate(const TSharedRef<SCollectionView> & InCollectionView)
```

AST · строки 320–324

```
321 Инициализирует — : CollectionView(InCollectionView)
323 Операция — CollectionView->PreventSelectionChangedDelegateCount++
```

<a id="sym-1017354"></a>

## SCollectionView::FScopedPreventSelectionChangedDelegate::~FScopedPreventSelectionChangedDelegate

Source/Editor/ContentBrowser/Private/SCollectionView.h, строка 326 · function

```
SCollectionView::FScopedPreventSelectionChangedDelegate::~FScopedPreventSelectionChangedDelegate()
```

AST · строки 326–330

```
328 Вызывает check(CollectionView->PreventSelectionChangedDelegateCount > 0)
329 Операция — CollectionView->PreventSelectionChangedDelegateCount--
```

<a id="sym-1017355"></a>

## UE::Editor::ContentBrowser::Private::FindSlotByWidgetTag

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 181 · function

```
int32 UE::Editor::ContentBrowser::Private::FindSlotByWidgetTag(const TSharedRef<SSplitter> & InSplitter,const FName InTag)
```

AST · строки 181–193

```
183 Цикл — for (int32 SlotIndex = 0; SlotIndex < InSplitter->GetChildren()->Num(); ++SlotIndex)
185   Объявляет — TSharedRef<SWidget> WidgetInSlot = InSplitter->SlotAt(SlotIndex).GetWidget();
186   Если (WidgetInSlot->GetTag() == InTag)
188     Возвращает SlotIndex
192 Возвращает INDEX_NONE
```

<a id="sym-1017356"></a>

## SContentBrowser::FCollectionSource::FCollectionSource

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 201 · function

```
SContentBrowser::FCollectionSource::FCollectionSource(SContentBrowser & InContentBrowser,const TSharedRef<ICollectionContainer> & InCollectionContainer)
```

AST · строки 201–221

```
203 Записывает в CollectionSearch значение MakeShared<FSourcesSearch>()
204 Вызывает CollectionSearch->Initialize()
205 Вызывает CollectionSearch->SetHintText(LOCTEXT("CollectionsViewSearchBoxHint", "Search Collections"))
207 Записывает в CollectionViewPtr значение SNew(SCollectionView) .OnCollectionSelected_Lambda([ContentBrowser = StaticCastWeakPtr<SContentBrowser>(InContentBrowser.AsWeak()), CollectionContainer = InCollectionContainer](const FCollectionNameType& SelectedCollection) { if (TSharedPtr<SContentBrowser> PinnedContentBrowser = ContentBrowser.Pin()) { PinnedContentBrowser->CollectionSelected(CollectionContainer, SelectedCollection); } }) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserCollections"))) .AllowCollectionDrag(true) .AllowQuickAssetManagement(true) .CollectionContainer(InCollectionContainer) .IsDocked(true) .ExternalSearch(CollectionSearch)
```

<a id="sym-1017357"></a>

## SContentBrowser::FCollectionSource::FCollectionSource::__anond82514f60102

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 209 · function

```
SContentBrowser::FCollectionSource::FCollectionSource::__anond82514f60102(const FCollectionNameType& SelectedCollection)
```

Лямбда AST · строки 209–214

```
208 Захват лямбды — [ContentBrowser = StaticCastWeakPtr<SContentBrowser>(InContentBrowser.AsWeak()), CollectionContainer = InCollectionContainer]
210 Если (TSharedPtr<SContentBrowser> PinnedContentBrowser = ContentBrowser.Pin())
212   Вызывает PinnedContentBrowser->CollectionSelected(CollectionContainer, SelectedCollection)
```

<a id="sym-1017358"></a>

## SContentBrowser::FCollectionSource::FCollectionSource

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 223 · prototype

```
SContentBrowser::FCollectionSource::FCollectionSource(const FCollectionSource &)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1017359"></a>

## SContentBrowser::FCollectionSource::operator =

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 225 · prototype

```
FCollectionSource & SContentBrowser::FCollectionSource::operator =(const FCollectionSource &)
```

Явное объявление · строки 225–225

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1017360"></a>

## SContentBrowser::FCollectionSource::GetCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 227 · function

```
const TSharedPtr<ICollectionContainer> & SContentBrowser::FCollectionSource::GetCollectionContainer() const
```

Возвращает результат CollectionViewPtr->GetCollectionContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–230

```
229 Возвращает CollectionViewPtr->GetCollectionContainer()
```

<a id="sym-1017361"></a>

## SContentBrowser::FCollectionSource::IsProjectCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 232 · function

```
bool SContentBrowser::FCollectionSource::IsProjectCollectionContainer() const
```

AST · строки 232–235

```
234 Возвращает GetCollectionContainer() == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer()
```

<a id="sym-1017362"></a>

## SContentBrowser::FCollectionSource::LoadSettings

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 237 · function

```
void SContentBrowser::FCollectionSource::LoadSettings(const FName & InInstanceName)
```

AST · строки 237–244

```
239 Объявляет — const FString SettingsString = GetSettingsString(InInstanceName);
240 Объявляет — const FString EditorPerProjectIni = GetCollectionContainer()->GetCollectionSource()->GetEditorPerProjectIni();
242 Вызывает CollectionViewPtr->LoadSettings(EditorPerProjectIni, SettingsIniSection, SettingsString)
243 Вызывает CollectionArea->LoadSettings(EditorPerProjectIni, SettingsIniSection, SettingsString)
```

<a id="sym-1017363"></a>

## SContentBrowser::FCollectionSource::SaveSettings

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 246 · function

```
void SContentBrowser::FCollectionSource::SaveSettings(const FName & InInstanceName) const
```

AST · строки 246–253

```
248 Объявляет — const FString SettingsString = GetSettingsString(InInstanceName);
249 Объявляет — const FString EditorPerProjectIni = GetCollectionContainer()->GetCollectionSource()->GetEditorPerProjectIni();
251 Вызывает CollectionViewPtr->SaveSettings(EditorPerProjectIni, SettingsIniSection, SettingsString)
252 Вызывает CollectionArea->SaveSettings(EditorPerProjectIni, SettingsIniSection, SettingsString)
```

<a id="sym-1017364"></a>

## SContentBrowser::FCollectionSource::GetSettingsString

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 256 · function

```
FString SContentBrowser::FCollectionSource::GetSettingsString(const FName & InInstanceName) const
```

AST · строки 256–267

```
258 Если (IsProjectCollectionContainer())
261   Возвращает InInstanceName.ToString()
263 Иначе
265   Возвращает InInstanceName.ToString() + TEXT(".") + GetCollectionContainer()->GetCollectionSource()->GetName().ToString()
```

<a id="sym-1017365"></a>

## SContentBrowser::SContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 280 · prototype

```
SContentBrowser::SContentBrowser()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1017366"></a>

## SContentBrowser::~SContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 282 · function

```
SContentBrowser::~SContentBrowser()
```

AST · строки 282–324

```
284 Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(CVarSinkHandle)
287 Вызывает UContentBrowserSettings::OnSettingChanged().RemoveAll( this )
290 Если (FCollectionManagerModule::IsModuleAvailable())
292   Объявляет — FCollectionManagerModule& CollectionManagerModule = FCollectionManagerModule::GetModule();
294   Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
295   Вызывает CollectionManagerModule.Get().GetCollectionContainers(CollectionContainers)
297   Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
299     Вызывает CollectionContainer->OnIsHiddenChanged().RemoveAll(this)
300     Вызывает CollectionContainer->OnCollectionRenamed().RemoveAll(this)
301     Вызывает CollectionContainer->OnCollectionDestroyed().RemoveAll(this)
302     Вызывает CollectionContainer->OnCollectionUpdated().RemoveAll(this)
305   Вызывает CollectionManagerModule.Get().OnCollectionContainerCreated().RemoveAll(this)
306   Вызывает CollectionManagerModule.Get().OnCollectionContainerDestroyed().RemoveAll(this)
309 Если (IContentBrowserDataModule* ContentBrowserDataModule = IContentBrowserDataModule::GetPtr())
311   Если (UContentBrowserDataSubsystem* ContentBrowserData = ContentBrowserDataModule->GetSubsystem())
313     Вызывает ContentBrowserData->OnItemDataUpdated().RemoveAll(this)
317 Если (bIsPrimaryBrowser && GEditor)
319   Если (USelection* EditorSelection = GEditor->GetSelectedObjects())
321     Вызывает EditorSelection->DeselectAll()
```

<a id="sym-1017367"></a>

## SContentBrowser::ShouldShowRedirectors

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 326 · function

```
bool SContentBrowser::ShouldShowRedirectors() const
```

AST · строки 326–329

```
328 Возвращает LegacyContentSourceWidgets->FilterListPtr.IsValid() ? ContentBrowserUtils::ShouldShowRedirectors(LegacyContentSourceWidgets->FilterListPtr) : false
```

<a id="sym-1017368"></a>

## SContentBrowser::Construct

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 332 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SContentBrowser::Construct(const FArguments & InArgs,const FName & InInstanceName,const FContentBrowserConfig * Config)
```

AST · строки 332–417

```
334 Объявляет — using namespace UE::Editor::ContentBrowser::Private;
336 Записывает в InstanceName значение InInstanceName
339 Если (Config)
342   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitConfig = *Config;
344   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bHasInitConfig = true;
348 Записывает в JumpMRU.MaxItems значение 30
351 Вызывает UContentBrowserFavoriteProjectSettings::Get()
353 Вызывает UContentBrowserConfig::Initialize()
354 Вызывает UContentBrowserConfig::Get()->LoadEditorConfig()
355 Объявляет — const FContentBrowserInstanceConfig* EditorConfig = CreateEditorConfigIfRequired();
357 Если ( InArgs._ContainingTab.IsValid() )
360   Записывает в ContainingTab значение InArgs._ContainingTab
361   Вызывает InArgs._ContainingTab->SetOnPersistVisualState( SDockTab::FOnPersistVisualState::CreateSP( this, &SContentBrowser::OnContainingTabSavingVisualState ) )
362   Вызывает InArgs._ContainingTab->SetOnTabClosed( SDockTab::FOnTabClosedCallback::CreateSP( this, &SContentBrowser::OnContainingTabClosed ) )
363   Вызывает InArgs._ContainingTab->SetOnTabActivated( SDockTab::FOnTabActivatedCallback::CreateSP( this, &SContentBrowser::OnContainingTabActivated ) )
366 Записывает в LegacyContentSource значение SNew(UE::Editor::ContentBrowser::SLegacyContentSource)
368 Записывает в bIsLocked значение InArgs._InitiallyLocked
369 Записывает в bCanSetAsPrimaryBrowser значение Config != nullptr ? Config->bCanSetAsPrimaryBrowser : true
370 Записывает в bIsDrawer значение InArgs._IsDrawer
372 Вызывает HistoryManager.SetOnApplyHistoryData(FOnApplyHistoryData::CreateSP(this, &SContentBrowser::OnApplyHistoryData))
373 Вызывает HistoryManager.SetOnUpdateHistoryData(FOnUpdateHistoryData::CreateSP(this, &SContentBrowser::OnUpdateHistoryData))
375 Записывает в FrontendFilters значение MakeShareable(new FAssetFilterCollectionType())
376 Записывает в TextFilter значение MakeShared<FAssetTextFilter>()
378 Записывает в PluginPathFilters значение MakeShareable(new FPluginFilterCollectionType())
380 Записывает в FavoritesSearch значение MakeShared<FSourcesSearch>()
381 Вызывает FavoritesSearch->Initialize()
382 Вызывает FavoritesSearch->SetHintText(LOCTEXT("SearchFavoritesHint", "Search Favorites"))
384 Записывает в SourcesSearch значение MakeShared<FSourcesSearch>()
385 Вызывает SourcesSearch->Initialize()
386 Вызывает SourcesSearch->SetHintText(LOCTEXT("SearchPathsHint", "Search Paths"))
388 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
390 Вызывает UContentBrowserSettings::OnSettingChanged().AddSP(this, &SContentBrowser::OnContentBrowserSettingsChanged)
393 Записывает в CVarSinkHandle значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateSP(this, &SContentBrowser::OnConsoleVariableChanged))
394 Вызывает UpdatePrivateContentFeatureEnabled(false /* bUpdateFilterIfChanged */)
396 Операция — ChildSlot [ // The legacy content source will be activated by default, which will call OnLegacyContentSourceEnabled which ends up creating the asset view // widgets and initiatializing all settings and so on SAssignNew(ContentSourcesContainer, UE::Editor::ContentBrowser::SContentSourcesView) .LegacyContentSource(LegacyContentSource) .OnLegacyContentSourceEnabled(this, &SContentBrowser::OnLegacyContentSourceEnabled) .OnLegacyContentSourceDisabled(this, &SContentBrowser::OnLegacyContentSourceDisabled) ]
407 Вызывает ExtendViewOptionsMenu(Config)
410 Вызывает HistoryManager.AddHistoryData()
413 Объявляет — IAddContentDialogModule& AddContentDialogModule = FModuleManager::LoadModuleChecked<IAddContentDialogModule>("AddContentDialog");
416 Вызывает OnContentBrowserSettingsChanged(NAME_None)
```

<a id="sym-1017369"></a>

## SContentBrowser::OnDragLeave

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 419 · function

```
void SContentBrowser::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 419–427

```
421 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
423 Если (bIsDrawer)
425   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->DismissContentBrowserDrawer()
```

<a id="sym-1017370"></a>

## SContentBrowser::BindCommands

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 431 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SContentBrowser::BindCommands()
```

AST · строки 431–511

```
433 Записывает в Commands значение TSharedPtr< FUICommandList >(new FUICommandList)
435 Объявляет — FContentBrowserCommands& ContentBrowserCommands = FContentBrowserCommands::Get();
436 Объявляет — FGenericCommands& GenericCommands = FGenericCommands::Get();
438 Вызывает Commands->MapAction(GenericCommands.Rename, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleRenameCommand), FCanExecuteAction::CreateSP(this, &SContentBrowser::HandleRenameCommandCanExecute) ))
443 Вызывает Commands->MapAction(GenericCommands.Delete, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleDeleteCommandExecute), FCanExecuteAction::CreateSP(this, &SContentBrowser::HandleDeleteCommandCanExecute) ))
448 Вызывает Commands->MapAction(ContentBrowserCommands.OpenAssetsOrFolders, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleOpenAssetsOrFoldersCommandExecute) ))
452 Вызывает Commands->MapAction(ContentBrowserCommands.PreviewAssets, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandlePreviewAssetsCommandExecute) ))
456 Вызывает Commands->MapAction(ContentBrowserCommands.CreateNewFolder, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleCreateNewFolderCommandExecute) ))
460 Вызывает Commands->MapAction(ContentBrowserCommands.GoUpToParentFolder, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleGoUpToParentFolder), FCanExecuteAction::CreateSP(this, &SContentBrowser::HandleCanGoUpToParentFolder) ))
465 Вызывает Commands->MapAction(ContentBrowserCommands.SaveSelectedAsset, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleSaveAssetCommand), FCanExecuteAction::CreateSP(this, &SContentBrowser::HandleSaveAssetCommandCanExecute) ))
470 Вызывает Commands->MapAction(ContentBrowserCommands.SaveAllCurrentFolder, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleSaveAllCurrentFolderCommand) ))
474 Вызывает Commands->MapAction(ContentBrowserCommands.ResaveAllCurrentFolder, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleResaveAllCurrentFolderCommand) ))
478 Вызывает Commands->MapAction(ContentBrowserCommands.EditPath, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::EditPathCommand) ))
482 Вызывает Commands->MapAction(ContentBrowserCommands.FilterBySelection, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleFilterBySelectionCommandExecute), FCanExecuteAction::CreateSP(this, &SContentBrowser::HandleFilterBySelectionCommandCanExecute) ))
488 Перебор — for (const TSharedPtr<FUICommandInfo>& FavoriteShortcut : ContentBrowserCommands.FavoriteShortcuts)
490   Вызывает Commands->MapAction( FavoriteShortcut, FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::HandleFavoriteShortcutCommandExecute, FavoriteShortcut->GetCommandName()) ) )
499 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
500 Объявляет — TArray<FContentBrowserCommandExtender>& CommandExtenderDelegates = ContentBrowserModule.GetAllContentBrowserCommandExtenders();
502 Цикл — for (int32 i = 0; i < CommandExtenderDelegates.Num(); ++i)
504   Если (CommandExtenderDelegates[i].IsBound())
506     Вызывает CommandExtenderDelegates[i].Execute(Commands.ToSharedRef(), FOnContentBrowserGetSelection::CreateSP(this, &SContentBrowser::GetSelectionState))
510 Вызывает FInputBindingManager::Get().RegisterCommandList(FContentBrowserCommands::Get().GetContextName(), Commands.ToSharedRef())
```

<a id="sym-1017371"></a>

## SContentBrowser::UnbindCommands

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 513 · function

```
void SContentBrowser::UnbindCommands()
```

Передаёт управление Commands.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает Commands.Reset()
```

<a id="sym-1017372"></a>

## SContentBrowser::GetFavoriteFolderVisibility

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 518 · function

```
EVisibility SContentBrowser::GetFavoriteFolderVisibility() const
```

AST · строки 518–526

```
520 Если (const FContentBrowserInstanceConfig* Config = GetConstInstanceConfig())
522   Возвращает Config->bShowFavorites ? EVisibility::Visible : EVisibility::Collapsed
525 Возвращает GetDefault<UContentBrowserSettings>()->GetDisplayFavorites() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017373"></a>

## SContentBrowser::GetLockButtonVisibility

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 528 · function

```
EVisibility SContentBrowser::GetLockButtonVisibility() const
```

AST · строки 528–531

```
530 Возвращает IsLocked() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017374"></a>

## SContentBrowser::UpdateFolderFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 533 · function

```
void SContentBrowser::UpdateFolderFavorite(const TArray<FString> & FolderPaths,const FString & InFolder,EItemDropZone InPosition)
```

AST · строки 533–567

```
535 Объявляет — const FContentBrowserItemPath TargetPath(InFolder, EContentBrowserPathType::Virtual);
537 Объявляет — auto InsertOrMoveFolder = [&TargetPath, &InPosition](const FString& InPath) { const FContentBrowserItemPath ItemPath(InPath, EContentBrowserPathType::Virtual); if (ContentBrowserUtils::IsFavoriteFolder(ItemPath)) { ContentBrowserUtils::MoveFavoriteFolder(ItemPath, TargetPath, InPosition); } else { ContentBrowserUtils::InsertFavoriteFolder(ItemPath, TargetPath, InPosition); } };
551 Если (InPosition == EItemDropZone::OntoItem || InPosition == EItemDropZone::BelowItem)
553   Цикл — for (int32 Index = FolderPaths.Num() - 1; Index >= 0; --Index)
555     Вызывает InsertOrMoveFolder(FolderPaths[Index])
558 Иначе
560   Перебор — for (const FString& FolderPath : FolderPaths)
562     Вызывает InsertOrMoveFolder(FolderPath)
566 Вызывает SaveAndShowNewFolderFavorites(FolderPaths)
```

<a id="sym-1017375"></a>

## SContentBrowser::UpdateFolderFavorite::__anond82514f60202

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 538 · function

```
SContentBrowser::UpdateFolderFavorite::__anond82514f60202(const FString& InPath)
```

Лямбда AST · строки 538–548

```
537 Захват лямбды — [&TargetPath, &InPosition]
539 Объявляет — const FContentBrowserItemPath ItemPath(InPath, EContentBrowserPathType::Virtual);
540 Если (ContentBrowserUtils::IsFavoriteFolder(ItemPath))
542   Вызывает ContentBrowserUtils::MoveFavoriteFolder(ItemPath, TargetPath, InPosition)
544 Иначе
546   Вызывает ContentBrowserUtils::InsertFavoriteFolder(ItemPath, TargetPath, InPosition)
```

<a id="sym-1017376"></a>

## SContentBrowser::ToggleFolderFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 569 · function

```
void SContentBrowser::ToggleFolderFavorite(const TArray<FString> & FolderPaths)
```

AST · строки 569–587

```
571 Объявляет — TArray<FString> FolderPathsAdded;
572 Перебор — for (const FString& FolderPath : FolderPaths)
574   Объявляет — const FContentBrowserItemPath ItemPath(FolderPath, EContentBrowserPathType::Virtual);
575   Если (ContentBrowserUtils::IsFavoriteFolder(ItemPath))
577     Вызывает ContentBrowserUtils::RemoveFavoriteFolder(ItemPath)
579   Иначе
581     Вызывает ContentBrowserUtils::AddFavoriteFolder(ItemPath)
582     Вызывает FolderPathsAdded.Add(FolderPath)
586 Вызывает SaveAndShowNewFolderFavorites(FolderPathsAdded)
```

<a id="sym-1017377"></a>

## SContentBrowser::EditFolderFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 589 · function

```
void SContentBrowser::EditFolderFavorite(const FContentBrowserItemPath & InItemPath)
```

AST · строки 589–595

```
591 Если (const FContentBrowserFavoriteItem* FavoriteItem = ContentBrowserUtils::FindFavoriteFolder(InItemPath))
593   Вызывает FContentBrowserSingleton::Get().OpenEditFavoriteItemWindow(*FavoriteItem)
```

<a id="sym-1017378"></a>

## SContentBrowser::SetFilterLayout

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 597 · function

```
void SContentBrowser::SetFilterLayout(const EFilterBarLayout InFilterBarLayout) const
```

AST · строки 597–611

```
599 Если (const TSharedPtr<SFilterList>& FilterBar = LegacyContentSourceWidgets->FilterListPtr; FilterBar && LegacyContentSourceWidgets->AssetViewPtr)
601   Вызывает FilterBar->SetFilterLayout(InFilterBarLayout)
602   Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetFilterBar(FilterBar)
604 Иначе
606   Вызывает UE_LOGF(LogContentBrowser, Warning, "SetFilterLayout failed: %ls is invalid. FilterListPtr: %ls, AssetViewPtr: %ls", TEXT("SContentBrowser::SetFilterLayout"), LegacyContentSourceWidgets->FilterListPtr.IsValid() ? TEXT("Valid") : TEXT("Invalid"), LegacyContentSourceWidgets->AssetViewPtr.IsValid() ? TEXT("Valid") : TEXT("Invalid"))
```

<a id="sym-1017379"></a>

## SContentBrowser::GetFilterLayout

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 613 · function

```
EFilterBarLayout SContentBrowser::GetFilterLayout() const
```

AST · строки 613–622

```
615 Если (const TSharedPtr<SFilterList>& FilterBar = LegacyContentSourceWidgets->FilterListPtr)
617   Возвращает FilterBar->GetFilterLayout()
620 Вызывает UE_LOGF(LogContentBrowser, Warning, "GetFilterLayout: FilterListPtr is invalid, returning default layout.")
621 Возвращает EFilterBarLayout::Vertical
```

<a id="sym-1017380"></a>

## SContentBrowser::GetActiveFilterContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 624 · function

```
TSharedPtr<SWidget> SContentBrowser::GetActiveFilterContainer() const
```

AST · строки 624–633

```
626 Если (const TSharedPtr<SFilterList>& FilterBar = LegacyContentSourceWidgets->FilterListPtr)
628   Возвращает FilterBar->GetActiveFilterContainer()
631 Вызывает UE_LOGF(LogContentBrowser, Warning, "GetFilterLayout: FilterListPtr is invalid, returning nullptr.")
632 Возвращает nullptr
```

<a id="sym-1017381"></a>

## SContentBrowser::SaveAndShowNewFolderFavorites

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 635 · function

```
void SContentBrowser::SaveAndShowNewFolderFavorites(const TArray<FString> & FolderPaths)
```

AST · строки 635–656

```
638 Если (!ContentSourcesContainer->IsLegacyContentSourceActive())
640   Завершает вызов без значения
643 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, InstanceName.ToString() + TEXT(".Favorites"))
644 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->Populate()
646 Если (!FolderPaths.IsEmpty())
648   Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SetSelectedPaths(FolderPaths)
649   Если (GetFavoriteFolderVisibility() == EVisibility::Collapsed)
651     Объявляет — UContentBrowserSettings* Settings = GetMutableDefault<UContentBrowserSettings>();
652     Вызывает Settings->SetDisplayFavorites(true)
653     Вызывает Settings->SaveConfig()
```

<a id="sym-1017382"></a>

## SContentBrowser::TogglePrivateContentEdit

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 658 · function

```
void SContentBrowser::TogglePrivateContentEdit(const TArray<FString> & FolderPaths)
```

AST · строки 658–675

```
660 Перебор — for (const FString& FolderPath : FolderPaths)
662   Вызывает ensure(FContentBrowserSingleton::Get().IsFolderShowPrivateContentToggleable(FolderPath))
664   Если (FContentBrowserSingleton::Get().IsShowingPrivateContent(FolderPath))
666     Вызывает ContentBrowserUtils::RemoveShowPrivateContentFolder(FolderPath, TEXT("ContentBrowser"))
668   Иначе
670     Вызывает ContentBrowserUtils::AddShowPrivateContentFolder(FolderPath, TEXT("ContentBrowser"))
674 Вызывает OnAssetViewRefreshRequested()
```

<a id="sym-1017383"></a>

## SContentBrowser::HandleAssetViewSearchOptionsChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 677 · function

```
void SContentBrowser::HandleAssetViewSearchOptionsChanged()
```

AST · строки 677–689

```
679 Объявляет — bool bIncludeClassName = LegacyContentSourceWidgets->AssetViewPtr->IsIncludingClassNames();
680 Объявляет — bool bIncludeAssetPath = LegacyContentSourceWidgets->AssetViewPtr->IsIncludingAssetPaths();
681 Объявляет — bool bIncludeCollectionNames = LegacyContentSourceWidgets->AssetViewPtr->IsIncludingCollectionNames();
683 Вызывает TextFilter->SetIncludeClassName(bIncludeClassName)
684 Вызывает TextFilter->SetIncludeAssetPath(bIncludeAssetPath)
685 Вызывает TextFilter->SetIncludeCollectionNames(bIncludeCollectionNames)
688 Вызывает LegacyContentSourceWidgets->FilterListPtr->UpdateCustomTextFilterIncludes(bIncludeClassName, bIncludeAssetPath, bIncludeCollectionNames)
```

<a id="sym-1017384"></a>

## SContentBrowser::CreateToolBar

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 691 · function

```
TSharedRef<SWidget> SContentBrowser::CreateToolBar(const FContentBrowserConfig * Config)
```

AST · строки 691–703

```
693 Объявляет — FToolMenuContext MenuContext;
695 Объявляет — UContentBrowserToolbarMenuContext* CommonContextObject = NewObject<UContentBrowserToolbarMenuContext>();
696 Записывает в CommonContextObject->ContentBrowser значение SharedThis(this)
697 Записывает в CommonContextObject->AssetView значение LegacyContentSourceWidgets->AssetViewPtr
698 Записывает в CommonContextObject->ContentBrowserConfig значение Config
700 Вызывает MenuContext.AddObject(CommonContextObject)
702 Возвращает UToolMenus::Get()->GenerateWidget("ContentBrowser.ToolBar", MenuContext)
```

<a id="sym-1017385"></a>

## SContentBrowser::CreateNavigationToolBar

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 705 · function

```
TSharedRef<SWidget> SContentBrowser::CreateNavigationToolBar(const FContentBrowserConfig * Config)
```

AST · строки 705–717

```
707 Объявляет — FToolMenuContext MenuContext;
709 Объявляет — UContentBrowserToolbarMenuContext* CommonContextObject = NewObject<UContentBrowserToolbarMenuContext>();
710 Записывает в CommonContextObject->ContentBrowser значение SharedThis(this)
711 Записывает в CommonContextObject->AssetView значение LegacyContentSourceWidgets->AssetViewPtr
712 Записывает в CommonContextObject->ContentBrowserConfig значение Config
714 Вызывает MenuContext.AddObject(CommonContextObject)
716 Возвращает UToolMenus::Get()->GenerateWidget("ContentBrowser.NavigationBar", MenuContext)
```

<a id="sym-1017386"></a>

## SContentBrowser::CreateLockButton

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 719 · function

```
TSharedRef<SWidget> SContentBrowser::CreateLockButton(const FContentBrowserConfig * Config)
```

AST · строки 719–738

```
721 Если (Config == nullptr || Config->bCanShowLockButton)
723   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests.")) .OnClicked(this, &SContentBrowser::ToggleLockClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserLock"))) .Visibility(this, &SContentBrowser::GetLockButtonVisibility) [ SNew(SImage) .Image(this, &SContentBrowser::GetLockIconBrush) .ColorAndOpacity(FSlateColor::UseStyle()) ]
737 Возвращает SNullWidget::NullWidget
```

<a id="sym-1017387"></a>

## SContentBrowser::OnFilterBarLayoutChanging

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 740 · function

```
void SContentBrowser::OnFilterBarLayoutChanging(EFilterBarLayout NewLayout)
```

AST · строки 740–993

```
742 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
744   Объявляет — using namespace UE::ContentBrowser::Private;
747   Объявляет — static FName HorizontalFilterViewTagName = "HorizontalFilterView";
748   Объявляет — static FName VerticalFilterViewTagName = "VerticalFilterView";
750   Если (NewLayout == EFilterBarLayout::Horizontal)
752     Объявляет — const int32 FoundVerticalFilterViewSlotIndex = UE::Editor::ContentBrowser::Private::FindSlotByWidgetTag( LegacyContentSourceWidgets->PathAssetSplitterPtr.ToSharedRef(), VerticalFilterViewTagName);
757     Если (FoundVerticalFilterViewSlotIndex != INDEX_NONE)
759       Вызывает LegacyContentSourceWidgets->PathAssetSplitterPtr->RemoveAt(FoundVerticalFilterViewSlotIndex)
762   Иначе
764     Объявляет — const int32 HorizontalFilterViewSlotIndex = UE::Editor::ContentBrowser::Private::FindSlotByWidgetTag( LegacyContentSourceWidgets->PathAssetSplitterPtr.ToSharedRef(), HorizontalFilterViewTagName);
769     Если (HorizontalFilterViewSlotIndex != INDEX_NONE)
771       Вызывает LegacyContentSourceWidgets->PathAssetSplitterPtr->RemoveAt(HorizontalFilterViewSlotIndex)
775     Объявляет — const int32 FoundVerticalFilterViewSlotIndex = UE::Editor::ContentBrowser::Private::FindSlotByWidgetTag( LegacyContentSourceWidgets->PathAssetSplitterPtr.ToSharedRef(), VerticalFilterViewTagName);
780     Если (FoundVerticalFilterViewSlotIndex != INDEX_NONE)
782       Вызывает LegacyContentSourceWidgets->PathAssetSplitterPtr->RemoveAt(FoundVerticalFilterViewSlotIndex)
785     Объявляет — constexpr int32 DesiredVerticalFilterViewSlotIndex = 1;
787     Операция — LegacyContentSourceWidgets->PathAssetSplitterPtr->AddSlot(DesiredVerticalFilterViewSlotIndex) .MinSize(95.0f) .Resizable(true) .SizeRule(SSplitter::SizeToContent) .OnSlotResized(this, &SContentBrowser::OnFilterBoxColumnResized) [ // Vertical Filter View SNew(SBox) .Tag(VerticalFilterViewTagName) .WidthOverride(this, &SContentBrowser::GetFilterViewBoxWidthOverride) // Don't take up space when there are no filters .Visibility_Lambda([this] { return LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .Padding(0.0f, 2.0f) .AutoHeight() [ SNew(SBorder) .BorderImage(FContentBrowserStyle::Get().GetBrush("ContentBrowser.VerticalFilterViewHeaderBrush")) .Padding(FContentBrowserStyle::Get().GetMargin("ContentBrowser.VerticalFilterViewHeaderPadding")) .Content() [ // Enforce widget height SNew(SBox) .HeightOverride(FContentBrowserStyle::Get().GetFloat("ContentBrowser.VerticalFilterViewHeaderTextHeight")) .Padding(0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FilterListVerticalHeader", "Filters")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] ] ] // Filter List + SVerticalBox::Slot() .Padding(0.0f) .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FContentBrowserStyle::Get().GetBrush("ContentBrowser.VerticalFilterViewBodyBrush")) .Padding(0.0f) [ LegacyContentSourceWidgets->FilterListPtr.ToSharedRef() ] ] ] ]
845 Иначе
847   Объявляет — const FOptionalSize SearchBoxDesiredWidth = 500.0f;
848   Объявляет — constexpr float SearchBoxMaxWidth = 0.0f;
850   Если (NewLayout == EFilterBarLayout::Horizontal)
852     Объявляет — TSharedPtr<SHorizontalBox> SearchBoxSlot = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding(6, 4, 2, 0) [ FilterComboButton.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Top) .Padding(0, 4, 0, 0) [ SNew(SBox) .VAlign(VAlign_Center) .WidthOverride(SearchBoxDesiredWidth) [ LegacyContentSourceWidgets->SearchBoxPtr.ToSharedRef() ] ];
879     Вызывает LegacyContentSourceWidgets->FilterListPtr->AddWidgetToCurrentLayout(SearchBoxSlot.ToSharedRef())
881     Вызывает LegacyContentSourceWidgets->AssetViewBorder->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f) .AutoHeight() [ LegacyContentSourceWidgets->FilterListPtr.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0, 0) [ LegacyContentSourceWidgets->AssetViewPtr.ToSharedRef() ] )
900   Иначе
902     Вызывает LegacyContentSourceWidgets->AssetViewBorder->SetContent( SNew(SSplitter) .PhysicalSplitterHandleSize(2.0f) /* Filters in an SScrollBox */ + SSplitter::Slot() .MinSize(95.f) .Resizable(true) .SizeRule(SSplitter::SizeToContent) .OnSlotResized(this, &SContentBrowser::OnFilterBoxColumnResized) [ SNew(SBox) .WidthOverride(this, &SContentBrowser::GetFilterViewBoxWidthOverride) // Don't take up space when there are no filters .Visibility_Lambda([this] { return LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .Padding(0.0f, 2.0f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(FMargin(8.0f, 6.0f)) .Content() [ SNew(STextBlock) .Text(LOCTEXT("FilterListVerticalHeader", "Filters")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] ] // Filter List + SVerticalBox::Slot() .Padding(0.0f) .FillHeight(1.0f) [ LegacyContentSourceWidgets->FilterListPtr.ToSharedRef() ] ] ] + SSplitter::Slot() .Value(0.88f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(6, 4, 0, 0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ FilterComboButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(SearchBoxMaxWidth) [ SNew(SBox) .VAlign(VAlign_Center) .WidthOverride(SearchBoxDesiredWidth) [ LegacyContentSourceWidgets->SearchBoxPtr.ToSharedRef() ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0, 0) [ LegacyContentSourceWidgets->AssetViewPtr.ToSharedRef() ] ] )
```

<a id="sym-1017388"></a>

## SContentBrowser::OnFilterBarLayoutChanging::__anond82514f60302

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 799 · function

```
SContentBrowser::OnFilterBarLayoutChanging::__anond82514f60302
```

Лямбда AST · строки 799–801

```
798 Захват лямбды — [this]
800 Возвращает LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017389"></a>

## SContentBrowser::OnFilterBarLayoutChanging::__anond82514f60402

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 918 · function

```
SContentBrowser::OnFilterBarLayoutChanging::__anond82514f60402
```

Лямбда AST · строки 918–920

```
917 Захват лямбды — [this]
919 Возвращает LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017390"></a>

## SContentBrowser::CreateAssetView

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 995 · function

```
TSharedRef<SWidget> SContentBrowser::CreateAssetView(const FContentBrowserConfig * Config)
```

AST с фрагментами · строки 995–1106

```
998 Записывает в LegacyContentSourceWidgets->FilterListPtr значение SNew(SFilterList) .CommandList(Commands) .OnFilterChanged(this, &SContentBrowser::OnFilterChanged) .Visibility((Config != nullptr ? Config->bCanShowFilters : true) ? EVisibility::Visible : EVisibility::Collapsed) .FrontendFilters(FrontendFilters) .FilterBarIdentifier(InstanceName) .FilterBarLayout(EFilterBarLayout::Vertical) .CanChangeOrientation(true) .OnFilterBarLayoutChanging(this, &SContentBrowser::OnFilterBarLayoutChanging) .UseSharedSettings(true) .CreateTextFilter(SFilterList::FCreateTextFilter::CreateSPLambda(this, [this] { TSharedPtr<FFrontendFilter_CustomText> NewFilter = MakeShared<FFrontendFilter_CustomText>(); // Make sure the new filter has the right search options from the AssetView. We only have to set it once, SFilterList handles syncing it on change NewFilter->UpdateCustomTextFilterIncludes(LegacyContentSourceWidgets->AssetViewPtr->IsIncludingClassNames(), LegacyContentSourceWidgets->AssetViewPtr->IsIncludingAssetPaths(), LegacyContentSourceWidgets->AssetViewPtr->IsIncludingCollectionNames()); return NewFilter; })) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserFilters")))
1022 Записывает в FilterComboButton значение SFilterList::MakeAddFilterButton(LegacyContentSourceWidgets->FilterListPtr.ToSharedRef())
1023 Объявляет — TSharedPtr<ISlateMetaData> FilterComboButtonMetaData = MakeShared<FTagMetaData>(TEXT("ContentBrowserFiltersCombo"));
1024 Вызывает FilterComboButton->AddMetadata(FilterComboButtonMetaData.ToSharedRef())
1025 Вызывает FilterComboButton->SetVisibility((Config != nullptr ? Config->bCanShowFilters : true) ? EVisibility::Visible : EVisibility::Collapsed)
1027 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetFilterBar(LegacyContentSourceWidgets->FilterListPtr)
1030 Вложенное определение — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS
1039 Объявляет — TSharedPtr<SWidget> SearchOverrideToggleWidget;
1040 Если (LegacyContentSourceWidgets->AssetSearchOverrideInstance.IsValid())
1042   Записывает в SearchOverrideToggleWidget значение LegacyContentSourceWidgets->AssetSearchOverrideInstance->GetOverrideModeToggleWidget()
1044 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS LegacyContentSourceWidgets->SearchBoxPtr = SNew(SAssetSearchBox) .SuggestionListPlacement(EMenuPlacement::MenuPlacement_AboveAnchor) // Avoid showing suggestion on filtered content browser results... .HintText(this, &SContentBrowser::GetSearchAssetsHintText) .ShowSearchHistory(true) .OnTextChanged(this, &SContentBrowser::OnSearchBoxChanged) .OnTextCommitted(this, &SContentBrowser::OnSearchBoxCommitted) .OnKeyDownHandler(this, &SContentBrowser::OnSearchKeyDown) .OnSaveSearchClicked(this, &SContentBrowser::OnSaveSearchButtonClicked) .OnAssetSearchBoxSuggestionFilter(this, &SContentBrowser::OnAssetSearchSuggestionFilter) .OnAssetSearchBoxSuggestionChosen(this, &SContentBrowser::OnAssetSearchSuggestionChosen) .DelayChangeNotificationsWhileTyping(true) .ExtraWidget(SearchOverrideToggleWidget) .Visibility((Config != nullptr ? Config->bCanShowAssetSearch : true) ? EVisibility::Visible : EVisibility::Collapsed) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserSearchAssets")));
1061 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1063   Записывает в LegacyContentSourceWidgets->NavigationBar значение SNew(SNavigationBar) .BreadcrumbButtonContentPadding(FMargin(2, 0, 2, -1)) // This ensures proper vertical alignment of the text to fit the 24px height of the toolbar .OnPathClicked(this, &SContentBrowser::OnPathClicked) .GetPathMenuContent(this, &SContentBrowser::OnGetCrumbDelimiterContent) .GetComboOptions(this, &SContentBrowser::GetRecentPaths) .OnNavigateToPath(this, &SContentBrowser::OnNavigateToPath) .OnCompletePrefix(this, &SContentBrowser::OnCompletePathPrefix) .OnGetEditPathAsText(this, &SContentBrowser::OnGetEditPathAsText) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserPath")))
1078 Объявляет — const FMargin AssetViewPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FMargin(2.0f, 0.0f, 2.0f, 0.0f) : FMargin(2.0f, 2.0f, 2.0f, 0.0f);
1083 Записывает в LegacyContentSourceWidgets->AssetViewBorder значение SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(AssetViewPadding) [ #if UE_SLATE_WITH_DYNAMIC_INVALIDATION SNew(SInvalidationPanel) .UseDynamicInvalidation(true) [ #endif SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0, 0) [ LegacyContentSourceWidgets->AssetViewPtr.ToSharedRef() ] #if UE_SLATE_WITH_DYNAMIC_INVALIDATION ] #endif ]
1105 Возвращает LegacyContentSourceWidgets->AssetViewBorder.ToSharedRef()
```

<a id="sym-1017391"></a>

## SContentBrowser::CreateAssetView::__anond82514f60502

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1009 · function

```
SContentBrowser::CreateAssetView::__anond82514f60502
```

Лямбда AST · строки 1009–1018

```
1008 Захват лямбды — [this]
1010 Объявляет — TSharedPtr<FFrontendFilter_CustomText> NewFilter = MakeShared<FFrontendFilter_CustomText>();
1013 Вызывает NewFilter->UpdateCustomTextFilterIncludes(LegacyContentSourceWidgets->AssetViewPtr->IsIncludingClassNames(), LegacyContentSourceWidgets->AssetViewPtr->IsIncludingAssetPaths(), LegacyContentSourceWidgets->AssetViewPtr->IsIncludingCollectionNames())
1017 Возвращает NewFilter
```

<a id="sym-1017392"></a>

## SContentBrowser::AddSlotForCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1108 · function

```
SContentBrowser::FCollectionSource & SContentBrowser::AddSlotForCollectionContainer(int32 Index,const TSharedRef<ICollectionContainer> & CollectionContainer)
```

Границы Ctags · строки 1108–1163

```
1110 Если (Index == INDEX_NONE)
1112   Записывает в Index значение CollectionSources.Num()
1115 Объявляет — const TUniquePtr<FCollectionSource>& CollectionSource = CollectionSources.EmplaceAt_GetRef(Index, new FCollectionSource(*this, CollectionContainer));
1117 Объявляет — const int32 SlotIndex = LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots + Index;
1118 Объявляет — SSplitter* Splitter = nullptr;
1119 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1121   Вызывает LegacyContentSourceWidgets->SourceTreePtr->AddSlot(SlotIndex) .AreaWidget(CreateCollectionsView(*CollectionSource)) .Size(0.4f)
1125   Записывает в Splitter значение LegacyContentSourceWidgets->SourceTreePtr->GetSplitter().Get()
1127 Иначе
1129   Объявляет — const float SourceTreeHeaderHeightMin = 26.0f + 3.0f;
1131   Объявляет — const TSharedRef<UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea> CollectionArea = CreateCollectionsView(*CollectionSource);
1133   Операция — LegacyContentSourceWidgets->PathFavoriteSplitterPtr->AddSlot(SlotIndex) .SizeRule_Lambda([CollectionArea]() { // Make sure the area is expanded return CollectionArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; }) .MinSize(SourceTreeHeaderHeightMin) .Value(0.4f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ CollectionArea ] ]
1150   Записывает в Splitter значение LegacyContentSourceWidgets->PathFavoriteSplitterPtr.Get()
1153 Объявляет — FString Key, Filename;
1154 Вызывает GetSourceTreeSplitterSlotSizeSettingKeyAndFilename(SlotIndex, Key, Filename)
1156 Объявляет — float SplitterSize = Splitter->SlotAt(SlotIndex).GetSizeValue();
1157 Вызывает GConfig->GetFloat(*SettingsIniSection, *Key, SplitterSize, Filename)
1158 Вызывает Splitter->SlotAt(SlotIndex).SetSizeValue(SplitterSize)
1160 Вызывает CollectionSource->LoadSettings(InstanceName)
1162 Возвращает *CollectionSource
```

<a id="sym-1017393"></a>

## SContentBrowser::AddSlotForCollectionContainer::__anond82514f60602

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1135 · function

```
SContentBrowser::AddSlotForCollectionContainer::__anond82514f60602()
```

Лямбда AST · строки 1135–1138

```
1134 Захват лямбды — [CollectionArea]
1137 Возвращает CollectionArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1017394"></a>

## SContentBrowser::RemoveSlotForCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1165 · function

```
void SContentBrowser::RemoveSlotForCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 1165–1196

```
1167 Объявляет — int32 Index = CollectionSources.IndexOfByPredicate([&CollectionContainer](const TUniquePtr<FCollectionSource>& CollectionSource) { return CollectionSource->GetCollectionContainer() == CollectionContainer; });
1171 Если (ensure(Index != INDEX_NONE))
1173   Вызывает CollectionSources[Index]->SaveSettings(InstanceName)
1175   Объявляет — const int32 SlotIndex = LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots + Index;
1176   Объявляет — SSplitter& Splitter = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? *LegacyContentSourceWidgets->SourceTreePtr->GetSplitter() : *LegacyContentSourceWidgets->PathFavoriteSplitterPtr;
1179   Объявляет — FString Key, Filename;
1180   Вызывает GetSourceTreeSplitterSlotSizeSettingKeyAndFilename(SlotIndex, Key, Filename)
1182   Объявляет — float SplitterSize = Splitter.SlotAt(SlotIndex).GetSizeValue();
1183   Вызывает GConfig->SetFloat(*SettingsIniSection, *Key, SplitterSize, Filename)
1185   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1187     Вызывает LegacyContentSourceWidgets->SourceTreePtr->RemoveSlotAt(SlotIndex)
1189   Иначе
1191     Вызывает Splitter.RemoveAt(SlotIndex)
1194   Вызывает CollectionSources.RemoveAt(Index)
```

<a id="sym-1017395"></a>

## SContentBrowser::RemoveSlotForCollectionContainer::__anond82514f60702

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1168 · function

```
SContentBrowser::RemoveSlotForCollectionContainer::__anond82514f60702(const TUniquePtr<FCollectionSource>& CollectionSource)
```

Лямбда AST · строки 1168–1170

```
1167 Захват лямбды — [&CollectionContainer]
1169 Возвращает CollectionSource->GetCollectionContainer() == CollectionContainer
```

<a id="sym-1017396"></a>

## SContentBrowser::SetFavoritesExpanded

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1198 · function

```
void SContentBrowser::SetFavoritesExpanded(bool bExpanded)
```

AST · строки 1198–1205

```
1200 Если (FContentBrowserInstanceConfig* EditorConfig = GetMutableInstanceConfig())
1202   Записывает в EditorConfig->bFavoritesExpanded значение bExpanded
1203   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
```

<a id="sym-1017397"></a>

## SContentBrowser::CreateFavoritesView

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1207 · function

```
TSharedRef<SWidget> SContentBrowser::CreateFavoritesView(const FContentBrowserConfig * Config)
```

AST · строки 1207–1239

```
1209 Вызывает SAssignNew(LegacyContentSourceWidgets->FavoritePathViewPtr, SFavoritePathView) .OnItemSelectionChanged(this, &SContentBrowser::OnItemSelectionChanged, EContentBrowserViewContext::FavoriteView) .OnGetItemContextMenu(this, &SContentBrowser::GetItemContextMenu, EContentBrowserViewContext::FavoriteView) .FocusSearchBoxWhenOpened(false) .ShowTreeTitle(false) .ShowSeparator(false) .AllowClassesFolder(true) .CanShowDevelopersFolder(true) .OwningContentBrowserName(InstanceName) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserFavorites"))) .ExternalSearch(FavoritesSearch)
1221 Объявляет — TSharedRef<UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea> ViewWidget = SAssignNew( FavoritesArea, UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea, "Favorites", FavoritesSearch, LegacyContentSourceWidgets->FavoritePathViewPtr.ToSharedRef()) .Label(LOCTEXT("Favorites", "Favorites")) .Visibility(this, &SContentBrowser::GetFavoriteFolderVisibility) .OnExpansionChanged(this, &SContentBrowser::SetFavoritesExpanded) .IsEmpty_Lambda([PathView = LegacyContentSourceWidgets->FavoritePathViewPtr] { return PathView->IsEmpty(); }) .EmptyBodyLabel(LOCTEXT("FavoritesEmpty", "Right click a folder to add it to your favorites."));
1237 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SetOnFolderFavoriteUpdated(SFavoritePathView::FOnFolderFavoriteUpdated::CreateSP(this, &SContentBrowser::UpdateFolderFavorite))
1238 Возвращает ViewWidget
```

<a id="sym-1017398"></a>

## SContentBrowser::CreateFavoritesView::__anond82514f60802

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1232 · function

```
SContentBrowser::CreateFavoritesView::__anond82514f60802
```

Лямбда AST · строки 1232–1234

```
1231 Захват лямбды — [PathView = LegacyContentSourceWidgets->FavoritePathViewPtr]
1233 Возвращает PathView->IsEmpty()
```

<a id="sym-1017399"></a>

## SContentBrowser::SetPathViewExpanded

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1241 · function

```
void SContentBrowser::SetPathViewExpanded(bool bExpanded)
```

AST · строки 1241–1248

```
1243 Если (FContentBrowserInstanceConfig* EditorConfig = GetMutableInstanceConfig())
1245   Записывает в EditorConfig->PathView.bExpanded значение bExpanded
1246   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
```

<a id="sym-1017400"></a>

## SContentBrowser::CreatePathView

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1250 · function

```
TSharedRef<SWidget> SContentBrowser::CreatePathView(const FContentBrowserConfig * Config)
```

AST · строки 1250–1282

```
1252 Вызывает SAssignNew(LegacyContentSourceWidgets->PathViewPtr, SPathView) .OnItemSelectionChanged(this, &SContentBrowser::OnItemSelectionChanged, EContentBrowserViewContext::PathView) .OnGetItemContextMenu(this, &SContentBrowser::GetItemContextMenu, EContentBrowserViewContext::PathView) .FocusSearchBoxWhenOpened(false) .ShowTreeTitle(false) .ShowSeparator(false) .ShowRedirectors(MakeAttributeSPLambda(this, [this]() { return ContentBrowserUtils::ShouldShowRedirectors(LegacyContentSourceWidgets->FilterListPtr); })) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserSources"))) .ExternalSearch(SourcesSearch) .PluginPathFilters(PluginPathFilters) .OwningContentBrowserName(InstanceName) .AllowClassesFolder(Config != nullptr ? Config->bCanShowClasses : true) .CanShowDevelopersFolder(Config != nullptr ? Config->bCanShowDevelopersFolder : true) .ShadowBoxStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBoxStyle>("ScrollBoxNoShadow")) .bEnableShadowBoxStyle(true)
1268 Объявляет — TSharedRef<UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea> ViewWidget = SAssignNew( PathArea, UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea, "Path", SourcesSearch, LegacyContentSourceWidgets->PathViewPtr.ToSharedRef()) .Label(FText::FromString(FApp::GetProjectName())) .ExpandedByDefault(true) // The path area, unlike the favorites and collection areas, are expanded by default (unless overridden) .OnExpansionChanged(this, &SContentBrowser::SetPathViewExpanded) .ShadowBoxStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBorderStyle>("ScrollBorderNoShadow")) .bEnableShadowBoxStyle(true);
1281 Возвращает ViewWidget
```

<a id="sym-1017401"></a>

## SContentBrowser::CreatePathView::__anond82514f60902

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1258 · function

```
SContentBrowser::CreatePathView::__anond82514f60902()
```

Лямбда AST · строки 1258–1258

```
1258 Захват лямбды — [this]
1258 Возвращает ContentBrowserUtils::ShouldShowRedirectors(LegacyContentSourceWidgets->FilterListPtr)
```

<a id="sym-1017402"></a>

## SContentBrowser::CreateCollectionsView

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1284 · function

```
TSharedRef<UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea> SContentBrowser::CreateCollectionsView(FCollectionSource & CollectionSource)
```

AST · строки 1284–1344

```
1286 Возвращает SAssignNew( CollectionSource.CollectionArea, UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea, "Collection", CollectionSource.CollectionSearch, CollectionSource.CollectionViewPtr.ToSharedRef()) .Label(CollectionSource.GetCollectionContainer()->GetCollectionSource()->GetTitle()) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddCollectionButtonTooltip", "Add a collection.")) .OnClicked(FOnClicked::CreateSPLambda(this, [this, CollectionContainer = CollectionSource.GetCollectionContainer()]() { for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources) { if (CollectionSource->GetCollectionContainer() == CollectionContainer) { CollectionSource->CollectionArea->SetExpanded(true); CollectionSource->CollectionViewPtr->MakeAddCollectionMenu(SharedThis(this)); break; } } return FReply::Handled(); })) .ContentPadding(FMargin(1, 0)) .Visibility_Lambda([CollectionContainer = CollectionSource.GetCollectionContainer()]() { return !CollectionContainer->IsReadOnly(ECollectionShareType::CST_All) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] .IsEmpty_Lambda([CollectionView = CollectionSource.CollectionViewPtr] { return CollectionView->IsEmpty(); }) .EmptyBodyLabel_Lambda([CollectionContainer = CollectionSource.GetCollectionContainer()]() { if (CollectionContainer->IsReadOnly(ECollectionShareType::CST_All)) { return LOCTEXT("CollectionsEmptyAndReadOnly", "No collections found."); } else { return LOCTEXT("CollectionsEmpty", "Click the <img src=\"Icons.PlusCircle\"/> in the section header to create a collection."); } })
```

<a id="sym-1017403"></a>

## SContentBrowser::CreateCollectionsView::__anond82514f60a02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1307 · function

```
SContentBrowser::CreateCollectionsView::__anond82514f60a02()
```

Лямбда AST · строки 1307–1319

```
1306 Захват лямбды — [this, CollectionContainer = CollectionSource.GetCollectionContainer()]
1308 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
1310   Если (CollectionSource->GetCollectionContainer() == CollectionContainer)
1312     Вызывает CollectionSource->CollectionArea->SetExpanded(true)
1313     Вызывает CollectionSource->CollectionViewPtr->MakeAddCollectionMenu(SharedThis(this))
1314     Выходит из ближайшего цикла или switch — break;
1318 Возвращает FReply::Handled()
```

<a id="sym-1017404"></a>

## SContentBrowser::CreateCollectionsView::__anond82514f60b02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1321 · function

```
SContentBrowser::CreateCollectionsView::__anond82514f60b02()
```

Лямбда AST · строки 1321–1321

```
1321 Захват лямбды — [CollectionContainer = CollectionSource.GetCollectionContainer()]
1321 Возвращает !CollectionContainer->IsReadOnly(ECollectionShareType::CST_All) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017405"></a>

## SContentBrowser::CreateCollectionsView::__anond82514f60c02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1330 · function

```
SContentBrowser::CreateCollectionsView::__anond82514f60c02
```

Лямбда AST · строки 1330–1332

```
1329 Захват лямбды — [CollectionView = CollectionSource.CollectionViewPtr]
1331 Возвращает CollectionView->IsEmpty()
```

<a id="sym-1017406"></a>

## SContentBrowser::CreateCollectionsView::__anond82514f60d02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1334 · function

```
SContentBrowser::CreateCollectionsView::__anond82514f60d02()
```

Лямбда AST · строки 1334–1343

```
1333 Захват лямбды — [CollectionContainer = CollectionSource.GetCollectionContainer()]
1335 Если (CollectionContainer->IsReadOnly(ECollectionShareType::CST_All))
1337   Возвращает LOCTEXT("CollectionsEmptyAndReadOnly", "No collections found.")
1339 Иначе
1341   Возвращает LOCTEXT("CollectionsEmpty", "Click the <img src=\"Icons.PlusCircle\"/> in the section header to create a collection.")
```

<a id="sym-1017407"></a>

## SContentBrowser::CreateDrawerDockButton

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1346 · function

```
TSharedRef<SWidget> SContentBrowser::CreateDrawerDockButton(const FContentBrowserConfig * Config)
```

AST · строки 1346–1378

```
1348 Если (bIsDrawer)
1350   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DockInLayout_Tooltip", "Docks this content browser in the current layout, copying all settings from the drawer.\nThe drawer will still be usable as a temporary browser.")) .OnClicked(this, &SContentBrowser::DockInLayoutClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DockInLayout", "Dock in Layout")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
1377 Возвращает SNullWidget::NullWidget
```

<a id="sym-1017408"></a>

## SContentBrowser::ExtendViewOptionsMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1380 · function

```
void SContentBrowser::ExtendViewOptionsMenu(const FContentBrowserConfig * Config)
```

AST · строки 1380–1455

```
1382 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetViewOptions");
1384 Объявляет — const bool bShowLockButton = Config == nullptr || Config->bCanShowLockButton;
1385 Объявляет — const bool bShowSourcesView = Config == nullptr || Config->bUseSourcesView;
1387 Если (!bShowLockButton && !bShowSourcesView)
1389   Завершает вызов без значения
1392 Вызывает Menu->AddDynamicSection("ContentBrowserViewOptionsSection", FNewToolMenuDelegate::CreateLambda( [bShowLockButton, bShowSourcesView](UToolMenu* InMenu) { if (UContentBrowserAssetViewContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetViewContextMenuContext>()) { if (TSharedPtr<SContentBrowser> ContentBrowser = Context->OwningContentBrowser.Pin()) { if (bShowLockButton) { if (UE::Editor::ContentBrowser::IsNewStyleEnabled()) { FToolMenuSection& Section = InMenu->FindOrAddSection("Manage"); Section.AddMenuEntry( "ToggleLock", TAttribute<FText>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockMenuText), LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests."), TAttribute<FSlateIcon>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockIcon), FUIAction( FExecuteAction::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { ContentBrowser.Pin()->ToggleLockClicked(); }) ) ); } else { FToolMenuSection& Section = InMenu->AddSection("Locking", LOCTEXT("LockingMenuHeader", "Locking"), FToolMenuInsert("AssetViewType", EToolMenuInsertType::After)); Section.AddMenuEntry( "ToggleLock", TAttribute<FText>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockMenuText), LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests."), TAttribute<FSlateIcon>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockIcon), FUIAction( FExecuteAction::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { ContentBrowser.Pin()->ToggleLockClicked(); }) ) ); } } if (bShowSourcesView) { FToolMenuSection& Section = InMenu->FindOrAddSection(UE::Editor::ContentBrowser::IsNewStyleEnabled() ? "Show" : "View"); Section.AddMenuEntry( "ToggleSources", UE::Editor::ContentBrowser::IsNewStyleEnabled() ? LOCTEXT("ToggleSourcesView_NewStyle", "Sources Panel") : LOCTEXT("ToggleSourcesView", "Show Sources Panel"), LOCTEXT("ToggleSourcesView_Tooltip", "Show or hide the sources panel"), TAttribute<FSlateIcon>(), FUIAction( FExecuteAction::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { ContentBrowser.Pin()->SourcesViewExpandClicked(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { return ContentBrowser.Pin()->bSourcesViewExpanded; })), EUserInterfaceActionType::ToggleButton ) .InsertPosition = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FToolMenuInsert(NAME_None, EToolMenuInsertType::First) : FToolMenuInsert(); } } } } ))
```

<a id="sym-1017409"></a>

## SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1395 · function

```
SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02(UToolMenu* InMenu)
```

Лямбда AST · строки 1395–1453

```
1394 Захват лямбды — [bShowLockButton, bShowSourcesView]
1396 Если (UContentBrowserAssetViewContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetViewContextMenuContext>())
1398   Если (TSharedPtr<SContentBrowser> ContentBrowser = Context->OwningContentBrowser.Pin())
1400     Если (bShowLockButton)
1402       Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1404         Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Manage");
1405         Вызывает Section.AddMenuEntry( "ToggleLock", TAttribute<FText>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockMenuText), LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests."), TAttribute<FSlateIcon>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockIcon), FUIAction( FExecuteAction::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { ContentBrowser.Pin()->ToggleLockClicked(); }) ) )
1415       Иначе
1417         Объявляет — FToolMenuSection& Section = InMenu->AddSection("Locking", LOCTEXT("LockingMenuHeader", "Locking"), FToolMenuInsert("AssetViewType", EToolMenuInsertType::After));
1418         Вызывает Section.AddMenuEntry( "ToggleLock", TAttribute<FText>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockMenuText), LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests."), TAttribute<FSlateIcon>(ContentBrowser.ToSharedRef(), &SContentBrowser::GetLockIcon), FUIAction( FExecuteAction::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { ContentBrowser.Pin()->ToggleLockClicked(); }) ) )
1430     Если (bShowSourcesView)
1432       Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(UE::Editor::ContentBrowser::IsNewStyleEnabled() ? "Show" : "View");
1433       Записывает в Section.AddMenuEntry( "ToggleSources", UE::Editor::ContentBrowser::IsNewStyleEnabled() ? LOCTEXT("ToggleSourcesView_NewStyle", "Sources Panel") : LOCTEXT("ToggleSourcesView", "Show Sources Panel"), LOCTEXT("ToggleSourcesView_Tooltip", "Show or hide the sources panel"), TAttribute<FSlateIcon>(), FUIAction( FExecuteAction::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { ContentBrowser.Pin()->SourcesViewExpandClicked(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([ContentBrowser = Context->OwningContentBrowser]() { return ContentBrowser.Pin()->bSourcesViewExpanded; })), EUserInterfaceActionType::ToggleButton ) .InsertPosition значение UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FToolMenuInsert(NAME_None, EToolMenuInsertType::First) : FToolMenuInsert()
```

<a id="sym-1017410"></a>

## SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f60f02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1411 · function

```
SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f60f02()
```

Лямбда AST · строки 1411–1411

```
1411 Захват лямбды — [ContentBrowser = Context->OwningContentBrowser]
1411 Вызывает ContentBrowser.Pin()->ToggleLockClicked()
```

<a id="sym-1017411"></a>

## SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f61002

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1424 · function

```
SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f61002()
```

Лямбда AST · строки 1424–1424

```
1424 Захват лямбды — [ContentBrowser = Context->OwningContentBrowser]
1424 Вызывает ContentBrowser.Pin()->ToggleLockClicked()
```

<a id="sym-1017412"></a>

## SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f61102

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1441 · function

```
SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f61102()
```

Лямбда AST · строки 1441–1441

```
1441 Захват лямбды — [ContentBrowser = Context->OwningContentBrowser]
1441 Вызывает ContentBrowser.Pin()->SourcesViewExpandClicked()
```

<a id="sym-1017413"></a>

## SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f61202

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1443 · function

```
SContentBrowser::ExtendViewOptionsMenu::__anond82514f60e02::__anond82514f61202()
```

Лямбда AST · строки 1443–1443

```
1443 Захват лямбды — [ContentBrowser = Context->OwningContentBrowser]
1443 Возвращает ContentBrowser.Pin()->bSourcesViewExpanded
```

<a id="sym-1017414"></a>

## SContentBrowser::GetFavoritesAreaSizeRule

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1457 · function

```
SSplitter::ESizeRule SContentBrowser::GetFavoritesAreaSizeRule() const
```

AST · строки 1457–1461

```
1460 Возвращает FavoritesArea->IsExpanded() && GetFavoriteFolderVisibility() == EVisibility::Visible ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1017415"></a>

## SContentBrowser::GetPathAreaSizeRule

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1463 · function

```
SSplitter::ESizeRule SContentBrowser::GetPathAreaSizeRule() const
```

AST · строки 1463–1466

```
1465 Возвращает PathArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1017416"></a>

## SContentBrowser::OnPathViewBoxColumnResized

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1468 · function

```
void SContentBrowser::OnPathViewBoxColumnResized(float InSize)
```

Выполняет присваивание PathViewBoxWidth из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1468–1471

```
1470 Записывает в PathViewBoxWidth значение InSize
```

<a id="sym-1017417"></a>

## SContentBrowser::GetPathViewBoxWidthOverride

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1473 · function

```
FOptionalSize SContentBrowser::GetPathViewBoxWidthOverride() const
```

Возвращает результат FOptionalSize с аргументами PathViewBoxWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает FOptionalSize(PathViewBoxWidth)
```

<a id="sym-1017418"></a>

## SContentBrowser::OnFilterBoxColumnResized

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1478 · function

```
void SContentBrowser::OnFilterBoxColumnResized(float InSize)
```

Выполняет присваивание FilterBoxWidth из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1478–1481

```
1480 Записывает в FilterBoxWidth значение InSize
```

<a id="sym-1017419"></a>

## SContentBrowser::GetFilterViewBoxWidthOverride

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1483 · function

```
FOptionalSize SContentBrowser::GetFilterViewBoxWidthOverride() const
```

Возвращает результат FOptionalSize с аргументами FilterBoxWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1486

```
1485 Возвращает FOptionalSize(FilterBoxWidth)
```

<a id="sym-1017420"></a>

## SContentBrowser::GetFavoritesAreaMinSize

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1488 · function

```
float SContentBrowser::GetFavoritesAreaMinSize() const
```

AST · строки 1488–1496

```
1490 Объявляет — static const float SourceTreeHeaderHeightMin = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? 36.0f : 26.0f + 3.0f;
1495 Возвращает GetFavoriteFolderVisibility() == EVisibility::Visible ? SourceTreeHeaderHeightMin : 0.0f
```

<a id="sym-1017421"></a>

## SContentBrowser::GetHighlightedText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1498 · function

```
FText SContentBrowser::GetHighlightedText() const
```

Возвращает результат TextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1498–1501

```
1500 Возвращает TextFilter->GetRawFilterText()
```

<a id="sym-1017422"></a>

## SContentBrowser::CreateNewAsset

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1503 · function

```
void SContentBrowser::CreateNewAsset(const FString & DefaultAssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory)
```

AST · строки 1503–1509

```
1506 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1508 Вызывает LegacyContentSourceWidgets->AssetViewPtr->CreateNewAsset(DefaultAssetName, PackagePath, AssetClass, Factory)
```

<a id="sym-1017423"></a>

## SContentBrowser::PrepareToSyncItems

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1511 · function

```
void SContentBrowser::PrepareToSyncItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bDisableFiltersThatHideAssets)
```

AST · строки 1511–1649

```
1514 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1516 Объявляет — bool bRepopulate = false;
1519 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1520 Объявляет — bool bDisplayDev = ContentBrowserSettings->GetDisplayDevelopersFolder();
1521 Объявляет — bool bDisplayEngine = ContentBrowserSettings->GetDisplayEngineFolder();
1522 Объявляет — bool bDisplayPlugins = ContentBrowserSettings->GetDisplayPluginFolders();
1523 Объявляет — bool bDisplayLocalized = ContentBrowserSettings->GetDisplayL10NFolder();
1526 Если (const FContentBrowserInstanceConfig* EditorConfig = GetConstInstanceConfig())
1528   Записывает в bDisplayDev значение EditorConfig->bShowDeveloperContent
1529   Записывает в bDisplayEngine значение EditorConfig->bShowEngineContent
1530   Записывает в bDisplayPlugins значение EditorConfig->bShowPluginContent
1531   Записывает в bDisplayLocalized значение EditorConfig->bShowLocalizedContent
1535 Объявляет — bool bDisplayDevChanged = false;
1536 Объявляет — bool bDisplayEngineChanged = false;
1537 Объявляет — bool bDisplayPluginsChanged = false;
1538 Объявляет — bool bDisplayLocalizedChanged = false;
1540 Если ( !bDisplayDev || !bDisplayEngine || !bDisplayPlugins || !bDisplayLocalized )
1542   Перебор — for (const FContentBrowserItem& ItemToSync : ItemsToSync)
1544     Если (!bDisplayDev && ContentBrowserUtils::IsItemDeveloperContent(ItemToSync))
1546       Записывает в bDisplayDev значение true
1547       Вызывает LegacyContentSourceWidgets->AssetViewPtr->OverrideShowDeveloperContent()
1548       Записывает в bRepopulate значение true
1549       Записывает в bDisplayDevChanged значение true
1552     Если (!bDisplayEngine && ContentBrowserUtils::IsItemEngineContent(ItemToSync))
1554       Записывает в bDisplayEngine значение true
1555       Вызывает LegacyContentSourceWidgets->AssetViewPtr->OverrideShowEngineContent()
1556       Записывает в bRepopulate значение true
1557       Записывает в bDisplayEngineChanged значение true
1560     Если (!bDisplayPlugins && ContentBrowserUtils::IsItemPluginContent(ItemToSync))
1562       Записывает в bDisplayPlugins значение true
1563       Вызывает LegacyContentSourceWidgets->AssetViewPtr->OverrideShowPluginContent()
1564       Записывает в bRepopulate значение true
1565       Записывает в bDisplayPluginsChanged значение true
1568     Если (!bDisplayLocalized && ContentBrowserUtils::IsItemLocalizedContent(ItemToSync))
1570       Записывает в bDisplayLocalized значение true
1571       Вызывает LegacyContentSourceWidgets->AssetViewPtr->OverrideShowLocalizedContent()
1572       Записывает в bRepopulate значение true
1573       Записывает в bDisplayLocalizedChanged значение true
1576     Если (bDisplayDev && bDisplayEngine && bDisplayPlugins && bDisplayLocalized)
1578       Выходит из ближайшего цикла или switch — break;
1584 Объявляет — bool bSomePluginPathFiltersChanged = false;
1585 Если (LegacyContentSourceWidgets->PathViewPtr->DisablePluginPathFiltersThatHideItems(ItemsToSync))
1587   Записывает в bSomePluginPathFiltersChanged значение true
1588   Записывает в bRepopulate значение true
1591 Если (bDisableFiltersThatHideAssets)
1595   Вызывает LegacyContentSourceWidgets->FilterListPtr->DisableFiltersThatHideItems(ItemsToSync)
1599 Если (bRepopulate)
1602   Если (bDisplayDevChanged || bDisplayEngineChanged || bDisplayPluginsChanged || bDisplayLocalizedChanged || bSomePluginPathFiltersChanged)
1604     Объявляет — TArray<FText> SettingsText;
1605     Если (bDisplayDevChanged)
1607       Вызывает SettingsText.Add(LOCTEXT("ShowDeveloperContent", "Show Developer Content"))
1609     Если (bDisplayEngineChanged)
1611       Вызывает SettingsText.Add(LOCTEXT("ShowEngineContent", "Show Engine Content"))
1613     Если (bDisplayPluginsChanged)
1615       Вызывает SettingsText.Add(LOCTEXT("ShowPluginContent", "Show Plugin Content"))
1617     Если (bDisplayLocalizedChanged)
1619       Вызывает SettingsText.Add(LOCTEXT("ShowLocalizedContent", "Show Localized Content"))
1621     Если (bSomePluginPathFiltersChanged)
1623       Вызывает SettingsText.Add(LOCTEXT("SomePluginPathFilters", "Some Plugin Filters"))
1625     Объявляет — FTextBuilder NotificationBuilder;
1626     Объявляет — const FText NotificationPrefix = FText::Format( LOCTEXT("AssetRequiresFilterChanges", "To show {0}|plural(one=this asset,other=these assets), the following {1}|plural(one=setting has,other=settings have) been changed for the active Content Browser:\n"), ItemsToSync.Num(), SettingsText.Num());
1630     Вызывает NotificationBuilder.AppendLine(NotificationPrefix)
1631     Вызывает NotificationBuilder.Indent()
1632     Перебор — for ( const FText& SettingsTextEntry : SettingsText)
1634       Вызывает NotificationBuilder.AppendLine(SettingsTextEntry)
1637     Объявляет — FNotificationInfo NotificationInfo(NotificationBuilder.ToText());
1638     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
1640   Вызывает LegacyContentSourceWidgets->PathViewPtr->Populate()
1641   Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->Populate()
1646 Вызывает SetSearchBoxText(FText::GetEmpty())
1647 Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetText(FText::GetEmpty())
1648 Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetError(FText::GetEmpty())
```

<a id="sym-1017424"></a>

## SContentBrowser::SyncToAssets

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1651 · function

```
void SContentBrowser::SyncToAssets(TArrayView<const FAssetData> AssetDataList,const bool bAllowImplicitSync,const bool bDisableFiltersThatHideAssets)
```

AST · строки 1651–1657

```
1654 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1656 Вызывает SyncToLegacy(AssetDataList, TArrayView<const FString>(), bAllowImplicitSync, bDisableFiltersThatHideAssets)
```

<a id="sym-1017425"></a>

## SContentBrowser::SyncToFolders

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1659 · function

```
void SContentBrowser::SyncToFolders(TArrayView<const FString> FolderList,const bool bAllowImplicitSync)
```

AST · строки 1659–1665

```
1662 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1664 Вызывает SyncToLegacy(TArrayView<const FAssetData>(), FolderList, bAllowImplicitSync, /*bDisableFiltersThatHideAssets*/false)
```

<a id="sym-1017426"></a>

## SContentBrowser::SyncToCollections

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1667 · function

```
void SContentBrowser::SyncToCollections(TArrayView<const FCollectionRef> CollectionsToSync)
```

AST · строки 1667–1706

```
1670 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1673 Вызывает LegacyContentSourceWidgets->PathViewPtr->ClearSelection()
1674 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->ClearSelection()
1676 Объявляет — TArray<FCollectionRef> SelectedCollections;
1677 Вызывает SelectedCollections.Reserve(CollectionsToSync.Num())
1679 Объявляет — TArray<FCollectionNameType> CollectionsToSelect;
1680 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
1682   Вызывает CollectionsToSelect.Reset(CollectionsToSync.Num())
1683   Перебор — for (const FCollectionRef& CollectionToSync : CollectionsToSync)
1685     Если (CollectionSource->GetCollectionContainer() == CollectionToSync.Container)
1687       Вызывает CollectionsToSelect.Emplace(CollectionToSync.Name, CollectionToSync.Type)
1690   Операция — CollectionSource->CollectionViewPtr->SetSelectedCollections(CollectionsToSelect), Algo::Transform( CollectionSource->CollectionViewPtr->GetSelectedCollections(), SelectedCollections, [&CollectionSource](const FCollectionNameType& Collection) { return FCollectionRef(CollectionSource->GetCollectionContainer(), Collection); })
1699 Если (SelectedCollections.Num() == 0 && !CollectionSources.IsEmpty())
1702   Вызывает SelectedCollections.Emplace(CollectionSources[0]->GetCollectionContainer(), FCollectionNameType(NAME_None, ECollectionShareType::CST_System))
1705 Вызывает SourcesChanged({}, SelectedCollections)
```

<a id="sym-1017427"></a>

## SContentBrowser::SyncToCollections::__anond82514f61302

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1695 · function

```
SContentBrowser::SyncToCollections::__anond82514f61302(const FCollectionNameType& Collection)
```

Лямбда AST · строки 1695–1695

```
1695 Захват лямбды — [&CollectionSource]
1695 Возвращает FCollectionRef(CollectionSource->GetCollectionContainer(), Collection)
```

<a id="sym-1017428"></a>

## SContentBrowser::SyncToItems

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1708 · function

```
void SContentBrowser::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync,const bool bDisableFiltersThatHideAssets)
```

AST · строки 1708–1721

```
1711 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1713 Объявляет — TArray<FContentBrowserItem> NewItemsToSync = ContentBrowserUtils::FilterOrAliasItems(ItemsToSync, *LegacyContentSourceWidgets->PathViewPtr);
1714 Записывает в ItemsToSync значение NewItemsToSync
1715 Вызывает PrepareToSyncItems(ItemsToSync, bDisableFiltersThatHideAssets)
1718 Вызывает LegacyContentSourceWidgets->PathViewPtr->SyncToItems(ItemsToSync, bAllowImplicitSync)
1719 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SyncToItems(ItemsToSync, bAllowImplicitSync)
1720 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SyncToItems(ItemsToSync)
```

<a id="sym-1017429"></a>

## SContentBrowser::SyncToLegacy

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1723 · function

```
void SContentBrowser::SyncToLegacy(TArrayView<const FAssetData> AssetDataList,TArrayView<const FString> FolderList,const bool bAllowImplicitSync,const bool bDisableFiltersThatHideAssets)
```

AST · строки 1723–1736

```
1726 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1728 Объявляет — TArray<FContentBrowserItem> ItemsToSync = ContentBrowserUtils::ConvertLegacySelectionToItems(AssetDataList, FolderList);
1730 Вызывает PrepareToSyncItems(ItemsToSync, bDisableFiltersThatHideAssets)
1733 Вызывает LegacyContentSourceWidgets->PathViewPtr->SyncToItems(ItemsToSync, bAllowImplicitSync)
1734 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SyncToItems(ItemsToSync, bAllowImplicitSync)
1735 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SyncToItems(ItemsToSync)
```

<a id="sym-1017430"></a>

## SContentBrowser::SyncTo

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1738 · function

```
void SContentBrowser::SyncTo(const FContentBrowserSelection & ItemSelection,const bool bAllowImplicitSync,const bool bDisableFiltersThatHideAssets)
```

AST · строки 1738–1751

```
1741 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1743 Если (ItemSelection.IsLegacy())
1745   Вызывает SyncToLegacy(ItemSelection.SelectedAssets, ItemSelection.SelectedFolders, bAllowImplicitSync, bDisableFiltersThatHideAssets)
1747 Иначе
1749   Вызывает SyncToItems(ItemSelection.SelectedItems, bAllowImplicitSync, bDisableFiltersThatHideAssets)
```

<a id="sym-1017431"></a>

## SContentBrowser::SetIsPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1753 · function

```
void SContentBrowser::SetIsPrimaryContentBrowser(bool NewIsPrimary)
```

AST · строки 1753–1774

```
1755 Если (!CanSetAsPrimaryContentBrowser())
1757   Завершает вызов без значения
1760 Записывает в bIsPrimaryBrowser значение NewIsPrimary
1762 Если ( bIsPrimaryBrowser )
1764   Вызывает SyncGlobalSelectionSet()
1766 Иначе
1768   Объявляет — USelection* EditorSelection = GEditor->GetSelectedObjects();
1769   Если ( ensure( EditorSelection != NULL ) )
1771     Вызывает EditorSelection->DeselectAll()
```

<a id="sym-1017432"></a>

## SContentBrowser::CanSetAsPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1776 · function

```
bool SContentBrowser::CanSetAsPrimaryContentBrowser() const
```

AST · строки 1776–1779

```
1778 Возвращает bCanSetAsPrimaryBrowser
```

<a id="sym-1017433"></a>

## SContentBrowser::GetTabManager

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1781 · function

```
TSharedPtr<FTabManager> SContentBrowser::GetTabManager() const
```

AST · строки 1781–1789

```
1783 Если (TSharedPtr<SDockTab> Tab = ContainingTab.Pin())
1785   Возвращает Tab->GetTabManagerPtr()
1788 Возвращает TSharedPtr<FTabManager>()
```

<a id="sym-1017434"></a>

## SContentBrowser::LoadSelectedObjectsIfNeeded

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1791 · function

```
void SContentBrowser::LoadSelectedObjectsIfNeeded()
```

AST · строки 1791–1813

```
1794 Объявляет — const TArray<FAssetData>& SelectedAssets = LegacyContentSourceWidgets->AssetViewPtr->GetSelectedAssets();
1797 Цикл — for ( auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt )
1799   Объявляет — const FAssetData& AssetData = *AssetIt;
1800   Объявляет — const bool bShowProgressDialog = (!AssetData.IsAssetLoaded() && FEditorFileUtils::IsMapPackageAsset(AssetData.GetObjectPathString()));
1801   Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingObjects", "Loading Objects..."), bShowProgressDialog)
1803   Вызывает (*AssetIt).GetAsset()
1805   Вызывает GWarn->EndSlowTask()
1809 Если ( bIsPrimaryBrowser )
1811   Вызывает SyncGlobalSelectionSet()
```

<a id="sym-1017435"></a>

## SContentBrowser::IsLegacyContentSourceActive

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1815 · function

```
bool SContentBrowser::IsLegacyContentSourceActive() const
```

AST · строки 1815–1818

```
1817 Возвращает ContentSourcesContainer.IsValid() && ContentSourcesContainer->IsLegacyContentSourceActive()
```

<a id="sym-1017436"></a>

## SContentBrowser::GetSelectedAssets

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1820 · function

```
void SContentBrowser::GetSelectedAssets(TArray<FAssetData> & SelectedAssets)
```

AST · строки 1820–1826

```
1823 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1825 Записывает в SelectedAssets значение LegacyContentSourceWidgets->AssetViewPtr->GetSelectedAssets()
```

<a id="sym-1017437"></a>

## SContentBrowser::GetSelectedFolders

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1828 · function

```
void SContentBrowser::GetSelectedFolders(TArray<FString> & SelectedFolders)
```

AST · строки 1828–1834

```
1831 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1833 Записывает в SelectedFolders значение LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFolders()
```

<a id="sym-1017438"></a>

## SContentBrowser::GetSelectedPathViewFolders

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1836 · function

```
TArray<FString> SContentBrowser::GetSelectedPathViewFolders()
```

AST · строки 1836–1843

```
1839 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
1841 Вызывает check(LegacyContentSourceWidgets->PathViewPtr.IsValid())
1842 Возвращает LegacyContentSourceWidgets->PathViewPtr->GetSelectedPaths()
```

<a id="sym-1017439"></a>

## SContentBrowser::SaveSettings

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1845 · function

```
void SContentBrowser::SaveSettings() const
```

AST · строки 1845–1903

```
1849 Если (!ContentSourcesContainer->IsLegacyContentSourceActive())
1851   Завершает вызов без значения
1854 Объявляет — const FString& SettingsString = InstanceName.ToString();
1856 Вызывает GConfig->SetBool(*SettingsIniSection, *(SettingsString + TEXT(".SourcesExpanded")), bSourcesViewExpanded, GEditorPerProjectIni)
1857 Вызывает GConfig->SetBool(*SettingsIniSection, *(SettingsString + TEXT(".IsLocked")), bIsLocked, GEditorPerProjectIni)
1859 Вызывает FavoritesArea->SaveSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
1860 Вызывает PathArea->SaveSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
1862 Цикл — for(int32 SlotIndex = 0; SlotIndex < LegacyContentSourceWidgets->PathAssetSplitterPtr->GetChildren()->Num(); SlotIndex++)
1867   Объявляет — const bool bIsFirstSlot = SlotIndex == 0;
1868   Объявляет — float SplitterSize = bIsFirstSlot ? PathViewBoxWidth : LegacyContentSourceWidgets->PathAssetSplitterPtr->SlotAt(SlotIndex).GetSizeValue();
1869   Если (bIsFirstSlot)
1871     Вызывает GConfig->SetFloat(*SettingsIniSection, *(SettingsString + FString::Printf(TEXT(".VerticalSplitter.FixedSlotSize%d"), SlotIndex)), SplitterSize, GEditorPerProjectIni)
1873   Иначе
1875     Вызывает GConfig->SetFloat(*SettingsIniSection, *(SettingsString + FString::Printf(TEXT(".VerticalSplitter.SlotSize%d"), SlotIndex)), SplitterSize, GEditorPerProjectIni)
1880 Объявляет — SSplitter& Splitter = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? *LegacyContentSourceWidgets->SourceTreePtr->GetSplitter() : *LegacyContentSourceWidgets->PathFavoriteSplitterPtr;
1882 Цикл — for (int32 SlotIndex = 0; SlotIndex < Splitter.GetChildren()->Num(); SlotIndex++)
1884   Объявляет — FString Key, Filename;
1885   Вызывает GetSourceTreeSplitterSlotSizeSettingKeyAndFilename(SlotIndex, Key, Filename)
1887   Объявляет — float SplitterSize = Splitter.SlotAt(SlotIndex).GetSizeValue();
1888   Вызывает GConfig->SetFloat(*SettingsIniSection, *Key, SplitterSize, Filename)
1893 Вызывает LegacyContentSourceWidgets->FilterListPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
1894 Вызывает LegacyContentSourceWidgets->PathViewPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
1895 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString + TEXT(".Favorites"))
1896 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
1898   Вызывает CollectionSource->SaveSettings(InstanceName)
1900 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
1902 Вызывает GConfig->SetArray(*SettingsIniSection, *(SettingsString + TEXT(".JumpMRU")), JumpMRU, GEditorPerProjectIni)
```

<a id="sym-1017440"></a>

## SContentBrowser::GetInstanceName

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1905 · function

```
const FName SContentBrowser::GetInstanceName() const
```

AST · строки 1905–1908

```
1907 Возвращает InstanceName
```

<a id="sym-1017441"></a>

## SContentBrowser::IsLocked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1910 · function

```
bool SContentBrowser::IsLocked() const
```

AST · строки 1910–1913

```
1912 Возвращает bIsLocked
```

<a id="sym-1017442"></a>

## SContentBrowser::SetKeyboardFocusOnSearch

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1915 · function

```
void SContentBrowser::SetKeyboardFocusOnSearch() const
```

AST · строки 1915–1922

```
1917 Если (ContentSourcesContainer->IsLegacyContentSourceActive())
1920   Вызывает FSlateApplication::Get().SetKeyboardFocus( LegacyContentSourceWidgets->SearchBoxPtr, EFocusCause::SetDirectly )
```

<a id="sym-1017443"></a>

## SContentBrowser::CopySettingsFromBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1924 · function

```
void SContentBrowser::CopySettingsFromBrowser(TSharedPtr<SContentBrowser> OtherBrowser)
```

AST · строки 1924–1936

```
1926 Если (ContentSourcesContainer->IsLegacyContentSourceActive())
1928   Объявляет — FName InstanceNameToCopyFrom = OtherBrowser->GetInstanceName();
1931   Вызывает LegacyContentSourceWidgets->FilterListPtr->RemoveAllFilters()
1933   Вызывает LoadSettings(InstanceNameToCopyFrom)
```

<a id="sym-1017444"></a>

## SContentBrowser::OnKeyDown

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1938 · function

```
FReply SContentBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1938–1950

```
1940 Если (ContentSourcesContainer->IsLegacyContentSourceActive())
1942   Объявляет — bool bIsRenamingAsset = LegacyContentSourceWidgets->AssetViewPtr && LegacyContentSourceWidgets->AssetViewPtr->IsRenamingAsset();
1943   Если (bIsRenamingAsset || Commands->ProcessCommandBindings( InKeyEvent ) )
1945     Возвращает FReply::Handled()
1949 Возвращает FReply::Unhandled()
```

<a id="sym-1017445"></a>

## SContentBrowser::OnPreviewMouseButtonDown

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1952 · function

```
FReply SContentBrowser::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1952–1958

```
1955 Вызывает FContentBrowserSingleton::Get().SetPrimaryContentBrowser(SharedThis(this))
1957 Возвращает FReply::Unhandled()
```

<a id="sym-1017446"></a>

## SContentBrowser::OnMouseButtonDown

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1960 · function

```
FReply SContentBrowser::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1960–1975

```
1963 Если ( MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
1965   Вызывает HistoryManager.GoBack()
1966   Возвращает FReply::Handled()
1968 Иначе
1968   Если ( MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
1970     Вызывает HistoryManager.GoForward()
1971     Возвращает FReply::Handled()
1974 Возвращает FReply::Unhandled()
```

<a id="sym-1017447"></a>

## SContentBrowser::OnMouseButtonDoubleClick

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1977 · function

```
FReply SContentBrowser::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1977–1992

```
1980 Если ( InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
1982   Вызывает HistoryManager.GoBack()
1983   Возвращает FReply::Handled()
1985 Иначе
1985   Если ( InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
1987     Вызывает HistoryManager.GoForward()
1988     Возвращает FReply::Handled()
1991 Возвращает FReply::Unhandled()
```

<a id="sym-1017448"></a>

## SContentBrowser::OnContainingTabSavingVisualState

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1994 · function

```
void SContentBrowser::OnContainingTabSavingVisualState() const
```

Передаёт управление SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1994–1997

```
1996 Вызывает SaveSettings()
```

<a id="sym-1017449"></a>

## SContentBrowser::OnContainingTabClosed

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 1999 · function

```
void SContentBrowser::OnContainingTabClosed(TSharedRef<SDockTab> DockTab)
```

AST · строки 1999–2002

```
2001 Вызывает FContentBrowserSingleton::Get().ContentBrowserClosed( SharedThis(this) )
```

<a id="sym-1017450"></a>

## SContentBrowser::OnContainingTabActivated

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2004 · function

```
void SContentBrowser::OnContainingTabActivated(TSharedRef<SDockTab> DockTab,ETabActivationCause InActivationCause)
```

AST · строки 2004–2010

```
2006 Если (InActivationCause == ETabActivationCause::UserClickedOnTab)
2008   Вызывает FContentBrowserSingleton::Get().SetPrimaryContentBrowser(SharedThis(this))
```

<a id="sym-1017451"></a>

## SContentBrowser::GetSourceTreeSplitterSlotSizeSettingKeyAndFilename

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2012 · function

```
void SContentBrowser::GetSourceTreeSplitterSlotSizeSettingKeyAndFilename(int32 SlotIndex,FString & OutKey,FString & OutFilename) const
```

AST · строки 2012–2038

```
2014 Записывает в OutKey значение InstanceName.ToString()
2016 Если (SlotIndex < LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots)
2018   Обновляет OutKey операцией += с FString::Printf(TEXT(".FavoriteSplitter.SlotSize%d"), SlotIndex)
2019   Записывает в OutFilename значение GEditorPerProjectIni
2021 Иначе
2023   Объявляет — const TUniquePtr<FCollectionSource>& CollectionSource = CollectionSources[SlotIndex - LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots];
2024   Если (CollectionSource->IsProjectCollectionContainer())
2027     Вызывает check(LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots == 2)
2030     Обновляет OutKey операцией += с FString::Printf(TEXT(".FavoriteSplitter.SlotSize%d"), LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots)
2032   Иначе
2034     Обновляет OutKey операцией += с FString::Printf(TEXT(".%s.FavoriteSplitter.SlotSize"), *CollectionSource->GetCollectionContainer()->GetCollectionSource()->GetName().ToString())
2036   Записывает в OutFilename значение CollectionSource->GetCollectionContainer()->GetCollectionSource()->GetEditorPerProjectIni()
```

<a id="sym-1017452"></a>

## SContentBrowser::LoadSettings

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2040 · function

```
void SContentBrowser::LoadSettings(const FName & InInstanceName)
```

AST · строки 2040–2117

```
2044 Если (!ContentSourcesContainer->IsLegacyContentSourceActive())
2046   Завершает вызов без значения
2049 Объявляет — FString SettingsString = InInstanceName.ToString();
2052 Записывает в bSourcesViewExpanded значение true
2053 Вызывает GConfig->GetBool(*SettingsIniSection, *(SettingsString + TEXT(".SourcesExpanded")), bSourcesViewExpanded, GEditorPerProjectIni)
2055 Записывает в bIsLocked значение false
2056 Вызывает GConfig->GetBool(*SettingsIniSection, *(SettingsString + TEXT(".IsLocked")), bIsLocked, GEditorPerProjectIni)
2058 Вызывает FavoritesArea->LoadSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
2059 Вызывает PathArea->LoadSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
2061 Цикл — for(int32 SlotIndex = 0; SlotIndex < LegacyContentSourceWidgets->PathAssetSplitterPtr->GetChildren()->Num(); SlotIndex++)
2066   Объявляет — const bool bIsFirstSlot = SlotIndex == 0;
2067   Объявляет — float SplitterSize = bIsFirstSlot ? PathViewBoxWidth : LegacyContentSourceWidgets->PathAssetSplitterPtr->SlotAt(SlotIndex).GetSizeValue();
2068   Если (bIsFirstSlot)
2070     Вызывает GConfig->GetFloat(*SettingsIniSection, *(SettingsString + FString::Printf(TEXT(".VerticalSplitter.FixedSlotSize%d"), SlotIndex)), SplitterSize, GEditorPerProjectIni)
2071     Записывает в PathViewBoxWidth значение SplitterSize
2073   Иначе
2075     Вызывает GConfig->GetFloat(*SettingsIniSection, *(SettingsString + FString::Printf(TEXT(".VerticalSplitter.SlotSize%d"), SlotIndex)), SplitterSize, GEditorPerProjectIni)
2076     Вызывает LegacyContentSourceWidgets->PathAssetSplitterPtr->SlotAt(SlotIndex).SetSizeValue(SplitterSize)
2081 Объявляет — SSplitter& Splitter = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? *LegacyContentSourceWidgets->SourceTreePtr->GetSplitter() : *LegacyContentSourceWidgets->PathFavoriteSplitterPtr;
2083 Цикл — for (int32 SlotIndex = 0; SlotIndex < Splitter.GetChildren()->Num(); SlotIndex++)
2085   Объявляет — FString Key, Filename;
2086   Вызывает GetSourceTreeSplitterSlotSizeSettingKeyAndFilename(SlotIndex, Key, Filename)
2088   Объявляет — float SplitterSize = Splitter.SlotAt(SlotIndex).GetSizeValue();
2089   Вызывает GConfig->GetFloat(*SettingsIniSection, *Key, SplitterSize, Filename)
2090   Вызывает Splitter.SlotAt(SlotIndex).SetSizeValue(SplitterSize)
2095 Вызывает LegacyContentSourceWidgets->FilterListPtr->LoadSettings(InInstanceName, GEditorPerProjectIni, SettingsIniSection, SettingsString)
2096 Вызывает LegacyContentSourceWidgets->PathViewPtr->LoadSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
2097 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->LoadSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString + TEXT(".Favorites"))
2098 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2100   Вызывает CollectionSource->LoadSettings(InstanceName)
2102 Вызывает LegacyContentSourceWidgets->AssetViewPtr->LoadSettings(GEditorPerProjectIni, SettingsIniSection, SettingsString)
2104 Объявляет — TArray<FString> TempJumpMRU;
2105 Вызывает GConfig->GetArray(*SettingsIniSection, *(SettingsString + TEXT(".JumpMRU")), TempJumpMRU, GEditorPerProjectIni)
2108 Вызывает JumpMRU.Reset(TempJumpMRU.Num())
2109 Перебор — for (FString& Path : TempJumpMRU)
2111   Вызывает FPaths::NormalizeDirectoryName(Path)
2112   Если (!JumpMRU.Contains(Path))
2114     Вызывает JumpMRU.Add(MoveTemp(Path))
```

<a id="sym-1017453"></a>

## SContentBrowser::SourcesChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2119 · function

```
void SContentBrowser::SourcesChanged(const TArray<FString> & SelectedPaths,const TArray<FCollectionRef> & SelectedCollections)
```

AST · строки 2119–2177

```
2121 Объявляет — FString NewSource = SelectedPaths.Num() > 0 ? SelectedPaths[0] : (SelectedCollections.Num() > 0 ? SelectedCollections[0].Name.ToString() : TEXT("None"));
2122 Вызывает UE_LOGF(LogContentBrowser, VeryVerbose, "The content browser source was changed by the sources view to '%ls'", *NewSource)
2124 Объявляет — FAssetViewContentSources ContentSources;
2126 Объявляет — TArray<FName> SelectedPathNames;
2127 Вызывает SelectedPathNames.Reserve(SelectedPaths.Num())
2128 Перебор — for (const FString& SelectedPath : SelectedPaths)
2130   Вызывает SelectedPathNames.Add(FName(*SelectedPath))
2132 Записывает в ContentSources значение FAssetViewContentSources(MoveTemp(SelectedPathNames), SelectedCollections)
2136 Если (ContentSources.IsDynamicCollection())
2139   Если (!StashedSearchBoxText.IsSet())
2141     Записывает в StashedSearchBoxText значение TextFilter->GetRawFilterText()
2144   Объявляет — const FCollectionRef& DynamicCollection = ContentSources.GetCollections()[0];
2146   Объявляет — FString DynamicQueryString;
2147   Вызывает DynamicCollection.Container->GetDynamicQueryText(DynamicCollection.Name, DynamicCollection.Type, DynamicQueryString)
2149   Объявляет — const FText DynamicQueryText = FText::FromString(DynamicQueryString);
2150   Вызывает SetSearchBoxText(DynamicQueryText)
2151   Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetText(DynamicQueryText)
2153 Иначе
2153   Если (StashedSearchBoxText.IsSet())
2156     Объявляет — const FText StashedText = StashedSearchBoxText.GetValue();
2157     Вызывает StashedSearchBoxText.Reset()
2159     Вызывает SetSearchBoxText(StashedText)
2160     Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetText(StashedText)
2163 Если (!LegacyContentSourceWidgets->AssetViewPtr->GetContentSources().IsEmpty())
2166   Вызывает HistoryManager.UpdateHistoryData()
2170 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetContentSources(ContentSources)
2173 Вызывает HistoryManager.AddHistoryData()
2176 Вызывает UpdatePath()
```

<a id="sym-1017454"></a>

## SContentBrowser::FolderEntered

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2179 · function

```
void SContentBrowser::FolderEntered(const FContentBrowserItem & Folder)
```

AST · строки 2179–2217

```
2181 Вызывает check(Folder.IsFolder())
2184 Объявляет — const bool bCollectionFolder = EnumHasAnyFlags(Folder.GetItemCategory(), EContentBrowserItemFlags::Category_Collection);
2185 Если (bCollectionFolder)
2187   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
2188   Объявляет — FName CollectionName;
2189   Объявляет — ECollectionShareType::Type CollectionFolderShareType = ECollectionShareType::CST_All;
2190   Если (ContentBrowserUtils::IsCollectionPath(Folder.GetVirtualPath().ToString(), &CollectionContainer, &CollectionName, &CollectionFolderShareType))
2192     Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2194       Если (CollectionSource->GetCollectionContainer() == CollectionContainer)
2196         Объявляет — const FCollectionNameType SelectedCollection(CollectionName, CollectionFolderShareType);
2198         Объявляет — TArray<FCollectionNameType> Collections;
2199         Вызывает Collections.Add(SelectedCollection)
2200         Вызывает CollectionSource->CollectionViewPtr->SetSelectedCollections(Collections)
2202         Вызывает CollectionSelected(CollectionContainer, SelectedCollection)
2203         Выходит из ближайшего цикла или switch — break;
2208 Иначе
2211   Объявляет — TArray<FString> SelectedPaths;
2212   Вызывает SelectedPaths.Add(Folder.GetVirtualPath().ToString())
2213   Вызывает LegacyContentSourceWidgets->PathViewPtr->SetSelectedPaths(SelectedPaths)
2215   Вызывает PathSelected(SelectedPaths[0])
```

<a id="sym-1017455"></a>

## SContentBrowser::PathSelected

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2219 · function

```
void SContentBrowser::PathSelected(const FString & FolderPath)
```

AST · строки 2219–2247

```
2221 Вызывает JumpMRU.AddUnique(FolderPath)
2224 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2226   Вызывает CollectionSource->CollectionViewPtr->ClearSelection()
2229 Объявляет — TArray<FString> SelectedPaths = LegacyContentSourceWidgets->PathViewPtr->GetSelectedPaths();
2231 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SetSelectedPaths(SelectedPaths)
2232 Объявляет — TArray<FCollectionRef> SelectedCollections;
2233 Вызывает SourcesChanged(SelectedPaths, SelectedCollections)
2235 Вызывает LegacyContentSourceWidgets->PathViewPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, InstanceName.ToString())
2238 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
2239 Объявляет — FContentBrowserModule::FOnAssetPathChanged& PathChangedDelegate = ContentBrowserModule.GetOnAssetPathChanged();
2240 Если (PathChangedDelegate.IsBound())
2242   Вызывает PathChangedDelegate.Broadcast(FolderPath)
2246 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetSelectedFolders(LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems())
```

<a id="sym-1017456"></a>

## SContentBrowser::FavoritePathSelected

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2249 · function

```
void SContentBrowser::FavoritePathSelected(const FString & FolderPath)
```

AST · строки 2249–2277

```
2251 Вызывает JumpMRU.AddUnique(FolderPath)
2254 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2256   Вызывает CollectionSource->CollectionViewPtr->ClearSelection()
2259 Объявляет — TArray<FString> SelectedPaths = LegacyContentSourceWidgets->FavoritePathViewPtr->GetSelectedPaths();
2261 Вызывает LegacyContentSourceWidgets->PathViewPtr->SetSelectedPaths(SelectedPaths)
2262 Объявляет — TArray<FCollectionRef> SelectedCollections;
2263 Вызывает SourcesChanged(SelectedPaths, SelectedCollections)
2265 Вызывает LegacyContentSourceWidgets->PathViewPtr->SaveSettings(GEditorPerProjectIni, SettingsIniSection, InstanceName.ToString())
2268 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2269 Объявляет — FContentBrowserModule::FOnAssetPathChanged& PathChangedDelegate = ContentBrowserModule.GetOnAssetPathChanged();
2270 Если (PathChangedDelegate.IsBound())
2272   Вызывает PathChangedDelegate.Broadcast(FolderPath)
2276 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetSelectedFolders(LegacyContentSourceWidgets->FavoritePathViewPtr->GetSelectedFolderItems())
```

<a id="sym-1017457"></a>

## SContentBrowser::GetPathContextMenuExtender

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2279 · function

```
TSharedRef<FExtender> SContentBrowser::GetPathContextMenuExtender(const TArray<FString> & InSelectedPaths) const
```

Возвращает результат LegacyContentSourceWidgets->PathContextMenu->MakePathViewContextMenuExtender с аргументами InSelectedPaths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2279–2282

```
2281 Возвращает LegacyContentSourceWidgets->PathContextMenu->MakePathViewContextMenuExtender(InSelectedPaths)
```

<a id="sym-1017458"></a>

## SContentBrowser::CollectionSelected

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2284 · function

```
void SContentBrowser::CollectionSelected(const TSharedPtr<ICollectionContainer> & CollectionContainer,const FCollectionNameType & SelectedCollection)
```

AST · строки 2284–2315

```
2287 Вызывает LegacyContentSourceWidgets->PathViewPtr->ClearSelection()
2288 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->ClearSelection()
2290 Объявляет — TArray<FCollectionRef> SelectedCollections;
2291 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2293   Если (CollectionSource->GetCollectionContainer() == CollectionContainer)
2295     Вызывает Algo::Transform( CollectionSource->CollectionViewPtr->GetSelectedCollections(), SelectedCollections, [&CollectionContainer](const FCollectionNameType& Collection) { return FCollectionRef(CollectionContainer, Collection); })
2300   Иначе
2302     Вызывает CollectionSource->CollectionViewPtr->ClearSelection()
2306 Объявляет — TArray<FString> SelectedPaths;
2308 Если (SelectedCollections.Num() == 0)
2311   Вызывает SelectedCollections.Emplace(CollectionContainer, FCollectionNameType(NAME_None, ECollectionShareType::CST_System))
2314 Вызывает SourcesChanged(SelectedPaths, SelectedCollections)
```

<a id="sym-1017459"></a>

## SContentBrowser::CollectionSelected::__anond82514f61402

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2298 · function

```
SContentBrowser::CollectionSelected::__anond82514f61402(const FCollectionNameType& Collection)
```

Лямбда AST · строки 2298–2298

```
2298 Захват лямбды — [&CollectionContainer]
2298 Возвращает FCollectionRef(CollectionContainer, Collection)
```

<a id="sym-1017460"></a>

## SContentBrowser::SetSelectedPaths

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2317 · function

```
void SContentBrowser::SetSelectedPaths(const TArray<FString> & FolderPaths,bool bNeedsRefresh)
```

AST · строки 2317–2338

```
2319 Если (FolderPaths.Num() > 0)
2321   Объявляет — TArray<FString> NormalizedFolderPaths = FolderPaths;
2322   Перебор — for (FString& NormalizedFolderPath : NormalizedFolderPaths)
2324     Вызывает FPaths::NormalizeDirectoryName(NormalizedFolderPath)
2327   Если (bNeedsRefresh)
2329     Вызывает LegacyContentSourceWidgets->PathViewPtr->RequestPopulation()
2330     Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->Populate()
2334   Вызывает LegacyContentSourceWidgets->PathViewPtr->SetSelectedPaths(NormalizedFolderPaths)
2335   Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SetSelectedPaths(NormalizedFolderPaths)
2336   Вызывает PathSelected(NormalizedFolderPaths[0])
```

<a id="sym-1017461"></a>

## SContentBrowser::ForceShowPluginContent

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2340 · function

```
void SContentBrowser::ForceShowPluginContent(bool bEnginePlugin)
```

AST · строки 2340–2349

```
2343 Вызывает ContentSourcesContainer->ActivateLegacyContentSource()
2345 Если (LegacyContentSourceWidgets->AssetViewPtr.IsValid())
2347   Вызывает LegacyContentSourceWidgets->AssetViewPtr->ForceShowPluginFolder(bEnginePlugin)
```

<a id="sym-1017462"></a>

## SContentBrowser::OnApplyHistoryData

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2351 · function

```
void SContentBrowser::OnApplyHistoryData(const FHistoryData & History)
```

AST · строки 2351–2379

```
2353 Если (!ContentSourcesContainer->IsLegacyContentSourceActive())
2355   Завершает вызов без значения
2358 Вызывает LegacyContentSourceWidgets->PathViewPtr->ApplyHistoryData(History)
2359 Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->ApplyHistoryData(History)
2360 Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2362   Вызывает CollectionSource->CollectionViewPtr->ApplyHistoryData(History)
2364 Вызывает LegacyContentSourceWidgets->AssetViewPtr->ApplyHistoryData(History)
2367 Вызывает UpdatePath()
2369 Если (History.ContentSources.HasVirtualPaths())
2372   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2373   Объявляет — FContentBrowserModule::FOnAssetPathChanged& PathChangedDelegate = ContentBrowserModule.GetOnAssetPathChanged();
2374   Если (PathChangedDelegate.IsBound())
2376     Вызывает PathChangedDelegate.Broadcast(History.ContentSources.GetVirtualPaths()[0].ToString())
```

<a id="sym-1017463"></a>

## SContentBrowser::OnUpdateHistoryData

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2381 · function

```
void SContentBrowser::OnUpdateHistoryData(FHistoryData & HistoryData) const
```

AST · строки 2381–2403

```
2383 Если (!ContentSourcesContainer->IsLegacyContentSourceActive())
2385   Завершает вызов без значения
2388 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
2389 Объявляет — const TArray<FContentBrowserItem> SelectedItems = LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems();
2391 Объявляет — const FText NewSource = ContentSources.HasVirtualPaths() ? IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(ContentSources.GetVirtualPaths()[0], EContentBrowserItemTypeFilter::IncludeFolders) : (ContentSources.HasCollections() ? FText::FromName(ContentSources.GetCollections()[0].Name) : LOCTEXT("AllAssets", "All Assets"));
2395 Записывает в HistoryData.HistoryDesc значение NewSource
2396 Записывает в HistoryData.ContentSources значение ContentSources
2398 Вызывает HistoryData.SelectionData.Reset()
2399 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
2401   Вызывает HistoryData.SelectionData.SelectedVirtualPaths.Add(SelectedItem.GetVirtualPath())
```

<a id="sym-1017464"></a>

## SContentBrowser::NewFolderRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2405 · function

```
void SContentBrowser::NewFolderRequested(const FString & SelectedPath)
```

AST · строки 2405–2411

```
2407 Если ( ensure(SelectedPath.Len() > 0) && LegacyContentSourceWidgets->AssetViewPtr.IsValid() )
2409   Вызывает CreateNewFolder(SelectedPath, FOnCreateNewFolder::CreateSP(LegacyContentSourceWidgets->AssetViewPtr.Get(), &SAssetView::NewFolderItemRequested))
```

<a id="sym-1017465"></a>

## SContentBrowser::NewFileItemRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2413 · function

```
void SContentBrowser::NewFileItemRequested(const FContentBrowserItemDataTemporaryContext & NewItemContext)
```

AST · строки 2413–2419

```
2415 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->AssetViewPtr)
2417   Вызывает LegacyContentSourceWidgets->AssetViewPtr->NewFileItemRequested(NewItemContext)
```

<a id="sym-1017466"></a>

## SContentBrowser::SetSearchText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2421 · function

```
void SContentBrowser::SetSearchText(const FText & InSearchText)
```

AST · строки 2421–2427

```
2423 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->SearchBoxPtr.IsValid())
2425   Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetText(InSearchText)
```

<a id="sym-1017467"></a>

## SContentBrowser::SetAssetViewUserSearching

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2429 · function

```
void SContentBrowser::SetAssetViewUserSearching(bool bIsSearching)
```

Передаёт управление LegacyContentSourceWidgets->AssetViewPtr->SetUserSearching с аргументами bIsSearching. Сам вызов записан как отдельная инструкция.

AST · строки 2429–2432

```
2431 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetUserSearching(bIsSearching)
```

<a id="sym-1017468"></a>

## SContentBrowser::SetSearchBoxText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2434 · function

```
void SContentBrowser::SetSearchBoxText(const FText & InSearchText)
```

AST · строки 2434–2450

```
2437 Если (!InSearchText.ToString().Equals(TextFilter->GetRawFilterText().ToString(), ESearchCase::CaseSensitive))
2439   Вызывает TextFilter->SetRawFilterText(InSearchText)
2440   Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetError(TextFilter->GetFilterErrorText())
2441   Если (InSearchText.IsEmpty())
2443     Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetUserSearching(false)
2445   Иначе
2447     Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetUserSearching(true)
```

<a id="sym-1017469"></a>

## SContentBrowser::OnSearchBoxChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2452 · function

```
void SContentBrowser::OnSearchBoxChanged(const FText & InSearchText)
```

AST с фрагментами · строки 2452–2473

```
2454 Объявляет — bool bOverrideHandled = false;
2456 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (LegacyContentSourceWidgets->AssetSearchOverrideInstance.IsValid() && LegacyContentSourceWidgets->AssetSearchOverrideInstance->IsOverrideActive())
2460 Вызывает LegacyContentSourceWidgets->AssetSearchOverrideInstance->OnSearchTextChanged(InSearchText)
2461 Записывает в bOverrideHandled значение true
2463 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS if (!bOverrideHandled)
2467 Вызывает SetSearchBoxText(InSearchText)
2471 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
2472 Вызывает ContentBrowserModule.GetOnSearchBoxChanged().Broadcast(InSearchText, bIsPrimaryBrowser)
```

<a id="sym-1017470"></a>

## SContentBrowser::OnSearchBoxCommitted

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2475 · function

```
void SContentBrowser::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

AST с фрагментами · строки 2475–2492

```
2477 Объявляет — bool bOverrideHandled = false;
2479 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (LegacyContentSourceWidgets->AssetSearchOverrideInstance.IsValid() && LegacyContentSourceWidgets->AssetSearchOverrideInstance->IsOverrideActive())
2483 Вызывает LegacyContentSourceWidgets->AssetSearchOverrideInstance->OnSearchTextCommitted(InSearchText, CommitInfo)
2484 Записывает в bOverrideHandled значение true
2486 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS if (!bOverrideHandled)
2490 Вызывает SetSearchBoxText(InSearchText)
```

<a id="sym-1017471"></a>

## SContentBrowser::OnSearchKeyDown

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2494 · function

```
FReply SContentBrowser::OnSearchKeyDown(const FGeometry & Geometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2494–2511

```
2496 Объявляет — FInputChord CheckChord(InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()));
2499 Если (FGlobalEditorCommonCommands::Get().OpenContentBrowserDrawer->HasActiveChord(CheckChord))
2501   Объявляет — FReply Reply = FReply::Handled().ClearUserFocus(EFocusCause::SetDirectly);
2503   Если (bIsDrawer)
2505     Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->DismissContentBrowserDrawer()
2507   Возвращает Reply
2510 Возвращает FReply::Unhandled()
```

<a id="sym-1017472"></a>

## SContentBrowser::IsSaveSearchButtonEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2513 · function

```
bool SContentBrowser::IsSaveSearchButtonEnabled() const
```

AST · строки 2513–2516

```
2515 Возвращает !TextFilter->GetRawFilterText().IsEmptyOrWhitespace()
```

<a id="sym-1017473"></a>

## SContentBrowser::OnSaveSearchButtonClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2518 · function

```
void SContentBrowser::OnSaveSearchButtonClicked(const FText & InSearchText)
```

AST · строки 2518–2618

```
2521 Если (!bSourcesViewExpanded)
2523   Вызывает SourcesViewExpandClicked()
2527 Объявляет — FString SelectedPathsQuery;
2529 Объявляет — const TArray<FName>& VirtualPaths = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources().GetVirtualPaths();
2530 Цикл — for (int32 SelectedPathIndex = 0; SelectedPathIndex < VirtualPaths.Num(); ++SelectedPathIndex)
2532   Вызывает SelectedPathsQuery.Append(TEXT("Path:'"))
2533   Вызывает SelectedPathsQuery.Append(VirtualPaths[SelectedPathIndex].ToString())
2534   Вызывает SelectedPathsQuery.Append(TEXT("'..."))
2536   Если (SelectedPathIndex + 1 < VirtualPaths.Num())
2538     Вызывает SelectedPathsQuery.Append(TEXT(" OR "))
2546 Объявляет — FText FinalQueryText;
2547 Если (SelectedPathsQuery.IsEmpty())
2549   Записывает в FinalQueryText значение TextFilter->GetRawFilterText()
2551 Иначе
2553   Записывает в FinalQueryText значение FText::FromString(FString::Printf(TEXT("(%s) AND (%s)"), *TextFilter->GetRawFilterText().ToString(), *SelectedPathsQuery))
2557 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2558 Объявляет — TArray<FContentBrowserMenuExtender> MenuExtenderDelegates = ContentBrowserModule.GetAllCollectionViewContextMenuExtenders();
2560 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
2561 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
2563   Если (MenuExtenderDelegates[i].IsBound())
2565     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute())
2568 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
2570 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, NULL, MenuExtender, true);
2573 Вызывает MenuBuilder.BeginSection("ContentBrowserSaveSearch", LOCTEXT("ContentBrowserCreateFilterMenuHeading", "Create Filter"))
2575 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContentBrowserSaveAsCustomFilter", "Save as Custom Filter"), LOCTEXT("ContentBrowserSaveAsCustomFilterTooltip", "Save the current search text as a custom filter in the filter bar"), FSlateIcon(), FUIAction(FSimpleDelegate::CreateSP(this, &SContentBrowser::SaveSearchAsFilter)) )
2582 Вызывает MenuBuilder.EndSection()
2584 Если (!CollectionSources.IsEmpty())
2586   Если (CollectionSources.Num() == 1)
2588     Вызывает CollectionSources[0]->CollectionViewPtr->MakeSaveDynamicCollectionMenu(MenuBuilder, FinalQueryText)
2590   Иначе
2592     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ContentBrowserCollectionContainersMenuHeading", "Collection Containers"))
2594     Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2596       Объявляет — const TSharedPtr<ICollectionContainer>& CollectionContainer = CollectionSource->GetCollectionContainer();
2597       Вызывает MenuBuilder.AddSubMenu( CollectionContainer->GetCollectionSource()->GetTitle(), TAttribute<FText>(), FNewMenuDelegate::CreateSP(CollectionSource->CollectionViewPtr.ToSharedRef(), &SCollectionView::MakeSaveDynamicCollectionMenu, FinalQueryText))
2603     Вызывает MenuBuilder.EndSection()
2607 Объявляет — FWidgetPath WidgetPath;
2608 Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(AsShared(), WidgetPath, EVisibility::All))
2610   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu) )
```

<a id="sym-1017474"></a>

## SContentBrowser::SaveSearchAsFilter

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2620 · function

```
void SContentBrowser::SaveSearchAsFilter()
```

AST · строки 2620–2623

```
2622 Вызывает LegacyContentSourceWidgets->FilterListPtr->CreateCustomFilterDialog(TextFilter->GetRawFilterText())
```

<a id="sym-1017475"></a>

## SContentBrowser::EditPathCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2625 · function

```
void SContentBrowser::EditPathCommand()
```

Передаёт управление LegacyContentSourceWidgets->NavigationBar->StartEditingPath без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2625–2628

```
2627 Вызывает LegacyContentSourceWidgets->NavigationBar->StartEditingPath()
```

<a id="sym-1017476"></a>

## SContentBrowser::OnNavigateToPath

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2630 · function

```
void SContentBrowser::OnNavigateToPath(const FString & NewPath)
```

AST · строки 2630–2637

```
2632 Объявляет — FContentBrowserItem Item = ContentBrowserUtils::TryGetItemFromUserProvidedPath(NewPath);
2633 Если (Item.IsValid())
2635   Вызывает SyncToItems(MakeArrayView(&Item, 1))
```

<a id="sym-1017477"></a>

## SContentBrowser::OnPathClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2639 · function

```
void SContentBrowser::OnPathClicked(const FString & CrumbData)
```

AST · строки 2639–2673

```
2641 Объявляет — FAssetViewContentSources ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
2643 Если (ContentSources.HasCollections() )
2646   Объявляет — FCollectionSource* CollectionSource = nullptr;
2647   Объявляет — FCollectionNameType CollectionClicked(NAME_None, ECollectionShareType::CST_System);
2648   Если (ParseCollectionCrumbData(CrumbData, CollectionSource, CollectionClicked) && (ContentSources.GetCollections()[0].Container != CollectionSource->GetCollectionContainer() || ContentSources.GetCollections()[0].Name != CollectionClicked.Name || ContentSources.GetCollections()[0].Type != CollectionClicked.Type))
2653     Объявляет — TArray<FCollectionNameType> Collections;
2654     Вызывает Collections.Add(CollectionClicked)
2655     Вызывает CollectionSource->CollectionViewPtr->SetSelectedCollections(Collections)
2657     Вызывает CollectionSelected(CollectionSource->GetCollectionContainer(), CollectionClicked)
2660 Иначе
2660   Если ( !ContentSources.HasVirtualPaths() )
2664   Иначе
2664     Если (ContentSources.GetVirtualPaths().Num() > 1 || ContentSources.GetVirtualPaths()[0].ToString() != CrumbData )
2667       Объявляет — TArray<FString> SelectedPaths;
2668       Вызывает SelectedPaths.Add(CrumbData)
2669       Вызывает LegacyContentSourceWidgets->PathViewPtr->SetSelectedPaths(SelectedPaths)
2670       Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->SetSelectedPaths(SelectedPaths)
2671       Вызывает PathSelected(SelectedPaths[0])
```

<a id="sym-1017478"></a>

## SContentBrowser::GetRecentPaths

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2675 · function

```
TArray<FNavigationBarComboOption> SContentBrowser::GetRecentPaths() const
```

AST · строки 2675–2689

```
2677 Объявляет — TArray<FNavigationBarComboOption> RecentPaths;
2678 Вызывает RecentPaths.Reserve(JumpMRU.Num())
2679 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2680 Перебор — for (const FString& RecentPath : JumpMRU)
2682   Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(FName(RecentPath), EContentBrowserItemTypeFilter::IncludeFolders);
2683   Если (Item.IsValid())
2685     Вызывает RecentPaths.Emplace(ContentBrowserData->ConvertVirtualPathToDisplay(Item), RecentPath)
2688 Возвращает RecentPaths
```

<a id="sym-1017479"></a>

## SContentBrowser::OnPathMenuItemClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2691 · function

```
void SContentBrowser::OnPathMenuItemClicked(FString ClickedPath)
```

Передаёт управление OnPathClicked с аргументами ClickedPath. Сам вызов записан как отдельная инструкция.

AST · строки 2691–2694

```
2693 Вызывает OnPathClicked(ClickedPath)
```

<a id="sym-1017480"></a>

## SContentBrowser::OnGetEditPathAsText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2696 · function

```
FText SContentBrowser::OnGetEditPathAsText(const FString & Path) const
```

AST · строки 2696–2709

```
2698 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
2699 Если (ContentSources.HasCollections())
2702   Возвращает FText::GetEmpty()
2704 Иначе
2704   Если (ContentSources.HasVirtualPaths())
2706     Возвращает ContentBrowserUtils::GetUserFacingPathFromVirtualPath(FName(Path))
2708 Возвращает FText::GetEmpty()
```

<a id="sym-1017481"></a>

## SContentBrowser::OnCompletePathPrefix

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2711 · function

```
TArray<FNavigationBarComboOption> SContentBrowser::OnCompletePathPrefix(const FString & Prefix) const
```

AST · строки 2711–2743

```
2713 Объявляет — FStringView PrefixView = Prefix;
2714 Объявляет — FStringView SuffixView;
2717 Если (int32 Index = UE::String::FindLastChar(PrefixView, '/'); Index != INDEX_NONE)
2719   Вызывает PrefixView.LeftInline(FMath::Max(1, Index))
2720   Записывает в SuffixView значение Prefix
2721   Вызывает SuffixView.RightChopInline(PrefixView.Len() + 1)
2725 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2726 Объявляет — TArray<FString> ChildPaths = ContentBrowserUtils::GetChildPathsFromUserProvidedPath( PrefixView, LegacyContentSourceWidgets->PathViewPtr->GetContentBrowserItemCategoryFilter(), LegacyContentSourceWidgets->PathViewPtr->GetContentBrowserItemAttributeFilter(), InstanceName, *LegacyContentSourceWidgets->PathViewPtr);
2732 Объявляет — TArray<FNavigationBarComboOption> Results;
2733 Перебор — for (const FString& ChildPath : ChildPaths)
2735   Объявляет — FStringView ChildSuffix = ChildPath;
2736   Вызывает ChildSuffix.RightChopInline(PrefixView.Len() + 1)
2737   Если (ChildSuffix.StartsWith(SuffixView))
2739     Вызывает Results.Emplace(FText::AsCultureInvariant(ChildPath), ChildPath)
2742 Возвращает Results
```

<a id="sym-1017482"></a>

## SContentBrowser::OnGetCrumbDelimiterContent

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2745 · function

```
TSharedRef<SWidget> SContentBrowser::OnGetCrumbDelimiterContent(const FString & CrumbData) const
```

AST · строки 2745–2845

```
2747 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
2749 Объявляет — TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
2750 Объявляет — TSharedPtr<SWidget> MenuWidget;
2752 Если ( ContentSources.HasCollections() )
2754   Объявляет — FCollectionSource* CollectionSource = nullptr;
2755   Объявляет — FCollectionNameType CollectionClicked(NAME_None, ECollectionShareType::CST_System);
2756   Если (ParseCollectionCrumbData(CrumbData, CollectionSource, CollectionClicked))
2758     Объявляет — TArray<FCollectionNameType> ChildCollections;
2759     Вызывает CollectionSource->GetCollectionContainer()->GetChildCollections(CollectionClicked.Name, CollectionClicked.Type, ChildCollections)
2761     Если ( ChildCollections.Num() > 0 )
2763       Объявляет — FMenuBuilder MenuBuilder( true, nullptr );
2765       Перебор — for( const FCollectionNameType& ChildCollection : ChildCollections )
2767         Объявляет — const FString ChildCollectionCrumbData = ContentBrowserUtils::FormatCollectionCrumbData(*CollectionSource->GetCollectionContainer(), ChildCollection);
2769         Вызывает MenuBuilder.AddMenuEntry( FText::FromName(ChildCollection.Name), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ChildCollection.Type)), FUIAction(FExecuteAction::CreateSP(const_cast<SContentBrowser*>(this), &SContentBrowser::OnPathMenuItemClicked, ChildCollectionCrumbData)) )
2777       Записывает в MenuWidget значение MenuBuilder.MakeWidget()
2781 Иначе
2781   Если ( ContentSources.HasVirtualPaths() )
2783     Объявляет — TArray<FContentBrowserItem> SubItems = ContentBrowserUtils::GetChildItemsFromVirtualPath( *CrumbData, LegacyContentSourceWidgets->PathViewPtr->GetContentBrowserItemCategoryFilter(), LegacyContentSourceWidgets->PathViewPtr->GetContentBrowserItemAttributeFilter(), InstanceName, *LegacyContentSourceWidgets->PathViewPtr);
2789     Вызывает SubItems.Sort([](const FContentBrowserItem& ItemOne, const FContentBrowserItem& ItemTwo) { return ItemOne.GetDisplayName().CompareTo(ItemTwo.GetDisplayName()) < 0; })
2794     Если (SubItems.Num() > 0)
2796       Объявляет — FMenuBuilder MenuBuilder( true, nullptr );
2798       Перебор — for (const FContentBrowserItem& SubItem : SubItems)
2800         Объявляет — FName FolderBrushName = NAME_None;
2801         Объявляет — FName FolderShadowBrushName = NAME_None;
2802         Вызывает ContentBrowserUtils::TryGetFolderBrushAndShadowNameSmall(SubItem, FolderBrushName, FolderShadowBrushName)
2804         Объявляет — FText EntryName = SubItem.GetDisplayName();
2805         Объявляет — FUIAction EntryAction = FUIAction(FExecuteAction::CreateSP(const_cast<SContentBrowser*>(this), &SContentBrowser::OnPathMenuItemClicked, SubItem.GetVirtualPath().ToString()));
2807         Если (FolderBrushName != NAME_None)
2809           Объявляет — FLinearColor FolderColor = UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(SubItem).Get(ContentBrowserUtils::GetDefaultColor());
2811           Объявляет — FMenuEntryParams Params;
2812           Записывает в Params.EntryWidget значение ContentBrowserUtils::GetFolderWidgetForNavigationBar(EntryName, FolderBrushName, FolderColor)
2813           Записывает в Params.DirectActions значение EntryAction
2814           Вызывает MenuBuilder.AddMenuEntry(Params)
2816         Иначе
2818           Вызывает MenuBuilder.AddMenuEntry( EntryName, FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), FolderBrushName), EntryAction )
2828       Записывает в MenuWidget значение MenuBuilder.MakeWidget()
2832 Если ( MenuWidget.IsValid() )
2835   Записывает в Widget значение SNew( SVerticalBox ) +SVerticalBox::Slot() .MaxHeight( 400.0f ) [ MenuWidget.ToSharedRef() ]
2844 Возвращает Widget.ToSharedRef()
```

<a id="sym-1017483"></a>

## SContentBrowser::OnGetCrumbDelimiterContent::__anond82514f61502

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2790 · function

```
SContentBrowser::OnGetCrumbDelimiterContent::__anond82514f61502(const FContentBrowserItem& ItemOne, const FContentBrowserItem& ItemTwo)
```

Лямбда AST · строки 2790–2792

```
2789 Захват лямбды — []
2791 Возвращает ItemOne.GetDisplayName().CompareTo(ItemTwo.GetDisplayName()) < 0
```

<a id="sym-1017484"></a>

## SContentBrowser::ParseCollectionCrumbData

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2847 · function

```
bool SContentBrowser::ParseCollectionCrumbData(const FString & CrumbData,FCollectionSource * & OutCollectionSource,FCollectionNameType & OutCollection) const
```

AST · строки 2847–2880

```
2849 Записывает в OutCollectionSource значение nullptr
2850 Записывает в OutCollection значение FCollectionNameType(NAME_None, ECollectionShareType::CST_System)
2852 Объявляет — TOptional<FCollectionNameType> Collection;
2854 Объявляет — FString CollectionContainerName;
2855 Объявляет — FString Temp;
2856 Если (CrumbData.Split(TEXT("?"), &CollectionContainerName, &Temp))
2858   Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
2860     Если (CollectionSource->GetCollectionContainer()->GetCollectionSource()->GetName() == CollectionContainerName)
2862       Объявляет — FString CollectionName;
2863       Объявляет — FString CollectionTypeString;
2864       Если (Temp.Split(TEXT("?"), &CollectionName, &CollectionTypeString))
2866         Объявляет — const int32 CollectionType = FCString::Atoi(*CollectionTypeString);
2867         Если (CollectionType >= 0 && CollectionType < ECollectionShareType::CST_All)
2869           Записывает в OutCollectionSource значение CollectionSource.Get()
2870           Записывает в OutCollection значение FCollectionNameType(FName(*CollectionName), ECollectionShareType::Type(CollectionType))
2871           Возвращает true
2874       Выходит из ближайшего цикла или switch — break;
2879 Возвращает false
```

<a id="sym-1017485"></a>

## SContentBrowser::GetCurrentPath

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2882 · function

```
FString SContentBrowser::GetCurrentPath(const EContentBrowserPathType PathType) const
```

AST · строки 2882–2903

```
2884 Объявляет — FString CurrentPath;
2885 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
2886 Если ( ContentSources.HasVirtualPaths() && ContentSources.GetVirtualPaths()[0] != NAME_None )
2888   Если (PathType == EContentBrowserPathType::Virtual)
2890     Вызывает ContentSources.GetVirtualPaths()[0].ToString(CurrentPath)
2892   Иначе
2892     Если (IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(FNameBuilder(ContentSources.GetVirtualPaths()[0]), CurrentPath) != PathType)
2894       Объявляет — const EContentBrowserPathType ConvertedPathType = IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(FNameBuilder(ContentSources.GetVirtualPaths()[0]), CurrentPath);
2895       Если (ConvertedPathType != PathType)
2897         Вызывает CurrentPath.Reset()
2902 Возвращает CurrentPath
```

<a id="sym-1017486"></a>

## SContentBrowser::AppendNewMenuContextObjects

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2905 · function

```
void SContentBrowser::AppendNewMenuContextObjects(const EContentBrowserDataMenuContext_AddNewMenuDomain InDomain,const TArray<FName> & InSelectedPaths,FToolMenuContext & InOutMenuContext,UContentBrowserToolbarMenuContext * CommonContext,bool bCanBeModified)
```

AST · строки 2905–2942

```
2907 Если (!CommonContext)
2909   Объявляет — UContentBrowserMenuContext* CommonContextObject = NewObject<UContentBrowserMenuContext>();
2910   Записывает в CommonContextObject->ContentBrowser значение SharedThis(this)
2911   Вызывает InOutMenuContext.AddObject(CommonContextObject)
2913 Иначе
2915   Вызывает InOutMenuContext.AddObject(CommonContext)
2919 Объявляет — bool bContainsValidPackagePath = false;
2920 Перебор — for (const FName SelectedPath : InSelectedPaths)
2922   Объявляет — FString ConvertedPath;
2923   Если (IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(FNameBuilder(SelectedPath), ConvertedPath) == EContentBrowserPathType::Internal)
2925     Если (FPackageName::IsValidPath(ConvertedPath))
2927       Записывает в bContainsValidPackagePath значение true
2928       Выходит из ближайшего цикла или switch — break;
2933 Объявляет — UContentBrowserDataMenuContext_AddNewMenu* DataContextObject = NewObject<UContentBrowserDataMenuContext_AddNewMenu>();
2934 Записывает в DataContextObject->SelectedPaths значение InSelectedPaths
2935 Записывает в DataContextObject->OwnerDomain значение InDomain
2936 Записывает в DataContextObject->OnBeginItemCreation значение UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation::CreateSP(this, &SContentBrowser::NewFileItemRequested)
2937 Записывает в DataContextObject->bCanBeModified значение bCanBeModified
2938 Записывает в DataContextObject->bContainsValidPackagePath значение bContainsValidPackagePath
2939 Записывает в DataContextObject->OwningInstanceConfig значение GetConstInstanceConfig()
2940 Вызывает InOutMenuContext.AddObject(DataContextObject)
```

<a id="sym-1017487"></a>

## SContentBrowser::MakeAddNewContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 2944 · function

```
TSharedRef<SWidget> SContentBrowser::MakeAddNewContextMenu(const EContentBrowserDataMenuContext_AddNewMenuDomain InDomain,UContentBrowserToolbarMenuContext * CommonContext)
```

AST · строки 2944–3000

```
2946 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
2948 Объявляет — bool bCanBeModified = false;
2951 Объявляет — TSharedPtr<FExtender> MenuExtender;
2953 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2954 Объявляет — TArray<FContentBrowserMenuExtender_SelectedPaths> MenuExtenderDelegates = ContentBrowserModule.GetAllAssetContextMenuExtenders();
2957 Объявляет — TArray<FString> SelectedPackagePaths;
2961 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2963 Перебор — for (const FName& VirtualPathToSync : ContentSources.GetVirtualPaths())
2965   Объявляет — const FContentBrowserItem ItemToSync = ContentBrowserData->GetItemAtPath(VirtualPathToSync, EContentBrowserItemTypeFilter::IncludeFolders);
2966   Если (ItemToSync.IsValid())
2968     Объявляет — FName PackagePath;
2969     Если (ItemToSync.Legacy_TryGetPackagePath(PackagePath))
2971       Вызывает SelectedPackagePaths.Add(PackagePath.ToString())
2977 Если (SelectedPackagePaths.Num() > 0)
2979   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
2980   Записывает в bCanBeModified значение AssetToolsModule.Get().AllPassWritableFolderFilter(SelectedPackagePaths)
2982   Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
2983   Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
2985     Если (MenuExtenderDelegates[i].IsBound())
2987       Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute(SelectedPackagePaths))
2990   Записывает в MenuExtender значение FExtender::Combine(Extenders)
2994 Объявляет — FToolMenuContext ToolMenuContext(nullptr, MenuExtender, nullptr);
2995 Вызывает AppendNewMenuContextObjects(InDomain, ContentSources.GetVirtualPaths(), ToolMenuContext, CommonContext, bCanBeModified)
2997 Объявляет — TSharedRef<SWidget> GeneratedWidget = UToolMenus::Get()->GenerateWidget("ContentBrowser.AddNewContextMenu", ToolMenuContext);
2998 Вызывает GeneratedWidget->AddMetadata<FTagMetaData>(MakeShared<FTagMetaData>(TEXT("ContentBrowser.AddNewContextMenu")))
2999 Возвращает GeneratedWidget
```

<a id="sym-1017488"></a>

## SContentBrowser::PopulateAddNewContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3002 · function

```
void SContentBrowser::PopulateAddNewContextMenu(class UToolMenu * Menu)
```

AST · строки 3002–3027

```
3004 Объявляет — const UContentBrowserDataMenuContext_AddNewMenu* ContextObject = Menu->FindContext<UContentBrowserDataMenuContext_AddNewMenu>();
3005 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_AddNewMenu was missing!"))
3008 Объявляет — FNewAssetOrClassContextMenu::FOnNewFolderRequested OnNewFolderRequested;
3009 Если (ContextObject->OwnerDomain != EContentBrowserDataMenuContext_AddNewMenuDomain::PathView && Algo::AllOf(CollectionSources, [](const TUniquePtr<FCollectionSource>& CollectionSource) { return CollectionSource->CollectionViewPtr->GetSelectedCollections().Num() == 0; }))
3012   Записывает в OnNewFolderRequested значение FNewAssetOrClassContextMenu::FOnNewFolderRequested::CreateSP(this, &SContentBrowser::NewFolderRequested)
3017 Объявляет — FNewAssetOrClassContextMenu::FOnGetContentRequested OnGetContentRequested;
3019 Записывает в OnGetContentRequested значение FNewAssetOrClassContextMenu::FOnGetContentRequested::CreateSP(this, &SContentBrowser::OnAddContentRequested)
3021 Вызывает FNewAssetOrClassContextMenu::MakeContextMenu( Menu, ContextObject->SelectedPaths, OnNewFolderRequested, OnGetContentRequested )
```

<a id="sym-1017489"></a>

## SContentBrowser::PopulateAddNewContextMenu::__anond82514f61602

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3010 · function

```
SContentBrowser::PopulateAddNewContextMenu::__anond82514f61602(const TUniquePtr<FCollectionSource>& CollectionSource)
```

Лямбда AST · строки 3010–3010

```
3010 Захват лямбды — []
3010 Возвращает CollectionSource->CollectionViewPtr->GetSelectedCollections().Num() == 0
```

<a id="sym-1017490"></a>

## SContentBrowser::CanWriteToCurrentPath

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3029 · function

```
bool SContentBrowser::CanWriteToCurrentPath() const
```

AST · строки 3029–3053

```
3031 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->AssetViewPtr.IsValid())
3033   Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
3034   Если (ContentSources.GetVirtualPaths().Num() == 1)
3036     Объявляет — FName CurrentPath = ContentSources.GetVirtualPaths()[0];
3037     Если (!CachedCanWriteToCurrentPath.IsSet() || CachedCanWriteToCurrentPath.GetValue() != CurrentPath)
3039       Записывает в CachedCanWriteToCurrentPath значение CurrentPath
3040       Записывает в bCachedCanWriteToCurrentPath значение CanWriteToPath(FContentBrowserItemPath(CurrentPath, EContentBrowserPathType::Virtual))
3043     Возвращает bCachedCanWriteToCurrentPath
3045   Иначе
3047     Вызывает CachedCanWriteToCurrentPath.Reset()
3048     Записывает в bCachedCanWriteToCurrentPath значение false
3052 Возвращает false
```

<a id="sym-1017491"></a>

## SContentBrowser::CanWriteToPath

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3055 · function

```
bool SContentBrowser::CanWriteToPath(const FContentBrowserItemPath InPath) const
```

AST · строки 3055–3078

```
3058 Если (!InPath.HasInternalPath())
3060   Возвращает false
3064 Если (!FPackageName::IsValidPath(InPath.GetInternalPathString()))
3066   Возвращает false
3070 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
3071 Объявляет — const TSharedRef<FPathPermissionList>& WritableFolderFilter = AssetToolsModule.Get().GetWritableFolderPermissionList();
3072 Если (!WritableFolderFilter->PassesStartsWithFilter(InPath.GetInternalPathName()))
3074   Возвращает false
3077 Возвращает true
```

<a id="sym-1017492"></a>

## SContentBrowser::AddCustomTextFilter

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3080 · function

```
void SContentBrowser::AddCustomTextFilter(const FCustomTextFilterData & FilterData,bool bApplyFilter)
```

AST · строки 3080–3086

```
3082 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->FilterListPtr.IsValid())
3084   Вызывает LegacyContentSourceWidgets->FilterListPtr->OnCreateCustomTextFilter(FilterData, bApplyFilter)
```

<a id="sym-1017493"></a>

## SContentBrowser::DeleteCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3088 · function

```
void SContentBrowser::DeleteCustomTextFilterByLabel(const FText & FilterLabel)
```

AST · строки 3088–3094

```
3090 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->FilterListPtr.IsValid())
3092   Вызывает LegacyContentSourceWidgets->FilterListPtr->DeleteCustomTextFilterByLabel(FilterLabel)
```

<a id="sym-1017494"></a>

## SContentBrowser::ModifyCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3096 · function

```
void SContentBrowser::ModifyCustomTextFilterByLabel(const FCustomTextFilterData & NewFilterData,const FText & FilterLabel)
```

AST · строки 3096–3102

```
3098 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->FilterListPtr.IsValid())
3100   Вызывает LegacyContentSourceWidgets->FilterListPtr->ModifyCustomTextFilterByLabel(NewFilterData, FilterLabel)
```

<a id="sym-1017495"></a>

## SContentBrowser::IsAssetViewDoneFiltering

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3104 · function

```
bool SContentBrowser::IsAssetViewDoneFiltering()
```

AST · строки 3104–3115

```
3106 Объявляет — bool isDoneFiltering = false;
3108 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->AssetViewPtr.IsValid())
3110   Записывает в isDoneFiltering значение !LegacyContentSourceWidgets->AssetViewPtr->HasItemsPendingFilter() && !LegacyContentSourceWidgets->AssetViewPtr->HasThumbnailsPendingUpdate()
3114 Возвращает isDoneFiltering
```

<a id="sym-1017496"></a>

## SContentBrowser::IsAddNewEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3117 · function

```
bool SContentBrowser::IsAddNewEnabled() const
```

Возвращает результат CanWriteToCurrentPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3117–3120

```
3119 Возвращает CanWriteToCurrentPath()
```

<a id="sym-1017497"></a>

## SContentBrowser::GetAddNewToolTipText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3122 · function

```
FText SContentBrowser::GetAddNewToolTipText() const
```

AST · строки 3122–3143

```
3124 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
3126 Если ( ContentSources.GetVirtualPaths().Num() == 1 )
3128   Объявляет — const FString CurrentPath = ContentSources.GetVirtualPaths()[0].ToString();
3130   Если (!CanWriteToCurrentPath())
3132     Возвращает FText::Format(LOCTEXT("AddNewToolTip_CannotWrite", "Cannot write to path {0}..."), FText::FromString(CurrentPath))
3135   Возвращает FText::Format( LOCTEXT("AddNewToolTip_AddNewContent", "Create new content in {0}...\nShortcut: Ctrl + RMB anywhere in the asset view"), FText::FromString(CurrentPath) )
3137 Иначе
3137   Если ( ContentSources.GetVirtualPaths().Num() > 1 )
3139     Возвращает LOCTEXT( "AddNewToolTip_MultiplePaths", "Cannot add content to multiple paths." )
3142 Возвращает LOCTEXT( "AddNewToolTip_NoPath", "No path is selected as an add target." )
```

<a id="sym-1017498"></a>

## SContentBrowser::PopulatePathViewFiltersMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3145 · function

```
void SContentBrowser::PopulatePathViewFiltersMenu(UToolMenu * Menu)
```

AST · строки 3145–3151

```
3147 Если (LegacyContentSourceWidgets && LegacyContentSourceWidgets->PathViewPtr.IsValid())
3149   Вызывает LegacyContentSourceWidgets->PathViewPtr->PopulatePathViewFiltersMenu(Menu)
```

<a id="sym-1017499"></a>

## SContentBrowser::ExtendAssetViewButtonMenuContext

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3153 · function

```
void SContentBrowser::ExtendAssetViewButtonMenuContext(FToolMenuContext & InMenuContext)
```

AST · строки 3153–3158

```
3155 Объявляет — UContentBrowserMenuContext* ContextObject = NewObject<UContentBrowserMenuContext>();
3156 Записывает в ContextObject->ContentBrowser значение SharedThis(this)
3157 Вызывает InMenuContext.AddObject(ContextObject)
```

<a id="sym-1017500"></a>

## SContentBrowser::OnSaveClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3160 · function

```
FReply SContentBrowser::OnSaveClicked()
```

AST · строки 3160–3164

```
3162 Вызывает ContentBrowserUtils::SaveDirtyPackages()
3163 Возвращает FReply::Handled()
```

<a id="sym-1017501"></a>

## SContentBrowser::OnAddContentRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3166 · function

```
void SContentBrowser::OnAddContentRequested()
```

AST · строки 3166–3172

```
3168 Объявляет — IAddContentDialogModule& AddContentDialogModule = FModuleManager::LoadModuleChecked<IAddContentDialogModule>("AddContentDialog");
3169 Объявляет — FWidgetPath WidgetPath;
3170 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(AsShared(), WidgetPath)
3171 Вызывает AddContentDialogModule.ShowDialog(WidgetPath.GetWindow())
```

<a id="sym-1017502"></a>

## SContentBrowser::OnNewItemRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3174 · function

```
void SContentBrowser::OnNewItemRequested(const FContentBrowserItem & NewItem)
```

AST · строки 3174–3188

```
3177 Объявляет — TArray<FString> SelectedPaths;
3178 Вызывает SelectedPaths.Add(FPaths::GetPath(NewItem.GetVirtualPath().ToString()))
3180 Объявляет — const TArray<FString> CurrentlySelectedPath = LegacyContentSourceWidgets->PathViewPtr->GetSelectedPaths();
3183 Если (SelectedPaths != CurrentlySelectedPath)
3185   Вызывает LegacyContentSourceWidgets->PathViewPtr->SetSelectedPaths(SelectedPaths)
3186   Вызывает PathSelected(SelectedPaths[0])
```

<a id="sym-1017503"></a>

## SContentBrowser::OnItemSelectionChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3190 · function

```
void SContentBrowser::OnItemSelectionChanged(const FContentBrowserItem & SelectedItem,ESelectInfo::Type SelectInfo,EContentBrowserViewContext ViewContext)
```

AST · строки 3190–3248

```
3192 Если (ViewContext == EContentBrowserViewContext::AssetView)
3194   Если (bIsPrimaryBrowser)
3196     Вызывает SyncGlobalSelectionSet()
3200   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
3201   Объявляет — FContentBrowserModule::FOnAssetSelectionChanged& AssetSelectionChangedDelegate = ContentBrowserModule.GetOnAssetSelectionChanged();
3203   Объявляет — const TArray<FContentBrowserItem> SelectedItems = LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems();
3204   Вызывает LegacyContentSourceWidgets->AssetContextMenu->SetSelectedItems(SelectedItems)
3207   Объявляет — TArray<FSoftObjectPath> SelectedCollectionItems;
3208   Перебор — for (const FContentBrowserItem& SelectedAssetItem : SelectedItems)
3210     Объявляет — FSoftObjectPath CollectionItemId;
3211     Если (SelectedAssetItem.TryGetCollectionId(CollectionItemId))
3213       Вызывает SelectedCollectionItems.Add(CollectionItemId)
3217   Перебор — for (const TUniquePtr<FCollectionSource>& CollectionSource : CollectionSources)
3219     Вызывает CollectionSource->CollectionViewPtr->SetSelectedAssetPaths(SelectedCollectionItems)
3223   Если (AssetSelectionChangedDelegate.IsBound())
3225     Объявляет — TArray<FAssetData> SelectedAssets;
3226     Перебор — for (const FContentBrowserItem& SelectedAssetItem : SelectedItems)
3228       Объявляет — FAssetData ItemAssetData;
3229       Если (SelectedAssetItem.Legacy_TryGetAssetData(ItemAssetData))
3231         Вызывает SelectedAssets.Add(MoveTemp(ItemAssetData))
3235     Вызывает AssetSelectionChangedDelegate.Broadcast(SelectedAssets, bIsPrimaryBrowser)
3238 Иначе
3238   Если (ViewContext == EContentBrowserViewContext::FavoriteView)
3240     Вызывает checkf(!SelectedItem.IsValid() || SelectedItem.IsFolder(), TEXT("File item passed to path view selection!"))
3241     Вызывает FavoritePathSelected(SelectedItem.IsValid() ? SelectedItem.GetVirtualPath().ToString() : FString())
3243   Иначе
3245     Вызывает checkf(!SelectedItem.IsValid() || SelectedItem.IsFolder(), TEXT("File item passed to path view selection!"))
3246     Вызывает PathSelected(SelectedItem.IsValid() ? SelectedItem.GetVirtualPath().ToString() : FString())
```

<a id="sym-1017504"></a>

## SContentBrowser::OnItemsActivated

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3250 · function

```
void SContentBrowser::OnItemsActivated(TArrayView<const FContentBrowserItem> ActivatedItems,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 3250–3315

```
3252 Объявляет — FContentBrowserItem FirstActivatedFolder;
3255 Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
3256 Перебор — for (const FContentBrowserItem& ActivatedItem : ActivatedItems)
3258   Если (ActivatedItem.IsFile())
3260     Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = ActivatedItem.GetInternalItems();
3261     Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
3263       Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
3265         Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
3266         Вызывает ItemsForSource.Add(ItemData)
3271   Если (ActivatedItem.IsFolder() && !FirstActivatedFolder.IsValid())
3273     Записывает в FirstActivatedFolder значение ActivatedItem
3277 Если (SourcesAndItems.Num() == 0 && FirstActivatedFolder.IsValid())
3280   Вызывает FolderEntered(FirstActivatedFolder)
3281   Завершает вызов без значения
3285 Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
3287   Если (ActivationMethod == EAssetTypeActivationMethod::Previewed)
3289     Вызывает SourceAndItemsPair.Key->BulkPreviewItems(SourceAndItemsPair.Value)
3291   Иначе
3293     Перебор — for (const FContentBrowserItemData& ItemToEdit : SourceAndItemsPair.Value)
3295       Объявляет — FText EditErrorMsg;
3296       Если (!SourceAndItemsPair.Key->CanEditItem(ItemToEdit, &EditErrorMsg) && !SourceAndItemsPair.Key->CanViewItem(ItemToEdit, &EditErrorMsg))
3298         Вызывает AssetViewUtils::ShowErrorNotifcation(EditErrorMsg)
3302     Если (!SourceAndItemsPair.Key->BulkEditItems(SourceAndItemsPair.Value))
3304       Объявляет — static const FText ErrorMessage = LOCTEXT("EditItemsFailure", "Unable to edit assets");
3306       Объявляет — FNotificationInfo WarningNotification(ErrorMessage);
3307       Записывает в WarningNotification.ExpireDuration значение 5.0f
3308       Записывает в WarningNotification.Hyperlink значение FSimpleDelegate::CreateStatic([](){ FMessageLog("LoadErrors").Open(EMessageSeverity::Info, true); })
3309       Записывает в WarningNotification.HyperlinkText значение LOCTEXT("LoadObjectHyperlink", "Show Message Log")
3310       Записывает в WarningNotification.bFireAndForget значение true
3311       Вызывает FSlateNotificationManager::Get().AddNotification(WarningNotification)
```

<a id="sym-1017505"></a>

## SContentBrowser::OnItemsActivated::__anond82514f61702

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3308 · function

```
SContentBrowser::OnItemsActivated::__anond82514f61702()
```

Лямбда AST · строки 3308–3308

```
3308 Захват лямбды — []
3308 Вызывает FMessageLog("LoadErrors").Open(EMessageSeverity::Info, true)
```

<a id="sym-1017506"></a>

## SContentBrowser::ToggleLockClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3317 · function

```
FReply SContentBrowser::ToggleLockClicked()
```

AST · строки 3317–3322

```
3319 Записывает в bIsLocked значение !bIsLocked
3321 Возвращает FReply::Handled()
```

<a id="sym-1017507"></a>

## SContentBrowser::DockInLayoutClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3324 · function

```
FReply SContentBrowser::DockInLayoutClicked()
```

AST · строки 3324–3329

```
3326 Вызывает FContentBrowserSingleton::Get().DockContentBrowserDrawer()
3328 Возвращает FReply::Handled()
```

<a id="sym-1017508"></a>

## SContentBrowser::GetLockMenuText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3331 · function

```
FText SContentBrowser::GetLockMenuText() const
```

AST · строки 3331–3334

```
3333 Возвращает IsLocked() ? LOCTEXT("ContentBrowserLockMenu_Unlock", "Unlock Content Browser") : LOCTEXT("ContentBrowserLockMenu_Lock", "Lock Content Browser")
```

<a id="sym-1017509"></a>

## SContentBrowser::GetLockIcon

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3336 · function

```
FSlateIcon SContentBrowser::GetLockIcon() const
```

AST · строки 3336–3341

```
3338 Объявляет — static const FSlateIcon Unlocked = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlock");
3339 Объявляет — static const FSlateIcon Locked = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Lock");
3340 Возвращает IsLocked() ? Locked : Unlocked
```

<a id="sym-1017510"></a>

## SContentBrowser::GetLockIconBrush

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3343 · function

```
const FSlateBrush * SContentBrowser::GetLockIconBrush() const
```

AST · строки 3343–3349

```
3345 Объявляет — static const FName Unlock = "Icons.Unlock";
3346 Объявляет — static const FName Lock = "Icons.Lock";
3348 Возвращает FAppStyle::Get().GetBrush(IsLocked() ? Lock : Unlock)
```

<a id="sym-1017511"></a>

## SContentBrowser::GetSourcesViewVisibility

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3351 · function

```
EVisibility SContentBrowser::GetSourcesViewVisibility() const
```

Выбирает возвращаемое выражение по условию bSourcesViewExpanded. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 3351–3354

```
3353 Возвращает bSourcesViewExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1017512"></a>

## SContentBrowser::SetSourcesViewExpanded

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3356 · function

```
void SContentBrowser::SetSourcesViewExpanded(bool bExpanded)
```

AST · строки 3356–3374

```
3358 Записывает в bSourcesViewExpanded значение bExpanded
3360 Если (FContentBrowserInstanceConfig* EditorConfig = GetMutableInstanceConfig())
3362   Записывает в EditorConfig->bSourcesExpanded значение bSourcesViewExpanded
3363   Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
3368 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
3369 Объявляет — FContentBrowserModule::FOnSourcesViewChanged& SourcesViewChangedDelegate = ContentBrowserModule.GetOnSourcesViewChanged();
3370 Если (SourcesViewChangedDelegate.IsBound())
3372   Вызывает SourcesViewChangedDelegate.Broadcast(bSourcesViewExpanded)
```

<a id="sym-1017513"></a>

## SContentBrowser::SourcesViewExpandClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3376 · function

```
FReply SContentBrowser::SourcesViewExpandClicked()
```

AST · строки 3376–3380

```
3378 Вызывает SetSourcesViewExpanded(!bSourcesViewExpanded)
3379 Возвращает FReply::Handled()
```

<a id="sym-1017514"></a>

## SContentBrowser::OnContentBrowserSettingsChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3382 · function

```
void SContentBrowser::OnContentBrowserSettingsChanged(FName PropertyName)
```

AST · строки 3382–3389

```
3384 Если (PropertyName.IsNone())
3387   Вызывает UpdatePath()
```

<a id="sym-1017515"></a>

## SContentBrowser::OnConsoleVariableChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3391 · function

```
void SContentBrowser::OnConsoleVariableChanged()
```

Передаёт управление UpdatePrivateContentFeatureEnabled с аргументами true /* bUpdateFilterIfChanged */. Сам вызов записан как отдельная инструкция.

AST · строки 3391–3394

```
3393 Вызывает UpdatePrivateContentFeatureEnabled(true /* bUpdateFilterIfChanged */)
```

<a id="sym-1017516"></a>

## SContentBrowser::UpdatePrivateContentFeatureEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3396 · function

```
void SContentBrowser::UpdatePrivateContentFeatureEnabled(bool bUpdateFilterIfChanged)
```

AST · строки 3396–3398

```
3397 Пустое тело функции.
```

<a id="sym-1017517"></a>

## SContentBrowser::OnLegacyContentSourceEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3400 · function

```
void SContentBrowser::OnLegacyContentSourceEnabled()
```

AST · строки 3400–3413

```
3403 Вызывает BindCommands()
3406 Вызывает LegacyContentSource->SetContent(CreateLegacyAssetViewWidgets())
3409 Вызывает LoadSettings(InstanceName)
3412 Вызывает SyncGlobalSelectionSet()
```

<a id="sym-1017518"></a>

## SContentBrowser::OnLegacyContentSourceDisabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3415 · function

```
void SContentBrowser::OnLegacyContentSourceDisabled()
```

AST · строки 3415–3448

```
3418 Вызывает SaveSettings()
3421 Вызывает UnbindCommands()
3424 Вызывает LegacyContentSource->SetContent(SNullWidget::NullWidget)
3425 Вызывает LegacyContentSourceWidgets.Reset()
3428 Объявляет — FCollectionManagerModule& CollectionManagerModule = FCollectionManagerModule::GetModule();
3430 Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
3431 Вызывает CollectionManagerModule.Get().GetCollectionContainers(CollectionContainers)
3433 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
3435   Вызывает CollectionContainer->OnIsHiddenChanged().RemoveAll(this)
3436   Вызывает CollectionContainer->OnCollectionRenamed().RemoveAll(this)
3437   Вызывает CollectionContainer->OnCollectionDestroyed().RemoveAll(this)
3438   Вызывает CollectionContainer->OnCollectionUpdated().RemoveAll(this)
3441 Вызывает CollectionManagerModule.Get().OnCollectionContainerCreated().RemoveAll(this)
3442 Вызывает CollectionManagerModule.Get().OnCollectionContainerDestroyed().RemoveAll(this)
3444 Вызывает CollectionSources.Empty()
3446 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
3447 Вызывает ContentBrowserData->OnItemDataUpdated().RemoveAll(this)
```

<a id="sym-1017519"></a>

## SContentBrowser::CreateLegacyAssetViewWidgets

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 3450 · function

```
TSharedRef<SWidget> SContentBrowser::CreateLegacyAssetViewWidgets()
```

AST с фрагментами · строки 3450–4002

```
3452 Записывает в LegacyContentSourceWidgets значение MakeUnique<FLegacyContentSourceWidgets>()
3454 Объявляет — using namespace UE::Editor::ContentBrowser::Private;
3457 Объявляет — TSharedRef<SWidget> FinalWidget = SNullWidget::NullWidget;
3459 Записывает в LegacyContentSourceWidgets->PathContextMenu значение MakeShareable(new FPathContextMenu( AsShared() ))
3460 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetOnRenameFolderRequested(FPathContextMenu::FOnRenameFolderRequested::CreateSP(this, &SContentBrowser::OnRenameRequested))
3461 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetOnFolderDeleted(FPathContextMenu::FOnFolderDeleted::CreateSP(this, &SContentBrowser::OnOpenedFolderDeleted))
3462 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetOnFolderFavoriteToggled(FPathContextMenu::FOnFolderFavoriteToggled::CreateSP(this, &SContentBrowser::ToggleFolderFavorite))
3463 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetOnFolderFavoriteEdited(FPathContextMenu::FOnFolderFavoriteEdited::CreateSP(this, &SContentBrowser::EditFolderFavorite))
3464 Вызывает LegacyContentSourceWidgets->PathContextMenu->SetOnPrivateContentEditToggled(FPathContextMenu::FOnPrivateContentEditToggled::CreateSP(this, &SContentBrowser::TogglePrivateContentEdit))
3467 Объявляет — const bool bShowBottomToolbar = InitConfig.bShowBottomToolbar;
3469 Объявляет — const FContentBrowserInstanceConfig* Config = GetConstInstanceConfig();
3471 Объявляет — const bool bShowAssetAccessSpecifier = Config ? Config->bShowAssetAccessSpecifier : false;
3473 Записывает в LegacyContentSourceWidgets->AssetViewPtr значение SNew(SAssetView) .ThumbnailLabel(InitConfig.ThumbnailLabel) //.ThumbnailScale(Config != nullptr ? Config->ThumbnailScale : 0.18f) .InitialViewType(InitConfig.InitialAssetViewType) .OnNewItemRequested(this, &SContentBrowser::OnNewItemRequested) .OnItemSelectionChanged(this, &SContentBrowser::OnItemSelectionChanged, EContentBrowserViewContext::AssetView) .OnItemsActivated(this, &SContentBrowser::OnItemsActivated) .OnGetItemContextMenu(this, &SContentBrowser::GetItemContextMenu, EContentBrowserViewContext::AssetView) .OnItemRenameCommitted(this, &SContentBrowser::OnItemRenameCommitted) .FrontendFilters(FrontendFilters) .TextFilter(TextFilter) .ShowRedirectors(this, &SContentBrowser::ShouldShowRedirectors) .HighlightedText(this, &SContentBrowser::GetHighlightedText) .ShowBottomToolbar(bShowBottomToolbar) .ShowViewOptions(false) // We control this for the main content browser .AllowThumbnailEditMode(true) .AllowThumbnailHintLabel(false) .CanShowFolders(InitConfig.bCanShowFolders) .CanShowClasses(InitConfig.bCanShowClasses) .CanShowRealTimeThumbnails(InitConfig.bCanShowRealTimeThumbnails) .CanShowDevelopersFolder(InitConfig.bCanShowDevelopersFolder) .CanShowFavorites(true) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserAssets"))) .OwningContentBrowser(SharedThis(this)) .OnSearchOptionsChanged(this, &SContentBrowser::HandleAssetViewSearchOptionsChanged) .bShowPathViewFilters(true) .FillEmptySpaceInTileView(true) .ShowDisallowedAssetClassAsUnsupportedItems(true) .AllowCustomView(true) .ShowAssetAccessSpecifier(bShowAssetAccessSpecifier)
3504 Объявляет — TSharedRef<SWidget> ViewOptions = SNullWidget::NullWidget;
3507 Если (bShowBottomToolbar)
3509   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
3511     Записывает в ViewOptions значение SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .OnGetMenuContent(LegacyContentSourceWidgets->AssetViewPtr.ToSharedRef(), &SAssetView::GetViewButtonContent) .Icon(FAppStyle::Get().GetBrush("Icons.Settings")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("AssetViewMenuButton")))
3518   Иначе
3520     Записывает в ViewOptions значение SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(LegacyContentSourceWidgets->AssetViewPtr.ToSharedRef(), &SAssetView::GetViewButtonContent) .HasDownArrow(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("AssetViewMenuButton"))) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Settings", "Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
3551 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
3553   Объявляет — constexpr float ToolBarVerticalPadding = 4.0f;
3554   Объявляет — constexpr float ToolBarButtonHeight = 24.0f;
3555   Объявляет — constexpr float PanelInsetPadding = 2.0f;
3556   Объявляет — constexpr float SourceTreeSectionPadding = 2.0f;
3558   Объявляет — const TSharedRef<SWidget> AssetView = CreateAssetView(&InitConfig);
3560   Вызывает CreateFavoritesView(&InitConfig)
3561   Вызывает CreatePathView(&InitConfig)
3564   Операция — SAssignNew(LegacyContentSourceWidgets->SourceTreePtr, SContentBrowserSourceTree) + SContentBrowserSourceTree::Slot() .AreaWidget(FavoritesArea) .Size(0.2f) .Visibility(this, &SContentBrowser::GetFavoriteFolderVisibility) + SContentBrowserSourceTree::Slot() .AreaWidget(PathArea) .Size(0.8f)
3576   Записывает в LegacyContentSourceWidgets->SearchBoxSizeSwitcher значение MakeShared<TWidgetDesiredSizeSwitcher<EAxis::X>>( LegacyContentSourceWidgets->SearchBoxPtr, nullptr, FInt16Range(100))
3581   Записывает в LegacyContentSourceWidgets->NavigationToolBarWidget значение CreateNavigationToolBar(&InitConfig)
3583   Объявляет — TSharedRef<SWidget> ToolBarWidget = CreateToolBar(&InitConfig);
3585   Вызывает LegacyContentSourceWidgets->SearchBoxSizeSwitcher->SetMaxSizeReferenceWidget(ToolBarWidget.ToSharedPtr())
3587   Объявляет — TSharedPtr<SBox> AssetViewNavigationToolBarContainer = nullptr;
3588   Объявляет — TSharedPtr<SBox> SourceTreeAndAssetViewNavigationToolBarContainer = nullptr;
3590   Записывает в FinalWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] // Source / Tree + Assets + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SHorizontalBox) // Tree + Assets + Navigation Bar + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(0.0f)) [ SNew(SVerticalBox) // Assets/tree + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(0.0f)) [ // The tree/assets splitter SAssignNew(LegacyContentSourceWidgets->PathAssetSplitterPtr, SSplitter) .PhysicalSplitterHandleSize(PanelInsetPadding) // Sources View + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::SizeToContent) .OnSlotResized(this, &SContentBrowser::OnPathViewBoxColumnResized) [ SNew(SBox) .Padding(0.0f) .Visibility(this, &SContentBrowser::GetSourcesViewVisibility) .WidthOverride(this, &SContentBrowser::GetPathViewBoxWidthOverride) [ SNew(SBorder) .Padding(SourceTreeSectionPadding) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ // Panel background, seen between items SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Panel) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ LegacyContentSourceWidgets->SourceTreePtr.ToSharedRef() ] ] ] ] // Asset View + SSplitter::Slot() .Value(0.75f) [ SNew(SBox) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(FMargin(3, ToolBarVerticalPadding)) .BorderImage(bIsDrawer ? FStyleDefaults::GetNoBrush() : FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(5, 0, 0, 0) [ ToolBarWidget ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(0.f, 2.f, 0.f, 0.f) [ CreateDrawerDockButton(&InitConfig) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(5.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(ToolBarButtonHeight) [ ViewOptions ] ] ] ] + SVerticalBox::Slot() [ AssetView ] // Navigation ToolBar + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(FMargin(0, PanelInsetPadding, 0, 0)) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(bIsDrawer ? FStyleDefaults::GetNoBrush() : FAppStyle::Get().GetBrush("Brushes.Panel")) [ SAssignNew(AssetViewNavigationToolBarContainer, SBox) .HAlign(HAlign_Fill) .Padding(0) [ LegacyContentSourceWidgets->NavigationToolBarWidget.ToSharedRef() ] ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SAssignNew(SourceTreeAndAssetViewNavigationToolBarContainer, SBox) .Padding(0) ] ] ]
3740   Записывает в LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots значение LegacyContentSourceWidgets->SourceTreePtr->GetSplitter()->GetChildren()->NumSlot()
3742 Иначе
3744   Записывает в FinalWidget значение SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding( 0, 0, 0, 0 ) [ SNew( SBorder ) .Padding( FMargin( 3 ) ) .BorderImage(bIsDrawer ? FStyleDefaults::GetNoBrush() : FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(5, 0, 0, 0) [ CreateToolBar(&InitConfig) ] // History Back Button +SHorizontalBox::Slot() .Padding(10, 0, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText( this, &SContentBrowser::GetHistoryBackTooltip ) .ContentPadding( FMargin(1, 0) ) .OnClicked(this, &SContentBrowser::BackClicked) .IsEnabled(this, &SContentBrowser::IsBackEnabled) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserHistoryBack"))) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowLeft")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // History Forward Button + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText( this, &SContentBrowser::GetHistoryForwardTooltip ) .ContentPadding( FMargin(1, 0) ) .OnClicked(this, &SContentBrowser::ForwardClicked) .IsEnabled(this, &SContentBrowser::IsForwardEnabled) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserHistoryForward"))) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowRight")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Path + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.0f) .Padding(2, 0, 0, 0) [ SAssignNew(LegacyContentSourceWidgets->NavigationBar, SNavigationBar) .OnPathClicked(this, &SContentBrowser::OnPathClicked) .GetPathMenuContent(this, &SContentBrowser::OnGetCrumbDelimiterContent) .GetComboOptions(this, &SContentBrowser::GetRecentPaths) .OnNavigateToPath(this, &SContentBrowser::OnNavigateToPath) .OnCompletePrefix(this, &SContentBrowser::OnCompletePathPrefix) .OnGetEditPathAsText(this, &SContentBrowser::OnGetEditPathAsText) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserPath"))) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateLockButton(&InitConfig) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateDrawerDockButton(&InitConfig) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ ViewOptions ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] // Assets/tree + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ // The tree/assets splitter SAssignNew(LegacyContentSourceWidgets->PathAssetSplitterPtr, SSplitter) .PhysicalSplitterHandleSize(2.0f) // Sources View + SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::SizeToContent) .OnSlotResized(this, &SContentBrowser::OnPathViewBoxColumnResized) [ SNew(SBox) .Padding(FMargin(4.f)) .Visibility(this, &SContentBrowser::GetSourcesViewVisibility) .WidthOverride(this, &SContentBrowser::GetPathViewBoxWidthOverride) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SAssignNew(LegacyContentSourceWidgets->PathFavoriteSplitterPtr, SSplitter) .Clipping(EWidgetClipping::ClipToBounds) .PhysicalSplitterHandleSize(2.0f) .HitDetectionSplitterHandleSize(8.0f) .Orientation(EOrientation::Orient_Vertical) .MinimumSlotHeight(26.0f) .Visibility( this, &SContentBrowser::GetSourcesViewVisibility ) +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>(this, &SContentBrowser::GetFavoritesAreaSizeRule)) .MinSize(TAttribute<float>(this, &SContentBrowser::GetFavoritesAreaMinSize)) .Value(0.2f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ CreateFavoritesView(&InitConfig) ] ] +SSplitter::Slot() .SizeRule(TAttribute<SSplitter::ESizeRule>(this, &SContentBrowser::GetPathAreaSizeRule)) .MinSize(29.0f) .Value(0.8f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ CreatePathView(&InitConfig) ] ] ] ] ] // Asset View + SSplitter::Slot() .Value(0.75f) [ CreateAssetView(&InitConfig) ] ]
3919   Записывает в LegacyContentSourceWidgets->SourceTreeSplitterNumFixedSlots значение LegacyContentSourceWidgets->PathFavoriteSplitterPtr->GetChildren()->NumSlot()
3922 Записывает в LegacyContentSourceWidgets->AssetContextMenu значение MakeShared<FAssetContextMenu>(LegacyContentSourceWidgets->AssetViewPtr)
3923 Вызывает LegacyContentSourceWidgets->AssetContextMenu->BindCommands(Commands)
3924 Вызывает LegacyContentSourceWidgets->AssetContextMenu->SetOnShowInPathsViewRequested( FAssetContextMenu::FOnShowInPathsViewRequested::CreateSP(this, &SContentBrowser::OnShowInPathsViewRequested) )
3925 Вызывает LegacyContentSourceWidgets->AssetContextMenu->SetOnRenameRequested( FAssetContextMenu::FOnRenameRequested::CreateSP(this, &SContentBrowser::OnRenameRequested) )
3926 Вызывает LegacyContentSourceWidgets->AssetContextMenu->SetOnDuplicateRequested( FAssetContextMenu::FOnDuplicateRequested::CreateSP(this, &SContentBrowser::OnDuplicateRequested) )
3927 Вызывает LegacyContentSourceWidgets->AssetContextMenu->SetOnAssetViewRefreshRequested( FAssetContextMenu::FOnAssetViewRefreshRequested::CreateSP( this, &SContentBrowser::OnAssetViewRefreshRequested) )
3929 Объявляет — TOptional<FCollectionRef> SelectedCollection;
3931 Записывает в SelectedCollection значение InitConfig.SelectedCollection
3933 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Check for someone using the deprecated SelectedCollectionName instead of SelectedCollection. if (!SelectedCollection.GetValue().IsValid() && InitConfig.SelectedCollectionName.Name != NAME_None)
3937 Записывает в SelectedCollection значение FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), InitConfig.SelectedCollectionName)
3939 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (SelectedCollection.IsSet() && SelectedCollection.GetValue().IsValid())
3944 Объявляет — FAssetViewContentSources DefaultContentSources(SelectedCollection.GetValue());
3945 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetContentSources(DefaultContentSources)
3947 Операция — else { // Select /Game by default const FName DefaultInvariantPath(TEXT("/Game"))
3951 Объявляет — FName DefaultVirtualPath;
3952 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(DefaultInvariantPath, DefaultVirtualPath)
3954 Объявляет — FAssetViewContentSources DefaultContentSources(DefaultVirtualPath);
3955 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetContentSources(DefaultContentSources)
```

<a id="sym-1017520"></a>

## SContentBrowser::OnSearchOverrideToggled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4004 · function

```
void SContentBrowser::OnSearchOverrideToggled()
```

AST · строки 4004–4018

```
4006 Если (LegacyContentSourceWidgets->AssetSearchOverrideInstance && LegacyContentSourceWidgets->AssetSearchOverrideInstance->IsOverrideActive())
4009   Вызывает LegacyContentSourceWidgets->AssetSearchOverrideInstance->OnSearchTextCommitted(LegacyContentSourceWidgets->SearchBoxPtr->GetText(), ETextCommit::OnEnter)
4010   Вызывает SetSearchBoxText(FText::GetEmpty())
4012 Иначе
4014   Вызывает SetSearchBoxText(LegacyContentSourceWidgets->SearchBoxPtr->GetText())
4017 Вызывает LegacyContentSourceWidgets->AssetViewPtr->RequestQuickFrontendListRefresh()
```

<a id="sym-1017521"></a>

## SContentBrowser::BackClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4020 · function

```
FReply SContentBrowser::BackClicked()
```

AST · строки 4020–4025

```
4022 Вызывает HistoryManager.GoBack()
4024 Возвращает FReply::Handled()
```

<a id="sym-1017522"></a>

## SContentBrowser::ForwardClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4027 · function

```
FReply SContentBrowser::ForwardClicked()
```

AST · строки 4027–4032

```
4029 Вызывает HistoryManager.GoForward()
4031 Возвращает FReply::Handled()
```

<a id="sym-1017523"></a>

## SContentBrowser::HandleFilterBySelectionCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4034 · function

```
bool SContentBrowser::HandleFilterBySelectionCommandCanExecute() const
```

AST · строки 4034–4043

```
4036 Если (!LegacyContentSourceWidgets.IsValid() || !LegacyContentSourceWidgets->FilterListPtr.IsValid())
4038   Возвращает false
4041 Объявляет — const TArray<FAssetData> SelectedAssets = LegacyContentSourceWidgets->AssetViewPtr->GetSelectedAssets();
4042 Возвращает !SelectedAssets.IsEmpty()
```

<a id="sym-1017524"></a>

## SContentBrowser::HandleFilterBySelectionCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4045 · function

```
void SContentBrowser::HandleFilterBySelectionCommandExecute()
```

AST · строки 4045–4066

```
4047 Если (!LegacyContentSourceWidgets.IsValid() || !LegacyContentSourceWidgets->FilterListPtr.IsValid())
4049   Завершает вызов без значения
4052 Объявляет — const TArray<FAssetData> SelectedAssets = LegacyContentSourceWidgets->AssetViewPtr->GetSelectedAssets();
4053 Если (SelectedAssets.IsEmpty())
4055   Завершает вызов без значения
4058 Объявляет — TArray<FTopLevelAssetPath> SelectedAssetPaths;
4059 Вызывает SelectedAssetPaths.Reserve(SelectedAssets.Num())
4060 Перебор — for (const FAssetData& SelectedAsset : SelectedAssets)
4062   Вызывает SelectedAssetPaths.Add(SelectedAsset.AssetClassPath)
4065 Вызывает LegacyContentSourceWidgets->FilterListPtr->SetActiveFilters(SelectedAssetPaths)
```

<a id="sym-1017525"></a>

## SContentBrowser::HandleFavoriteShortcutCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4068 · function

```
void SContentBrowser::HandleFavoriteShortcutCommandExecute(FName InCommandName)
```

AST · строки 4068–4091

```
4070 Если (InCommandName.IsNone())
4072   Завершает вызов без значения
4075 Объявляет — const UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get();
4076 Если (!FavoriteSettings)
4078   Завершает вызов без значения
4082 Перебор — for (const FContentBrowserFavoriteItem& FavoriteItem : FavoriteSettings->FavoriteItems)
4084   Если (FavoriteItem.ShortcutCommandName == InCommandName)
4086     Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
4087     Вызывает ContentBrowserModule.Get().SyncBrowserToFolders({ FavoriteItem.Path })
4088     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017526"></a>

## SContentBrowser::HandleRenameCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4093 · function

```
bool SContentBrowser::HandleRenameCommandCanExecute() const
```

AST · строки 4093–4134

```
4098 Если (LegacyContentSourceWidgets->PathViewPtr->HasFocusedDescendants())
4103   Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4105     Возвращает LegacyContentSourceWidgets->PathContextMenu->CanExecuteRename()
4108 Иначе
4108   Если (LegacyContentSourceWidgets->AssetViewPtr->HasFocusedDescendants())
4113     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems().Num() > 0)
4115       Возвращает LegacyContentSourceWidgets->AssetContextMenu->CanExecuteRename()
4118   Иначе
4118     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFolderItems().Num() > 0)
4121       Возвращает LegacyContentSourceWidgets->PathContextMenu->CanExecuteRename()
4123     Иначе
4123       Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFileItems().Num() > 0)
4126         Возвращает LegacyContentSourceWidgets->AssetContextMenu->CanExecuteRename()
4128       Иначе
4128         Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4130           Возвращает LegacyContentSourceWidgets->PathContextMenu->CanExecuteRename()
4133 Возвращает false
```

<a id="sym-1017527"></a>

## SContentBrowser::HandleRenameCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4136 · function

```
void SContentBrowser::HandleRenameCommand()
```

AST · строки 4136–4175

```
4141 Если (LegacyContentSourceWidgets->PathViewPtr->HasFocusedDescendants())
4146   Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4148     Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteRename(EContentBrowserViewContext::PathView)
4151 Иначе
4151   Если (LegacyContentSourceWidgets->AssetViewPtr->HasFocusedDescendants())
4156     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems().Num() > 0)
4158       Вызывает LegacyContentSourceWidgets->AssetContextMenu->ExecuteRename(EContentBrowserViewContext::AssetView)
4161   Иначе
4161     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFolderItems().Num() > 0)
4164       Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteRename(EContentBrowserViewContext::AssetView)
4166     Иначе
4166       Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFileItems().Num() > 0)
4169         Вызывает LegacyContentSourceWidgets->AssetContextMenu->ExecuteRename(EContentBrowserViewContext::AssetView)
4171       Иначе
4171         Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4173           Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteRename(EContentBrowserViewContext::PathView)
```

<a id="sym-1017528"></a>

## SContentBrowser::HandleSaveAssetCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4177 · function

```
bool SContentBrowser::HandleSaveAssetCommandCanExecute() const
```

AST · строки 4177–4185

```
4179 Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFileItems().Num() > 0 && !LegacyContentSourceWidgets->AssetViewPtr->IsRenamingAsset())
4181   Возвращает LegacyContentSourceWidgets->AssetContextMenu->CanExecuteSaveAsset()
4184 Возвращает false
```

<a id="sym-1017529"></a>

## SContentBrowser::HandleSaveAssetCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4187 · function

```
void SContentBrowser::HandleSaveAssetCommand()
```

AST · строки 4187–4193

```
4189 Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFileItems().Num() > 0)
4191   Вызывает LegacyContentSourceWidgets->AssetContextMenu->ExecuteSaveAsset()
```

<a id="sym-1017530"></a>

## SContentBrowser::HandleSaveAllCurrentFolderCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4195 · function

```
void SContentBrowser::HandleSaveAllCurrentFolderCommand() const
```

Передаёт управление LegacyContentSourceWidgets->PathContextMenu->ExecuteSaveFolder без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4195–4198

```
4197 Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteSaveFolder()
```

<a id="sym-1017531"></a>

## SContentBrowser::HandleResaveAllCurrentFolderCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4200 · function

```
void SContentBrowser::HandleResaveAllCurrentFolderCommand() const
```

Передаёт управление LegacyContentSourceWidgets->PathContextMenu->ExecuteResaveFolder без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4200–4203

```
4202 Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteResaveFolder()
```

<a id="sym-1017532"></a>

## SContentBrowser::CopySelectedAssetPathCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4205 · function

```
void SContentBrowser::CopySelectedAssetPathCommand() const
```

Передаёт управление LegacyContentSourceWidgets->PathContextMenu->CopySelectedFolder без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4205–4208

```
4207 Вызывает LegacyContentSourceWidgets->PathContextMenu->CopySelectedFolder()
```

<a id="sym-1017533"></a>

## SContentBrowser::HandleDeleteCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4210 · function

```
bool SContentBrowser::HandleDeleteCommandCanExecute() const
```

AST · строки 4210–4261

```
4215 Если (LegacyContentSourceWidgets->PathViewPtr->HasFocusedDescendants())
4220   Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4222     Возвращает LegacyContentSourceWidgets->PathContextMenu->CanExecuteDelete()
4225 Иначе
4225   Если (LegacyContentSourceWidgets->AssetViewPtr->HasFocusedDescendants())
4230     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems().Num() > 0)
4232       Возвращает LegacyContentSourceWidgets->AssetContextMenu->CanExecuteDelete()
4235   Иначе
4235     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFolderItems().Num() > 0)
4238       Возвращает LegacyContentSourceWidgets->PathContextMenu->CanExecuteDelete()
4240     Иначе
4240       Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFileItems().Num() > 0)
4243         Возвращает LegacyContentSourceWidgets->AssetContextMenu->CanExecuteDelete()
4245       Иначе
4245         Если (LegacyContentSourceWidgets->FavoritePathViewPtr->GetSelectedFolderItems().Num() > 0)
4247           Возвращает true
4249         Иначе
4249           Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4251             Возвращает LegacyContentSourceWidgets->PathContextMenu->CanExecuteDelete()
4255 Если (LegacyContentSourceWidgets->PathViewPtr->HasFocusedDescendants() || LegacyContentSourceWidgets->AssetViewPtr->HasFocusedDescendants())
4257   Возвращает true
4260 Возвращает false
```

<a id="sym-1017534"></a>

## SContentBrowser::HandleDeleteCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4263 · function

```
void SContentBrowser::HandleDeleteCommandExecute()
```

AST · строки 4263–4306

```
4268 Если (LegacyContentSourceWidgets->PathViewPtr->HasFocusedDescendants())
4273   Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4275     Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteDelete()
4278 Иначе
4278   Если (LegacyContentSourceWidgets->AssetViewPtr->HasFocusedDescendants())
4283     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems().Num() > 0)
4285       Вызывает LegacyContentSourceWidgets->AssetContextMenu->ExecuteDelete()
4288   Иначе
4288     Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFolderItems().Num() > 0)
4291       Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteDelete()
4293     Иначе
4293       Если (LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFileItems().Num() > 0)
4296         Вызывает LegacyContentSourceWidgets->AssetContextMenu->ExecuteDelete()
4298       Иначе
4298         Если (LegacyContentSourceWidgets->FavoritePathViewPtr->GetSelectedFolderItems().Num() > 0)
4300           Вызывает HandleDeleteFavorite(LegacyContentSourceWidgets->PathContextMenu->GetParentContent())
4302         Иначе
4302           Если (LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems().Num() > 0)
4304             Вызывает LegacyContentSourceWidgets->PathContextMenu->ExecuteDelete()
```

<a id="sym-1017535"></a>

## SContentBrowser::HandleDeleteFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4308 · function

```
void SContentBrowser::HandleDeleteFavorite(TSharedPtr<SWidget> ParentWidget)
```

AST · строки 4308–4335

```
4310 Объявляет — TArray<FContentBrowserItem> SelectedFolders = LegacyContentSourceWidgets->FavoritePathViewPtr->GetSelectedFolderItems();
4311 Если (ParentWidget.IsValid() && SelectedFolders.Num() > 0)
4313   Объявляет — FText Prompt;
4314   Если (SelectedFolders.Num() == 1)
4316     Записывает в Prompt значение FText::Format(LOCTEXT("FavoriteDeleteConfirm_Single", "Remove favorite '{0}'?"), SelectedFolders[0].GetDisplayName())
4318   Иначе
4320     Записывает в Prompt значение FText::Format(LOCTEXT("FavoriteDeleteConfirm_Multiple", "Remove {0} favorites?"), SelectedFolders.Num())
4324   Если (ContentBrowserUtils::DisplayConfirmationDialog(LOCTEXT("FavoriteRemoveConfirm_Yes", "Remove"), Prompt))
4326     Перебор — for (const FContentBrowserItem& Folder : SelectedFolders)
4328       Вызывает ContentBrowserUtils::RemoveFavoriteFolder(FContentBrowserItemPath(Folder.GetVirtualPath(), EContentBrowserPathType::Virtual))
4331     Вызывает GConfig->Flush(false, GEditorPerProjectIni)
4332     Вызывает LegacyContentSourceWidgets->FavoritePathViewPtr->Populate()
```

<a id="sym-1017536"></a>

## SContentBrowser::HandleOpenAssetsOrFoldersCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4337 · function

```
void SContentBrowser::HandleOpenAssetsOrFoldersCommandExecute()
```

Передаёт управление LegacyContentSourceWidgets->AssetViewPtr->OnOpenAssetsOrFolders без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4337–4340

```
4339 Вызывает LegacyContentSourceWidgets->AssetViewPtr->OnOpenAssetsOrFolders()
```

<a id="sym-1017537"></a>

## SContentBrowser::HandlePreviewAssetsCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4342 · function

```
void SContentBrowser::HandlePreviewAssetsCommandExecute()
```

Передаёт управление LegacyContentSourceWidgets->AssetViewPtr->OnPreviewAssets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4342–4345

```
4344 Вызывает LegacyContentSourceWidgets->AssetViewPtr->OnPreviewAssets()
```

<a id="sym-1017538"></a>

## SContentBrowser::HandleCreateNewFolderCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4347 · function

```
void SContentBrowser::HandleCreateNewFolderCommandExecute()
```

AST · строки 4347–4363

```
4349 Объявляет — TArray<FString> SelectedPaths = LegacyContentSourceWidgets->PathViewPtr->GetSelectedPaths();
4352 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
4353 Объявляет — const bool bCanCreateNewFolder = SelectedPaths.Num() == 1 && ContentBrowserData->CanCreateFolder(*SelectedPaths[0], nullptr);
4353 Операция — ;
4355 Если (bCanCreateNewFolder)
4357   Вызывает CreateNewFolder( SelectedPaths.Num() > 0 ? SelectedPaths[0] : FString(), FOnCreateNewFolder::CreateSP(LegacyContentSourceWidgets->AssetViewPtr.Get(), &SAssetView::NewFolderItemRequested))
```

<a id="sym-1017539"></a>

## SContentBrowser::HandleGoUpToParentFolder

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4365 · function

```
void SContentBrowser::HandleGoUpToParentFolder()
```

AST · строки 4365–4375

```
4367 Объявляет — const FString SelectedPath = LegacyContentSourceWidgets->PathViewPtr->GetSelectedPath();
4368 Объявляет — int32 LastSlashIdx = INDEX_NONE;
4369 Если (ensure(SelectedPath.FindLastChar('/', LastSlashIdx)))
4371   Объявляет — const int32 ChopCount = SelectedPath.Len() - LastSlashIdx;
4372   Объявляет — const FString NewPathSelection = SelectedPath.LeftChop(ChopCount);
4373   Вызывает SetSelectedPaths({NewPathSelection}, true)
```

<a id="sym-1017540"></a>

## SContentBrowser::HandleCanGoUpToParentFolder

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4377 · function

```
bool SContentBrowser::HandleCanGoUpToParentFolder() const
```

AST · строки 4377–4390

```
4380 Объявляет — TArray<FString> SelectedPaths = LegacyContentSourceWidgets->PathViewPtr->GetSelectedPaths();
4381 Если (SelectedPaths.Num() == 1)
4383   Объявляет — int32 LastSlashIdx = INDEX_NONE;
4384   Если (SelectedPaths[0].FindLastChar('/', LastSlashIdx))
4386     Возвращает LastSlashIdx > 0
4389 Возвращает false
```

<a id="sym-1017541"></a>

## SContentBrowser::GetSelectionState

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4392 · function

```
void SContentBrowser::GetSelectionState(TArray<FAssetData> & SelectedAssets,TArray<FString> & SelectedPaths)
```

AST · строки 4392–4411

```
4394 Вызывает SelectedAssets.Reset()
4395 Вызывает SelectedPaths.Reset()
4396 Если (LegacyContentSourceWidgets->AssetViewPtr->HasAnyUserFocusOrFocusedDescendants())
4398   Записывает в SelectedAssets значение LegacyContentSourceWidgets->AssetViewPtr->GetSelectedAssets()
4399   Записывает в SelectedPaths значение LegacyContentSourceWidgets->AssetViewPtr->GetSelectedFolders()
4401 Иначе
4401   Если (LegacyContentSourceWidgets->PathViewPtr->HasAnyUserFocusOrFocusedDescendants())
4403     Записывает в SelectedPaths значение LegacyContentSourceWidgets->PathViewPtr->GetSelectedPaths()
4406   Иначе
4406     Если (const FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
4408       Вызывает ContentBrowserModule->Get().GetSelectedAssets(SelectedAssets)
4409       Вызывает ContentBrowserModule->Get().GetSelectedFolders(SelectedPaths)
```

<a id="sym-1017542"></a>

## SContentBrowser::IsBackEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4413 · function

```
bool SContentBrowser::IsBackEnabled() const
```

Возвращает результат HistoryManager.CanGoBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4413–4416

```
4415 Возвращает HistoryManager.CanGoBack()
```

<a id="sym-1017543"></a>

## SContentBrowser::IsForwardEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4418 · function

```
bool SContentBrowser::IsForwardEnabled() const
```

Возвращает результат HistoryManager.CanGoForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4418–4421

```
4420 Возвращает HistoryManager.CanGoForward()
```

<a id="sym-1017544"></a>

## SContentBrowser::GetHistoryBackTooltip

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4423 · function

```
FText SContentBrowser::GetHistoryBackTooltip() const
```

AST · строки 4423–4430

```
4425 Если ( HistoryManager.CanGoBack() )
4427   Возвращает FText::Format( LOCTEXT("HistoryBackTooltipFmt", "Back to {0}"), HistoryManager.GetBackDesc() )
4429 Возвращает FText::GetEmpty()
```

<a id="sym-1017545"></a>

## SContentBrowser::GetHistoryForwardTooltip

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4432 · function

```
FText SContentBrowser::GetHistoryForwardTooltip() const
```

AST · строки 4432–4439

```
4434 Если ( HistoryManager.CanGoForward() )
4436   Возвращает FText::Format( LOCTEXT("HistoryForwardTooltipFmt", "Forward to {0}"), HistoryManager.GetForwardDesc() )
4438 Возвращает FText::GetEmpty()
```

<a id="sym-1017546"></a>

## SContentBrowser::SyncGlobalSelectionSet

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4441 · function

```
void SContentBrowser::SyncGlobalSelectionSet()
```

AST · строки 4441–4489

```
4443 Если (!ContentSourcesContainer->IsLegacyContentSourceActive())
4445   Завершает вызов без значения
4448 Объявляет — USelection* EditorSelection = GEditor->GetSelectedObjects();
4449 Если ( !ensure( EditorSelection != NULL ) )
4451   Завершает вызов без значения
4455 Объявляет — const TArray<FAssetData>& SelectedAssets = LegacyContentSourceWidgets->AssetViewPtr->GetSelectedAssets();
4457 Вызывает EditorSelection->BeginBatchSelectOperation()
4459 Объявляет — TSet< UObject* > SelectedObjects;
4461 Цикл — for ( auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt )
4464   Если ( (*AssetIt).IsAssetLoaded() )
4466     Объявляет — UObject* FoundObject = (*AssetIt).GetAsset();
4467     Если ( FoundObject != NULL && FoundObject->GetClass() != UObjectRedirector::StaticClass() )
4469       Вызывает SelectedObjects.Add( FoundObject )
4472       Вызывает EditorSelection->Select( FoundObject )
4478 Объявляет — TArray<UObject*> EditorSelectedObjects;
4479 Вызывает EditorSelection->GetSelectedObjects(EditorSelectedObjects)
4480 Перебор — for (UObject* CurEditorObject : EditorSelectedObjects)
4482   Если (CurEditorObject && !SelectedObjects.Contains(CurEditorObject))
4484     Вызывает EditorSelection->Deselect(CurEditorObject)
4488 Вызывает EditorSelection->EndBatchSelectOperation()
```

<a id="sym-1017547"></a>

## SContentBrowser::UpdatePath

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4491 · function

```
void SContentBrowser::UpdatePath()
```

AST · строки 4491–4499

```
4493 Если (ContentSourcesContainer->IsLegacyContentSourceActive())
4495   Вызывает ContentBrowserUtils::UpdateNavigationBar(LegacyContentSourceWidgets->NavigationBar, LegacyContentSourceWidgets->AssetViewPtr, LegacyContentSourceWidgets->PathViewPtr)
4497   Вызывает CachedCanWriteToCurrentPath.Reset()
```

<a id="sym-1017548"></a>

## SContentBrowser::OnFilterChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4501 · function

```
void SContentBrowser::OnFilterChanged()
```

AST · строки 4501–4510

```
4503 Объявляет — TArray<TSharedRef<const FPathPermissionList>> CustomPermissionLists;
4504 Объявляет — FARFilter Filter = LegacyContentSourceWidgets->FilterListPtr->GetCombinedBackendFilter(CustomPermissionLists);
4505 Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetBackendFilter(Filter, &CustomPermissionLists)
4508 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
4509 Вызывает ContentBrowserModule.GetOnFilterChanged().Broadcast(Filter, bIsPrimaryBrowser)
```

<a id="sym-1017549"></a>

## SContentBrowser::GetPathText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4512 · function

```
FText SContentBrowser::GetPathText() const
```

AST · строки 4512–4539

```
4514 Объявляет — FText PathLabelText;
4516 Если ( IsFilteredBySource() )
4518   Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
4521   Объявляет — const int32 NumSources = ContentSources.GetVirtualPaths().Num() + ContentSources.GetCollections().Num();
4523   Если (NumSources > 0)
4525     Записывает в PathLabelText значение FText::FromName(ContentSources.HasVirtualPaths() ? ContentSources.GetVirtualPaths()[0] : ContentSources.GetCollections()[0].Name)
4527     Если (NumSources > 1)
4529       Записывает в PathLabelText значение FText::Format(LOCTEXT("PathTextFmt", "{0} and {1} {1}|plural(one=other,other=others)..."), PathLabelText, NumSources - 1)
4533 Иначе
4535   Записывает в PathLabelText значение LOCTEXT("AllAssets", "All Assets")
4538 Возвращает PathLabelText
```

<a id="sym-1017550"></a>

## SContentBrowser::IsFilteredBySource

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4541 · function

```
bool SContentBrowser::IsFilteredBySource() const
```

AST · строки 4541–4545

```
4543 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
4544 Возвращает !ContentSources.IsEmpty()
```

<a id="sym-1017551"></a>

## SContentBrowser::OnItemRenameCommitted

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4547 · function

```
void SContentBrowser::OnItemRenameCommitted(TArrayView<const FContentBrowserItem> Items)
```

AST · строки 4547–4555

```
4552 Объявляет — const bool bAllowImplicitSync = true;
4553 Объявляет — const bool bDisableFiltersThatHideAssets = false;
4554 Вызывает SyncToItems(Items, bAllowImplicitSync, bDisableFiltersThatHideAssets)
```

<a id="sym-1017552"></a>

## SContentBrowser::OnShowInPathsViewRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4557 · function

```
void SContentBrowser::OnShowInPathsViewRequested(TArrayView<const FContentBrowserItem> ItemsToFind)
```

Передаёт управление SyncToItems с аргументами ItemsToFind. Сам вызов записан как отдельная инструкция.

AST · строки 4557–4560

```
4559 Вызывает SyncToItems(ItemsToFind)
```

<a id="sym-1017553"></a>

## SContentBrowser::OnRenameRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4562 · function

```
void SContentBrowser::OnRenameRequested(const FContentBrowserItem & Item,EContentBrowserViewContext ViewContext)
```

AST · строки 4562–4580

```
4564 Объявляет — FText RenameErrorMsg;
4565 Если (Item.CanRename(nullptr, &RenameErrorMsg))
4567   Если (ViewContext == EContentBrowserViewContext::AssetView)
4569     Вызывает LegacyContentSourceWidgets->AssetViewPtr->RenameItem(Item)
4571   Иначе
4573     Вызывает LegacyContentSourceWidgets->PathViewPtr->RenameFolderItem(Item)
4576 Иначе
4578   Вызывает AssetViewUtils::ShowErrorNotifcation(RenameErrorMsg)
```

<a id="sym-1017554"></a>

## SContentBrowser::OnOpenedFolderDeleted

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4582 · function

```
void SContentBrowser::OnOpenedFolderDeleted()
```

AST · строки 4582–4589

```
4585 Объявляет — TArray<FString> DefaultSelectedPaths;
4586 Вызывает DefaultSelectedPaths.Add(TEXT("/Game"))
4587 Вызывает LegacyContentSourceWidgets->PathViewPtr->SetSelectedPaths(DefaultSelectedPaths)
4588 Вызывает PathSelected(TEXT("/Game"))
```

<a id="sym-1017555"></a>

## SContentBrowser::OnDuplicateRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4591 · function

```
void SContentBrowser::OnDuplicateRequested(TArrayView<const FContentBrowserItem> OriginalItems)
```

AST · строки 4591–4658

```
4593 Если (OriginalItems.Num() == 1)
4596   Объявляет — const FContentBrowserItem& OriginalItem = OriginalItems[0];
4597   Если (ensureAlwaysMsgf(OriginalItem.IsFile(), TEXT("Can only duplicate files!")))
4599     Объявляет — FText DuplicateErrorMsg;
4600     Если (OriginalItem.CanDuplicate(&DuplicateErrorMsg))
4602       Объявляет — const FContentBrowserItemDataTemporaryContext NewItemContext = OriginalItem.Duplicate();
4603       Если (NewItemContext.IsValid())
4605         Вызывает LegacyContentSourceWidgets->AssetViewPtr->NewFileItemRequested(NewItemContext)
4608     Иначе
4610       Вызывает AssetViewUtils::ShowErrorNotifcation(DuplicateErrorMsg)
4614 Иначе
4614   Если (OriginalItems.Num() > 1)
4617     Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
4618     Перебор — for (const FContentBrowserItem& OriginalItem : OriginalItems)
4620       Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = OriginalItem.GetInternalItems();
4621       Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
4623         Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
4625           Объявляет — FText DuplicateErrorMsg;
4626           Если (ItemDataSource->CanDuplicateItem(ItemData, &DuplicateErrorMsg))
4628             Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
4629             Вызывает ItemsForSource.Add(ItemData)
4631           Иначе
4633             Вызывает AssetViewUtils::ShowErrorNotifcation(DuplicateErrorMsg)
4640     Объявляет — TArray<FContentBrowserItemData> NewItems;
4641     Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
4643       Вызывает SourceAndItemsPair.Key->BulkDuplicateItems(SourceAndItemsPair.Value, NewItems)
4647     Если (NewItems.Num() > 0)
4649       Объявляет — TArray<FContentBrowserItem> ItemsToSync;
4650       Перебор — for (const FContentBrowserItemData& NewItem : NewItems)
4652         Вызывает ItemsToSync.Emplace(NewItem)
4655       Вызывает SyncToItems(ItemsToSync)
```

<a id="sym-1017556"></a>

## SContentBrowser::OnAssetViewRefreshRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4660 · function

```
void SContentBrowser::OnAssetViewRefreshRequested()
```

Передаёт управление LegacyContentSourceWidgets->AssetViewPtr->RequestSlowFullListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4660–4663

```
4662 Вызывает LegacyContentSourceWidgets->AssetViewPtr->RequestSlowFullListRefresh()
```

<a id="sym-1017557"></a>

## SContentBrowser::HandleCollectionContainerAdded

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4665 · function

```
void SContentBrowser::HandleCollectionContainerAdded(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 4665–4676

```
4667 Если (!CollectionContainer->IsHidden())
4669   Вызывает ShowCollectionContainer(CollectionContainer)
4672 Вызывает CollectionContainer->OnIsHiddenChanged().AddSP(this, &SContentBrowser::HandleIsHiddenChanged)
4673 Вызывает CollectionContainer->OnCollectionRenamed().AddSP(this, &SContentBrowser::HandleCollectionRenamed)
4674 Вызывает CollectionContainer->OnCollectionDestroyed().AddSP(this, &SContentBrowser::HandleCollectionRemoved)
4675 Вызывает CollectionContainer->OnCollectionUpdated().AddSP(this, &SContentBrowser::HandleCollectionUpdated)
```

<a id="sym-1017558"></a>

## SContentBrowser::ShowCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4678 · function

```
void SContentBrowser::ShowCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 4678–4711

```
4680 Объявляет — TArray<FSoftObjectPath> SelectedCollectionItems;
4681 Перебор — for (const FContentBrowserItem& SelectedAssetItem : LegacyContentSourceWidgets->AssetViewPtr->GetSelectedItems())
4683   Объявляет — FSoftObjectPath CollectionItemId;
4684   Если (SelectedAssetItem.TryGetCollectionId(CollectionItemId))
4686     Вызывает SelectedCollectionItems.Add(CollectionItemId)
4690 Объявляет — int32 InsertIndex = INDEX_NONE;
4692 Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
4693 Вызывает FCollectionManagerModule::GetModule().Get().GetVisibleCollectionContainers(CollectionContainers)
4695 Цикл — for (int32 Index = 0; Index < CollectionContainers.Num(); ++Index)
4697   Если (CollectionContainer == CollectionContainers[Index])
4699     Записывает в InsertIndex значение Index
4700     Выходит из ближайшего цикла или switch — break;
4704   Если (!ensure(Index < CollectionSources.Num() && CollectionContainers[Index] == CollectionSources[Index]->GetCollectionContainer()))
4706     Выходит из ближайшего цикла или switch — break;
4710 Вызывает AddSlotForCollectionContainer(InsertIndex, CollectionContainer).CollectionViewPtr->SetSelectedAssetPaths(SelectedCollectionItems)
```

<a id="sym-1017559"></a>

## SContentBrowser::HandleCollectionContainerRemoved

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4713 · function

```
void SContentBrowser::HandleCollectionContainerRemoved(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 4713–4721

```
4715 Вызывает CollectionContainer->OnIsHiddenChanged().RemoveAll(this)
4716 Вызывает CollectionContainer->OnCollectionRenamed().RemoveAll(this)
4717 Вызывает CollectionContainer->OnCollectionDestroyed().RemoveAll(this)
4718 Вызывает CollectionContainer->OnCollectionUpdated().RemoveAll(this)
4720 Вызывает HideCollectionContainer(CollectionContainer)
```

<a id="sym-1017560"></a>

## SContentBrowser::HideCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4723 · function

```
void SContentBrowser::HideCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 4723–4769

```
4725 Вызывает RemoveSlotForCollectionContainer(CollectionContainer)
4727 Объявляет — auto UpdateContentSources = [&CollectionContainer](const FAssetViewContentSources& ContentSources, FAssetViewContentSources& OutNewContentSources) { auto Predicate = [&CollectionContainer](const FCollectionRef& Collection) { return CollectionContainer == Collection.Container; }; if (ContentSources.GetCollections().ContainsByPredicate(Predicate)) { TArray<FCollectionRef> NewCollections = ContentSources.GetCollections(); NewCollections.RemoveAll(Predicate); OutNewContentSources = ContentSources; OutNewContentSources.SetCollections(NewCollections); return true; } return false; };
4747 Объявляет — FAssetViewContentSources NewContentSources;
4748 Если (UpdateContentSources(LegacyContentSourceWidgets->AssetViewPtr->GetContentSources(), NewContentSources))
4750   Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetContentSources(NewContentSources)
4754 Вызывает HistoryManager.RemoveHistoryData([&UpdateContentSources](FHistoryData& HistoryData) { FAssetViewContentSources NewContentSources; if (UpdateContentSources(HistoryData.ContentSources, NewContentSources)) { if (!NewContentSources.HasCollections()) { // Remove the history if we removed the last collection. return true; } HistoryData.ContentSources = MoveTemp(NewContentSources); } return false; })
```

<a id="sym-1017561"></a>

## SContentBrowser::HideCollectionContainer::__anond82514f61802

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4728 · function

```
SContentBrowser::HideCollectionContainer::__anond82514f61802(const FAssetViewContentSources& ContentSources, FAssetViewContentSources& OutNewContentSources)
```

Лямбда AST · строки 4728–4744

```
4727 Захват лямбды — [&CollectionContainer]
4729 Объявляет — auto Predicate = [&CollectionContainer](const FCollectionRef& Collection) { return CollectionContainer == Collection.Container; };
4734 Если (ContentSources.GetCollections().ContainsByPredicate(Predicate))
4736   Объявляет — TArray<FCollectionRef> NewCollections = ContentSources.GetCollections();
4737   Вызывает NewCollections.RemoveAll(Predicate)
4739   Записывает в OutNewContentSources значение ContentSources
4740   Вызывает OutNewContentSources.SetCollections(NewCollections)
4741   Возвращает true
4743 Возвращает false
```

<a id="sym-1017562"></a>

## SContentBrowser::HideCollectionContainer::__anond82514f61802::__anond82514f61902

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4730 · function

```
SContentBrowser::HideCollectionContainer::__anond82514f61802::__anond82514f61902(const FCollectionRef& Collection)
```

Лямбда AST · строки 4730–4732

```
4729 Захват лямбды — [&CollectionContainer]
4731 Возвращает CollectionContainer == Collection.Container
```

<a id="sym-1017563"></a>

## SContentBrowser::HideCollectionContainer::__anond82514f61a02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4755 · function

```
SContentBrowser::HideCollectionContainer::__anond82514f61a02(FHistoryData& HistoryData)
```

Лямбда AST · строки 4755–4768

```
4754 Захват лямбды — [&UpdateContentSources]
4756 Объявляет — FAssetViewContentSources NewContentSources;
4757 Если (UpdateContentSources(HistoryData.ContentSources, NewContentSources))
4759   Если (!NewContentSources.HasCollections())
4762     Возвращает true
4765   Записывает в HistoryData.ContentSources значение MoveTemp(NewContentSources)
4767 Возвращает false
```

<a id="sym-1017564"></a>

## SContentBrowser::HandleIsHiddenChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4771 · function

```
void SContentBrowser::HandleIsHiddenChanged(ICollectionContainer & CollectionContainer,bool bIsHidden)
```

AST · строки 4771–4781

```
4773 Если (bIsHidden)
4775   Вызывает HideCollectionContainer(CollectionContainer.AsShared())
4777 Иначе
4779   Вызывает ShowCollectionContainer(CollectionContainer.AsShared())
```

<a id="sym-1017565"></a>

## SContentBrowser::HandleCollectionRemoved

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4783 · function

```
void SContentBrowser::HandleCollectionRemoved(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 4783–4829

```
4786 Объявляет — auto UpdateContentSources = [&CollectionContainer, &Collection](const FAssetViewContentSources& ContentSources, FAssetViewContentSources& OutNewContentSources) { const int32 FoundIndex = ContentSources.GetCollections().IndexOfByPredicate([&CollectionContainer, &Collection](const FCollectionRef& CollectionRef) { return &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type; }); if (FoundIndex != INDEX_NONE) { TArray<FCollectionRef> NewCollections = ContentSources.GetCollections(); NewCollections.RemoveAt(FoundIndex); OutNewContentSources = ContentSources; OutNewContentSources.SetCollections(NewCollections); return true; } return false; };
4807 Объявляет — FAssetViewContentSources NewContentSources;
4808 Если (UpdateContentSources(LegacyContentSourceWidgets->AssetViewPtr->GetContentSources(), NewContentSources))
4810   Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetContentSources(NewContentSources)
4814 Вызывает HistoryManager.RemoveHistoryData([&UpdateContentSources](FHistoryData& HistoryData) { FAssetViewContentSources NewContentSources; if (UpdateContentSources(HistoryData.ContentSources, NewContentSources)) { if (!NewContentSources.HasCollections()) { // Remove the history if we removed the last collection. return true; } HistoryData.ContentSources = MoveTemp(NewContentSources); } return false; })
```

<a id="sym-1017566"></a>

## SContentBrowser::HandleCollectionRemoved::__anond82514f61b02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4787 · function

```
SContentBrowser::HandleCollectionRemoved::__anond82514f61b02(const FAssetViewContentSources& ContentSources, FAssetViewContentSources& OutNewContentSources)
```

Лямбда AST · строки 4787–4804

```
4786 Захват лямбды — [&CollectionContainer, &Collection]
4788 Объявляет — const int32 FoundIndex = ContentSources.GetCollections().IndexOfByPredicate([&CollectionContainer, &Collection](const FCollectionRef& CollectionRef) { return &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type; });
4794 Если (FoundIndex != INDEX_NONE)
4796   Объявляет — TArray<FCollectionRef> NewCollections = ContentSources.GetCollections();
4797   Вызывает NewCollections.RemoveAt(FoundIndex)
4799   Записывает в OutNewContentSources значение ContentSources
4800   Вызывает OutNewContentSources.SetCollections(NewCollections)
4801   Возвращает true
4803 Возвращает false
```

<a id="sym-1017567"></a>

## SContentBrowser::HandleCollectionRemoved::__anond82514f61b02::__anond82514f61c02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4789 · function

```
SContentBrowser::HandleCollectionRemoved::__anond82514f61b02::__anond82514f61c02(const FCollectionRef& CollectionRef)
```

Лямбда AST · строки 4789–4793

```
4788 Захват лямбды — [&CollectionContainer, &Collection]
4790 Возвращает &CollectionContainer == CollectionRef.Container.Get() && Collection.Name == CollectionRef.Name && Collection.Type == CollectionRef.Type
```

<a id="sym-1017568"></a>

## SContentBrowser::HandleCollectionRemoved::__anond82514f61d02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4815 · function

```
SContentBrowser::HandleCollectionRemoved::__anond82514f61d02(FHistoryData& HistoryData)
```

Лямбда AST · строки 4815–4828

```
4814 Захват лямбды — [&UpdateContentSources]
4816 Объявляет — FAssetViewContentSources NewContentSources;
4817 Если (UpdateContentSources(HistoryData.ContentSources, NewContentSources))
4819   Если (!NewContentSources.HasCollections())
4822     Возвращает true
4825   Записывает в HistoryData.ContentSources значение MoveTemp(NewContentSources)
4827 Возвращает false
```

<a id="sym-1017569"></a>

## SContentBrowser::HandleCollectionRenamed

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4831 · function

```
void SContentBrowser::HandleCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

AST · строки 4831–4870

```
4834 Объявляет — auto UpdateContentSources = [&CollectionContainer, &OriginalCollection, &NewCollection](const FAssetViewContentSources& ContentSources, FAssetViewContentSources& OutNewContentSources) { const int32 FoundIndex = ContentSources.GetCollections().IndexOfByPredicate([&CollectionContainer, &OriginalCollection](const FCollectionRef& Collection) { return &CollectionContainer == Collection.Container.Get() && OriginalCollection.Name == Collection.Name && OriginalCollection.Type == Collection.Type; }); if (FoundIndex != INDEX_NONE) { TArray<FCollectionRef> NewCollections = ContentSources.GetCollections(); NewCollections[FoundIndex] = FCollectionRef(CollectionContainer.AsShared(), NewCollection); OutNewContentSources = ContentSources; OutNewContentSources.SetCollections(NewCollections); return true; } return false; };
4855 Объявляет — FAssetViewContentSources NewContentSources;
4856 Если (UpdateContentSources(LegacyContentSourceWidgets->AssetViewPtr->GetContentSources(), NewContentSources))
4858   Вызывает LegacyContentSourceWidgets->AssetViewPtr->SetContentSources(NewContentSources)
4862 Вызывает HistoryManager.RewriteHistoryData([&UpdateContentSources](FHistoryData& HistoryData) { FAssetViewContentSources NewContentSources; if (UpdateContentSources(HistoryData.ContentSources, NewContentSources)) { HistoryData.ContentSources = MoveTemp(NewContentSources); } })
```

<a id="sym-1017570"></a>

## SContentBrowser::HandleCollectionRenamed::__anond82514f61e02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4835 · function

```
SContentBrowser::HandleCollectionRenamed::__anond82514f61e02(const FAssetViewContentSources& ContentSources, FAssetViewContentSources& OutNewContentSources)
```

Лямбда AST · строки 4835–4852

```
4834 Захват лямбды — [&CollectionContainer, &OriginalCollection, &NewCollection]
4836 Объявляет — const int32 FoundIndex = ContentSources.GetCollections().IndexOfByPredicate([&CollectionContainer, &OriginalCollection](const FCollectionRef& Collection) { return &CollectionContainer == Collection.Container.Get() && OriginalCollection.Name == Collection.Name && OriginalCollection.Type == Collection.Type; });
4842 Если (FoundIndex != INDEX_NONE)
4844   Объявляет — TArray<FCollectionRef> NewCollections = ContentSources.GetCollections();
4845   Записывает в NewCollections[FoundIndex] значение FCollectionRef(CollectionContainer.AsShared(), NewCollection)
4847   Записывает в OutNewContentSources значение ContentSources
4848   Вызывает OutNewContentSources.SetCollections(NewCollections)
4849   Возвращает true
4851 Возвращает false
```

<a id="sym-1017571"></a>

## SContentBrowser::HandleCollectionRenamed::__anond82514f61e02::__anond82514f61f02

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4837 · function

```
SContentBrowser::HandleCollectionRenamed::__anond82514f61e02::__anond82514f61f02(const FCollectionRef& Collection)
```

Лямбда AST · строки 4837–4841

```
4836 Захват лямбды — [&CollectionContainer, &OriginalCollection]
4838 Возвращает &CollectionContainer == Collection.Container.Get() && OriginalCollection.Name == Collection.Name && OriginalCollection.Type == Collection.Type
```

<a id="sym-1017572"></a>

## SContentBrowser::HandleCollectionRenamed::__anond82514f62002

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4863 · function

```
SContentBrowser::HandleCollectionRenamed::__anond82514f62002(FHistoryData& HistoryData)
```

Лямбда AST · строки 4863–4869

```
4862 Захват лямбды — [&UpdateContentSources]
4864 Объявляет — FAssetViewContentSources NewContentSources;
4865 Если (UpdateContentSources(HistoryData.ContentSources, NewContentSources))
4867   Записывает в HistoryData.ContentSources значение MoveTemp(NewContentSources)
```

<a id="sym-1017573"></a>

## SContentBrowser::HandleCollectionUpdated

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4872 · function

```
void SContentBrowser::HandleCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 4872–4892

```
4874 Объявляет — const FAssetViewContentSources& ContentSources = LegacyContentSourceWidgets->AssetViewPtr->GetContentSources();
4877 Если (ContentSources.IsDynamicCollection())
4879   Объявляет — const FCollectionRef& DynamicCollection = ContentSources.GetCollections()[0];
4880   Если (DynamicCollection.Container.Get() == &CollectionContainer && DynamicCollection.Name == Collection.Name && DynamicCollection.Type == Collection.Type)
4884     Объявляет — FString DynamicQueryString;
4885     Вызывает DynamicCollection.Container->GetDynamicQueryText(DynamicCollection.Name, DynamicCollection.Type, DynamicQueryString)
4887     Объявляет — const FText DynamicQueryText = FText::FromString(DynamicQueryString);
4888     Вызывает SetSearchBoxText(DynamicQueryText)
4889     Вызывает LegacyContentSourceWidgets->SearchBoxPtr->SetText(DynamicQueryText)
```

<a id="sym-1017574"></a>

## SContentBrowser::HandlePathRemoved

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4894 · function

```
void SContentBrowser::HandlePathRemoved(const FName Path)
```

AST · строки 4894–4901

```
4896 Вызывает HistoryManager.RemoveHistoryData([&Path](const FHistoryData& HistoryData) { return HistoryData.ContentSources.GetVirtualPaths().Num() == 1 && HistoryData.ContentSources.GetVirtualPaths().Contains(Path); })
```

<a id="sym-1017575"></a>

## SContentBrowser::HandlePathRemoved::__anond82514f62102

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4897 · function

```
SContentBrowser::HandlePathRemoved::__anond82514f62102(const FHistoryData& HistoryData)
```

Лямбда AST · строки 4897–4900

```
4896 Захват лямбды — [&Path]
4898 Возвращает HistoryData.ContentSources.GetVirtualPaths().Num() == 1 && HistoryData.ContentSources.GetVirtualPaths().Contains(Path)
```

<a id="sym-1017576"></a>

## SContentBrowser::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4903 · function

```
void SContentBrowser::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

AST · строки 4903–4930

```
4905 Перебор — for (const FContentBrowserItemDataUpdate& ItemDataUpdate : InUpdatedItems)
4907   Если (!ItemDataUpdate.GetItemData().IsFolder())
4909     Переходит к следующей итерации — continue;
4912   Выбор ветви — switch (ItemDataUpdate.GetUpdateType())
4914     Ветка EContentBrowserItemUpdateType::Moved
4915       Вызывает HandlePathRemoved(ItemDataUpdate.GetPreviousVirtualPath())
4916       Выходит из ближайшего цикла или switch — break;
4918     Ветка EContentBrowserItemUpdateType::Removed
4919       Вызывает HandlePathRemoved(ItemDataUpdate.GetItemData().GetVirtualPath())
4920       Выходит из ближайшего цикла или switch — break;
4922     Ветка EContentBrowserItemUpdateType::Unmounted
4923       Вызывает HandlePathRemoved(ItemDataUpdate.GetItemData().GetVirtualPath())
4924       Выходит из ближайшего цикла или switch — break;
4926     Ветка default
4927       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017577"></a>

## SContentBrowser::GetSearchAssetsHintText

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4932 · function

```
FText SContentBrowser::GetSearchAssetsHintText() const
```

AST · строки 4932–4961

```
4934 Если (LegacyContentSourceWidgets->PathViewPtr.IsValid())
4936   Объявляет — TArray<FContentBrowserItem> Paths = LegacyContentSourceWidgets->PathViewPtr->GetSelectedFolderItems();
4937   Если (Paths.Num() > 0)
4939     Объявляет — FString SearchHint = NSLOCTEXT( "ContentBrowser", "SearchBoxPartialHint", "Search" ).ToString();
4940     Обновляет SearchHint операцией += с TEXT(" ")
4941     Цикл — for(int32 i = 0; i < Paths.Num(); i++)
4943       Объявляет — const FString PathDisplayNameString = Paths[i].GetDisplayName().ToString();
4944       Если (PathDisplayNameString.IsEmpty())
4946         Переходит к следующей итерации — continue;
4949       Обновляет SearchHint операцией += с PathDisplayNameString
4950       Если (i + 1 < Paths.Num())
4952         Обновляет SearchHint операцией += с ", "
4956     Возвращает FText::FromString(SearchHint)
4960 Возвращает NSLOCTEXT( "ContentBrowser", "SearchBoxHint", "Search Assets" )
```

<a id="sym-1017578"></a>

## ExtractAssetSearchFilterTerms

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 4963 · function

```
void ExtractAssetSearchFilterTerms(const FText & SearchText,FString * OutFilterKey,FString * OutFilterValue,int32 * OutSuggestionInsertionIndex)
```

AST · строки 4963–5048

```
4965 Объявляет — const FString SearchString = SearchText.ToString();
4967 Если (OutFilterKey)
4969   Вызывает OutFilterKey->Reset()
4971 Если (OutFilterValue)
4973   Вызывает OutFilterValue->Reset()
4975 Если (OutSuggestionInsertionIndex)
4977   Записывает в *OutSuggestionInsertionIndex значение SearchString.Len()
4981 Объявляет — FTextFilterExpressionEvaluator LocalFilter(ETextFilterExpressionEvaluatorMode::Complex);
4982 Вызывает LocalFilter.SetFilterText(SearchText)
4987 Объявляет — const TArray<FExpressionToken>& FilterTokens = LocalFilter.GetFilterExpressionTokens();
4988 Если (FilterTokens.Num() > 0)
4990   Объявляет — const FExpressionToken& LastToken = FilterTokens.Last();
4993   Если (LastToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
4995     Если (OutFilterValue)
4997       Записывает в *OutFilterValue значение LastToken.Context.GetString()
4999     Если (OutSuggestionInsertionIndex)
5001       Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, LastToken.Context.GetCharacterIndex())
5004     Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 2))
5006       Объявляет — const FExpressionToken& ComparisonToken = FilterTokens[FilterTokens.Num() - 2];
5007       Если (ComparisonToken.Node.Cast<TextFilterExpressionParser::FEqual>())
5009         Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 3))
5011           Объявляет — const FExpressionToken& KeyToken = FilterTokens[FilterTokens.Num() - 3];
5012           Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
5014             Если (OutFilterKey)
5016               Записывает в *OutFilterKey значение KeyToken.Context.GetString()
5018             Если (OutSuggestionInsertionIndex)
5020               Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, KeyToken.Context.GetCharacterIndex())
5029   Иначе
5029     Если (LastToken.Node.Cast<TextFilterExpressionParser::FEqual>())
5031       Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 2))
5033         Объявляет — const FExpressionToken& KeyToken = FilterTokens[FilterTokens.Num() - 2];
5034         Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
5036           Если (OutFilterKey)
5038             Записывает в *OutFilterKey значение KeyToken.Context.GetString()
5040           Если (OutSuggestionInsertionIndex)
5042             Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, KeyToken.Context.GetCharacterIndex())
```

<a id="sym-1017579"></a>

## SContentBrowser::OnAssetSearchSuggestionFilter

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5050 · function

```
void SContentBrowser::OnAssetSearchSuggestionFilter(const FText & SearchText,TArray<FAssetSearchBoxSuggestion> & PossibleSuggestions,FText & SuggestionHighlightText) const
```

AST · строки 5050–5158

```
5053 Вызывает check(PossibleSuggestions.Num() == 0)
5055 Объявляет — FString FilterKey;
5056 Объявляет — FString FilterValue;
5057 Вызывает ExtractAssetSearchFilterTerms(SearchText, &FilterKey, &FilterValue, nullptr)
5059 Объявляет — auto PassesValueFilter = [&FilterValue](const FString& InOther) { return FilterValue.IsEmpty() || InOther.Contains(FilterValue); };
5064 Объявляет — auto SortPredicate = [](const FAssetSearchBoxSuggestion& A, const FAssetSearchBoxSuggestion& B) { return A.DisplayName.CompareTo(B.DisplayName) < 0; };
5069 Если (FilterKey.IsEmpty() || (FilterKey == TEXT("Type") || FilterKey == TEXT("Class")))
5071   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
5072   Объявляет — TArray< TWeakPtr<IAssetTypeActions> > AssetTypeActionsList;
5073   Вызывает AssetToolsModule.Get().GetAssetTypeActionsList(AssetTypeActionsList)
5075   Объявляет — const int32 StartIndex = PossibleSuggestions.Num();
5076   Объявляет — const FText TypesCategoryName = NSLOCTEXT("ContentBrowser", "TypesCategoryName", "Types");
5077   Цикл — for (auto TypeActionsIt = AssetTypeActionsList.CreateConstIterator(); TypeActionsIt; ++TypeActionsIt)
5079     Если ((*TypeActionsIt).IsValid())
5081       Объявляет — const TSharedPtr<IAssetTypeActions> TypeActions = (*TypeActionsIt).Pin();
5082       Если (TypeActions->GetSupportedClass())
5084         Объявляет — const FString TypeName = TypeActions->GetSupportedClass()->GetName();
5085         Объявляет — const FText TypeDisplayName = TypeActions->GetSupportedClass()->GetDisplayNameText();
5086         Объявляет — FString TypeSuggestion = FString::Printf(TEXT("Type=%s"), *TypeName);
5087         Если (PassesValueFilter(TypeSuggestion))
5089           Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion{ MoveTemp(TypeSuggestion), TypeDisplayName, TypesCategoryName })
5095   Вызывает Algo::Sort(TArrayView<FAssetSearchBoxSuggestion>(PossibleSuggestions.GetData() + StartIndex, PossibleSuggestions.Num() - StartIndex), SortPredicate)
5098 Если (FilterKey.IsEmpty() || (FilterKey == TEXT("Collection") || FilterKey == TEXT("Tag")))
5100   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
5102   Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
5103   Вызывает CollectionManager.GetVisibleCollectionContainers(CollectionContainers)
5105   Объявляет — const int32 StartIndex = PossibleSuggestions.Num();
5106   Объявляет — const FText CollectionsCategoryName = NSLOCTEXT("ContentBrowser", "CollectionsCategoryName", "Collections");
5107   Объявляет — TArray<FCollectionNameType> AllCollections;
5108   Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
5110     Вызывает AllCollections.Reset()
5111     Вызывает CollectionContainer->GetCollections(AllCollections)
5113     Перебор — for (const FCollectionNameType& Collection : AllCollections)
5115       Объявляет — FString CollectionName = Collection.Name.ToString();
5116       Объявляет — FString CollectionSuggestion = FString::Printf(TEXT("Collection=%s"), *CollectionName);
5117       Если (PassesValueFilter(CollectionSuggestion))
5119         Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion{ MoveTemp(CollectionSuggestion), FText::FromString(MoveTemp(CollectionName)), CollectionsCategoryName })
5124   Вызывает Algo::Sort(TArrayView<FAssetSearchBoxSuggestion>(PossibleSuggestions.GetData() + StartIndex, PossibleSuggestions.Num() - StartIndex), SortPredicate)
5127   Вызывает PossibleSuggestions.SetNum(StartIndex + Algo::Unique( TArrayView<FAssetSearchBoxSuggestion>(PossibleSuggestions.GetData() + StartIndex, PossibleSuggestions.Num() - StartIndex), [](const FAssetSearchBoxSuggestion& A, const FAssetSearchBoxSuggestion& B) { return A.SuggestionString.Compare(B.SuggestionString) == 0; }))
5135 Если (FilterKey.IsEmpty())
5137   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
5139   Объявляет — const int32 StartIndex = PossibleSuggestions.Num();
5140   Объявляет — const FText MetaDataCategoryName = NSLOCTEXT("ContentBrowser", "MetaDataCategoryName", "Meta-Data");
5141   Объявляет — FString TagNameStr;
5142   Вызывает AssetRegistry.ReadLockEnumerateAllTagToAssetDatas( [&PassesValueFilter, &PossibleSuggestions, &MetaDataCategoryName, &TagNameStr](FName TagName, IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets) { TagName.ToString(TagNameStr); if (PassesValueFilter(TagNameStr)) { PossibleSuggestions.Add(FAssetSearchBoxSuggestion{ TagNameStr, FText::FromString(TagNameStr), MetaDataCategoryName }); } return true; })
5154   Вызывает Algo::Sort(TArrayView<FAssetSearchBoxSuggestion>(PossibleSuggestions.GetData() + StartIndex, PossibleSuggestions.Num() - StartIndex), SortPredicate)
5157 Записывает в SuggestionHighlightText значение FText::FromString(FilterValue)
```

<a id="sym-1017580"></a>

## SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62202

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5060 · function

```
SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62202(const FString& InOther)
```

Лямбда AST · строки 5060–5062

```
5059 Захват лямбды — [&FilterValue]
5061 Возвращает FilterValue.IsEmpty() || InOther.Contains(FilterValue)
```

<a id="sym-1017581"></a>

## SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62302

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5065 · function

```
SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62302(const FAssetSearchBoxSuggestion& A, const FAssetSearchBoxSuggestion& B)
```

Лямбда AST · строки 5065–5067

```
5064 Захват лямбды — []
5066 Возвращает A.DisplayName.CompareTo(B.DisplayName) < 0
```

<a id="sym-1017582"></a>

## SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62402

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5130 · function

```
SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62402(const FAssetSearchBoxSuggestion& A, const FAssetSearchBoxSuggestion& B)
```

Лямбда AST · строки 5130–5132

```
5129 Захват лямбды — []
5131 Возвращает A.SuggestionString.Compare(B.SuggestionString) == 0
```

<a id="sym-1017583"></a>

## SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62502

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5144 · function

```
SContentBrowser::OnAssetSearchSuggestionFilter::__anond82514f62502(FName TagName, IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets)
```

Лямбда AST · строки 5144–5152

```
5143 Захват лямбды — [&PassesValueFilter, &PossibleSuggestions, &MetaDataCategoryName, &TagNameStr]
5145 Вызывает TagName.ToString(TagNameStr)
5146 Если (PassesValueFilter(TagNameStr))
5148   Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion{ TagNameStr, FText::FromString(TagNameStr), MetaDataCategoryName })
5151 Возвращает true
```

<a id="sym-1017584"></a>

## SContentBrowser::OnAssetSearchSuggestionChosen

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5160 · function

```
FText SContentBrowser::OnAssetSearchSuggestionChosen(const FText & SearchText,const FString & Suggestion) const
```

AST · строки 5160–5170

```
5162 Объявляет — int32 SuggestionInsertionIndex = 0;
5163 Вызывает ExtractAssetSearchFilterTerms(SearchText, nullptr, nullptr, &SuggestionInsertionIndex)
5165 Объявляет — FString SearchString = SearchText.ToString();
5166 Вызывает SearchString.RemoveAt(SuggestionInsertionIndex, SearchString.Len() - SuggestionInsertionIndex, EAllowShrinking::No)
5167 Вызывает SearchString.Append(Suggestion)
5169 Возвращает FText::FromString(SearchString)
```

<a id="sym-1017585"></a>

## SContentBrowser::GetItemContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5172 · function

```
TSharedPtr<SWidget> SContentBrowser::GetItemContextMenu(TArrayView<const FContentBrowserItem> SelectedItems,EContentBrowserViewContext ViewContext)
```

AST · строки 5172–5293

```
5175 Объявляет — TArray<FContentBrowserItem> SelectedFolders;
5176 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
5178   Если (SelectedItem.IsFolder())
5180     Вызывает SelectedFolders.Add(SelectedItem)
5184 Объявляет — const bool bIsControlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
5185 Объявляет — const bool bIsAssetViewContext = ViewContext == EContentBrowserViewContext::AssetView;
5186 Объявляет — const bool bShouldForceAddMenu = bIsControlDown && bIsAssetViewContext;
5189 Если (SelectedFolders.Num() > 0 && !bShouldForceAddMenu)
5195   Если (ViewContext != EContentBrowserViewContext::AssetView)
5197     Вызывает LegacyContentSourceWidgets->AssetViewPtr->ClearSelection()
5201   Вызывает LegacyContentSourceWidgets->PathContextMenu->SetSelectedFolders(SelectedFolders)
5203   Объявляет — TArray<FString> SelectedPackagePaths;
5204   Объявляет — bool bPhysicalPathExists = false;
5205   Перебор — for (const FContentBrowserItem& SelectedFolder : SelectedFolders)
5207     Объявляет — FName PackagePath;
5208     Если (SelectedFolder.Legacy_TryGetPackagePath(PackagePath))
5210       Вызывает SelectedPackagePaths.Add(PackagePath.ToString())
5213     Если (!bPhysicalPathExists)
5215       Объявляет — FString PhysicalPath;
5216       Если (SelectedFolder.GetItemPhysicalPath(PhysicalPath) && FPaths::DirectoryExists(PhysicalPath))
5218         Записывает в bPhysicalPathExists значение true
5223   Объявляет — TSharedPtr<FExtender> Extender;
5224   Если (SelectedPackagePaths.Num() > 0)
5226     Записывает в Extender значение GetPathContextMenuExtender(SelectedPackagePaths)
5229   Объявляет — UContentBrowserFolderContext* Context = NewObject<UContentBrowserFolderContext>();
5230   Записывает в Context->ContentBrowser значение SharedThis(this)
5232   Записывает в Context->OnCreateNewFolder значение ViewContext == EContentBrowserViewContext::AssetView ? FOnCreateNewFolder::CreateSP(LegacyContentSourceWidgets->AssetViewPtr.Get(), &SAssetView::NewFolderItemRequested) : FOnCreateNewFolder::CreateSP(LegacyContentSourceWidgets->PathViewPtr.Get(), &SPathView::NewFolderItemRequested)
5236   Вызывает ContentBrowserUtils::CountPathTypes(SelectedPackagePaths, Context->NumAssetPaths, Context->NumClassPaths)
5238   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
5239   Записывает в Context->bCanBeModified значение AssetToolsModule.Get().AllPassWritableFolderFilter(SelectedPackagePaths)
5241   Если (SelectedPackagePaths.Num() == 0)
5243     Записывает в Context->bCanBeModified значение false
5246   Если (!bPhysicalPathExists)
5248     Записывает в Context->bNoFolderOnDisk значение true
5251   Объявляет — FToolMenuContext MenuContext(Commands, Extender, Context);
5254   Объявляет — UContentBrowserDataMenuContext_FolderMenu* DataContextObject = NewObject<UContentBrowserDataMenuContext_FolderMenu>();
5256   Записывает в DataContextObject->SelectedItems значение SelectedItems
5257   Записывает в DataContextObject->bCanBeModified значение Context->bCanBeModified
5258   Записывает в DataContextObject->ParentWidget значение ViewContext == EContentBrowserViewContext::AssetView ? TSharedPtr<SWidget>(LegacyContentSourceWidgets->AssetViewPtr) : ViewContext == EContentBrowserViewContext::FavoriteView ? TSharedPtr<SWidget>(LegacyContentSourceWidgets->FavoritePathViewPtr) : TSharedPtr<SWidget>(LegacyContentSourceWidgets->PathViewPtr)
5264   Вызывает MenuContext.AddObject(DataContextObject)
5268   Объявляет — TArray<FName> SelectedVirtualPaths;
5269   Перебор — for (const FContentBrowserItem& SelectedFolder : SelectedFolders)
5271     Вызывает SelectedVirtualPaths.Add(SelectedFolder.GetVirtualPath())
5273   Вызывает AppendNewMenuContextObjects(EContentBrowserDataMenuContext_AddNewMenuDomain::PathView, SelectedVirtualPaths, MenuContext, nullptr, Context->bCanBeModified)
5276   Записывает в Context->SelectedPackagePaths значение MoveTemp(SelectedPackagePaths)
5277   Возвращает UToolMenus::Get()->GenerateWidget("ContentBrowser.FolderContextMenu", MenuContext)
5279 Иначе
5279   Если (ViewContext == EContentBrowserViewContext::AssetView)
5281     Если (SelectedItems.IsEmpty() || bShouldForceAddMenu)
5284       Возвращает MakeAddNewContextMenu(EContentBrowserDataMenuContext_AddNewMenuDomain::AssetView, nullptr)
5286     Иначе
5288       Возвращает LegacyContentSourceWidgets->AssetContextMenu->MakeContextMenu(SelectedItems, LegacyContentSourceWidgets->AssetViewPtr->GetContentSources(), Commands)
5292 Возвращает nullptr
```

<a id="sym-1017586"></a>

## SContentBrowser::PopulateFolderContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5295 · function

```
void SContentBrowser::PopulateFolderContextMenu(UToolMenu * Menu)
```

AST · строки 5295–5351

```
5297 Объявляет — UContentBrowserFolderContext* Context = Menu->FindContext<UContentBrowserFolderContext>();
5298 Вызывает check(Context)
5300 Объявляет — const TArray<FContentBrowserItem>& SelectedFolders = LegacyContentSourceWidgets->PathContextMenu->GetSelectedFolders();
5303 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
5304 Объявляет — const bool bCanCreateNewFolder = SelectedFolders.Num() == 1 && ContentBrowserData->CanCreateFolder(SelectedFolders[0].GetVirtualPath(), nullptr);
5306 Объявляет — FText NewFolderToolTip;
5307 Если (SelectedFolders.Num() == 1)
5309   Если (bCanCreateNewFolder)
5311     Записывает в NewFolderToolTip значение FText::Format(LOCTEXT("NewFolderTooltip_CreateIn", "Create a new folder in {0}."), ContentBrowserData->ConvertVirtualPathToDisplay(SelectedFolders[0]))
5313   Иначе
5315     Записывает в NewFolderToolTip значение FText::Format(LOCTEXT("NewFolderTooltip_InvalidPath", "Cannot create new folders in {0}."), ContentBrowserData->ConvertVirtualPathToDisplay(SelectedFolders[0]))
5318 Иначе
5320   Записывает в NewFolderToolTip значение LOCTEXT("NewFolderTooltip_InvalidNumberOfPaths", "Can only create folders when there is a single path selected.")
5324 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
5326 Если (Context->bCanBeModified)
5329   Вызывает Section.AddMenuEntry( "NewFolder", LOCTEXT("NewFolder", "New Folder"), NewFolderToolTip, FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.NewFolderIcon"), FUIAction( FExecuteAction::CreateSP(this, &SContentBrowser::CreateNewFolder, SelectedFolders.Num() > 0 ? SelectedFolders[0].GetVirtualPath().ToString() : FString(), Context->OnCreateNewFolder), FCanExecuteAction::CreateLambda([bCanCreateNewFolder] { return bCanCreateNewFolder; }) ) )
5341 Вызывает Section.AddMenuEntry( "FolderContext", LOCTEXT("ShowInNewContentBrowser", "Show in New Content Browser"), LOCTEXT("ShowInNewContentBrowserTooltip", "Opens a new Content Browser at this folder location (at least 1 Content Browser window needs to be locked)"), FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.TabIcon"), FUIAction(FExecuteAction::CreateSP(this, &SContentBrowser::OpenNewContentBrowser)) )
5350 Вызывает LegacyContentSourceWidgets->PathContextMenu->MakePathViewContextMenu(Menu)
```

<a id="sym-1017587"></a>

## SContentBrowser::PopulateFolderContextMenu::__anond82514f62602

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5336 · function

```
SContentBrowser::PopulateFolderContextMenu::__anond82514f62602
```

Лямбда AST · строки 5336–5336

```
5336 Захват лямбды — [bCanCreateNewFolder]
5336 Возвращает bCanCreateNewFolder
```

<a id="sym-1017588"></a>

## SContentBrowser::CreateNewFolder

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5353 · function

```
void SContentBrowser::CreateNewFolder(FString FolderPath,FOnCreateNewFolder InOnCreateNewFolder)
```

AST · строки 5353–5385

```
5355 Объявляет — const FText DefaultFolderBaseName = LOCTEXT("DefaultFolderName", "NewFolder");
5356 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
5359 Объявляет — FString DefaultFolderName = DefaultFolderBaseName.ToString();
5360 Объявляет — int32 NewFolderPostfix = 0;
5361 Объявляет — FName CombinedPathName;
5362 Цикл — for (;;)
5364   Объявляет — FString CombinedPathNameStr = FolderPath / DefaultFolderName;
5365   Если (NewFolderPostfix > 0)
5367     Вызывает CombinedPathNameStr.AppendInt(NewFolderPostfix)
5369   Операция — ++NewFolderPostfix
5371   Записывает в CombinedPathName значение *CombinedPathNameStr
5373   Объявляет — const FContentBrowserItem ExistingFolder = ContentBrowserData->GetItemAtPath(CombinedPathName, EContentBrowserItemTypeFilter::IncludeFolders);
5374   Если (!ExistingFolder.IsValid())
5376     Выходит из ближайшего цикла или switch — break;
5380 Объявляет — const FContentBrowserItemTemporaryContext NewFolderItem = ContentBrowserData->CreateFolder(CombinedPathName);
5381 Если (NewFolderItem.IsValid())
5383   Вызывает InOnCreateNewFolder.ExecuteIfBound(NewFolderItem)
```

<a id="sym-1017589"></a>

## SContentBrowser::OpenNewContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5387 · function

```
void SContentBrowser::OpenNewContentBrowser()
```

AST · строки 5387–5391

```
5389 Объявляет — const TArray<FContentBrowserItem> SelectedFolders = LegacyContentSourceWidgets->PathContextMenu->GetSelectedFolders();
5390 Вызывает FContentBrowserSingleton::Get().SyncBrowserToItems(SelectedFolders, false, true, NAME_None, true)
```

<a id="sym-1017590"></a>

## SContentBrowser::GetConstInstanceConfig

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5393 · function

```
const FContentBrowserInstanceConfig * SContentBrowser::GetConstInstanceConfig() const
```

Возвращает результат ContentBrowserUtils::GetConstInstanceConfig с аргументами InstanceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5393–5396

```
5395 Возвращает ContentBrowserUtils::GetConstInstanceConfig(InstanceName)
```

<a id="sym-1017591"></a>

## SContentBrowser::GetMutableInstanceConfig

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5398 · function

```
FContentBrowserInstanceConfig * SContentBrowser::GetMutableInstanceConfig()
```

AST · строки 5398–5413

```
5400 Если (InstanceName.IsNone())
5402   Возвращает nullptr
5405 Объявляет — UContentBrowserConfig* Config = UContentBrowserConfig::Get();
5406 Если (Config == nullptr)
5408   Возвращает nullptr
5411 Объявляет — FContentBrowserInstanceConfig* InstanceConfig = Config->Instances.Find(InstanceName);
5412 Возвращает InstanceConfig
```

<a id="sym-1017592"></a>

## SContentBrowser::CreateEditorConfigIfRequired

Source/Editor/ContentBrowser/Private/SContentBrowser.cpp, строка 5415 · function

```
FContentBrowserInstanceConfig * SContentBrowser::CreateEditorConfigIfRequired()
```

AST · строки 5415–5448

```
5417 Объявляет — UContentBrowserConfig* Config = UContentBrowserConfig::Get();
5418 Если (Config == nullptr)
5420   Возвращает nullptr
5423 Объявляет — FContentBrowserInstanceConfig* InstanceConfig = Config->Instances.Find(InstanceName);
5424 Если (InstanceConfig != nullptr)
5426   Возвращает InstanceConfig
5429 Записывает в InstanceConfig значение &Config->Instances.Add(InstanceName, FContentBrowserInstanceConfig())
5431 Объявляет — const UContentBrowserSettings* Settings = GetDefault<UContentBrowserSettings>();
5432 Записывает в InstanceConfig->bShowEngineContent значение Settings->GetDisplayEngineFolder()
5433 Записывает в InstanceConfig->bShowDeveloperContent значение Settings->GetDisplayDevelopersFolder()
5434 Записывает в InstanceConfig->bShowLocalizedContent значение Settings->GetDisplayL10NFolder()
5435 Записывает в InstanceConfig->bShowPluginContent значение Settings->GetDisplayPluginFolders()
5436 Записывает в InstanceConfig->bShowFolders значение Settings->DisplayFolders
5437 Записывает в InstanceConfig->bShowEmptyFolders значение Settings->DisplayEmptyFolders
5438 Записывает в InstanceConfig->bShowCppFolders значение Settings->GetDisplayCppFolders()
5439 Записывает в InstanceConfig->bFavoritesExpanded значение Settings->GetDisplayFavorites()
5440 Записывает в InstanceConfig->bSearchAssetPaths значение Settings->GetIncludeAssetPaths()
5441 Записывает в InstanceConfig->bSearchClasses значение Settings->GetIncludeClassNames()
5442 Записывает в InstanceConfig->bSearchCollections значение Settings->GetIncludeCollectionNames()
5443 Записывает в InstanceConfig->bFilterRecursively значение Settings->FilterRecursively
5445 Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
5447 Возвращает InstanceConfig
```

<a id="sym-1017593"></a>

## SContentBrowser::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 104 · function

```
SContentBrowser::SLATE_BEGIN_ARGS(SContentBrowser)
```

AST · строки 104–108

```
105 Инициализирует — : _ContainingTab() , _InitiallyLocked(false) , _IsDrawer(false)
108 Пустое тело функции.
```

<a id="sym-1017594"></a>

## SContentBrowser::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 110 · prototype

```
SContentBrowser::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ContainingTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The tab in which the content browser resides
```

<a id="sym-1017595"></a>

## SContentBrowser::~SContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 119 · prototype

```
SContentBrowser::~SContentBrowser()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017366)

<a id="sym-1017596"></a>

## SContentBrowser::ShouldShowRedirectors

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 121 · prototype

```
bool SContentBrowser::ShouldShowRedirectors() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017367)

<a id="sym-1017597"></a>

## SContentBrowser::Construct

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 124 · prototype

```
void SContentBrowser::Construct(const FArguments & InArgs,const FName & InstanceName,const FContentBrowserConfig * Config)
```

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1017598"></a>

## SContentBrowser::OnDragLeave

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 126 · prototype

```
void SContentBrowser::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017369)

<a id="sym-1017599"></a>

## SContentBrowser::CreateNewAsset

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 129 · prototype

```
void SContentBrowser::CreateNewAsset(const FString & DefaultAssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017422)

Комментарий исходника

```
Sets up an inline-name for the creation of a new asset using the specified path and the specified class and/or factory
```

<a id="sym-1017600"></a>

## SContentBrowser::SyncToAssets

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 139 · prototype

```
void SContentBrowser::SyncToAssets(TArrayView<const FAssetData> AssetDataList,const bool bAllowImplicitSync=false,const bool bDisableFiltersThatHideAssets=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017424)

Комментарий исходника

```
Changes sources to show the specified assets and selects them in the asset view

@param AssetDataList		- A list of assets to sync the view to

@param bAllowImplicitSync	- true to allow the view to sync to parent folders if they are already selected,
							  false to force the view to select the explicit Parent folders of each asset
```

<a id="sym-1017601"></a>

## SContentBrowser::SyncToFolders

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 149 · prototype

```
void SContentBrowser::SyncToFolders(TArrayView<const FString> FolderList,const bool bAllowImplicitSync=false)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017425)

Комментарий исходника

```
Changes sources to show the specified folders and selects them in the asset view

@param FolderList			- A list of folders to sync the view to

@param bAllowImplicitSync	- true to allow the view to sync to parent folders if they are already selected,
							  false to force the view to select the explicit Parent folders of each asset
```

<a id="sym-1017602"></a>

## SContentBrowser::SyncToCollections

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 156 · prototype

```
void SContentBrowser::SyncToCollections(TArrayView<const FCollectionRef> CollectionsToSync)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017426)

Комментарий исходника

```
Changes sources to show the specified collections and selects them in the collection view

@param CollectionsToSync	- A list of collections to sync the view to
```

<a id="sym-1017603"></a>

## SContentBrowser::SyncToItems

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 166 · prototype

```
void SContentBrowser::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync=false,const bool bDisableFiltersThatHideAssets=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017428)

Комментарий исходника

```
Changes sources to show the specified items and selects them in the asset view

@param ItemsToSync			- A list of items to sync the view to

@param bAllowImplicitSync	- true to allow the view to sync to parent folders if they are already selected,
							  false to force the view to select the explicit Parent folders of each asset
```

<a id="sym-1017604"></a>

## SContentBrowser::SyncToLegacy

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 177 · prototype

```
void SContentBrowser::SyncToLegacy(TArrayView<const FAssetData> AssetDataList,TArrayView<const FString> FolderList,const bool bAllowImplicitSync=false,const bool bDisableFiltersThatHideAssets=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017429)

Комментарий исходника

```
Changes sources to show the specified assets and folders and selects them in the asset view

@param AssetDataList		- A list of assets to sync the view to
@param FolderList			- A list of folders to sync the view to

@param bAllowImplicitSync	- true to allow the view to sync to parent folders if they are already selected,
							  false to force the view to select the explicit Parent folders of each asset
```

<a id="sym-1017605"></a>

## SContentBrowser::SyncTo

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 187 · prototype

```
void SContentBrowser::SyncTo(const FContentBrowserSelection & ItemSelection,const bool bAllowImplicitSync=false,const bool bDisableFiltersThatHideAssets=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017430)

Комментарий исходника

```
Changes sources to show the specified items and selects them in the asset view

@param AssetDataList		- A list of assets to sync the view to

@param bAllowImplicitSync	- true to allow the view to sync to parent folders if they are already selected,
							  false to force the view to select the explicit Parent folders of each asset
```

<a id="sym-1017606"></a>

## SContentBrowser::SetIsPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 190 · prototype

```
void SContentBrowser::SetIsPrimaryContentBrowser(bool NewIsPrimary)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017431)

Комментарий исходника

```
Sets this content browser as the primary browser. The primary browser is the target for asset syncs and contributes to the global selection set.
```

<a id="sym-1017607"></a>

## SContentBrowser::CanSetAsPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 193 · prototype

```
bool SContentBrowser::CanSetAsPrimaryContentBrowser() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017432)

Комментарий исходника

```
Returns if this browser can be used as the primary browser.
```

<a id="sym-1017608"></a>

## SContentBrowser::GetTabManager

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 196 · prototype

```
TSharedPtr<FTabManager> SContentBrowser::GetTabManager() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017433)

Комментарий исходника

```
Gets the tab manager for the tab containing this browser
```

<a id="sym-1017609"></a>

## SContentBrowser::LoadSelectedObjectsIfNeeded

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 199 · prototype

```
void SContentBrowser::LoadSelectedObjectsIfNeeded()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017434)

Комментарий исходника

```
Loads all selected assets if unloaded
```

<a id="sym-1017610"></a>

## SContentBrowser::IsLegacyContentSourceActive

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 202 · prototype

```
bool SContentBrowser::IsLegacyContentSourceActive() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017435)

Комментарий исходника

```
Returns true if the legacy (asset view) content source is the active content source
```

<a id="sym-1017611"></a>

## SContentBrowser::GetSelectedAssets

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 205 · prototype

```
void SContentBrowser::GetSelectedAssets(TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017436)

Комментарий исходника

```
Returns all the assets that are selected in the asset view
```

<a id="sym-1017612"></a>

## SContentBrowser::GetSelectedFolders

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 208 · prototype

```
void SContentBrowser::GetSelectedFolders(TArray<FString> & SelectedFolders)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017437)

Комментарий исходника

```
Returns all the folders that are selected in the asset view
```

<a id="sym-1017613"></a>

## SContentBrowser::GetSelectedPathViewFolders

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 211 · prototype

```
TArray<FString> SContentBrowser::GetSelectedPathViewFolders()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017438)

Комментарий исходника

```
Returns the folders that are selected in the path view
```

<a id="sym-1017614"></a>

## SContentBrowser::SaveSettings

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 214 · prototype

```
void SContentBrowser::SaveSettings() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017439)

Комментарий исходника

```
Saves all persistent settings to config and returns a string identifier
```

<a id="sym-1017615"></a>

## SContentBrowser::SetSelectedPaths

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 217 · prototype

```
void SContentBrowser::SetSelectedPaths(const TArray<FString> & FolderPaths,bool bNeedsRefresh=false)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017460)

Комментарий исходника

```
Sets the content browser to show the specified paths
```

<a id="sym-1017616"></a>

## SContentBrowser::GetCurrentPath

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 220 · prototype

```
FString SContentBrowser::GetCurrentPath(const EContentBrowserPathType PathType) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017485)

Комментарий исходника

```
Gets the current path if one exists, otherwise returns empty string.
```

<a id="sym-1017617"></a>

## SContentBrowser::ForceShowPluginContent

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 227 · prototype

```
void SContentBrowser::ForceShowPluginContent(bool bEnginePlugin)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017461)

Комментарий исходника

```
Forces the content browser to show plugin content

@param bEnginePlugin		If true, the content browser will also be forced to show engine content
```

<a id="sym-1017618"></a>

## SContentBrowser::GetInstanceName

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 230 · prototype

```
const FName SContentBrowser::GetInstanceName() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017440)

Комментарий исходника

```
Get the unique name of this content browser's in
```

<a id="sym-1017619"></a>

## SContentBrowser::IsLocked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 233 · prototype

```
bool SContentBrowser::IsLocked() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017441)

Комментарий исходника

```
Returns true if this content browser does not accept syncing from an external source
```

<a id="sym-1017620"></a>

## SContentBrowser::SetKeyboardFocusOnSearch

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 236 · prototype

```
void SContentBrowser::SetKeyboardFocusOnSearch() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017442)

Комментарий исходника

```
Gives keyboard focus to the asset search box
```

<a id="sym-1017621"></a>

## SContentBrowser::CopySettingsFromBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 242 · prototype

```
void SContentBrowser::CopySettingsFromBrowser(TSharedPtr<SContentBrowser> OtherBrowser)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017443)

Комментарий исходника

```
Copies settings from a different browser to this browser
Note this overrides any settings already saved for this browser
```

<a id="sym-1017622"></a>

## SContentBrowser::OnKeyDown

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 245 · prototype

```
FReply SContentBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017444)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1017623"></a>

## SContentBrowser::OnMouseButtonDown

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 246 · prototype

```
FReply SContentBrowser::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017446)

<a id="sym-1017624"></a>

## SContentBrowser::OnPreviewMouseButtonDown

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 247 · prototype

```
FReply SContentBrowser::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017445)

<a id="sym-1017625"></a>

## SContentBrowser::OnMouseButtonDoubleClick

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 248 · prototype

```
FReply SContentBrowser::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017447)

<a id="sym-1017626"></a>

## SContentBrowser::CanWriteToCurrentPath

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 251 · prototype

```
bool SContentBrowser::CanWriteToCurrentPath() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017490)

Комментарий исходника

```
Returns true if current path can be written to
```

<a id="sym-1017627"></a>

## SContentBrowser::CanWriteToPath

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 254 · prototype

```
bool SContentBrowser::CanWriteToPath(const FContentBrowserItemPath InPath) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017491)

Комментарий исходника

```
Returns true if path can be written to
```

<a id="sym-1017628"></a>

## SContentBrowser::AddCustomTextFilter

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 257 · prototype

```
void SContentBrowser::AddCustomTextFilter(const FCustomTextFilterData & FilterData,bool bApplyFilter)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017492)

Комментарий исходника

```
Adds a new Custom Text Filter to the Filter List
```

<a id="sym-1017629"></a>

## SContentBrowser::DeleteCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 260 · prototype

```
void SContentBrowser::DeleteCustomTextFilterByLabel(const FText & FilterLabel)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017493)

Комментарий исходника

```
Deletes the specified Custom Text Filter
```

<a id="sym-1017630"></a>

## SContentBrowser::ModifyCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 263 · prototype

```
void SContentBrowser::ModifyCustomTextFilterByLabel(const FCustomTextFilterData & NewFilterData,const FText & FilterLabel)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017494)

Комментарий исходника

```
Modifies the specified Custom Text Filter
```

<a id="sym-1017631"></a>

## SContentBrowser::IsAssetViewDoneFiltering

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 266 · prototype

```
bool SContentBrowser::IsAssetViewDoneFiltering()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017495)

Комментарий исходника

```
Gets whether the AssetView in the Content Browser is done filtering
```

<a id="sym-1017632"></a>

## SContentBrowser::SetSearchText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 269 · prototype

```
void SContentBrowser::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017466)

Комментарий исходника

```
Sets the actual text in the Search Box
```

<a id="sym-1017633"></a>

## SContentBrowser::OnSearchBoxCommitted

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 272 · prototype

```
void SContentBrowser::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017470)

Комментарий исходника

```
Called by the editable text control when the user commits a text change
```

<a id="sym-1017634"></a>

## SContentBrowser::ToggleFolderFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 275 · prototype

```
void SContentBrowser::ToggleFolderFavorite(const TArray<FString> & FolderPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017376)

Комментарий исходника

```
Toggles the favorite status of an array of folders
```

<a id="sym-1017635"></a>

## SContentBrowser::EditFolderFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 278 · prototype

```
void SContentBrowser::EditFolderFavorite(const FContentBrowserItemPath & InItemPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017377)

Комментарий исходника

```
Edit favorite folder options
```

<a id="sym-1017636"></a>

## SContentBrowser::SetFilterLayout

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 281 · prototype

```
void SContentBrowser::SetFilterLayout(EFilterBarLayout InFilterBarLayout) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017378)

Комментарий исходника

```
Sets the Content Browser filter layout to either vertical or horizontal
```

<a id="sym-1017637"></a>

## SContentBrowser::GetFilterLayout

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 284 · prototype

```
EFilterBarLayout SContentBrowser::GetFilterLayout() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017379)

Комментарий исходника

```
Gets the current Content Browser filter layout
```

<a id="sym-1017638"></a>

## SContentBrowser::GetActiveFilterContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 287 · prototype

```
TSharedPtr<SWidget> SContentBrowser::GetActiveFilterContainer() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017380)

Комментарий исходника

```
Gets a pointer to the active filter container widget (Horizontal or Vertical), nullptr if neither is active
```

<a id="sym-1017639"></a>

## SContentBrowser::PrepareToSyncItems

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 293 · prototype

```
void SContentBrowser::PrepareToSyncItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bDisableFiltersThatHideAssets)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017423)

Комментарий исходника

```
Called prior to syncing the selection in this Content Browser
```

<a id="sym-1017640"></a>

## SContentBrowser::GetHighlightedText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 296 · prototype

```
FText SContentBrowser::GetHighlightedText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017421)

Комментарий исходника

```
Called to retrieve the text that should be highlighted on assets
```

<a id="sym-1017641"></a>

## SContentBrowser::OnContainingTabSavingVisualState

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 299 · prototype

```
void SContentBrowser::OnContainingTabSavingVisualState() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017448)

Комментарий исходника

```
Called when a containing tab is closing, if there is one
```

<a id="sym-1017642"></a>

## SContentBrowser::OnContainingTabClosed

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 302 · prototype

```
void SContentBrowser::OnContainingTabClosed(TSharedRef<SDockTab> DockTab)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017449)

Комментарий исходника

```
Called when a containing tab is closed, if there is one
```

<a id="sym-1017643"></a>

## SContentBrowser::OnContainingTabActivated

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 305 · prototype

```
void SContentBrowser::OnContainingTabActivated(TSharedRef<SDockTab> DockTab,ETabActivationCause InActivationCause)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017450)

Комментарий исходника

```
Called when a containing tab is activated, if there is one
```

<a id="sym-1017644"></a>

## SContentBrowser::GetSourceTreeSplitterSlotSizeSettingKeyAndFilename

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 308 · prototype

```
void SContentBrowser::GetSourceTreeSplitterSlotSizeSettingKeyAndFilename(int32 SlotIndex,FString & OutKey,FString & OutFilename) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017451)

Комментарий исходника

```
Gets the key and ini file used to store the settings for each splitter slot
```

<a id="sym-1017645"></a>

## SContentBrowser::LoadSettings

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 311 · prototype

```
void SContentBrowser::LoadSettings(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017452)

Комментарий исходника

```
Loads settings from config based on the browser's InstanceName
```

<a id="sym-1017646"></a>

## SContentBrowser::SourcesChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 314 · prototype

```
void SContentBrowser::SourcesChanged(const TArray<FString> & SelectedPaths,const TArray<FCollectionRef> & SelectedCollections)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017453)

Комментарий исходника

```
Handler for when the sources were changed
```

<a id="sym-1017647"></a>

## SContentBrowser::FolderEntered

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 317 · prototype

```
void SContentBrowser::FolderEntered(const FContentBrowserItem & Folder)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017454)

Комментарий исходника

```
Handler for when a folder has been entered in the asset view
```

<a id="sym-1017648"></a>

## SContentBrowser::PathSelected

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 320 · prototype

```
void SContentBrowser::PathSelected(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017455)

Комментарий исходника

```
Handler for when a path has been selected in the path view
```

<a id="sym-1017649"></a>

## SContentBrowser::FavoritePathSelected

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 323 · prototype

```
void SContentBrowser::FavoritePathSelected(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017456)

Комментарий исходника

```
Handler for when a path has been selected in the favorite path view
```

<a id="sym-1017650"></a>

## SContentBrowser::GetPathContextMenuExtender

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 326 · prototype

```
TSharedRef<FExtender> SContentBrowser::GetPathContextMenuExtender(const TArray<FString> & SelectedPaths) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017457)

Комментарий исходника

```
Get the asset tree context menu
```

<a id="sym-1017651"></a>

## SContentBrowser::CollectionSelected

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 329 · prototype

```
void SContentBrowser::CollectionSelected(const TSharedPtr<ICollectionContainer> & CollectionContainer,const FCollectionNameType & SelectedCollection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017458)

Комментарий исходника

```
Handler for when a collection has been selected in the collection view
```

<a id="sym-1017652"></a>

## SContentBrowser::OnApplyHistoryData

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 332 · prototype

```
void SContentBrowser::OnApplyHistoryData(const FHistoryData & History)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017462)

Комментарий исходника

```
Sets the state of the browser to the one described by the supplied history data
```

<a id="sym-1017653"></a>

## SContentBrowser::OnUpdateHistoryData

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 335 · prototype

```
void SContentBrowser::OnUpdateHistoryData(FHistoryData & History) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017463)

Комментарий исходника

```
Updates the supplied history data with current information
```

<a id="sym-1017654"></a>

## SContentBrowser::NewFolderRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 338 · prototype

```
void SContentBrowser::NewFolderRequested(const FString & SelectedPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017464)

Комментарий исходника

```
Handler for when the path context menu requests a folder creation
```

<a id="sym-1017655"></a>

## SContentBrowser::NewFileItemRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 341 · prototype

```
void SContentBrowser::NewFileItemRequested(const FContentBrowserItemDataTemporaryContext & NewItemContext)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017465)

Комментарий исходника

```
Handler for when a data source requests file item creation
```

<a id="sym-1017656"></a>

## SContentBrowser::SetSearchBoxText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 344 · prototype

```
void SContentBrowser::SetSearchBoxText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017468)

Комментарий исходника

```
Called when the editable text needs to be set or cleared
```

<a id="sym-1017657"></a>

## SContentBrowser::SetAssetViewUserSearching

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 347 · prototype

```
void SContentBrowser::SetAssetViewUserSearching(bool bIsSearching)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017467)

Комментарий исходника

```
Forwards the user-searching state to the asset view
```

<a id="sym-1017658"></a>

## SContentBrowser::OnSearchBoxChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 350 · prototype

```
void SContentBrowser::OnSearchBoxChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017469)

Комментарий исходника

```
Called by the editable text control when the search text is changed by the user
```

<a id="sym-1017659"></a>

## SContentBrowser::OnSearchKeyDown

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 353 · prototype

```
FReply SContentBrowser::OnSearchKeyDown(const FGeometry & Geometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017471)

Комментарий исходника

```
Called by the editable text control to allow the content browser to handle specific key presses without it resulting in typing into the search box
```

<a id="sym-1017660"></a>

## SContentBrowser::IsSaveSearchButtonEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 356 · prototype

```
bool SContentBrowser::IsSaveSearchButtonEnabled() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017472)

Комментарий исходника

```
Should the "Save Search" button be enabled?
```

<a id="sym-1017661"></a>

## SContentBrowser::OnSaveSearchButtonClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 359 · prototype

```
void SContentBrowser::OnSaveSearchButtonClicked(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017473)

Комментарий исходника

```
Open the menu to let you save the current search text as a filter or dynamic collection
```

<a id="sym-1017662"></a>

## SContentBrowser::SaveSearchAsFilter

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 362 · prototype

```
void SContentBrowser::SaveSearchAsFilter()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017474)

Комментарий исходника

```
Save the current search as a filter pill
```

<a id="sym-1017663"></a>

## SContentBrowser::EditPathCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 365 · prototype

```
void SContentBrowser::EditPathCommand()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017475)

Комментарий исходника

```
Binding for begining to edit text in the location bar
```

<a id="sym-1017664"></a>

## SContentBrowser::OnPathClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 368 · prototype

```
void SContentBrowser::OnPathClicked(const FString & VirtualPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017477)

Комментарий исходника

```
Called when a crumb in the path breadcrumb trail or menu is clicked
```

<a id="sym-1017665"></a>

## SContentBrowser::OnPathMenuItemClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 371 · prototype

```
void SContentBrowser::OnPathMenuItemClicked(FString ClickedPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017479)

Комментарий исходника

```
Called when item in the path delimiter arrow menu is clicked
```

<a id="sym-1017666"></a>

## SContentBrowser::OnGetCrumbDelimiterContent

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 379 · prototype

```
TSharedRef<SWidget> SContentBrowser::OnGetCrumbDelimiterContent(const FString & CrumbData) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017482)

Комментарий исходника

```
Populates the delimiter arrow with a menu of directories under the current directory that can be navigated to

@param CrumbData	The current directory path
@return The directory menu
```

<a id="sym-1017667"></a>

## SContentBrowser::ParseCollectionCrumbData

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 381 · prototype

```
bool SContentBrowser::ParseCollectionCrumbData(const FString & CrumbData,FCollectionSource * & OutCollectionSource,FCollectionNameType & OutCollection) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017484)

<a id="sym-1017668"></a>

## SContentBrowser::GetRecentPaths

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 384 · prototype

```
TArray<FNavigationBarComboOption> SContentBrowser::GetRecentPaths() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017478)

Комментарий исходника

```
Return a list of recently visited locations which can be used with OnNavigateToPath to return to those locations
```

<a id="sym-1017669"></a>

## SContentBrowser::OnNavigateToPath

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 387 · prototype

```
void SContentBrowser::OnNavigateToPath(const FString & Path)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017476)

Комментарий исходника

```
Navigate to a location by text identifier. E.g. a virtual path such as /All/Game/MyFolder
```

<a id="sym-1017670"></a>

## SContentBrowser::OnGetEditPathAsText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 390 · prototype

```
FText SContentBrowser::OnGetEditPathAsText(const FString & Text) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017480)

Комментарий исходника

```
Returns how the currently shown location should be presented to the user as text when beginning to edit the path
```

<a id="sym-1017671"></a>

## SContentBrowser::OnCompletePathPrefix

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 393 · prototype

```
TArray<FNavigationBarComboOption> SContentBrowser::OnCompletePathPrefix(const FString & Prefix) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017481)

Комментарий исходника

```
Returns a list of valid paths starting with Prefix which can be navigated to with OnNavigateToPath
```

<a id="sym-1017672"></a>

## SContentBrowser::AppendNewMenuContextObjects

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 396 · prototype

```
void SContentBrowser::AppendNewMenuContextObjects(const EContentBrowserDataMenuContext_AddNewMenuDomain InDomain,const TArray<FName> & InSelectedPaths,FToolMenuContext & InOutMenuContext,UContentBrowserToolbarMenuContext * CommonContext,bool bCanBeModified)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017486)

Комментарий исходника

```
Register the context objects needed for the "Add New" menu
```

<a id="sym-1017673"></a>

## SContentBrowser::MakeAddNewContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 399 · prototype

```
TSharedRef<SWidget> SContentBrowser::MakeAddNewContextMenu(const EContentBrowserDataMenuContext_AddNewMenuDomain InDomain,UContentBrowserToolbarMenuContext * CommonContext)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017487)

Комментарий исходника

```
Handle creating a context menu for the "Add New" button
```

<a id="sym-1017674"></a>

## SContentBrowser::PopulateAddNewContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 402 · prototype

```
void SContentBrowser::PopulateAddNewContextMenu(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017488)

Комментарий исходника

```
Handle populating a context menu for the "Add New" button
```

<a id="sym-1017675"></a>

## SContentBrowser::IsAddNewEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 405 · prototype

```
bool SContentBrowser::IsAddNewEnabled() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017496)

Комментарий исходника

```
Called to work out whether the import button should be enabled
```

<a id="sym-1017676"></a>

## SContentBrowser::GetAddNewToolTipText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 408 · prototype

```
FText SContentBrowser::GetAddNewToolTipText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017497)

Комментарий исходника

```
Gets the tool tip for the "Add New" button
```

<a id="sym-1017677"></a>

## SContentBrowser::OnSaveClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 411 · prototype

```
FReply SContentBrowser::OnSaveClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017500)

Комментарий исходника

```
Saves dirty content.
```

<a id="sym-1017678"></a>

## SContentBrowser::OnAddContentRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 414 · prototype

```
void SContentBrowser::OnAddContentRequested()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017501)

Комментарий исходника

```
Opens the add content dialog.
```

<a id="sym-1017679"></a>

## SContentBrowser::OnNewItemRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 417 · prototype

```
void SContentBrowser::OnNewItemRequested(const FContentBrowserItem & NewItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017502)

Комментарий исходника

```
Handler for when a new item is requested in the asset view
```

<a id="sym-1017680"></a>

## SContentBrowser::OnItemSelectionChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 420 · prototype

```
void SContentBrowser::OnItemSelectionChanged(const FContentBrowserItem & SelectedItem,ESelectInfo::Type SelectInfo,EContentBrowserViewContext ViewContext)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017503)

Комментарий исходника

```
Handler for when the selection set in any view has changed.
```

<a id="sym-1017681"></a>

## SContentBrowser::OnItemsActivated

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 423 · prototype

```
void SContentBrowser::OnItemsActivated(TArrayView<const FContentBrowserItem> ActivatedItems,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017504)

Комментарий исходника

```
Handler for when the user double clicks, presses enter, or presses space on a Content Browser item
```

<a id="sym-1017682"></a>

## SContentBrowser::ToggleLockClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 426 · prototype

```
FReply SContentBrowser::ToggleLockClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017506)

Комментарий исходника

```
Handler for clicking the lock button
```

<a id="sym-1017683"></a>

## SContentBrowser::DockInLayoutClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 429 · prototype

```
FReply SContentBrowser::DockInLayoutClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017507)

Комментарий исходника

```
Handler for clicking the dock drawer in layout button
```

<a id="sym-1017684"></a>

## SContentBrowser::GetLockMenuText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 432 · prototype

```
FText SContentBrowser::GetLockMenuText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017508)

Комментарий исходника

```
Gets the menu text
```

<a id="sym-1017685"></a>

## SContentBrowser::GetLockIcon

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 435 · prototype

```
FSlateIcon SContentBrowser::GetLockIcon() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017509)

Комментарий исходника

```
Gets icon for the lock button
```

<a id="sym-1017686"></a>

## SContentBrowser::GetLockIconBrush

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 438 · prototype

```
const FSlateBrush * SContentBrowser::GetLockIconBrush() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017510)

Комментарий исходника

```
Gets brush for the lock button
```

<a id="sym-1017687"></a>

## SContentBrowser::GetSourcesViewVisibility

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 441 · prototype

```
EVisibility SContentBrowser::GetSourcesViewVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017511)

Комментарий исходника

```
Gets the visibility state of the asset tree
```

<a id="sym-1017688"></a>

## SContentBrowser::SetSourcesViewExpanded

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 444 · prototype

```
void SContentBrowser::SetSourcesViewExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017512)

Комментарий исходника

```
Set whether or not we the sources view is expanded.
```

<a id="sym-1017689"></a>

## SContentBrowser::SourcesViewExpandClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 447 · prototype

```
FReply SContentBrowser::SourcesViewExpandClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017513)

Комментарий исходника

```
Handler for clicking the tree expand/collapse button
```

<a id="sym-1017690"></a>

## SContentBrowser::OnContentBrowserSettingsChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 450 · prototype

```
void SContentBrowser::OnContentBrowserSettingsChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017514)

Комментарий исходника

```
Called to handle the Content Browser settings changing
```

<a id="sym-1017691"></a>

## SContentBrowser::OnConsoleVariableChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 456 · prototype

```
void SContentBrowser::OnConsoleVariableChanged()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017515)

Комментарий исходника

```
Called when engine Cvars change to update content browser settings
e.g. private content feature
```

<a id="sym-1017692"></a>

## SContentBrowser::BackClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 459 · prototype

```
FReply SContentBrowser::BackClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017521)

Комментарий исходника

```
Handler for clicking the history back button
```

<a id="sym-1017693"></a>

## SContentBrowser::ForwardClicked

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 462 · prototype

```
FReply SContentBrowser::ForwardClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017522)

Комментарий исходника

```
Handler for clicking the history forward button
```

<a id="sym-1017694"></a>

## SContentBrowser::HandleFilterBySelectionCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 465 · prototype

```
bool SContentBrowser::HandleFilterBySelectionCommandCanExecute() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017523)

Комментарий исходника

```
Handler to check if filter by selection command is allowed
```

<a id="sym-1017695"></a>

## SContentBrowser::HandleFilterBySelectionCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 468 · prototype

```
void SContentBrowser::HandleFilterBySelectionCommandExecute()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017524)

Комментарий исходника

```
Handler for filter by selection
```

<a id="sym-1017696"></a>

## SContentBrowser::HandleFavoriteShortcutCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 471 · prototype

```
void SContentBrowser::HandleFavoriteShortcutCommandExecute(FName InCommandName)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017525)

Комментарий исходника

```
Handler for favorite shortcuts
```

<a id="sym-1017697"></a>

## SContentBrowser::HandleRenameCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 474 · prototype

```
bool SContentBrowser::HandleRenameCommandCanExecute() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017526)

Комментарий исходника

```
Handler to check to see if a rename command is allowed
```

<a id="sym-1017698"></a>

## SContentBrowser::HandleRenameCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 477 · prototype

```
void SContentBrowser::HandleRenameCommand()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017527)

Комментарий исходника

```
Handler for Rename
```

<a id="sym-1017699"></a>

## SContentBrowser::HandleSaveAssetCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 480 · prototype

```
bool SContentBrowser::HandleSaveAssetCommandCanExecute() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017528)

Комментарий исходника

```
Handler to check to see if a save asset command is allowed
```

<a id="sym-1017700"></a>

## SContentBrowser::HandleSaveAssetCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 483 · prototype

```
void SContentBrowser::HandleSaveAssetCommand()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017529)

Комментарий исходника

```
Handler for save asset
```

<a id="sym-1017701"></a>

## SContentBrowser::HandleSaveAllCurrentFolderCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 486 · prototype

```
void SContentBrowser::HandleSaveAllCurrentFolderCommand() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017530)

Комментарий исходника

```
Handler for SaveAll in folder
```

<a id="sym-1017702"></a>

## SContentBrowser::HandleResaveAllCurrentFolderCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 489 · prototype

```
void SContentBrowser::HandleResaveAllCurrentFolderCommand() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017531)

Комментарий исходника

```
Handler for Resave on a folder
```

<a id="sym-1017703"></a>

## SContentBrowser::CopySelectedAssetPathCommand

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 492 · prototype

```
void SContentBrowser::CopySelectedAssetPathCommand() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017532)

Комментарий исходника

```
Handler for Copy path on an asset
```

<a id="sym-1017704"></a>

## SContentBrowser::HandleDeleteCommandCanExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 495 · prototype

```
bool SContentBrowser::HandleDeleteCommandCanExecute() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017533)

Комментарий исходника

```
Handler to check to see if a delete command is allowed
```

<a id="sym-1017705"></a>

## SContentBrowser::HandleDeleteCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 498 · prototype

```
void SContentBrowser::HandleDeleteCommandExecute()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017534)

Комментарий исходника

```
Handler for Delete
```

<a id="sym-1017706"></a>

## SContentBrowser::HandleDeleteFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 501 · prototype

```
void SContentBrowser::HandleDeleteFavorite(TSharedPtr<SWidget> ParentWidget)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017535)

Комментарий исходника

```
Handler for deleting a favorite using a keybind.
```

<a id="sym-1017707"></a>

## SContentBrowser::HandleOpenAssetsOrFoldersCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 504 · prototype

```
void SContentBrowser::HandleOpenAssetsOrFoldersCommandExecute()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017536)

Комментарий исходника

```
Handler for opening assets or folders
```

<a id="sym-1017708"></a>

## SContentBrowser::HandlePreviewAssetsCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 507 · prototype

```
void SContentBrowser::HandlePreviewAssetsCommandExecute()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017537)

Комментарий исходника

```
Handler for previewing assets
```

<a id="sym-1017709"></a>

## SContentBrowser::HandleCreateNewFolderCommandExecute

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 510 · prototype

```
void SContentBrowser::HandleCreateNewFolderCommandExecute()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017538)

Комментарий исходника

```
Handler for creating new folder
```

<a id="sym-1017710"></a>

## SContentBrowser::HandleGoUpToParentFolder

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 513 · prototype

```
void SContentBrowser::HandleGoUpToParentFolder()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017539)

Комментарий исходника

```
Handler for navigating up to the parent folder of the one currently open
```

<a id="sym-1017711"></a>

## SContentBrowser::HandleCanGoUpToParentFolder

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 516 · prototype

```
bool SContentBrowser::HandleCanGoUpToParentFolder() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017540)

Комментарий исходника

```
True if the user may navigate from the currently selected folder to its parent
```

<a id="sym-1017712"></a>

## SContentBrowser::IsBackEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 519 · prototype

```
bool SContentBrowser::IsBackEnabled() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017542)

Комментарий исходника

```
True if the user may use the history back button
```

<a id="sym-1017713"></a>

## SContentBrowser::IsForwardEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 522 · prototype

```
bool SContentBrowser::IsForwardEnabled() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017543)

Комментарий исходника

```
True if the user may use the history forward button
```

<a id="sym-1017714"></a>

## SContentBrowser::GetHistoryBackTooltip

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 525 · prototype

```
FText SContentBrowser::GetHistoryBackTooltip() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017544)

Комментарий исходника

```
Gets the tool tip text for the history back button
```

<a id="sym-1017715"></a>

## SContentBrowser::GetHistoryForwardTooltip

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 528 · prototype

```
FText SContentBrowser::GetHistoryForwardTooltip() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017545)

Комментарий исходника

```
Gets the tool tip text for the history forward button
```

<a id="sym-1017716"></a>

## SContentBrowser::SyncGlobalSelectionSet

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 531 · prototype

```
void SContentBrowser::SyncGlobalSelectionSet()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017546)

Комментарий исходника

```
Sets the global selection set to the asset view's selected items
```

<a id="sym-1017717"></a>

## SContentBrowser::UpdatePath

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 534 · prototype

```
void SContentBrowser::UpdatePath()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017547)

Комментарий исходника

```
Updates the breadcrumb trail to the current path
```

<a id="sym-1017718"></a>

## SContentBrowser::OnFilterChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 537 · prototype

```
void SContentBrowser::OnFilterChanged()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017548)

Комментарий исходника

```
Handler for when a filter in the filter list has changed
```

<a id="sym-1017719"></a>

## SContentBrowser::GetPathText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 540 · prototype

```
FText SContentBrowser::GetPathText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017549)

Комментарий исходника

```
Gets the text for the path label
```

<a id="sym-1017720"></a>

## SContentBrowser::IsFilteredBySource

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 543 · prototype

```
bool SContentBrowser::IsFilteredBySource() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017550)

Комментарий исходника

```
Returns true if currently filtering by a source
```

<a id="sym-1017721"></a>

## SContentBrowser::OnShowInPathsViewRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 546 · prototype

```
void SContentBrowser::OnShowInPathsViewRequested(TArrayView<const FContentBrowserItem> ItemsToFind)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017552)

Комментарий исходника

```
Handler for when the context menu or asset view requests to find items in the paths view
```

<a id="sym-1017722"></a>

## SContentBrowser::OnItemRenameCommitted

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 549 · prototype

```
void SContentBrowser::OnItemRenameCommitted(TArrayView<const FContentBrowserItem> Items)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017551)

Комментарий исходника

```
Handler for when the user has committed a rename of an item
```

<a id="sym-1017723"></a>

## SContentBrowser::OnRenameRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 552 · prototype

```
void SContentBrowser::OnRenameRequested(const FContentBrowserItem & Item,EContentBrowserViewContext ViewContext)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017553)

Комментарий исходника

```
Handler for when the asset context menu requests to rename an item
```

<a id="sym-1017724"></a>

## SContentBrowser::OnOpenedFolderDeleted

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 555 · prototype

```
void SContentBrowser::OnOpenedFolderDeleted()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017554)

Комментарий исходника

```
Handler for when the path context menu has successfully deleted a folder
```

<a id="sym-1017725"></a>

## SContentBrowser::OnDuplicateRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 558 · prototype

```
void SContentBrowser::OnDuplicateRequested(TArrayView<const FContentBrowserItem> OriginalItems)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017555)

Комментарий исходника

```
Handler for when the asset context menu requests to duplicate an item
```

<a id="sym-1017726"></a>

## SContentBrowser::OnAssetViewRefreshRequested

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 561 · prototype

```
void SContentBrowser::OnAssetViewRefreshRequested()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017556)

Комментарий исходника

```
Handler for when the asset context menu requests to refresh the asset view
```

<a id="sym-1017727"></a>

## SContentBrowser::HandleCollectionContainerAdded

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 564 · prototype

```
void SContentBrowser::HandleCollectionContainerAdded(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017557)

Комментарий исходника

```
Handles an on collection container created event
```

<a id="sym-1017728"></a>

## SContentBrowser::ShowCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 566 · prototype

```
void SContentBrowser::ShowCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017558)

<a id="sym-1017729"></a>

## SContentBrowser::HandleCollectionContainerRemoved

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 569 · prototype

```
void SContentBrowser::HandleCollectionContainerRemoved(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017559)

Комментарий исходника

```
Handles an on collection container destroyed event
```

<a id="sym-1017730"></a>

## SContentBrowser::HideCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 571 · prototype

```
void SContentBrowser::HideCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017560)

<a id="sym-1017731"></a>

## SContentBrowser::HandleIsHiddenChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 574 · prototype

```
void SContentBrowser::HandleIsHiddenChanged(ICollectionContainer & CollectionContainer,bool bIsHidden)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017564)

Комментарий исходника

```
Handles an on collection container is hidden changed event
```

<a id="sym-1017732"></a>

## SContentBrowser::HandleCollectionRemoved

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 577 · prototype

```
void SContentBrowser::HandleCollectionRemoved(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017565)

Комментарий исходника

```
Handles an on collection destroyed event
```

<a id="sym-1017733"></a>

## SContentBrowser::HandleCollectionRenamed

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 580 · prototype

```
void SContentBrowser::HandleCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017569)

Комментарий исходника

```
Handles an on collection renamed event
```

<a id="sym-1017734"></a>

## SContentBrowser::HandleCollectionUpdated

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 583 · prototype

```
void SContentBrowser::HandleCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017573)

Комментарий исходника

```
Handles an on collection updated event
```

<a id="sym-1017735"></a>

## SContentBrowser::HandlePathRemoved

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 586 · prototype

```
void SContentBrowser::HandlePathRemoved(const FName Path)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017574)

Комментарий исходника

```
Handles a path removed event
```

<a id="sym-1017736"></a>

## SContentBrowser::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 589 · prototype

```
void SContentBrowser::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017576)

Комментарий исходника

```
Handles content items being updated
```

<a id="sym-1017737"></a>

## SContentBrowser::OnAssetSearchSuggestionFilter

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 592 · prototype

```
void SContentBrowser::OnAssetSearchSuggestionFilter(const FText & SearchText,TArray<FAssetSearchBoxSuggestion> & PossibleSuggestions,FText & SuggestionHighlightText) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017579)

Комментарий исходника

```
Gets all suggestions for the asset search box
```

<a id="sym-1017738"></a>

## SContentBrowser::OnAssetSearchSuggestionChosen

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 595 · prototype

```
FText SContentBrowser::OnAssetSearchSuggestionChosen(const FText & SearchText,const FString & Suggestion) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017584)

Комментарий исходника

```
Combines the chosen suggestion with the active search text
```

<a id="sym-1017739"></a>

## SContentBrowser::GetSearchAssetsHintText

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 598 · prototype

```
FText SContentBrowser::GetSearchAssetsHintText() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017577)

Комментарий исходника

```
Gets the dynamic hint text for the "Search Assets" search text box
```

<a id="sym-1017740"></a>

## SContentBrowser::GetItemContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 601 · prototype

```
TSharedPtr<SWidget> SContentBrowser::GetItemContextMenu(TArrayView<const FContentBrowserItem> SelectedItems,EContentBrowserViewContext ViewContext)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017585)

Комментарий исходника

```
Delegate called when generating the context menu for an item
```

<a id="sym-1017741"></a>

## SContentBrowser::PopulateFolderContextMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 604 · prototype

```
void SContentBrowser::PopulateFolderContextMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017586)

Комментарий исходника

```
Populate the context menu for a folder
```

<a id="sym-1017742"></a>

## SContentBrowser::GetSelectionState

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 607 · prototype

```
void SContentBrowser::GetSelectionState(TArray<FAssetData> & SelectedAssets,TArray<FString> & SelectedPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017541)

Комментарий исходника

```
Delegate called to get the current selection state
```

<a id="sym-1017743"></a>

## SContentBrowser::CreateNewFolder

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 610 · prototype

```
void SContentBrowser::CreateNewFolder(FString FolderPath,FOnCreateNewFolder OnCreateNewFolder)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017588)

Комментарий исходника

```
Sets up an inline-name for the creation of a default-named folder the specified path
```

<a id="sym-1017744"></a>

## SContentBrowser::OpenNewContentBrowser

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 613 · prototype

```
void SContentBrowser::OpenNewContentBrowser()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017589)

Комментарий исходника

```
Handler for when "Open in new Content Browser" is selected
```

<a id="sym-1017745"></a>

## SContentBrowser::BindCommands

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 616 · prototype

```
void SContentBrowser::BindCommands()
```

Комментарий исходника

```
Bind our UI commands
```

<a id="sym-1017746"></a>

## SContentBrowser::UnbindCommands

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 619 · prototype

```
void SContentBrowser::UnbindCommands()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017371)

Комментарий исходника

```
Unbind our UI commands
```

<a id="sym-1017747"></a>

## SContentBrowser::GetFavoriteFolderVisibility

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 622 · prototype

```
EVisibility SContentBrowser::GetFavoriteFolderVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017372)

Комментарий исходника

```
Gets the visibility of the favorites view
```

<a id="sym-1017748"></a>

## SContentBrowser::GetLockButtonVisibility

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 625 · prototype

```
EVisibility SContentBrowser::GetLockButtonVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017373)

Комментарий исходника

```
Get the visibility of the lock button
```

<a id="sym-1017749"></a>

## SContentBrowser::UpdateFolderFavorite

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 628 · prototype

```
void SContentBrowser::UpdateFolderFavorite(const TArray<FString> & FolderPaths,const FString & InFolder,EItemDropZone InPosition)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017374)

Комментарий исходника

```
Updates favorite status of an array of folders
```

<a id="sym-1017750"></a>

## SContentBrowser::SaveAndShowNewFolderFavorites

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 631 · prototype

```
void SContentBrowser::SaveAndShowNewFolderFavorites(const TArray<FString> & FolderPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017381)

Комментарий исходника

```
Save the favorite paths to settings and optionally select and show the paths passed in
```

<a id="sym-1017751"></a>

## SContentBrowser::TogglePrivateContentEdit

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 634 · prototype

```
void SContentBrowser::TogglePrivateContentEdit(const TArray<FString> & FolderPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017382)

Комментарий исходника

```
Toggles the private show private content state of an array of folders
```

<a id="sym-1017752"></a>

## SContentBrowser::HandleAssetViewSearchOptionsChanged

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 637 · prototype

```
void SContentBrowser::HandleAssetViewSearchOptionsChanged()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017383)

Комментарий исходника

```
Called when Asset View Options "Search" options change
```

<a id="sym-1017753"></a>

## SContentBrowser::PopulatePathViewFiltersMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 640 · prototype

```
void SContentBrowser::PopulatePathViewFiltersMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017498)

Комментарий исходника

```
Fill menu for filtering path view with items
```

<a id="sym-1017754"></a>

## SContentBrowser::ExtendAssetViewButtonMenuContext

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 643 · prototype

```
void SContentBrowser::ExtendAssetViewButtonMenuContext(FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017499)

Комментарий исходника

```
Add data so that menus can access content browser
```

<a id="sym-1017755"></a>

## SContentBrowser::CreateToolBar

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 646 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateToolBar(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017384)

Комментарий исходника

```
Creates various widgets for the content browser main view
```

<a id="sym-1017756"></a>

## SContentBrowser::CreateNavigationToolBar

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 648 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateNavigationToolBar(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017385)

<a id="sym-1017757"></a>

## SContentBrowser::CreateLockButton

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 650 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateLockButton(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017386)

<a id="sym-1017758"></a>

## SContentBrowser::CreateAssetView

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 651 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateAssetView(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017390)

<a id="sym-1017759"></a>

## SContentBrowser::CreateFavoritesView

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 652 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateFavoritesView(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017397)

<a id="sym-1017760"></a>

## SContentBrowser::CreatePathView

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 653 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreatePathView(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017400)

<a id="sym-1017761"></a>

## SContentBrowser::CreateCollectionsView

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 654 · prototype

```
TSharedRef<UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea> SContentBrowser::CreateCollectionsView(FCollectionSource & CollectionSource)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017402)

<a id="sym-1017762"></a>

## SContentBrowser::CreateDrawerDockButton

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 655 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateDrawerDockButton(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017407)

<a id="sym-1017763"></a>

## SContentBrowser::AddSlotForCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 657 · prototype

```
FCollectionSource & SContentBrowser::AddSlotForCollectionContainer(int32 Index,const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017392)

<a id="sym-1017764"></a>

## SContentBrowser::RemoveSlotForCollectionContainer

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 658 · prototype

```
void SContentBrowser::RemoveSlotForCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017394)

<a id="sym-1017765"></a>

## SContentBrowser::SetFavoritesExpanded

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 660 · prototype

```
void SContentBrowser::SetFavoritesExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017396)

<a id="sym-1017766"></a>

## SContentBrowser::SetPathViewExpanded

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 661 · prototype

```
void SContentBrowser::SetPathViewExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017399)

<a id="sym-1017767"></a>

## SContentBrowser::ExtendViewOptionsMenu

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 664 · prototype

```
void SContentBrowser::ExtendViewOptionsMenu(const FContentBrowserConfig * Config)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017408)

Комментарий исходника

```
Adds menu options to the view menu
```

<a id="sym-1017768"></a>

## SContentBrowser::GetFavoritesAreaSizeRule

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 667 · prototype

```
SSplitter::ESizeRule SContentBrowser::GetFavoritesAreaSizeRule() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017414)

Комментарий исходника

```
Gets the size rule for various areas. When areas are a collapsed the splitter slot becomes auto sized, otherwise it is user sized
```

<a id="sym-1017769"></a>

## SContentBrowser::GetPathAreaSizeRule

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 668 · prototype

```
SSplitter::ESizeRule SContentBrowser::GetPathAreaSizeRule() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017415)

<a id="sym-1017770"></a>

## SContentBrowser::OnPathViewBoxColumnResized

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 671 · prototype

```
void SContentBrowser::OnPathViewBoxColumnResized(float InSize)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017416)

Комментарий исходника

```
Called when the Splitter containing the PathView Box gets resized
```

<a id="sym-1017771"></a>

## SContentBrowser::GetPathViewBoxWidthOverride

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 674 · prototype

```
FOptionalSize SContentBrowser::GetPathViewBoxWidthOverride() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017417)

Комментарий исходника

```
Returns the PathView Box width
```

<a id="sym-1017772"></a>

## SContentBrowser::OnFilterBoxColumnResized

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 677 · prototype

```
void SContentBrowser::OnFilterBoxColumnResized(float InSize)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017418)

Комментарий исходника

```
Called when the Splitter containing the filters Box gets resized
```

<a id="sym-1017773"></a>

## SContentBrowser::GetFilterViewBoxWidthOverride

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 680 · prototype

```
FOptionalSize SContentBrowser::GetFilterViewBoxWidthOverride() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017419)

Комментарий исходника

```
Returns the filters Box width
```

<a id="sym-1017774"></a>

## SContentBrowser::GetFavoritesAreaMinSize

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 683 · prototype

```
float SContentBrowser::GetFavoritesAreaMinSize() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017420)

Комментарий исходника

```
Gets the min size for various areas. When areas are not visible the min size is 0, otherwise there is a minimum size to prevent overlap
```

<a id="sym-1017775"></a>

## SContentBrowser::OnFilterBarLayoutChanging

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 686 · prototype

```
void SContentBrowser::OnFilterBarLayoutChanging(EFilterBarLayout NewLayout)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017387)

Комментарий исходника

```
Called when the layout of the SFilterList is changing
```

<a id="sym-1017776"></a>

## SContentBrowser::GetConstInstanceConfig

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 689 · prototype

```
const FContentBrowserInstanceConfig * SContentBrowser::GetConstInstanceConfig() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017590)

Комментарий исходника

```
Fetch the const config for this content browser instance.
```

<a id="sym-1017777"></a>

## SContentBrowser::GetMutableInstanceConfig

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 692 · prototype

```
FContentBrowserInstanceConfig * SContentBrowser::GetMutableInstanceConfig()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017591)

Комментарий исходника

```
Fetch the mutable config for this content browser instance.
```

<a id="sym-1017778"></a>

## SContentBrowser::CreateEditorConfigIfRequired

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 695 · prototype

```
FContentBrowserInstanceConfig * SContentBrowser::CreateEditorConfigIfRequired()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017592)

Комментарий исходника

```
Initialize an editor config for this instance if one does not exist.
```

<a id="sym-1017779"></a>

## SContentBrowser::UpdatePrivateContentFeatureEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 697 · prototype

```
void SContentBrowser::UpdatePrivateContentFeatureEnabled(bool bUpdateFilterIfChanged)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017516)

<a id="sym-1017780"></a>

## SContentBrowser::OnLegacyContentSourceEnabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 700 · prototype

```
void SContentBrowser::OnLegacyContentSourceEnabled()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017517)

Комментарий исходника

```
Executed when the legacy content source is enabled.
```

<a id="sym-1017781"></a>

## SContentBrowser::OnLegacyContentSourceDisabled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 703 · prototype

```
void SContentBrowser::OnLegacyContentSourceDisabled()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017518)

Комментарий исходника

```
Executed when the legacy content source is enabled.
```

<a id="sym-1017782"></a>

## SContentBrowser::CreateLegacyAssetViewWidgets

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 706 · prototype

```
TSharedRef<SWidget> SContentBrowser::CreateLegacyAssetViewWidgets()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017519)

Комментарий исходника

```
Create the content browser widgets (SPathView, SAssetView, search and filter bars etc)
```

<a id="sym-1017783"></a>

## SContentBrowser::OnSearchOverrideToggled

Source/Editor/ContentBrowser/Private/SContentBrowser.h, строка 708 · prototype

```
void SContentBrowser::OnSearchOverrideToggled()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017520)

<a id="sym-1017784"></a>

## SFilterList::Construct

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 81 · function

```
void SFilterList::Construct(const FArguments & InArgs)
```

AST · строки 81–185

```
83 Записывает в bUseSharedSettings значение InArgs._UseSharedSettings
84 Записывает в this->OnFilterChanged значение InArgs._OnFilterChanged
85 Записывает в this->ActiveFilters значение InArgs._FrontendFilters
86 Записывает в InitialClassFilters значение InArgs._InitialClassFilters
88 Объявляет — TSharedPtr<FFrontendFilterCategory> DefaultCategory = MakeShareable( new FFrontendFilterCategory(LOCTEXT("FrontendFiltersCategory", "Other Filters"), LOCTEXT("FrontendFiltersCategoryTooltip", "Filter assets by all filters in this category.")) );
90 Объявляет — TSharedRef<FFilter_HideOtherDevelopers> OtherDevelopersFilter = MakeShared<FFilter_HideOtherDevelopers>(DefaultCategory, InArgs._FilterBarIdentifier);
92 Вызывает OtherDevelopersFilter->OnChanged().Add(this->OnFilterChanged)
95 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_CheckedOut(DefaultCategory)) )
96 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_Modified(DefaultCategory)) )
97 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_Writable(DefaultCategory)) )
98 Вызывает AllFrontendFilters_Internal.Add(OtherDevelopersFilter)
99 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_ReplicatedBlueprint(DefaultCategory)) )
100 Вызывает AllFrontendFilters_Internal.Add(MakeShared<FFilter_ShowRedirectors>(DefaultCategory))
101 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_InUseByLoadedLevels(DefaultCategory)) )
102 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_UsedInAnyLevel(DefaultCategory)) )
103 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_NotUsedInAnyLevel(DefaultCategory)) )
104 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_NotUsedInAnyAsset(DefaultCategory)) )
105 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_ArbitraryComparisonOperation(DefaultCategory)) )
106 Вызывает AllFrontendFilters_Internal.Add(MakeShareable(new FFrontendFilter_Recent(DefaultCategory)))
107 Вызывает AllFrontendFilters_Internal.Add( MakeShareable(new FFrontendFilter_NotSourceControlled(DefaultCategory)) )
108 Вызывает AllFrontendFilters_Internal.Add(MakeShareable(new FFrontendFilter_VirtualizedData(DefaultCategory)))
109 Вызывает AllFrontendFilters_Internal.Add(MakeShared<FFrontendFilter_Unsupported>(DefaultCategory))
110 Вызывает AllFrontendFilters_Internal.Add(MakeShareable(new FFrontendFilter_Favorites(DefaultCategory)))
113 Цикл — for (TObjectIterator<UContentBrowserFrontEndFilterExtension> ExtensionIt(RF_NoFlags); ExtensionIt; ++ExtensionIt)
115   Если (UContentBrowserFrontEndFilterExtension* PotentialExtension = *ExtensionIt)
117     Если (PotentialExtension->HasAnyFlags(RF_ClassDefaultObject) && !PotentialExtension->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
120       Объявляет — TArray< TSharedRef<FFrontendFilter> > ExtendedFrontendFilters;
121       Вызывает PotentialExtension->AddFrontEndFilterExtensions(DefaultCategory, ExtendedFrontendFilters)
122       Вызывает AllFrontendFilters_Internal.Append(ExtendedFrontendFilters)
125       Перебор — for (const TSharedRef<FFrontendFilter>& FilterRef : ExtendedFrontendFilters)
127         Объявляет — TSharedPtr<FFilterCategory> Category = FilterRef->GetCategory();
128         Если (Category.IsValid())
130           Вызывает this->AllFilterCategories.AddUnique(Category)
138 Перебор — for (const TSharedRef<FFrontendFilter>& Filter : InArgs._ExtraFrontendFilters)
140   Если (TSharedPtr<FFilterCategory> Category = Filter->GetCategory())
142     Вызывает this->AllFilterCategories.AddUnique(Category)
145   Вызывает AllFrontendFilters_Internal.Add(Filter)
148 Вызывает this->AllFilterCategories.AddUnique(DefaultCategory)
151 Перебор — for(TSharedRef<FFrontendFilter> FrontendFilter : AllFrontendFilters_Internal)
153   Вызывает this->AddFilter(FrontendFilter)
156 Объявляет — SAssetFilterBar<FAssetFilterType>::FArguments Args;
159 Записывает в Args._UseDefaultAssetFilters значение true
160 Записывает в Args._OnFilterChanged значение this->OnFilterChanged
161 Записывает в Args._CreateTextFilter значение InArgs._CreateTextFilter
162 Записывает в Args._FilterBarIdentifier значение InArgs._FilterBarIdentifier
163 Записывает в Args._OnFilterBarLayoutChanging значение InArgs._OnFilterBarLayoutChanging
164 Записывает в Args._FilterBarLayout значение InArgs._FilterBarLayout
165 Записывает в Args._CanChangeOrientation значение InArgs._CanChangeOrientation
166 Записывает в Args._OnExtendAddFilterMenu значение InArgs._OnExtendAddFilterMenu
167 Записывает в Args._FilterMenuName значение FName("ContentBrowser.FilterMenu")
168 Записывает в Args._DefaultMenuExpansionCategory значение InArgs._DefaultMenuExpansionCategory
169 Записывает в Args._bUseSectionsForCustomCategories значение InArgs._bUseSectionsForCustomCategories
170 Записывает в Args._CommandList значение InArgs._CommandList
172 Вызывает SAssetFilterBar<FAssetFilterType>::Construct(Args)
177 Если (bUseSharedSettings)
179   Вызывает UFilterBarConfig::Get()->FilterBars.FindOrAdd(SharedIdentifier)
182   Вызывает CustomTextFilterEvent.AddSP(this, &SFilterList::OnExternalCustomTextFilterCreated)
```

<a id="sym-1017785"></a>

## SFilterList::GetInitialClassFilters

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 187 · function

```
const TArray<UClass * > & SFilterList::GetInitialClassFilters()
```

Границы Ctags · строки 187–190

```
189 Возвращает InitialClassFilters
```

<a id="sym-1017786"></a>

## SFilterList::GetFrontendFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 192 · function

```
TSharedPtr<FFrontendFilter> SFilterList::GetFrontendFilter(const FString & InName) const
```

AST · строки 192–202

```
194 Перебор — for (const TSharedRef<FFrontendFilter>& Filter : AllFrontendFilters_Internal)
196   Если (Filter->GetName() == InName)
198     Возвращает Filter
201 Возвращает TSharedPtr<FFrontendFilter>()
```

<a id="sym-1017787"></a>

## SFilterList::ActivateClassFilterByPath

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 204 · function

```
void SFilterList::ActivateClassFilterByPath(const FTopLevelAssetPath & ClassPath)
```

AST · строки 204–216

```
206 Если (GetAssetTypeFilterCheckState(ClassPath) == ECheckBoxState::Checked)
209   Вызывает ToggleAssetTypeFilterEnabled(ClassPath, true)
211 Иначе
214   Вызывает SetAssetTypeFilterCheckState(ClassPath, ECheckBoxState::Checked, true)
```

<a id="sym-1017788"></a>

## SFilterList::ExternalMakeAddFilterMenu

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 218 · function

```
TSharedRef<SWidget> SFilterList::ExternalMakeAddFilterMenu()
```

AST · строки 218–221

```
220 Возвращает SAssetFilterBar<FAssetFilterType>::MakeAddFilterMenu()
```

<a id="sym-1017789"></a>

## SFilterList::GetCombinedBackendFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 223 · function

```
FARFilter SFilterList::GetCombinedBackendFilter(TArray<TSharedRef<const FPathPermissionList>> & OutPermissionLists) const
```

AST · строки 223–239

```
225 Объявляет — TSharedPtr<FFilter_HideOtherDevelopers> OtherDevelopersFilter = StaticCastSharedPtr<FFilter_HideOtherDevelopers>(GetFrontendFilter("HideOtherDevelopersBackend"));
226 Если (OtherDevelopersFilter.IsValid() && OtherDevelopersFilter->IsActive())
228   Вызывает OutPermissionLists.Add(OtherDevelopersFilter->GetPathPermissionList())
231 Объявляет — FARFilter CombinedFilter = Super::GetCombinedBackendFilter();
233 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
235   Записывает в CombinedFilter.bRecursivePaths значение this->bFilterPathsRecursively
238 Возвращает CombinedFilter
```

<a id="sym-1017790"></a>

## SFilterList::DisableFiltersThatHideItems

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 241 · function

```
void SFilterList::DisableFiltersThatHideItems(TArrayView<const FContentBrowserItem> ItemList)
```

AST · строки 241–380

```
243 Если (HasAnyFilters() && ItemList.Num() > 0)
246   Объявляет — bool bDisableAllBackendFilters = false;
248   Объявляет — FContentBrowserDataCompiledFilter CompiledDataFilter;
250   Объявляет — static const FName RootPath = "/";
252   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
254   Объявляет — FContentBrowserDataFilter DataFilter;
255   Записывает в DataFilter.bRecursivePaths значение true
256   Объявляет — TArray<TSharedRef<const FPathPermissionList>> UnusedPermissionLists;
257   Вызывает ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter(GetCombinedBackendFilter(UnusedPermissionLists), nullptr, nullptr, DataFilter)
259   Вызывает ContentBrowserData->CompileFilter(RootPath, DataFilter, CompiledDataFilter)
262   Перебор — for (const FContentBrowserItem& Item : ItemList)
264     Если (!Item.IsFile())
266       Переходит к следующей итерации — continue;
269     Объявляет — FContentBrowserItem::FItemDataArrayView InternalItems = Item.GetInternalItems();
270     Перебор — for (const FContentBrowserItemData& InternalItemRef : InternalItems)
272       Объявляет — UContentBrowserDataSource* ItemDataSource = InternalItemRef.GetOwnerDataSource();
274       Объявляет — FContentBrowserItemData InternalItem = InternalItemRef;
275       Вызывает ItemDataSource->ConvertItemForFilter(InternalItem, CompiledDataFilter)
277       Если (!ItemDataSource->DoesItemPassFilter(InternalItem, CompiledDataFilter))
279         Записывает в bDisableAllBackendFilters значение true
280         Выходит из ближайшего цикла или switch — break;
284     Если (bDisableAllBackendFilters)
286       Выходит из ближайшего цикла или switch — break;
292   Объявляет — bool ExecuteOnFilterChanged = false;
293   Перебор — for (const TSharedPtr<SFilter> Filter : Filters)
295     Если (Filter->IsEnabled())
297       Если (const TSharedPtr<FFilterBase<FAssetFilterType>>& FrontendFilter = Filter->GetFrontendFilter())
299         Перебор — for (const FContentBrowserItem& Item : ItemList)
301           Если (!FrontendFilter->IsInverseFilter() && !FrontendFilter->PassesFilter(Item))
304             Вызывает Filter->SetEnabled(false, false)
305             Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), false)
306             Записывает в ExecuteOnFilterChanged значение true
313   Объявляет — TSharedPtr<FFilter_HideOtherDevelopers> OtherDevelopersFilter = StaticCastSharedPtr<FFilter_HideOtherDevelopers>(GetFrontendFilter("HideOtherDevelopersBackend"));
315   Если (OtherDevelopersFilter.IsValid() && OtherDevelopersFilter->IsActive())
317     Объявляет — TSharedRef<const FPathPermissionList> PermissionList = OtherDevelopersFilter->GetPathPermissionList();
318     Перебор — for (const FContentBrowserItem& Item : ItemList)
320       Если (PermissionList->PassesStartsWithFilter(WriteToString<256>(Item.GetInternalPath())))
322         Объявляет — TSharedRef<FFilter_HideOtherDevelopers> OtherDevelopersFilterAsRef = OtherDevelopersFilter.ToSharedRef();
323         Объявляет — int32 ExistingIndex = Filters.IndexOfByPredicate([OtherDevelopersFilterAsRef](TSharedPtr<SFilter> Filter) { return Filter->GetFrontendFilter() == OtherDevelopersFilterAsRef; });
324         Объявляет — TSharedRef<SFilter> FilterWidget = ExistingIndex == INDEX_NONE ? AddFilterToBar(OtherDevelopersFilterAsRef) : Filters[ExistingIndex];
325         Вызывает FilterWidget->SetEnabled(false, false)
326         Вызывает SetFrontendFilterActive(OtherDevelopersFilterAsRef, false)
327         Записывает в ExecuteOnFilterChanged значение true
328         Выходит из ближайшего цикла или switch — break;
333   Объявляет — auto AddAndActivateInverseFilter = [this, &ExecuteOnFilterChanged](const TSharedRef<FFilterBase<FAssetFilterType>>& InFilter) { int32 ExistingIndex = Filters.IndexOfByPredicate([InFilter](TSharedPtr<SFilter> Filter) { return Filter->GetFrontendFilter() == InFilter; }); TSharedRef<SFilter> FilterWidget = ExistingIndex == INDEX_NONE ? AddFilterToBar(InFilter) : Filters[ExistingIndex]; FilterWidget->SetEnabled(true, false); SetFrontendFilterActive(InFilter, true); ExecuteOnFilterChanged = true; };
344   Объявляет — FString RedirectorClassPath = UObjectRedirector::StaticClass()->GetPathName();
345   Объявляет — const bool bAnyRedirectors = Algo::AnyOf(ItemList, [RedirectorClassPath](const FContentBrowserItem& Item) { FContentBrowserItemDataAttributeValue Attribute = Item.GetItemAttribute(ContentBrowserItemAttributes::ItemTypeName, false); return Attribute.IsValid() && Attribute.GetValueString() == RedirectorClassPath; });
349   Если (bAnyRedirectors)
351     Объявляет — TSharedPtr<FFilter_ShowRedirectors> RedirectorFilter = StaticCastSharedPtr<FFilter_ShowRedirectors>(GetFrontendFilter("ShowRedirectorsBackend"));
352     Если (RedirectorFilter.IsValid())
354       Вызывает AddAndActivateInverseFilter(RedirectorFilter.ToSharedRef())
359   Если (bDisableAllBackendFilters)
361     Перебор — for(const TSharedPtr<SAssetFilter> AssetFilter : AssetFilters)
363       Если (AssetFilter.IsValid())
365         Объявляет — FARFilter BackendFilter = AssetFilter->GetBackendFilter();
366         Если (!BackendFilter.IsEmpty())
368           Вызывает AssetFilter->SetEnabled(false, false)
369           Записывает в ExecuteOnFilterChanged значение true
375   Если (ExecuteOnFilterChanged)
377     Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-1017791"></a>

## SFilterList::DisableFiltersThatHideItems::__anon38d001390102

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 323 · function

```
SFilterList::DisableFiltersThatHideItems::__anon38d001390102(TSharedPtr<SFilter> Filter)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [OtherDevelopersFilterAsRef]
323 Возвращает Filter->GetFrontendFilter() == OtherDevelopersFilterAsRef
```

<a id="sym-1017792"></a>

## SFilterList::DisableFiltersThatHideItems::__anon38d001390202

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 334 · function

```
SFilterList::DisableFiltersThatHideItems::__anon38d001390202(const TSharedRef<FFilterBase<FAssetFilterType>>& InFilter)
```

Лямбда AST · строки 334–340

```
333 Захват лямбды — [this, &ExecuteOnFilterChanged]
335 Объявляет — int32 ExistingIndex = Filters.IndexOfByPredicate([InFilter](TSharedPtr<SFilter> Filter) { return Filter->GetFrontendFilter() == InFilter; });
336 Объявляет — TSharedRef<SFilter> FilterWidget = ExistingIndex == INDEX_NONE ? AddFilterToBar(InFilter) : Filters[ExistingIndex];
337 Вызывает FilterWidget->SetEnabled(true, false)
338 Вызывает SetFrontendFilterActive(InFilter, true)
339 Записывает в ExecuteOnFilterChanged значение true
```

<a id="sym-1017793"></a>

## SFilterList::DisableFiltersThatHideItems::__anon38d001390202::__anon38d001390302

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 335 · function

```
SFilterList::DisableFiltersThatHideItems::__anon38d001390202::__anon38d001390302(TSharedPtr<SFilter> Filter)
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [InFilter]
335 Возвращает Filter->GetFrontendFilter() == InFilter
```

<a id="sym-1017794"></a>

## SFilterList::DisableFiltersThatHideItems::__anon38d001390402

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 345 · function

```
SFilterList::DisableFiltersThatHideItems::__anon38d001390402(const FContentBrowserItem& Item)
```

Лямбда AST · строки 345–348

```
345 Захват лямбды — [RedirectorClassPath]
346 Объявляет — FContentBrowserItemDataAttributeValue Attribute = Item.GetItemAttribute(ContentBrowserItemAttributes::ItemTypeName, false);
347 Возвращает Attribute.IsValid() && Attribute.GetValueString() == RedirectorClassPath
```

<a id="sym-1017795"></a>

## SFilterList::SetFrontendFilterCheckState

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 382 · function

```
void SFilterList::SetFrontendFilterCheckState(const TSharedPtr<FFrontendFilter> & InFrontendFilter,ECheckBoxState CheckState)
```

Передаёт управление this->SetFilterCheckState с аргументами InFrontendFilter, CheckState. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает this->SetFilterCheckState(InFrontendFilter, CheckState)
```

<a id="sym-1017796"></a>

## SFilterList::GetFrontendFilterCheckState

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 387 · function

```
ECheckBoxState SFilterList::GetFrontendFilterCheckState(const TSharedPtr<FFrontendFilter> & InFrontendFilter) const
```

Возвращает результат this->GetFilterCheckState с аргументами InFrontendFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает this->GetFilterCheckState(InFrontendFilter)
```

<a id="sym-1017797"></a>

## SFilterList::IsFrontendFilterActive

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 392 · function

```
bool SFilterList::IsFrontendFilterActive(const TSharedPtr<FFrontendFilter> & InFrontendFilter) const
```

Возвращает результат this->IsFilterActive с аргументами InFrontendFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает this->IsFilterActive(InFrontendFilter)
```

<a id="sym-1017798"></a>

## IsFilteredByPicker

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 397 · function

```
bool IsFilteredByPicker(const TArray<UClass * > & FilterClassList,UClass * TestClass)
```

AST · строки 397–411

```
399 Если (FilterClassList.Num() == 0)
401   Возвращает false
403 Перебор — for (const UClass* Class : FilterClassList)
405   Если (TestClass->IsChildOf(Class))
407     Возвращает false
410 Возвращает true
```

<a id="sym-1017799"></a>

## SFilterList::CreateAssetFilterBarContext

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 413 · function

```
UAssetFilterBarContext * SFilterList::CreateAssetFilterBarContext()
```

AST · строки 413–426

```
415 Объявляет — UAssetFilterBarContext* AssetFilterBarContext = SAssetFilterBar<const FContentBrowserItem&>::CreateAssetFilterBarContext();
418 Записывает в AssetFilterBarContext->PopulateFilterMenu значение FOnPopulateAddAssetFilterMenu::CreateSP(this, &SFilterList::PopulateAddFilterMenu)
420 Записывает в AssetFilterBarContext->OnFilterAssetType значение FOnFilterAssetType::CreateLambda([this](UClass *TestClass) { return !IsFilteredByPicker(this->InitialClassFilters, TestClass); })
425 Возвращает AssetFilterBarContext
```

<a id="sym-1017800"></a>

## SFilterList::CreateAssetFilterBarContext::__anon38d001390502

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 421 · function

```
SFilterList::CreateAssetFilterBarContext::__anon38d001390502(UClass *TestClass)
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [this]
422 Возвращает !IsFilteredByPicker(this->InitialClassFilters, TestClass)
```

<a id="sym-1017801"></a>

## SFilterList::PopulateAddFilterMenu

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 428 · function

```
void SFilterList::PopulateAddFilterMenu(UToolMenu * Menu,TSharedPtr<FFilterCategory> MenuExpansion,FOnFilterAssetType OnFilterAssetType)
```

AST · строки 428–703

```
430 Если (!UE::Editor::ContentBrowser::IsNewStyleEnabled())
432   Вызывает Super::PopulateAddFilterMenu(Menu, MenuExpansion, OnFilterAssetType)
433   Завершает вызов без значения
436 Объявляет — using namespace UE::Editor::Widgets;
438 Объявляет — TMap<TSharedPtr<FFilterCategory>, FFilterCategoryMenu> CategoryToMenuMap = BuildCategoryToMenuMap(AssetFilterCategories, CustomClassFilters, OnFilterAssetType);
442 Вызывает this->PopulateCommonFilterSections(Menu)
445 Вызывает Menu->RemoveSection("FilterBarTextFilters")
447 Объявляет — FToolMenuSection& AdvancedSection = Menu->FindOrAddSection( "FilterBarAdvanced", LOCTEXT("FilterBarAdvancedSection", "Advanced"), FToolMenuInsert("BasicFilterBarFiltersMenu", EToolMenuInsertType::Last));
453 Если (this->CreateTextFilter.IsBound())
455   Вызывает AdvancedSection.AddSubMenu( "CustomFiltersSubMenu", LOCTEXT("FilterBarTextFilters", "Custom Filters"), LOCTEXT("FilterBarTextFiltersTooltip", "Custom Filters"), FNewToolMenuDelegate::CreateSP(this, &SFilterList::CreateTextFiltersMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Filter"))
464 Если (FToolMenuSection* ManageSection = Menu->FindSection("FilterBarResetFilters"))
466   Записывает в ManageSection->Label значение LOCTEXT("FilterBarManageSection", "Manage")
468   Вызывает ManageSection->AddMenuEntry( "CopyFilters", LOCTEXT("FilterListCopyFilters", "Copy Filters"), LOCTEXT("FilterListCopyFiltersTooltip", "Copy the current filter selection"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &SFilterList::OnCopyFilters)) )
477   Вызывает ManageSection->AddMenuEntry( "PasteFilters", LOCTEXT("FilterListPasteFilters", "Paste Filters"), LOCTEXT("FilterListPasteFiltersTooltip", "Paste to the current filter selection"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &SFilterList::OnPasteFilters), FCanExecuteAction::CreateSP(this, &SFilterList::CanPasteFilters)) )
487   Вызывает ManageSection->AddMenuEntry( "FilterRecursively", LOCTEXT("FilterListFilterRecursively", "Filter Recursively"), LOCTEXT("FilterListFilterRecursivelyTooltip", "Apply the current filter selection recursively, relevant to the current path"), { }, FUIAction( FExecuteAction::CreateSP(this, &SFilterList::ToggleFilterPathsRecursively), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFilterList::IsFilteringPathsRecursively)), EUserInterfaceActionType::ToggleButton )
500   Если (const TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
502     Объявляет — const FContentBrowserCommands& ContentBrowserCommands = FContentBrowserCommands::Get();
503     Если (CommandList->IsActionMapped(ContentBrowserCommands.FilterBySelection))
505       Вызывает ManageSection->AddMenuEntry(ContentBrowserCommands.FilterBySelection)
509   Вызывает ManageSection->AddMenuEntry( "FilterAlphabetically", LOCTEXT("FilterAlphabetically", "Sort Filters Alphabetically"), LOCTEXT("FilterAlphabeticallyToolTip", "Active filters will be sorted and displayed in alphabetical order in the layout instead of their insertion order"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilterList::ToggleSortFiltersAlphabetically), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFilterList::GetSortFiltersAlphabetically)), EUserInterfaceActionType::ToggleButton )
522 Объявляет — FToolMenuSection& DisplaySection = Menu->AddSection( "FilterBarDisplay", LOCTEXT("FilterListDisplaySection", "Filter Display"));
526 Вызывает DisplaySection.AddMenuEntry( "HorizontalLayout", LOCTEXT("FilterListHorizontalLayout", "Horizontal"), LOCTEXT("FilterListHorizontalLayoutToolTip", "Swap to a Horizontal layout for the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda( this, [this] { if (this->GetFilterLayout() != EFilterBarLayout::Horizontal) { this->SetFilterLayout(EFilterBarLayout::Horizontal); } }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this] { return this->GetFilterLayout() == EFilterBarLayout::Horizontal; })), EUserInterfaceActionType::RadioButton )
548 Вызывает DisplaySection.AddMenuEntry( "VerticalLayout", LOCTEXT("FilterListVerticalLayout", "Vertical"), LOCTEXT("FilterListVerticalLayoutToolTip", "Swap to a vertical layout for the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this] { if (this->GetFilterLayout() != EFilterBarLayout::Vertical) { this->SetFilterLayout(EFilterBarLayout::Vertical); } }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this] { return this->GetFilterLayout() == EFilterBarLayout::Vertical; })), EUserInterfaceActionType::RadioButton )
571 Если (UE::Editor::ContentBrowser::Private::bUseFavoritesFilters)
574   Объявляет — FToolMenuSection& FavoritesSection = Menu->FindOrAddSection( "FilterBarFavorites", LOCTEXT("FilterBarFavoritesSection", "Favorites Filter"), FToolMenuInsert("FilterBarDisplay", EToolMenuInsertType::After));
580   Перебор — for (const TSharedRef<FFilterBase<FAssetFilterType>>& Filter : AllFrontendFilters)
582     Если (Filter->GetName() == "Favorites")
584       Вызывает FavoritesSection.AddMenuEntry( "FavoritesFilter", Filter->GetDisplayName(), Filter->GetToolTipText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Star"), FUIAction( FExecuteAction::CreateSP(this, &SFilterList::FrontendFilterClicked, Filter), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFilterList::IsFrontendFilterInUse, Filter)), EUserInterfaceActionType::ToggleButton )
595       Выходит из ближайшего цикла или switch — break;
602 Вызывает CategoryToMenuMap.KeySort( [](const TSharedPtr<FFilterCategory>& A, const TSharedPtr<FFilterCategory>& B) { return A.IsValid() && B.IsValid() && A->Title.CompareTo(B->Title) < 0; } )
612 Перебор — for (TPair<TSharedPtr<FFilterCategory>, FFilterCategoryMenu>& CategoryToMenu : CategoryToMenuMap)
614   Вызывает CategoryToMenu.Value.Classes.Sort( [](const TSharedPtr<FCustomClassFilterData>& A, const TSharedPtr<FCustomClassFilterData>& B) { return A.IsValid() && B.IsValid() && A->GetName().CompareTo(B->GetName()) < 0; } )
625 Вызывает AllFrontendFilters.Sort( [](const TSharedRef<FFilterBase<FAssetFilterType>>& A, const TSharedRef<FFilterBase<FAssetFilterType>>& B) { return A->GetDisplayName().CompareTo(B->GetDisplayName()) < 0; } )
633 Вызывает CustomTextFilters.Sort( [](const TSharedRef<ICustomTextFilter<FAssetFilterType>>& A, const TSharedRef<ICustomTextFilter<FAssetFilterType>>& B) { return A->GetFilter().IsValid() && B->GetFilter().IsValid() && A->GetFilter()->GetDisplayName().CompareTo(B->GetFilter()->GetDisplayName()) < 0; } )
643 Если (MenuExpansion)
646   Если (FFilterCategoryMenu* ExpandedCategory = CategoryToMenuMap.Find( MenuExpansion ))
648     Объявляет — FToolMenuSection& Section = Menu->AddSection(ExpandedCategory->SectionExtensionHook, ExpandedCategory->SectionHeading);
651     Вызывает Section.AddMenuEntry( FName(FText::AsCultureInvariant(ExpandedCategory->SectionHeading).ToString()), ExpandedCategory->SectionHeading, MenuExpansion->Tooltip, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.Basic"), FUIAction( FExecuteAction::CreateSP( this, &SFilterList::FilterByTypeCategory, MenuExpansion, ExpandedCategory->Classes ), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SFilterList::IsTypeCategoryChecked, MenuExpansion, ExpandedCategory->Classes ) ), EUserInterfaceActionType::ToggleButton )
663     Вызывает Section.AddSeparator("ExpandedCategorySeparator")
666     Вызывает SFilterList::CreateFiltersMenuCategory( Section, ExpandedCategory->Classes)
669     Вызывает CategoryToMenuMap.Remove(MenuExpansion)
673 Объявляет — FToolMenuSection& AdvancedSection = Menu->FindOrAddSection("FilterBarAdvanced");
675 Объявляет — FToolMenuEntry& AllFiltersSubMenu = AdvancedSection.AddSubMenu( "AllFilters", LOCTEXT("AllAssetsMenuHeading", "All Filters"), { }, FNewToolMenuDelegate::CreateLambda([this, CategoryToMenuMap](UToolMenu* InMenu){ // Add all the other categories as submenus, un-labelled, acts only as a root for the submenus FToolMenuSection& TypeFiltersSection = InMenu->AddSection("AssetFilterBarFilterAdvancedAsset", { }); for (const TPair<TSharedPtr<FFilterCategory>, FFilterCategoryMenu>& CategoryMenuPair : CategoryToMenuMap) { TypeFiltersSection.AddSubMenu( FName(FText::AsCultureInvariant(CategoryMenuPair.Key->Title).ToString()), CategoryMenuPair.Key->Title, CategoryMenuPair.Key->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SFilterList::CreateFiltersMenuCategory, CategoryMenuPair.Value.Classes), FUIAction( FExecuteAction::CreateSP(this, &SFilterList::FilterByTypeCategory, CategoryMenuPair.Key, CategoryMenuPair.Value.Classes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SFilterList::IsTypeCategoryChecked, CategoryMenuPair.Key, CategoryMenuPair.Value.Classes)), EUserInterfaceActionType::ToggleButton ); } // Now add all non-asset filters this->PopulateCustomFilters(InMenu); }));
702 Записывает в AllFiltersSubMenu.InsertPosition.Position значение EToolMenuInsertType::Last
```

<a id="sym-1017802"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390602

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 534 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390602
```

Лямбда AST · строки 534–539

```
533 Захват лямбды — [this]
535 Если (this->GetFilterLayout() != EFilterBarLayout::Horizontal)
537   Вызывает this->SetFilterLayout(EFilterBarLayout::Horizontal)
```

<a id="sym-1017803"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390702

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 542 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390702
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [this]
543 Возвращает this->GetFilterLayout() == EFilterBarLayout::Horizontal
```

<a id="sym-1017804"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390802

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 555 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390802
```

Лямбда AST · строки 555–560

```
554 Захват лямбды — [this]
556 Если (this->GetFilterLayout() != EFilterBarLayout::Vertical)
558   Вызывает this->SetFilterLayout(EFilterBarLayout::Vertical)
```

<a id="sym-1017805"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390902

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 563 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390902
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — [this]
564 Возвращает this->GetFilterLayout() == EFilterBarLayout::Vertical
```

<a id="sym-1017806"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390a02

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 604 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390a02(const TSharedPtr<FFilterCategory>& A, const TSharedPtr<FFilterCategory>& B)
```

Лямбда AST · строки 604–608

```
603 Захват лямбды — []
605 Возвращает A.IsValid() && B.IsValid() && A->Title.CompareTo(B->Title) < 0
```

<a id="sym-1017807"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390b02

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 616 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390b02(const TSharedPtr<FCustomClassFilterData>& A, const TSharedPtr<FCustomClassFilterData>& B)
```

Лямбда AST · строки 616–620

```
615 Захват лямбды — []
617 Возвращает A.IsValid() && B.IsValid() && A->GetName().CompareTo(B->GetName()) < 0
```

<a id="sym-1017808"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390c02

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 627 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390c02(const TSharedRef<FFilterBase<FAssetFilterType>>& A, const TSharedRef<FFilterBase<FAssetFilterType>>& B)
```

Лямбда AST · строки 627–629

```
626 Захват лямбды — []
628 Возвращает A->GetDisplayName().CompareTo(B->GetDisplayName()) < 0
```

<a id="sym-1017809"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390d02

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 635 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390d02(const TSharedRef<ICustomTextFilter<FAssetFilterType>>& A, const TSharedRef<ICustomTextFilter<FAssetFilterType>>& B)
```

Лямбда AST · строки 635–639

```
634 Захват лямбды — []
636 Возвращает A->GetFilter().IsValid() && B->GetFilter().IsValid() && A->GetFilter()->GetDisplayName().CompareTo(B->GetFilter()->GetDisplayName()) < 0
```

<a id="sym-1017810"></a>

## SFilterList::PopulateAddFilterMenu::__anon38d001390e02

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 679 · function

```
SFilterList::PopulateAddFilterMenu::__anon38d001390e02(UToolMenu* InMenu)
```

Лямбда AST · строки 679–700

```
679 Захват лямбды — [this, CategoryToMenuMap]
681 Объявляет — FToolMenuSection& TypeFiltersSection = InMenu->AddSection("AssetFilterBarFilterAdvancedAsset", { });
683 Перебор — for (const TPair<TSharedPtr<FFilterCategory>, FFilterCategoryMenu>& CategoryMenuPair : CategoryToMenuMap)
685   Вызывает TypeFiltersSection.AddSubMenu( FName(FText::AsCultureInvariant(CategoryMenuPair.Key->Title).ToString()), CategoryMenuPair.Key->Title, CategoryMenuPair.Key->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SFilterList::CreateFiltersMenuCategory, CategoryMenuPair.Value.Classes), FUIAction( FExecuteAction::CreateSP(this, &SFilterList::FilterByTypeCategory, CategoryMenuPair.Key, CategoryMenuPair.Value.Classes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SFilterList::IsTypeCategoryChecked, CategoryMenuPair.Key, CategoryMenuPair.Value.Classes)), EUserInterfaceActionType::ToggleButton )
699 Вызывает this->PopulateCustomFilters(InMenu)
```

<a id="sym-1017811"></a>

## SFilterList::CreateCustomFilterDialog

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 705 · function

```
void SFilterList::CreateCustomFilterDialog(const FText & InText)
```

Передаёт управление CreateCustomTextFilterFromSearch с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 705–708

```
707 Вызывает CreateCustomTextFilterFromSearch(InText)
```

<a id="sym-1017812"></a>

## SFilterList::OnCreateCustomTextFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 710 · function

```
void SFilterList::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

AST · строки 710–721

```
712 Вызывает SAssetFilterBar<FAssetFilterType>::OnCreateCustomTextFilter(InFilterData, bApplyFilter)
715 Если (bUseSharedSettings)
718   Вызывает SaveSettings()
719   Вызывает CustomTextFilterEvent.Broadcast(AsShared())
```

<a id="sym-1017813"></a>

## SFilterList::OnModifyCustomTextFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 723 · function

```
void SFilterList::OnModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,TSharedPtr<ICustomTextFilter<FAssetFilterType>> InFilter)
```

AST · строки 723–734

```
725 Вызывает SAssetFilterBar<FAssetFilterType>::OnModifyCustomTextFilter(InFilterData, InFilter)
728 Если (bUseSharedSettings)
731   Вызывает SaveSettings()
732   Вызывает CustomTextFilterEvent.Broadcast(AsShared())
```

<a id="sym-1017814"></a>

## SFilterList::ModifyCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 736 · function

```
void SFilterList::ModifyCustomTextFilterByLabel(const FCustomTextFilterData & NewFilterData,const FText & FilterLabel)
```

AST · строки 736–749

```
739 Объявляет — TSharedRef<ICustomTextFilter<FAssetFilterType>>* MatchingFilter = CustomTextFilters .FindByPredicate([&FilterLabel](const TSharedRef<ICustomTextFilter<FAssetFilterType>>& FilterElement) { return FilterElement->CreateCustomTextFilterData().FilterLabel.EqualTo(FilterLabel); });
745 Если (MatchingFilter)
747   Вызывает OnModifyCustomTextFilter(NewFilterData, MatchingFilter->ToSharedPtr())
```

<a id="sym-1017815"></a>

## SFilterList::ModifyCustomTextFilterByLabel::__anon38d001390f02

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 741 · function

```
SFilterList::ModifyCustomTextFilterByLabel::__anon38d001390f02(const TSharedRef<ICustomTextFilter<FAssetFilterType>>& FilterElement)
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [&FilterLabel]
742 Возвращает FilterElement->CreateCustomTextFilterData().FilterLabel.EqualTo(FilterLabel)
```

<a id="sym-1017816"></a>

## SFilterList::IsFilteringPathsRecursively

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 751 · function

```
bool SFilterList::IsFilteringPathsRecursively() const
```

AST · строки 751–754

```
753 Возвращает bFilterPathsRecursively
```

<a id="sym-1017817"></a>

## SFilterList::SetFilterPathsRecursively

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 756 · function

```
void SFilterList::SetFilterPathsRecursively(const bool bInFilterRecursively)
```

AST · строки 756–763

```
758 Если (bFilterPathsRecursively != bInFilterRecursively)
760   Записывает в bFilterPathsRecursively значение bInFilterRecursively
761   Вызывает this->OnFilterChanged.ExecuteIfBound()
```

<a id="sym-1017818"></a>

## SFilterList::ToggleFilterPathsRecursively

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 765 · function

```
void SFilterList::ToggleFilterPathsRecursively()
```

Передаёт управление SetFilterPathsRecursively с аргументами !bFilterPathsRecursively. Сам вызов записан как отдельная инструкция.

AST · строки 765–768

```
767 Вызывает SetFilterPathsRecursively(!bFilterPathsRecursively)
```

<a id="sym-1017819"></a>

## SFilterList::ToggleSortFiltersAlphabetically

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 770 · function

```
void SFilterList::ToggleSortFiltersAlphabetically()
```

AST · строки 770–774

```
772 Записывает в bSortFiltersAlphabetically значение !bSortFiltersAlphabetically
773 Вызывает RequestFiltersUpdate()
```

<a id="sym-1017820"></a>

## SFilterList::GetActiveFilterContainer

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 776 · function

```
TSharedPtr<SWidget> SFilterList::GetActiveFilterContainer() const
```

AST · строки 776–789

```
778 Если (HorizontalFilterBox.IsValid() && HorizontalFilterBox->GetChildren()->Num() > 0)
780   Возвращает HorizontalFilterBox
782 Если (VerticalFilterBox.IsValid() && VerticalFilterBox->GetChildren()->Num() > 0)
784   Возвращает VerticalFilterBox
788 Возвращает nullptr
```

<a id="sym-1017821"></a>

## SFilterList::OnDeleteCustomTextFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 791 · function

```
void SFilterList::OnDeleteCustomTextFilter(const TSharedPtr<ICustomTextFilter<FAssetFilterType>> InFilter)
```

AST · строки 791–802

```
793 Вызывает SAssetFilterBar<FAssetFilterType>::OnDeleteCustomTextFilter(InFilter)
796 Если (bUseSharedSettings)
799   Вызывает SaveSettings()
800   Вызывает CustomTextFilterEvent.Broadcast(AsShared())
```

<a id="sym-1017822"></a>

## SFilterList::DeleteCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 804 · function

```
void SFilterList::DeleteCustomTextFilterByLabel(const FText & FilterLabel)
```

AST · строки 804–817

```
807 Объявляет — TSharedRef<ICustomTextFilter<FAssetFilterType>>* MatchingFilter = CustomTextFilters .FindByPredicate([&FilterLabel](const TSharedRef<ICustomTextFilter<FAssetFilterType>>& FilterElement) { return FilterElement->CreateCustomTextFilterData().FilterLabel.EqualTo(FilterLabel); });
813 Если (MatchingFilter)
815   Вызывает OnDeleteCustomTextFilter(MatchingFilter->ToSharedPtr())
```

<a id="sym-1017823"></a>

## SFilterList::DeleteCustomTextFilterByLabel::__anon38d001391002

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 809 · function

```
SFilterList::DeleteCustomTextFilterByLabel::__anon38d001391002(const TSharedRef<ICustomTextFilter<FAssetFilterType>>& FilterElement)
```

Лямбда AST · строки 809–811

```
808 Захват лямбды — [&FilterLabel]
810 Возвращает FilterElement->CreateCustomTextFilterData().FilterLabel.EqualTo(FilterLabel)
```

<a id="sym-1017824"></a>

## SFilterList::RestoreCustomTextFilterState

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 819 · function

```
bool SFilterList::RestoreCustomTextFilterState(const FCustomTextFilterState & InFilterState)
```

AST · строки 819–845

```
822 Объявляет — TSharedRef< ICustomTextFilter<FAssetFilterType> >* Filter = CustomTextFilters.FindByPredicate([&InFilterState](const TSharedRef< ICustomTextFilter<FAssetFilterType> >& Element) { return Element->CreateCustomTextFilterData().FilterLabel.EqualTo(InFilterState.FilterData.FilterLabel); });
829 Если (!Filter)
831   Возвращает false
835 Объявляет — TSharedRef<FFilterBase<FAssetFilterType>> ActualFilter = Filter->Get().GetFilter().ToSharedRef();
838 Объявляет — TSharedRef<SFilter> AddedFilter = this->AddFilterToBar(ActualFilter);
841 Вызывает AddedFilter->SetEnabled(InFilterState.bIsActive, false)
842 Вызывает this->SetFrontendFilterActive(ActualFilter, InFilterState.bIsActive)
844 Возвращает true
```

<a id="sym-1017825"></a>

## SFilterList::RestoreCustomTextFilterState::__anon38d001391102

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 824 · function

```
SFilterList::RestoreCustomTextFilterState::__anon38d001391102(const TSharedRef< ICustomTextFilter<FAssetFilterType> >& Element)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — [&InFilterState]
825 Возвращает Element->CreateCustomTextFilterData().FilterLabel.EqualTo(InFilterState.FilterData.FilterLabel)
```

<a id="sym-1017826"></a>

## SFilterList::OnExternalCustomTextFilterCreated

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 847 · function

```
void SFilterList::OnExternalCustomTextFilterCreated(TSharedPtr<SWidget> BroadcastingFilterList)
```

AST · строки 847–899

```
850 Если (!bUseSharedSettings || BroadcastingFilterList == AsShared())
852   Завершает вызов без значения
860 Объявляет — TArray<FCustomTextFilterState> CurrentCustomTextFilterStates;
862 Перебор — for (const TSharedRef<ICustomTextFilter<FAssetFilterType>>& CustomTextFilter : this->CustomTextFilters)
865   Объявляет — TSharedRef<FFilterBase<FAssetFilterType>> CustomFilter = CustomTextFilter->GetFilter().ToSharedRef();
868   Объявляет — bool bIsChecked = IsFrontendFilterInUse(CustomFilter);
871   Объявляет — bool bIsActive = IsFilterActive(CustomFilter);
874   Если (bIsChecked)
879     Вызывает SBasicFilterBar<FAssetFilterType>::RemoveFilter(CustomFilter, false)
881     Объявляет — FCustomTextFilterState FilterState;
882     Записывает в FilterState.FilterData значение CustomTextFilter->CreateCustomTextFilterData()
883     Записывает в FilterState.bIsChecked значение bIsChecked
884     Записывает в FilterState.bIsActive значение bIsActive
886     Вызывает CurrentCustomTextFilterStates.Add(FilterState)
891 Объявляет — FFilterBarSettings* SharedSettings = &UFilterBarConfig::Get()->FilterBars.FindOrAdd(SharedIdentifier);
892 Вызывает LoadCustomTextFilters(SharedSettings)
895 Перебор — for(const FCustomTextFilterState& SavedFilterState : CurrentCustomTextFilterStates)
897   Вызывает RestoreCustomTextFilterState(SavedFilterState)
```

<a id="sym-1017827"></a>

## SFilterList::UpdateCustomTextFilterIncludes

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 901 · function

```
void SFilterList::UpdateCustomTextFilterIncludes(const bool InIncludeClassName,const bool InIncludeAssetPath,const bool InIncludeCollectionNames)
```

AST · строки 901–915

```
903 Записывает в bIncludeClassName значение InIncludeClassName
904 Записывает в bIncludeAssetPath значение InIncludeAssetPath
905 Записывает в bIncludeCollectionNames значение InIncludeCollectionNames
907 Перебор — for (TSharedPtr<ICustomTextFilter<FAssetFilterType>> CustomTextFilter : CustomTextFilters)
910   Если (TSharedPtr<FFrontendFilter_CustomText> FilterListCustomTextFilter = StaticCastSharedPtr<FFrontendFilter_CustomText>(CustomTextFilter))
912     Вызывает FilterListCustomTextFilter->UpdateCustomTextFilterIncludes(bIncludeClassName, bIncludeAssetPath, bIncludeCollectionNames)
```

<a id="sym-1017828"></a>

## SFilterList::SaveSettingsInternal

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 917 · function

```
void SFilterList::SaveSettingsInternal(FFilterBarSettings * InSettingsToSave)
```

AST · строки 917–1008

```
919 Вызывает check(InSettingsToSave)
922 Если (!bUseSharedSettings)
925   Записывает в InSettingsToSave->bIsLayoutSaved значение this->bCanChangeOrientation
926   Если (this->bCanChangeOrientation)
928     Записывает в InSettingsToSave->FilterBarLayout значение this->FilterBarLayout
930     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
932       Записывает в InSettingsToSave->bFilterRecursively значение this->bFilterPathsRecursively
935   Записывает в InSettingsToSave->bSortFiltersAlphabetically значение this->bSortFiltersAlphabetically
937   Вызывает SAssetFilterBar<FAssetFilterType>::SaveSettingsInternal(InSettingsToSave)
938   Завершает вызов без значения
941 Если (FilterBarIdentifier.IsNone())
943   Вызывает UE_LOGF(LogSlate, Error, "SFilterList Requires that you specify a FilterBarIdentifier to save settings")
944   Завершает вызов без значения
948 Объявляет — FFilterBarSettings* InstanceSettings = &UFilterBarConfig::Get()->FilterBars.FindOrAdd(FilterBarIdentifier);
949 Объявляет — FFilterBarSettings* SharedSettings = &UFilterBarConfig::Get()->FilterBars.FindOrAdd(SharedIdentifier);
952 Вызывает InstanceSettings->Empty()
953 Вызывает SharedSettings->Empty()
956 Вызывает SaveFilters(InstanceSettings)
964 Перебор — for (const TSharedRef<ICustomTextFilter<FAssetFilterType>>& CustomTextFilter : this->CustomTextFilters)
967   Объявляет — TSharedRef<FFilterBase<FAssetFilterType>> CustomFilter = CustomTextFilter->GetFilter().ToSharedRef();
970   Объявляет — bool bIsChecked = IsFrontendFilterInUse(CustomFilter);
973   Объявляет — bool bIsActive = IsFilterActive(CustomFilter);
976   Объявляет — FCustomTextFilterData FilterData = CustomTextFilter->CreateCustomTextFilterData();
979   Объявляет — FCustomTextFilterState SharedFilterState;
980   Записывает в SharedFilterState.FilterData значение FilterData
981   Вызывает SharedSettings->CustomTextFilters.Add(SharedFilterState)
983   Если (bIsChecked)
986     Объявляет — FCustomTextFilterData InstanceFilterData;
987     Записывает в InstanceFilterData.FilterLabel значение FilterData.FilterLabel
990     Объявляет — FCustomTextFilterState InstanceFilterState;
991     Записывает в InstanceFilterState.bIsChecked значение bIsChecked
992     Записывает в InstanceFilterState.bIsActive значение bIsActive
993     Записывает в InstanceFilterState.FilterData значение InstanceFilterData
995     Вызывает InstanceSettings->CustomTextFilters.Add(InstanceFilterState)
1000 Записывает в InstanceSettings->bIsLayoutSaved значение this->bCanChangeOrientation
1001 Если (this->bCanChangeOrientation)
1003   Записывает в InstanceSettings->FilterBarLayout значение this->FilterBarLayout
1005 Записывает в InSettingsToSave->bSortFiltersAlphabetically значение this->bSortFiltersAlphabetically
1007 Вызывает SaveConfig()
```

<a id="sym-1017829"></a>

## SFilterList::SaveSettings

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1010 · function

```
void SFilterList::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 1010–1027

```
1013 Перебор — for ( const TSharedPtr<SFilter> Filter : this->Filters )
1015   Объявляет — const FString FilterName = Filter->GetFilterName();
1018   Если ( Filter->GetFrontendFilter().IsValid() )
1020     Объявляет — const TSharedPtr<FFilterBase<FAssetFilterType>>& FrontendFilter = Filter->GetFrontendFilter();
1021     Объявляет — const FString CustomSettingsString = FString::Printf(TEXT("%s.CustomSettings.%s"), *SettingsString, *FilterName);
1022     Вызывает FrontendFilter->SaveSettings(IniFilename, IniSection, CustomSettingsString)
1026 Вызывает SaveSettings()
```

<a id="sym-1017830"></a>

## SFilterList::LoadSettings

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1029 · function

```
void SFilterList::LoadSettings(const FName & InInstanceName,const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 1029–1042

```
1032 Цикл — for ( auto FrontendFilterIt = this->AllFrontendFilters.CreateIterator(); FrontendFilterIt; ++FrontendFilterIt )
1034   Объявляет — TSharedRef<FFilterBase<FAssetFilterType>>& FrontendFilter = *FrontendFilterIt;
1035   Объявляет — const FString& FilterName = FrontendFilter->GetName();
1037   Объявляет — const FString CustomSettingsString = FString::Printf(TEXT("%s.CustomSettings.%s"), *SettingsString, *FilterName);
1038   Вызывает FrontendFilter->LoadSettings(IniFilename, IniSection, CustomSettingsString)
1041 Вызывает LoadSettings(InInstanceName)
```

<a id="sym-1017831"></a>

## SFilterList::LoadSettings

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1045 · function

```
void SFilterList::LoadSettings(const FName & InInstanceName)
```

AST · строки 1045–1109

```
1048 Если (!bUseSharedSettings)
1050   Объявляет — const FFilterBarSettings* FilterBarConfig = GetConstConfig();
1052   Если (!FilterBarConfig)
1054     Вызывает UE_LOGF(LogSlate, Error, "SFilterBar Requires that you specify a FilterBarIdentifier to load settings")
1055     Завершает вызов без значения
1059   Если (FilterBarConfig->bIsLayoutSaved)
1061     Вызывает this->SetFilterLayout(FilterBarConfig->FilterBarLayout)
1062     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1064       Вызывает this->SetFilterPathsRecursively(FilterBarConfig->bFilterRecursively)
1066     Вызывает this->SetSortFiltersAlphabetically(FilterBarConfig->bSortFiltersAlphabetically)
1069   Вызывает SAssetFilterBar<FAssetFilterType>::LoadSettings()
1071   Завершает вызов без значения
1074 Если (InInstanceName.IsNone())
1076   Вызывает UE_LOGF(LogSlate, Error, "SFilterList Requires that you specify a FilterBarIdentifier to load settings")
1077   Завершает вызов без значения
1081 Объявляет — const FFilterBarSettings* InstanceSettings = UFilterBarConfig::Get()->FilterBars.Find(InInstanceName);
1082 Объявляет — const FFilterBarSettings* SharedSettings = UFilterBarConfig::Get()->FilterBars.Find(SharedIdentifier);
1085 Вызывает LoadFilters(InstanceSettings)
1088 Вызывает LoadCustomTextFilters(SharedSettings)
1091 Перебор — for(const FCustomTextFilterState& FilterState : InstanceSettings->CustomTextFilters)
1093   Если (!RestoreCustomTextFilterState(FilterState))
1095     Вызывает UE_LOGF(LogSlate, Warning, "SFilterList was unable to load the following custom text filter: %ls", *FilterState.FilterData.FilterLabel.ToString())
1099 Если (InstanceSettings->bIsLayoutSaved)
1101   Записывает в FilterBarLayout значение InstanceSettings->FilterBarLayout
1102   Вызывает SetSortFiltersAlphabetically(InstanceSettings->bSortFiltersAlphabetically)
1106 Вызывает SetFilterLayout(FilterBarLayout)
1108 Вызывает this->OnFilterChanged.ExecuteIfBound()
```

<a id="sym-1017832"></a>

## SFilterList::LoadSettings

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1111 · function

```
void SFilterList::LoadSettings()
```

Передаёт управление LoadSettings с аргументами FilterBarIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 1111–1114

```
1113 Вызывает LoadSettings(FilterBarIdentifier)
```

<a id="sym-1017833"></a>

## SFilterList::LoadCustomTextFilters

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1116 · function

```
void SFilterList::LoadCustomTextFilters(const FFilterBarSettings * FilterBarConfig)
```

AST · строки 1116–1135

```
1118 Вызывает CustomTextFilters.Empty()
1121 Перебор — for(const FCustomTextFilterState& FilterState : FilterBarConfig->CustomTextFilters)
1124   Объявляет — TSharedRef<ICustomTextFilter<FAssetFilterType>> NewTextFilter = this->CreateTextFilter.Execute().ToSharedRef();
1127   Объявляет — TSharedRef<FFilterBase<FAssetFilterType>> NewFilter = NewTextFilter->GetFilter().ToSharedRef();
1130   Вызывает NewTextFilter->SetFromCustomTextFilterData(FilterState.FilterData)
1133   Вызывает CustomTextFilters.Add(NewTextFilter)
```

<a id="sym-1017834"></a>

## SFilterList::AddWidgetToCurrentLayout

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1137 · function

```
void SFilterList::AddWidgetToCurrentLayout(TSharedRef<SWidget> InWidget)
```

AST · строки 1137–1153

```
1139 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
1141   Операция — HorizontalFilterBox->AddSlot() [ InWidget ]
1146 Иначе
1148   Операция — VerticalFilterBox->AddSlot() [ InWidget ]
```

<a id="sym-1017835"></a>

## FFrontendFilter_CustomText::FFrontendFilter_CustomText

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1159 · function

```
FFrontendFilter_CustomText::FFrontendFilter_CustomText()
```

AST · строки 1159–1163

```
1160 Инициализирует — : FFrontendFilter(nullptr)
1161 Пустое тело функции.
```

<a id="sym-1017836"></a>

## FFrontendFilter_CustomText::GetName

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1166 · function

```
FString FFrontendFilter_CustomText::GetName() const
```

AST · строки 1166–1170

```
1169 Возвращает FCustomTextFilter<FAssetFilterType>::GetFilterTypeName().ToString()
```

<a id="sym-1017837"></a>

## FFrontendFilter_CustomText::GetDisplayName

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1172 · function

```
FText FFrontendFilter_CustomText::GetDisplayName() const
```

AST · строки 1172–1175

```
1174 Возвращает DisplayName
```

<a id="sym-1017838"></a>

## FFrontendFilter_CustomText::GetToolTipText

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1176 · function

```
FText FFrontendFilter_CustomText::GetToolTipText() const
```

AST · строки 1176–1179

```
1178 Возвращает RawFilterText
```

<a id="sym-1017839"></a>

## FFrontendFilter_CustomText::GetColor

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1181 · function

```
FLinearColor FFrontendFilter_CustomText::GetColor() const
```

AST · строки 1181–1184

```
1183 Возвращает Color
```

<a id="sym-1017840"></a>

## FFrontendFilter_CustomText::UpdateCustomTextFilterIncludes

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1186 · function

```
void FFrontendFilter_CustomText::UpdateCustomTextFilterIncludes(const bool InIncludeClassName,const bool InIncludeAssetPath,const bool InIncludeCollectionNames)
```

AST · строки 1186–1191

```
1188 Записывает в bIncludeClassName значение InIncludeClassName
1189 Записывает в bIncludeAssetPath значение InIncludeAssetPath
1190 Записывает в bIncludeCollectionNames значение InIncludeCollectionNames
```

<a id="sym-1017841"></a>

## FFrontendFilter_CustomText::SetFromCustomTextFilterData

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1193 · function

```
void FFrontendFilter_CustomText::SetFromCustomTextFilterData(const FCustomTextFilterData & InFilterData)
```

AST · строки 1193–1198

```
1195 Записывает в Color значение InFilterData.FilterColor
1196 Записывает в DisplayName значение InFilterData.FilterLabel
1197 Записывает в RawFilterText значение InFilterData.FilterString
```

<a id="sym-1017842"></a>

## FFrontendFilter_CustomText::CreateCustomTextFilterData

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1200 · function

```
FCustomTextFilterData FFrontendFilter_CustomText::CreateCustomTextFilterData() const
```

AST · строки 1200–1209

```
1202 Объявляет — FCustomTextFilterData CustomTextFilterData;
1204 Записывает в CustomTextFilterData.FilterColor значение Color
1205 Записывает в CustomTextFilterData.FilterLabel значение DisplayName
1206 Записывает в CustomTextFilterData.FilterString значение RawFilterText
1208 Возвращает CustomTextFilterData
```

<a id="sym-1017843"></a>

## FFrontendFilter_CustomText::GetFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1211 · function

```
TSharedPtr<FFilterBase<FAssetFilterType>> FFrontendFilter_CustomText::GetFilter()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1211–1214

```
1213 Возвращает AsShared()
```

<a id="sym-1017844"></a>

## FFrontendFilter_CustomText::GetAsCustomTextFilter

Source/Editor/ContentBrowser/Private/SFilterList.cpp, строка 1216 · function

```
TOptional<FText> FFrontendFilter_CustomText::GetAsCustomTextFilter()
```

AST · строки 1216–1219

```
1218 Возвращает RawFilterText
```

<a id="sym-1017845"></a>

## SLocationListView::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 41 · function

```
SLocationListView::SLATE_BEGIN_ARGS(SLocationListView)
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-1017846"></a>

## SLocationListView::SLATE_EVENT

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 43 · function

```
SLocationListView::SLATE_EVENT(FOnGenerateRow,OnGenerateRow)
```

Границы Ctags · строки 43–60

```
51 Записывает в OnKeyCharHandler значение InArgs._OnKeyCharHandler
52 Операция — using SSuper = SListView<TSharedPtr<FLocationItem>>;
53 Вызывает SSuper::Construct(SSuper::FArguments() .ListItemsSource(&Items) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(InArgs._OnGenerateRow) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnKeyDownHandler(InArgs._OnKeyDownHandler) )
```

<a id="sym-1017847"></a>

## SLocationListView::OnKeyChar

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 63 · function

```
FReply SLocationListView::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 63–70

```
65 Если (OnKeyCharHandler.IsBound())
67   Возвращает OnKeyCharHandler.Execute(MyGeometry, InCharacterEvent)
69 Возвращает FReply::Unhandled()
```

<a id="sym-1017848"></a>

## SLocationListView::SetItems

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 72 · function

```
void SLocationListView::SetItems(TArray<FNavigationBarComboOption> InItems,ELocationSource InSource)
```

AST · строки 72–81

```
74 Вызывает RequestListRefresh()
75 Вызывает ClearSelection()
76 Вызывает Items.Reset(InItems.Num())
77 Перебор — for (FNavigationBarComboOption& Item : InItems)
79   Вызывает Items.Emplace(MakeShared<FLocationItem>(FLocationItem{ MoveTemp(Item.DisplayPath), MoveTemp(Item.Path), InSource }))
```

<a id="sym-1017849"></a>

## SLocationListView::NavigateToFirst

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 83 · function

```
FReply SLocationListView::NavigateToFirst()
```

AST · строки 83–91

```
85 Если (Items.Num() > 0)
87   Вызывает SetSelection(Items[0], ESelectInfo::OnNavigation)
88   Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::SetDirectly)
90 Возвращает FReply::Handled()
```

<a id="sym-1017850"></a>

## SLocationListView::NavigateToLast

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 92 · function

```
FReply SLocationListView::NavigateToLast()
```

AST · строки 92–100

```
94 Если (Items.Num() > 0)
96   Вызывает SetSelection(Items.Last(), ESelectInfo::OnNavigation)
97   Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::SetDirectly)
99 Возвращает FReply::Handled()
```

<a id="sym-1017851"></a>

## FNavigationBarComboOption::FNavigationBarComboOption

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 107 · function

```
FNavigationBarComboOption::FNavigationBarComboOption(const FText & InDisplayPath,const FString & InPath)
```

AST · строки 107–111

```
108 Инициализирует — : DisplayPath(InDisplayPath) , Path(InPath)
110 Пустое тело функции.
```

<a id="sym-1017852"></a>

## SNavigationBar::Construct

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 113 · function

```
void SNavigationBar::Construct(const FArguments & InArgs)
```

AST · строки 113–241

```
115 Записывает в OnGetComboOptions значение InArgs._GetComboOptions
116 Записывает в OnCompletePrefix значение InArgs._OnCompletePrefix
117 Записывает в OnNavigateToPath значение InArgs._OnNavigateToPath
118 Записывает в OnGetEditPathAsText значение InArgs._OnGetEditPathAsText
119 Записывает в OnPathClicked значение InArgs._OnPathClicked
120 Записывает в OnGetPathMenuContent значение InArgs._GetPathMenuContent
122 Записывает в ComboBoxStyle значение InArgs._ComboBoxStyle
123 Записывает в TextBoxStyle значение InArgs._TextBoxStyle
124 Записывает в TableRowStyle значение InArgs._ItemStyle
125 Записывает в bShowMenuBackground значение false
127 Объявляет — const ISlateStyle& StyleSet = FAppStyle::Get();
128 Записывает в SuggestionIcon значение StyleSet.GetBrush("Icons.Search")
129 Записывает в HistoryIcon значение StyleSet.GetBrush("Icons.Recent")
131 Вызывает SComboButton::Construct(SComboButton::FArguments() .ComboButtonStyle(&ComboBoxStyle->ComboButtonStyle) .ButtonStyle(&ComboBoxStyle->ComboButtonStyle.ButtonStyle) .ContentPadding(ComboBoxStyle->ContentPadding) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SOverlay) // Breadcrumb trail aligned to left in combo box + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Invisible button under visible controls to handle clicking in blank space SNew(SButton) .OnClicked(this, &SNavigationBar::HandleBlankSpaceClicked) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.0f) [ SAssignNew(BreadcrumbBar, SBreadcrumbTrail<FNavigationCrumb>) .Visibility(this, &SNavigationBar::GetNonEditVisibility) .TextStyle(InArgs._BreadcrumbTextStyle) .ButtonStyle(InArgs._BreadcrumbButtonStyle) .ButtonContentPadding(InArgs._BreadcrumbButtonContentPadding) .DelimiterImage(InArgs._BreadcrumbDelimiterImage) .OnCrumbClicked(this, &SNavigationBar::HandleCrumbClicked) .HasCrumbMenuContent(this, &SNavigationBar::HandleHasCrumbMenuContent) .GetCrumbMenuContent(this, &SNavigationBar::HandleGetCrumbMenuContent) ] // Spacer to allow some blank space to enter edit mode always + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetNoBrush()) .DesiredSizeOverride(FVector2D(10.0f, 1.0f)) ] ] ] // Editable text box taking up all space + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew( EditableText, SEditableText ) .Visibility(this, &SNavigationBar::GetEditTextVisibility) .OnTextCommitted(this, &SNavigationBar::HandleTextCommitted) .OnTextChanged(this, &SNavigationBar::HandleTextChanged) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(true) .OnKeyDownHandler(this, &SNavigationBar::HandleEditableTextKeyDown) ] ] ] .MenuContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(StyleSet.GetMargin("Menu.Heading.Padding")) .AutoHeight() [ // This matches multibox heading control, it could be refactored to use that (or a shared control) SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SNavigationBar::GetPopupHeading) .TextStyle(&StyleSet, "Menu.Heading") ] + SHorizontalBox::Slot() .Padding(FMargin(14.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.0f) .SeparatorImage(StyleSet.GetBrush("Menu.Separator")) ] ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(300.0f) .Padding(2.0f,2.0f) [ SAssignNew(ComboListView, SLocationListView) .OnGenerateRow(this, &SNavigationBar::HandleGenerateComboRow) .OnSelectionChanged(this, &SNavigationBar::HandleComboSelectionChanged) .OnKeyDownHandler(this, &SNavigationBar::HandleComboKeyDown) .OnKeyCharHandler(this, &SNavigationBar::HandleComboKeyChar) ] ] )
237 Вызывает BreadcrumbBar->ScrollToEnd()
238 Вызывает ComboListView->SetBackgroundBrush(FStyleDefaults::GetNoBrush())
239 Вызывает EditableText->SetTextBlockStyle(&TextBoxStyle->TextStyle)
240 Вызывает SetMenuContentWidgetToFocus(ComboListView)
```

<a id="sym-1017853"></a>

## SNavigationBar::ClearPaths

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 243 · function

```
void SNavigationBar::ClearPaths()
```

Передаёт управление BreadcrumbBar->ClearCrumbs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает BreadcrumbBar->ClearCrumbs()
```

<a id="sym-1017854"></a>

## SNavigationBar::PushPath

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 248 · function

```
void SNavigationBar::PushPath(const FText & ElementText,const FString & FullPath,bool bHasChildren)
```

AST · строки 248–252

```
250 Вызывает BreadcrumbBar->PushCrumb(ElementText, FNavigationCrumb{FullPath, bHasChildren})
251 Вызывает BreadcrumbBar->ScrollToEnd()
```

<a id="sym-1017855"></a>

## SNavigationBar::HandleCrumbClicked

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 254 · function

```
void SNavigationBar::HandleCrumbClicked(const FNavigationCrumb & Crumb)
```

Передаёт управление OnPathClicked.ExecuteIfBound с аргументами Crumb.Path. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает OnPathClicked.ExecuteIfBound(Crumb.Path)
```

<a id="sym-1017856"></a>

## SNavigationBar::HandleHasCrumbMenuContent

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 259 · function

```
bool SNavigationBar::HandleHasCrumbMenuContent(const FNavigationCrumb & Crumb)
```

AST · строки 259–262

```
261 Возвращает Crumb.bHasChildren
```

<a id="sym-1017857"></a>

## SNavigationBar::HandleGetCrumbMenuContent

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 264 · function

```
TSharedRef<SWidget> SNavigationBar::HandleGetCrumbMenuContent(const FNavigationCrumb & Crumb)
```

AST · строки 264–271

```
266 Если (OnGetPathMenuContent.IsBound())
268   Возвращает OnGetPathMenuContent.Execute(Crumb.Path)
270 Возвращает SNullWidget::NullWidget
```

<a id="sym-1017858"></a>

## SNavigationBar::SupportsKeyboardFocus

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 273 · function

```
bool SNavigationBar::SupportsKeyboardFocus() const
```

AST · строки 273–276

```
275 Возвращает bIsFocusable
```

<a id="sym-1017859"></a>

## SNavigationBar::OnFocusChanging

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 278 · function

```
void SNavigationBar::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 278–296

```
281 Объявляет — TSharedPtr<SWindow> Popup = PopupWindowPtr.Pin();
282 Если (PreviousFocusPath.ContainsWidget(this) || PreviousFocusPath.ContainsWidget(Popup.Get()))
284   Если (!NewWidgetPath.ContainsWidget(this) && !NewWidgetPath.ContainsWidget(Popup.Get()))
286     Если (CompletionTimerHandle.IsValid())
288       Вызывает UnRegisterActiveTimer(CompletionTimerHandle.ToSharedRef())
289       Вызывает CompletionTimerHandle.Reset()
292     Записывает в EditTextVisibility значение EVisibility::Hidden
293     Вызывает SetIsOpen(false, false)
```

<a id="sym-1017860"></a>

## SNavigationBar::OnButtonClicked

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 298 · function

```
FReply SNavigationBar::OnButtonClicked()
```

AST · строки 298–302

```
300 Вызывает GenerateHistoryOptions()
301 Возвращает SComboButton::OnButtonClicked()
```

<a id="sym-1017861"></a>

## SNavigationBar::GenerateHistoryOptions

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 304 · function

```
void SNavigationBar::GenerateHistoryOptions()
```

AST · строки 304–313

```
306 Записывает в PopupHeading значение LOCTEXT("NavigationBar.HistoryHeader", "HISTORY")
307 Объявляет — TArray<FNavigationBarComboOption> Options;
308 Если (OnGetComboOptions.IsBound())
310   Записывает в Options значение OnGetComboOptions.Execute()
312 Вызывает ComboListView->SetItems(MoveTemp(Options), ELocationSource::History)
```

<a id="sym-1017862"></a>

## SNavigationBar::GenerateCompletionOptions

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 315 · function

```
void SNavigationBar::GenerateCompletionOptions(const FString & Prefix)
```

AST · строки 315–324

```
317 Записывает в PopupHeading значение LOCTEXT("NavigationBar.SuggestionsHeader", "SUGGESTIONS")
318 Объявляет — TArray<FNavigationBarComboOption> Options;
319 Если (OnCompletePrefix.IsBound())
321   Записывает в Options значение OnCompletePrefix.Execute(Prefix)
323 Вызывает ComboListView->SetItems(MoveTemp(Options), ELocationSource::Suggestion)
```

<a id="sym-1017863"></a>

## SNavigationBar::HandleBlankSpaceClicked

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 326 · function

```
FReply SNavigationBar::HandleBlankSpaceClicked()
```

AST · строки 326–330

```
328 Вызывает StartEditingPath()
329 Возвращает FReply::Handled()
```

<a id="sym-1017864"></a>

## SNavigationBar::HandleComboKeyChar

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 332 · function

```
FReply SNavigationBar::HandleComboKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharEvent)
```

AST · строки 332–346

```
335 Объявляет — TArray<TSharedPtr<FLocationItem>> SelectedItems = ComboListView->GetSelectedItems();
336 Если (SelectedItems.Num() != 0)
338   Объявляет — FString NewText = SelectedItems[0]->Path;
339   Обновляет NewText операцией += с InCharEvent.GetCharacter()
340   Вызывает EditableText->SetText(FText::FromString(NewText))
341   Вызывает EditableText->SetSelectAllTextWhenFocused(false)
343   Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef())
345 Возвращает FReply::Unhandled()
```

<a id="sym-1017865"></a>

## SNavigationBar::HandleComboKeyDown

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 348 · function

```
FReply SNavigationBar::HandleComboKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 348–393

```
350 Если (InKeyEvent.GetKey() == EKeys::Enter)
353   Объявляет — TArray<TSharedPtr<FLocationItem>> SelectedItems = ComboListView->GetSelectedItems();
354   Если (SelectedItems.Num() > 0)
356     Вызывает HandleComboSelectionChanged(SelectedItems[0], ESelectInfo::OnKeyPress)
359     Вызывает FSlateApplication::Get().ForEachUser([this](FSlateUser& User) { TSharedRef<SWidget> ThisRef = this->AsShared(); if (User.IsWidgetInFocusPath(this->ComboListView)) { User.SetFocus(ThisRef); } })
368     Возвращает FReply::Handled()
371 Иначе
371   Если (InKeyEvent.GetKey() == EKeys::Escape)
374     Записывает в EditTextVisibility значение EVisibility::Hidden
375     Вызывает SetIsOpen(false, false)
376     Возвращает FReply::Handled()
378   Иначе
378     Если (InKeyEvent.GetKey() == EKeys::Tab)
381       Объявляет — TArray<TSharedPtr<FLocationItem>> SelectedItems = ComboListView->GetSelectedItems();
382       Если (SelectedItems.Num() > 0)
384         Объявляет — FString NewText = SelectedItems[0]->Path + TEXT("/");
385         Вызывает EditableText->SetText(FText::FromString(NewText))
386         Вызывает EditableText->SetSelectAllTextWhenFocused(false)
387         Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), EFocusCause::SetDirectly)
389       Возвращает FReply::Handled()
392 Возвращает FReply::Unhandled()
```

<a id="sym-1017866"></a>

## SNavigationBar::HandleComboKeyDown::__anon2a21e57c0102

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 360 · function

```
SNavigationBar::HandleComboKeyDown::__anon2a21e57c0102(FSlateUser& User)
```

Лямбда AST · строки 360–366

```
359 Захват лямбды — [this]
361 Объявляет — TSharedRef<SWidget> ThisRef = this->AsShared();
362 Если (User.IsWidgetInFocusPath(this->ComboListView))
364   Вызывает User.SetFocus(ThisRef)
```

<a id="sym-1017867"></a>

## SNavigationBar::HandleEditableTextKeyDown

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 395 · function

```
FReply SNavigationBar::HandleEditableTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 395–436

```
397 Если (EditableText->HasKeyboardFocus() && KeyEvent.GetKey() == EKeys::Escape)
400   Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Cleared)
403 Если (EditableText->HasKeyboardFocus() && KeyEvent.GetKey() == EKeys::Tab)
406   Возвращает FReply::Handled()
409 Объявляет — bool bUp = KeyEvent.GetKey() == EKeys::Up;
410 Объявляет — bool bDown = KeyEvent.GetKey() == EKeys::Down;
412 Если (bUp || bDown)
414   Если (!IsOpen())
417     Вызывает GenerateCompletionOptions(EditableText->GetText().ToString())
418     Вызывает SetIsOpen(true, false)
419     Возвращает FReply::Handled()
421   Иначе
424     Если (bUp)
426       Возвращает ComboListView->NavigateToLast()
428     Иначе
430       Возвращает ComboListView->NavigateToFirst()
435 Возвращает FReply::Unhandled()
```

<a id="sym-1017868"></a>

## SNavigationBar::StartEditingPath

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 438 · function

```
void SNavigationBar::StartEditingPath()
```

AST · строки 438–453

```
440 Записывает в EditTextVisibility значение EVisibility::Visible
441 Объявляет — FText Text = FText::GetEmpty();
442 Если (BreadcrumbBar->HasCrumbs())
444   Объявляет — FNavigationCrumb Crumb = BreadcrumbBar->PeekCrumb();
445   Если (OnGetEditPathAsText.IsBound())
447     Записывает в Text значение OnGetEditPathAsText.Execute(Crumb.Path)
450 Вызывает EditableText->SetSelectAllTextWhenFocused(true)
451 Вызывает EditableText->SetText(Text)
452 Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableText.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-1017869"></a>

## SNavigationBar::HandleTextChanged

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 455 · function

```
void SNavigationBar::HandleTextChanged(const FText & NewText)
```

AST · строки 455–466

```
457 Если (EditableText->GetVisibility().IsVisible() && !bNoSuggestionsFromTextChange)
459   Если (CompletionTimerHandle.IsValid())
461     Вызывает UnRegisterActiveTimer(CompletionTimerHandle.ToSharedRef())
464   Записывает в CompletionTimerHandle значение RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SNavigationBar::HandleUpdateCompletionOptions))
```

<a id="sym-1017870"></a>

## SNavigationBar::HandleTextCommitted

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 468 · function

```
void SNavigationBar::HandleTextCommitted(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 468–483

```
470 Выбор ветви — switch (CommitType)
472   Ветка ETextCommit::Default
473   Ветка ETextCommit::OnCleared
474   Ветка ETextCommit::OnUserMovedFocus
475     Завершает вызов без значения
479 Вызывает EditableText->SetSelectAllTextWhenFocused(true)
480 Записывает в EditTextVisibility значение EVisibility::Hidden
481 Вызывает SetIsOpen(false, false)
482 Вызывает OnNavigateToPath.ExecuteIfBound(InText.ToString())
```

<a id="sym-1017871"></a>

## SNavigationBar::HandleUpdateCompletionOptions

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 485 · function

```
EActiveTimerReturnType SNavigationBar::HandleUpdateCompletionOptions(double InCurrentTime,float InDeltaTime)
```

AST · строки 485–491

```
487 Вызывает GenerateCompletionOptions(EditableText->GetText().ToString())
488 Вызывает SetIsOpen(true, false)
489 Записывает в CompletionTimerHandle значение nullptr
490 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1017872"></a>

## SNavigationBar::HandleGenerateComboRow

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 493 · function

```
TSharedRef<ITableRow> SNavigationBar::HandleGenerateComboRow(TSharedPtr<FLocationItem> ForItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 493–517

```
495 Возвращает SNew(STableRow<TSharedPtr<FLocationItem>>, OwnerTable) .Padding(ComboBoxStyle->MenuRowPadding) .Style(TableRowStyle) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(GetImageForItem(*ForItem)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(ForItem->DisplayPath) ] ]
```

<a id="sym-1017873"></a>

## SNavigationBar::HandleComboSelectionChanged

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 519 · function

```
void SNavigationBar::HandleComboSelectionChanged(TSharedPtr<FLocationItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 519–542

```
521 Если (!SelectedItem.IsValid())
523   Завершает вызов без значения
526 Выбор ветви — switch(SelectInfo)
528   Ветка ESelectInfo::Direct
529   Ветка ESelectInfo::OnKeyPress
530   Ветка ESelectInfo::OnMouseClick
532     Записывает в EditTextVisibility значение EVisibility::Hidden
533     Вызывает SetIsOpen(false)
534     Вызывает OnNavigateToPath.ExecuteIfBound(SelectedItem->Path)
535     Выходит из ближайшего цикла или switch — break;
536   Ветка ESelectInfo::OnNavigation
538     Объявляет — TGuardValue<bool> BlockSuggestions{bNoSuggestionsFromTextChange, true};
539     Вызывает EditableText->SetText(FText::FromString(SelectedItem->Path))
540     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1017874"></a>

## SNavigationBar::GetPopupHeading

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 544 · function

```
FText SNavigationBar::GetPopupHeading() const
```

AST · строки 544–547

```
546 Возвращает PopupHeading
```

<a id="sym-1017875"></a>

## SNavigationBar::GetImageForItem

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 549 · function

```
const FSlateBrush * SNavigationBar::GetImageForItem(const FLocationItem & ForItem) const
```

AST · строки 549–559

```
551 Выбор ветви — switch (ForItem.Source)
553   Ветка ELocationSource::History
554     Возвращает HistoryIcon
555   Ветка ELocationSource::Suggestion
556   Ветка default
557     Возвращает SuggestionIcon
```

<a id="sym-1017876"></a>

## SNavigationBar::GetEditTextVisibility

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 561 · function

```
EVisibility SNavigationBar::GetEditTextVisibility() const
```

AST · строки 561–564

```
563 Возвращает EditTextVisibility
```

<a id="sym-1017877"></a>

## SNavigationBar::GetNonEditVisibility

Source/Editor/ContentBrowser/Private/SNavigationBar.cpp, строка 566 · function

```
EVisibility SNavigationBar::GetNonEditVisibility() const
```

AST · строки 566–576

```
568 Если (EditTextVisibility.IsVisible())
570   Возвращает EVisibility::Hidden
572 Иначе
574   Возвращает EVisibility::Visible
```

<a id="sym-1017878"></a>

## FNavigationBarComboOption::FNavigationBarComboOption

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 27 · prototype

```
FNavigationBarComboOption::FNavigationBarComboOption()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1017879"></a>

## FNavigationBarComboOption::FNavigationBarComboOption

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 28 · prototype

```
FNavigationBarComboOption::FNavigationBarComboOption(const FText & InDisplayPath,const FString & InPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017851)

<a id="sym-1017880"></a>

## SNavigationBar::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 48 · function

```
SNavigationBar::SLATE_BEGIN_ARGS(SNavigationBar)
```

AST · строки 48–56

```
49 Инициализирует — : _ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle< FComboBoxStyle >("ComboBox")) , _ItemStyle(&FAppStyle::Get().GetWidgetStyle< FTableRowStyle >("ComboBox.Row")) , _TextBoxStyle(&FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) , _BreadcrumbButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) , _BreadcrumbTextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) , _BreadcrumbButtonContentPadding(FMargin(2,2)) , _BreadcrumbDelimiterImage(FAppStyle::Get().GetBrush("Icons.ChevronRight"))
56 Пустое тело функции.
```

<a id="sym-1017881"></a>

## SNavigationBar::SLATE_STYLE_ARGUMENT

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 58 · prototype

```
SNavigationBar::SLATE_STYLE_ARGUMENT(FComboBoxStyle,ComboBoxStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The styling of the combo box which wraps the other navigation controls
```

<a id="sym-1017882"></a>

## SNavigationBar::ClearPaths

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 104 · prototype

```
void SNavigationBar::ClearPaths()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017853)

Комментарий исходника

```
Remove all paths from the breadcrumb bar
```

<a id="sym-1017883"></a>

## SNavigationBar::PushPath

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 106 · prototype

```
void SNavigationBar::PushPath(const FText & SegmentDisplayText,const FString & FullLocation,bool bHasChildren)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017854)

Комментарий исходника

```
Add a new segment to the breadcrumb bar
```

<a id="sym-1017884"></a>

## SNavigationBar::StartEditingPath

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 108 · prototype

```
void SNavigationBar::StartEditingPath()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017868)

Комментарий исходника

```
Replace the breadcrumb bar with an editable text box and focus it
```

<a id="sym-1017885"></a>

## SNavigationBar::OnFocusChanging

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 112 · prototype

```
void SNavigationBar::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017859)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1017886"></a>

## SNavigationBar::OnButtonClicked

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 114 · prototype

```
FReply SNavigationBar::OnButtonClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017860)

Комментарий исходника

```
SComboButton overrides
```

<a id="sym-1017887"></a>

## SNavigationBar::HandleBlankSpaceClicked

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 117 · prototype

```
FReply SNavigationBar::HandleBlankSpaceClicked()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017863)

Комментарий исходника

```
Handle clicking on part of the navigation bar which is not the combo button or the breadcrumb bar, to switch to edit mode
```

<a id="sym-1017888"></a>

## SNavigationBar::HandleTextChanged

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 118 · prototype

```
void SNavigationBar::HandleTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017869)

<a id="sym-1017889"></a>

## SNavigationBar::HandleTextCommitted

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 119 · prototype

```
void SNavigationBar::HandleTextCommitted(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017870)

<a id="sym-1017890"></a>

## SNavigationBar::HandleComboSelectionChanged

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 120 · prototype

```
void SNavigationBar::HandleComboSelectionChanged(TSharedPtr<FLocationItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017873)

<a id="sym-1017891"></a>

## SNavigationBar::HandleGenerateComboRow

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 121 · prototype

```
TSharedRef<ITableRow> SNavigationBar::HandleGenerateComboRow(TSharedPtr<FLocationItem> ForItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017872)

<a id="sym-1017892"></a>

## SNavigationBar::HandleEditableTextKeyDown

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 122 · prototype

```
FReply SNavigationBar::HandleEditableTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017867)

<a id="sym-1017893"></a>

## SNavigationBar::HandleComboKeyDown

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 123 · prototype

```
FReply SNavigationBar::HandleComboKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017865)

<a id="sym-1017894"></a>

## SNavigationBar::HandleComboKeyChar

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 124 · prototype

```
FReply SNavigationBar::HandleComboKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharEvent)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017864)

<a id="sym-1017895"></a>

## SNavigationBar::HandleCrumbClicked

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 125 · prototype

```
void SNavigationBar::HandleCrumbClicked(const FNavigationCrumb & Crumb)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017855)

<a id="sym-1017896"></a>

## SNavigationBar::HandleHasCrumbMenuContent

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 126 · prototype

```
bool SNavigationBar::HandleHasCrumbMenuContent(const FNavigationCrumb & Crumb)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017856)

<a id="sym-1017897"></a>

## SNavigationBar::HandleGetCrumbMenuContent

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 127 · prototype

```
TSharedRef<SWidget> SNavigationBar::HandleGetCrumbMenuContent(const FNavigationCrumb & Crumb)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017857)

<a id="sym-1017898"></a>

## SNavigationBar::HandleUpdateCompletionOptions

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 129 · prototype

```
EActiveTimerReturnType SNavigationBar::HandleUpdateCompletionOptions(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017871)

<a id="sym-1017899"></a>

## SNavigationBar::GenerateHistoryOptions

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 131 · prototype

```
void SNavigationBar::GenerateHistoryOptions()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017861)

<a id="sym-1017900"></a>

## SNavigationBar::GenerateCompletionOptions

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 132 · prototype

```
void SNavigationBar::GenerateCompletionOptions(const FString & Prefix)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017862)

<a id="sym-1017901"></a>

## SNavigationBar::GetEditTextVisibility

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 134 · prototype

```
EVisibility SNavigationBar::GetEditTextVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017876)

<a id="sym-1017902"></a>

## SNavigationBar::GetNonEditVisibility

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 135 · prototype

```
EVisibility SNavigationBar::GetNonEditVisibility() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017877)

<a id="sym-1017903"></a>

## SNavigationBar::GetPopupHeading

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 136 · prototype

```
FText SNavigationBar::GetPopupHeading() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017874)

<a id="sym-1017904"></a>

## SNavigationBar::GetImageForItem

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 137 · prototype

```
const FSlateBrush * SNavigationBar::GetImageForItem(const FLocationItem & ForItem) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017875)

<a id="sym-1017905"></a>

## SNavigationBar::SupportsKeyboardFocus

Source/Editor/ContentBrowser/Private/SNavigationBar.h, строка 139 · prototype

```
bool SNavigationBar::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017858)

<a id="sym-1017906"></a>

## SPathPicker::Construct

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 31 · function

```
void SPathPicker::Construct(const FArguments & InArgs)
```

AST · строки 31–88

```
33 Цикл — for (auto DelegateIt = InArgs._PathPickerConfig.SetPathsDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
35   Если ((*DelegateIt) != nullptr)
37     Записывает в (**DelegateIt) значение FSetPathPickerPathsDelegate::CreateSP(this, &SPathPicker::SetPaths)
41 Записывает в OnPathSelected значение InArgs._PathPickerConfig.OnPathSelected
42 Записывает в OnGetFolderContextMenu значение InArgs._PathPickerConfig.OnGetFolderContextMenu
43 Записывает в OnGetPathContextMenuExtender значение InArgs._PathPickerConfig.OnGetPathContextMenuExtender
44 Записывает в bOnPathSelectedPassesVirtualPaths значение InArgs._PathPickerConfig.bOnPathSelectedPassesVirtualPaths
47 Операция — ChildSlot [ SAssignNew(PathViewPtr, SPathView) .InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAssets) // TODO: Allow this to be wholesale overridden via the picker config .OnItemSelectionChanged(this, &SPathPicker::OnItemSelectionChanged) // TODO: Allow this to be wholesale overridden via the picker config .OnGetItemContextMenu(this, &SPathPicker::GetItemContextMenu) // TODO: Allow this to be wholesale overridden via the picker config .FocusSearchBoxWhenOpened(InArgs._PathPickerConfig.bFocusSearchBoxWhenOpened) .AllowContextMenu(InArgs._PathPickerConfig.bAllowContextMenu) .AllowReadOnlyFolders(InArgs._PathPickerConfig.bAllowReadOnlyFolders) .SelectionMode(ESelectionMode::Single) .CustomFolderPermissionList(InArgs._PathPickerConfig.CustomFolderPermissionList) .ShowFavorites(InArgs._PathPickerConfig.bShowFavorites) .DefaultPath(InArgs._PathPickerConfig.DefaultPath) .CreateDefaultPath(InArgs._PathPickerConfig.bAddDefaultPath) .AllowClassesFolder(InArgs._PathPickerConfig.bAllowClassesFolder) .CanShowDevelopersFolder(InArgs._PathPickerConfig.bCanShowDevelopersFolder) .ForceShowEngineContent(InArgs._PathPickerConfig.bForceShowEngineContent) .ForceShowPluginContent(InArgs._PathPickerConfig.bForceShowPluginContent) .ShowViewOptions(InArgs._PathPickerConfig.bShowViewOptions) ]
69 Объявляет — const FString& DefaultPath = InArgs._PathPickerConfig.DefaultPath;
70 Если (!DefaultPath.IsEmpty() && PathViewPtr->InternalPathPassesBlockLists(*DefaultPath))
72   Объявляет — const FName VirtualPath = IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(*DefaultPath);
74   Если (bOnPathSelectedPassesVirtualPaths)
76     Записывает в LastSelectedPath значение VirtualPath.ToString()
78   Иначе
80     Записывает в LastSelectedPath значение DefaultPath
83   Если (InArgs._PathPickerConfig.bNotifyDefaultPathSelected)
85     Вызывает OnPathSelected.ExecuteIfBound(LastSelectedPath)
```

<a id="sym-1017907"></a>

## SPathPicker::OnItemSelectionChanged

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 90 · function

```
void SPathPicker::OnItemSelectionChanged(const FContentBrowserItem & SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 90–111

```
92 Объявляет — FString NewSelectedPath;
93 Объявляет — FName SelectedPackagePath;
94 Если (SelectedItem.IsFolder())
96   Если (bOnPathSelectedPassesVirtualPaths)
98     Записывает в NewSelectedPath значение SelectedItem.GetVirtualPath().ToString()
100   Иначе
100     Если (SelectedItem.Legacy_TryGetPackagePath(SelectedPackagePath))
102       Записывает в NewSelectedPath значение SelectedPackagePath.ToString()
106 Если (!NewSelectedPath.IsEmpty() && NewSelectedPath != LastSelectedPath)
108   Записывает в LastSelectedPath значение NewSelectedPath
109   Вызывает OnPathSelected.ExecuteIfBound(NewSelectedPath)
```

<a id="sym-1017908"></a>

## SPathPicker::GetItemContextMenu

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 113 · function

```
TSharedPtr<SWidget> SPathPicker::GetItemContextMenu(TArrayView<const FContentBrowserItem> SelectedItems)
```

AST · строки 113–128

```
115 Если (SelectedItems.IsEmpty())
117   Возвращает nullptr
120 Объявляет — FOnCreateNewFolder OnCreateNewFolder = FOnCreateNewFolder::CreateSP(PathViewPtr.Get(), &SPathView::NewFolderItemRequested);
122 Если (OnGetFolderContextMenu.IsBound())
124   Возвращает OnGetFolderContextMenu.Execute(GetInternalPaths(SelectedItems), OnGetPathContextMenuExtender, OnCreateNewFolder)
127 Возвращает GetFolderContextMenu(SelectedItems, OnGetPathContextMenuExtender, OnCreateNewFolder)
```

<a id="sym-1017909"></a>

## SPathPicker::GetFolderContextMenu

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 130 · function

```
TSharedPtr<SWidget> SPathPicker::GetFolderContextMenu(TArrayView<const FContentBrowserItem> SelectedItems,FContentBrowserMenuExtender_SelectedPaths InMenuExtender,FOnCreateNewFolder InOnCreateNewFolder)
```

AST · строки 130–182

```
132 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
134 Объявляет — TSharedPtr<FExtender> Extender;
135 Если (InMenuExtender.IsBound())
138   Записывает в Extender значение InMenuExtender.Execute(GetInternalPaths(SelectedItems))
141 Объявляет — const bool bInShouldCloseWindowAfterSelection = true;
142 Объявляет — const bool bCloseSelfOnly = true;
143 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterSelection, nullptr, Extender, bCloseSelfOnly);
146 Объявляет — const bool bCanCreateNewFolder = SelectedItems.Num() == 1 && ContentBrowserData->CanCreateFolder(SelectedItems[0].GetVirtualPath(), nullptr);
148 Объявляет — FText NewFolderToolTip;
149 Если (SelectedItems.Num() == 1)
151   Если (bCanCreateNewFolder)
153     Записывает в NewFolderToolTip значение FText::Format( LOCTEXT("NewFolderTooltip_CreateIn", "Create a new folder in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(SelectedItems[0]))
157   Иначе
159     Записывает в NewFolderToolTip значение FText::Format( LOCTEXT("NewFolderTooltip_InvalidPath", "Cannot create new folders in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(SelectedItems[0]))
164 Иначе
166   Записывает в NewFolderToolTip значение LOCTEXT("NewFolderTooltip_InvalidNumberOfPaths", "Can only create folders when there is a single path selected.")
170 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NewFolder", "New Folder"), NewFolderToolTip, FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.NewFolderIcon"), FUIAction( FExecuteAction::CreateSP(this, &SPathPicker::CreateNewFolder, SelectedItems.Num() > 0 ? SelectedItems[0].GetVirtualPath().ToString() : FString(), InOnCreateNewFolder), FCanExecuteAction::CreateLambda( [bCanCreateNewFolder] { return bCanCreateNewFolder; } ) ), "FolderContext" )
181 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1017910"></a>

## SPathPicker::GetFolderContextMenu::__anon9b70b0a20102

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 176 · function

```
SPathPicker::GetFolderContextMenu::__anon9b70b0a20102
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [bCanCreateNewFolder]
176 Возвращает bCanCreateNewFolder
```

<a id="sym-1017911"></a>

## SPathPicker::GetInternalPaths

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 184 · function

```
TArray<FString> SPathPicker::GetInternalPaths(TArrayView<const FContentBrowserItem> SelectedItems)
```

AST · строки 184–197

```
186 Объявляет — TArray<FString> InternalPaths;
187 Вызывает InternalPaths.Reserve(SelectedItems.Num())
188 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
190   Объявляет — const FName InternalPath = SelectedItem.GetInternalPath();
191   Если (!InternalPath.IsNone())
193     Вызывает InternalPaths.Add(InternalPath.ToString())
196 Возвращает InternalPaths
```

<a id="sym-1017912"></a>

## SPathPicker::ExecuteRenameFolder

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 199 · function

```
void SPathPicker::ExecuteRenameFolder()
```

AST · строки 199–209

```
201 Если (PathViewPtr.IsValid())
203   Объявляет — const TArray<FContentBrowserItem> SelectedItems = PathViewPtr->GetSelectedFolderItems();
204   Если (SelectedItems.Num() == 1)
206     Вызывает PathViewPtr->RenameFolderItem(SelectedItems[0])
```

<a id="sym-1017913"></a>

## SPathPicker::ExecuteAddFolder

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 211 · function

```
void SPathPicker::ExecuteAddFolder()
```

AST · строки 211–222

```
213 Если (PathViewPtr.IsValid())
215   Объявляет — const TArray<FString> SelectedItems = PathViewPtr->GetSelectedPaths();
216   Если (SelectedItems.Num() == 1)
218     Объявляет — FOnCreateNewFolder OnCreateNewFolder = FOnCreateNewFolder::CreateSP(PathViewPtr.Get(), &SPathView::NewFolderItemRequested);
219     Вызывает CreateNewFolder(SelectedItems[0], OnCreateNewFolder)
```

<a id="sym-1017914"></a>

## SPathPicker::CreateNewFolder

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 224 · function

```
void SPathPicker::CreateNewFolder(FString FolderPath,FOnCreateNewFolder InOnCreateNewFolder)
```

AST · строки 224–256

```
226 Объявляет — const FText DefaultFolderBaseName = LOCTEXT("DefaultFolderName", "NewFolder");
227 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
230 Объявляет — FString DefaultFolderName = DefaultFolderBaseName.ToString();
231 Объявляет — int32 NewFolderPostfix = 0;
232 Объявляет — FName CombinedPathName;
233 Цикл — for (;;)
235   Объявляет — FString CombinedPathNameStr = FolderPath / DefaultFolderName;
236   Если (NewFolderPostfix > 0)
238     Вызывает CombinedPathNameStr.AppendInt(NewFolderPostfix)
240   Операция — ++NewFolderPostfix
242   Записывает в CombinedPathName значение *CombinedPathNameStr
244   Объявляет — const FContentBrowserItem ExistingFolder = ContentBrowserData->GetItemAtPath(CombinedPathName, EContentBrowserItemTypeFilter::IncludeFolders);
245   Если (!ExistingFolder.IsValid())
247     Выходит из ближайшего цикла или switch — break;
251 Объявляет — const FContentBrowserItemTemporaryContext NewFolderItem = ContentBrowserData->CreateFolder(CombinedPathName);
252 Если (NewFolderItem.IsValid())
254   Вызывает InOnCreateNewFolder.ExecuteIfBound(NewFolderItem)
```

<a id="sym-1017915"></a>

## SPathPicker::RefreshPathView

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 258 · function

```
void SPathPicker::RefreshPathView()
```

Передаёт управление PathViewPtr->Populate с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает PathViewPtr->Populate(true)
```

<a id="sym-1017916"></a>

## SPathPicker::SetPaths

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 263 · function

```
void SPathPicker::SetPaths(const TArray<FString> & NewPaths)
```

Передаёт управление PathViewPtr->SetSelectedPaths с аргументами NewPaths. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает PathViewPtr->SetSelectedPaths(NewPaths)
```

<a id="sym-1017917"></a>

## SPathPicker::GetPaths

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 268 · function

```
TArray<FString> SPathPicker::GetPaths() const
```

Возвращает результат PathViewPtr->GetSelectedPaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает PathViewPtr->GetSelectedPaths()
```

<a id="sym-1017918"></a>

## SPathPicker::GetPathView

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 273 · function

```
const TSharedPtr<SPathView> & SPathPicker::GetPathView() const
```

Границы Ctags · строки 273–276

```
275 Возвращает PathViewPtr
```

<a id="sym-1017919"></a>

## SPathPicker::SyncToItems

Source/Editor/ContentBrowser/Private/SPathPicker.cpp, строка 278 · function

```
void SPathPicker::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync)
```

AST · строки 278–285

```
280 Если (PathViewPtr->DisablePluginPathFiltersThatHideItems(ItemsToSync))
282   Вызывает PathViewPtr->Populate()
284 Вызывает PathViewPtr->SyncToItems(ItemsToSync, bAllowImplicitSync)
```

<a id="sym-1017920"></a>

## SPathPicker::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 25 · function

```
SPathPicker::SLATE_BEGIN_ARGS(SPathPicker)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1017921"></a>

## SPathPicker::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 28 · prototype

```
SPathPicker::SLATE_ARGUMENT(FPathPickerConfig,PathPickerConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A struct containing details about how the path picker should behave
```

<a id="sym-1017922"></a>

## SPathPicker::SetPaths

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 36 · prototype

```
void SPathPicker::SetPaths(const TArray<FString> & NewPaths)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017916)

Комментарий исходника

```
Sets the selected paths in this picker
```

<a id="sym-1017923"></a>

## SPathPicker::GetPaths

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 39 · prototype

```
TArray<FString> SPathPicker::GetPaths() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017917)

Комментарий исходника

```
Return the selected paths in this picker
```

<a id="sym-1017924"></a>

## SPathPicker::GetPathView

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 42 · prototype

```
const TSharedPtr<SPathView> & SPathPicker::GetPathView() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017918)

Комментарий исходника

```
Return the associated SPathView
```

<a id="sym-1017925"></a>

## SPathPicker::SyncToItems

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 44 · prototype

```
void SPathPicker::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017919)

<a id="sym-1017926"></a>

## SPathPicker::CreateNewFolder

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 47 · prototype

```
void SPathPicker::CreateNewFolder(FString FolderPath,FOnCreateNewFolder InOnCreateNewFolder)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017914)

Комментарий исходника

```
Handler for creating a new folder in the path picker
```

<a id="sym-1017927"></a>

## SPathPicker::ExecuteRenameFolder

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 50 · prototype

```
void SPathPicker::ExecuteRenameFolder()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017912)

Комментарий исходника

```
Rename the selected, will just use the first folder selected
```

<a id="sym-1017928"></a>

## SPathPicker::ExecuteAddFolder

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 53 · prototype

```
void SPathPicker::ExecuteAddFolder()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017913)

Комментарий исходника

```
Add a folder to the first selected folder
```

<a id="sym-1017929"></a>

## SPathPicker::RefreshPathView

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 56 · prototype

```
void SPathPicker::RefreshPathView()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017915)

Комментарий исходника

```
Refresh the path view
```

<a id="sym-1017930"></a>

## SPathPicker::OnItemSelectionChanged

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 61 · prototype

```
void SPathPicker::OnItemSelectionChanged(const FContentBrowserItem & SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017907)

Комментарий исходника

```
Handle for when selection changes
```

<a id="sym-1017931"></a>

## SPathPicker::GetItemContextMenu

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 64 · prototype

```
TSharedPtr<SWidget> SPathPicker::GetItemContextMenu(TArrayView<const FContentBrowserItem> SelectedItems)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017908)

Комментарий исходника

```
Handler for the context menu for folder items
```

<a id="sym-1017932"></a>

## SPathPicker::GetFolderContextMenu

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 65 · prototype

```
TSharedPtr<SWidget> SPathPicker::GetFolderContextMenu(TArrayView<const FContentBrowserItem> SelectedItems,FContentBrowserMenuExtender_SelectedPaths InMenuExtender,FOnCreateNewFolder InOnCreateNewFolder)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017909)

<a id="sym-1017933"></a>

## SPathPicker::GetInternalPaths

Source/Editor/ContentBrowser/Private/SPathPicker.h, строка 66 · prototype

```
TArray<FString> SPathPicker::GetInternalPaths(TArrayView<const FContentBrowserItem> SelectedItems)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017911)

<a id="sym-1017934"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 89 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPathView,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1017935"></a>

## UE::PathView::__anon46e95dbf0102

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 99 · function

```
UE::PathView::__anon46e95dbf0102()
```

Лямбда AST · строки 99–107

```
99 Захват лямбды — []
100 Перебор — for (TWeakPtr<SPathView> WeakView : AllPathViews)
102   Если (TSharedPtr<SPathView> View = WeakView.Pin())
104     Вызывает View->Populate()
```

<a id="sym-1017936"></a>

## UE::PathView::CreateOrReuseNode

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 109 · function

```
TSharedRef<FTreeItem> UE::PathView::CreateOrReuseNode(FContentBrowserItemData && InData,TMap<FName,TSharedPtr<FTreeItem>> * OldItemsByInvariantPath)
```

AST · строки 109–125

```
112 Если (OldItemsByInvariantPath)
114   Объявляет — TSharedPtr<FTreeItem> ExistingItem;
116   Если (OldItemsByInvariantPath->RemoveAndCopyValue(InData.GetInvariantPath(), ExistingItem) && ExistingItem.IsValid())
119     Вызывает ExistingItem->RemoveAllChildren()
120     Вызывает ExistingItem->SetItemData(FContentBrowserItem(MoveTemp(InData)))
121     Возвращает ExistingItem.ToSharedRef()
124 Возвращает MakeShared<FTreeItem>(MoveTemp(InData))
```

<a id="sym-1017937"></a>

## UE::PathView::DefaultSort

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 127 · function

```
void UE::PathView::DefaultSort(TArray<TSharedPtr<FTreeItem>> & InChildren)
```

AST · строки 127–291

```
129 Если (InChildren.Num() < 2)
131   Завершает вызов без значения
134 Объявляет — static const FString ClassesPrefix = TEXT("Classes_");
136 Операция — struct FItemSortInfo { // Name to display FString FolderName; float Priority; int32 SpecialDefaultFolderPriority; bool bIsClassesFolder; TSharedPtr<FTreeItem> TreeItem; // Name to use when comparing "MyPlugin" vs "Classes_MyPlugin", looking up a plugin by name and other situations FName ItemNameWithoutClassesPrefix; }
148 Объявляет — TArray<FItemSortInfo> SortInfoArray;
149 Вызывает SortInfoArray.Reserve(InChildren.Num())
151 Объявляет — const TArray<FName>& SpecialSortFolders = IContentBrowserDataModule::Get().GetSubsystem()->GetPathViewSpecialSortFolders();
155 Перебор — for (TSharedPtr<FTreeItem>& It : InChildren)
157   Объявляет — FItemSortInfo& SortInfo = SortInfoArray.AddDefaulted_GetRef();
158   Записывает в SortInfo.TreeItem значение It
160   Объявляет — const FName InvariantPathFName = It->GetItem().GetInvariantPath();
161   Объявляет — FNameBuilder InvariantPathBuilder(InvariantPathFName);
162   Объявляет — const FStringView InvariantPath(InvariantPathBuilder);
164   Объявляет — bool bIsRootInvariantFolder = false;
165   Если (InvariantPath.Len() > 1)
167     Объявляет — FStringView RootInvariantFolder(InvariantPath);
168     Вызывает RootInvariantFolder.RightChopInline(1)
169     Объявляет — int32 SecondSlashIndex = INDEX_NONE;
170     Записывает в bIsRootInvariantFolder значение !RootInvariantFolder.FindChar(TEXT('/'), SecondSlashIndex)
173   Записывает в SortInfo.FolderName значение It->GetItem().GetDisplayName().ToString()
175   Записывает в SortInfo.bIsClassesFolder значение false
176   Если (bIsRootInvariantFolder)
178     Объявляет — FNameBuilder ItemNameBuilder(It->GetItem().GetItemName());
179     Объявляет — const FStringView ItemNameView(ItemNameBuilder);
180     Если (ItemNameView.StartsWith(ClassesPrefix))
182       Записывает в SortInfo.bIsClassesFolder значение true
183       Записывает в SortInfo.ItemNameWithoutClassesPrefix значение FName(ItemNameView.RightChop(ClassesPrefix.Len()))
186     Если (SortInfo.FolderName.StartsWith(ClassesPrefix))
188       Записывает в SortInfo.bIsClassesFolder значение true
189       Вызывает SortInfo.FolderName.RightChopInline(ClassesPrefix.Len(), EAllowShrinking::No)
193   Если (SortInfo.ItemNameWithoutClassesPrefix.IsNone())
195     Записывает в SortInfo.ItemNameWithoutClassesPrefix значение It->GetItem().GetItemName()
198   Если (SortInfo.bIsClassesFolder)
201     Объявляет — FStringView InvariantWithoutClassesPrefix(InvariantPath);
202     Вызывает InvariantWithoutClassesPrefix.RightChopInline(1)
203     Если (InvariantWithoutClassesPrefix.StartsWith(ClassesPrefix))
205       Вызывает InvariantWithoutClassesPrefix.RightChopInline(ClassesPrefix.Len())
206       Объявляет — FNameBuilder Builder;
207       Вызывает Builder.Append(TEXT("/"))
208       Вызывает Builder.Append(InvariantWithoutClassesPrefix)
209       Записывает в SortInfo.SpecialDefaultFolderPriority значение SpecialSortFolders.IndexOfByKey(FName(Builder))
211     Иначе
213       Записывает в SortInfo.SpecialDefaultFolderPriority значение SpecialSortFolders.IndexOfByKey(InvariantPathFName)
216   Иначе
218     Записывает в SortInfo.SpecialDefaultFolderPriority значение SpecialSortFolders.IndexOfByKey(InvariantPathFName)
221   Если (bIsRootInvariantFolder)
223     Если (SortInfo.SpecialDefaultFolderPriority == INDEX_NONE)
225       Записывает в SortInfo.Priority значение FContentBrowserSingleton::Get() .GetPluginSettings(SortInfo.ItemNameWithoutClassesPrefix) .RootFolderSortPriority
229     Иначе
231       Записывает в SortInfo.Priority значение 1.f
234   Иначе
236     Если (SortInfo.SpecialDefaultFolderPriority != INDEX_NONE)
238       Записывает в SortInfo.Priority значение 1.f
240     Иначе
242       Записывает в SortInfo.Priority значение 0.f
248 Вызывает SortInfoArray.Sort([](const FItemSortInfo& SortInfoA, const FItemSortInfo& SortInfoB) -> bool { if (SortInfoA.Priority != SortInfoB.Priority) { // Not the same priority, use priority to sort return SortInfoA.Priority > SortInfoB.Priority; } else if (SortInfoA.SpecialDefaultFolderPriority != SortInfoB.SpecialDefaultFolderPriority) { // Special folders use the index to sort. Non special folders are all set to 0. return SortInfoA.SpecialDefaultFolderPriority < SortInfoB.SpecialDefaultFolderPriority; } else { // If either is a class folder and names without classes prefix are same if ((SortInfoA.bIsClassesFolder != SortInfoB.bIsClassesFolder) && (SortInfoA.ItemNameWithoutClassesPrefix == SortInfoB.ItemNameWithoutClassesPrefix)) { return !SortInfoA.bIsClassesFolder; } // Two non special folders of the same priority, sort alphabetically const int32 CompareResult = UE::ComparisonUtility::CompareWithNumericSuffix(SortInfoA.FolderName, SortInfoB.FolderName); if (CompareResult != 0) { return CompareResult < 0; } else { // Classes folders have the same name so sort them adjacent but under non-classes return !SortInfoA.bIsClassesFolder; } } })
284 Объявляет — TArray<TSharedPtr<FTreeItem>> NewList;
285 Вызывает NewList.Reserve(SortInfoArray.Num())
286 Перебор — for (const FItemSortInfo& It : SortInfoArray)
288   Вызывает NewList.Add(It.TreeItem)
290 Записывает в InChildren значение MoveTemp(NewList)
```

<a id="sym-1017938"></a>

## UE::PathView::DefaultSort::__anon46e95dbf0202

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 248 · function

```
bool UE::PathView::DefaultSort::__anon46e95dbf0202(const FItemSortInfo& SortInfoA, const FItemSortInfo& SortInfoB)
```

Лямбда AST · строки 248–281

```
248 Захват лямбды — []
249 Если (SortInfoA.Priority != SortInfoB.Priority)
252   Возвращает SortInfoA.Priority > SortInfoB.Priority
254 Иначе
254   Если (SortInfoA.SpecialDefaultFolderPriority != SortInfoB.SpecialDefaultFolderPriority)
257     Возвращает SortInfoA.SpecialDefaultFolderPriority < SortInfoB.SpecialDefaultFolderPriority
259   Иначе
262     Если ((SortInfoA.bIsClassesFolder != SortInfoB.bIsClassesFolder) && (SortInfoA.ItemNameWithoutClassesPrefix == SortInfoB.ItemNameWithoutClassesPrefix))
265       Возвращает !SortInfoA.bIsClassesFolder
269     Объявляет — const int32 CompareResult = UE::ComparisonUtility::CompareWithNumericSuffix(SortInfoA.FolderName, SortInfoB.FolderName);
271     Если (CompareResult != 0)
273       Возвращает CompareResult < 0
275     Иначе
278       Возвращает !SortInfoA.bIsClassesFolder
```

<a id="sym-1017939"></a>

## FPathViewData::__anon46e95dbf0302

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 305 · function

```
FPathViewData::__anon46e95dbf0302(FStringView Input, TArray<FString>& Out)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — []
305 Вызывает Out.Emplace(FString(Input))
```

<a id="sym-1017940"></a>

## FPathViewData::FPathViewData

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 300 · function

```
FPathViewData::FPathViewData(FName InContentBrowserName,bool InFlat)
```

AST · строки 300–307

```
301 Инициализирует — : Version(0) , OwningContentBrowserName(InContentBrowserName) , bFlat(InFlat) , FolderPathTextFilter(decltype(FolderPathTextFilter)::FItemToStringArray::CreateStatic( [](FStringView Input, TArray<FString>& Out) { Out.Emplace(FString(Input)); }))
306 Пустое тело функции.
```

<a id="sym-1017941"></a>

## FPathViewData::~FPathViewData

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 309 · function

```
FPathViewData::~FPathViewData()
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-1017942"></a>

## FPathViewData::GetVersion

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 311 · function

```
uint64 FPathViewData::GetVersion()
```

AST · строки 311–314

```
313 Возвращает Version
```

<a id="sym-1017943"></a>

## FPathViewData::GetVisibleRootItems

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 317 · function

```
TArray<TSharedPtr<FTreeItem>> * FPathViewData::GetVisibleRootItems()
```

Применяет унарный оператор & к VisibleRootItems и возвращает результат.

AST · строки 317–320

```
319 Возвращает &VisibleRootItems
```

<a id="sym-1017944"></a>

## FPathViewData::GetFolderPathTextFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 322 · function

```
TTextFilter<FStringView> & FPathViewData::GetFolderPathTextFilter()
```

Границы Ctags · строки 322–325

```
324 Возвращает FolderPathTextFilter
```

<a id="sym-1017945"></a>

## FPathViewData::PopulateFullFolderTree

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 328 · prototype

```
void FPathViewData::PopulateFullFolderTree(const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017963)

Комментарий исходника

```
Fetch all data from the content browser data backend and transform it into the tree data
```

<a id="sym-1017946"></a>

## FPathViewData::PopulateWithFavorites

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 331 · prototype

```
void FPathViewData::PopulateWithFavorites(const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017965)

Комментарий исходника

```
Fetch favorite folders from config, filter them against the content browser data filter
bFlat parameter adds all items at the root of the tree and not create parents
```

<a id="sym-1017947"></a>

## FPathViewData::FilterFullFolderTree

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 333 · prototype

```
void FPathViewData::FilterFullFolderTree()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017973)

Комментарий исходника

```
Apply the current text filter to everything in the tree
```

<a id="sym-1017948"></a>

## FPathViewData::ClearItemFilterState

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 335 · prototype

```
void FPathViewData::ClearItemFilterState()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017972)

Комментарий исходника

```
Clear the filter state of all items in the tree
```

<a id="sym-1017949"></a>

## FPathViewData::SortRootItems

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 337 · prototype

```
void FPathViewData::SortRootItems()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017974)

Комментарий исходника

```
Sort the roots of the tree
```

<a id="sym-1017950"></a>

## FPathViewData::AddFolderItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 340 · prototype

```
TSharedRef<FTreeItem> FPathViewData::AddFolderItem(FContentBrowserItemData && InItemData)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017981)

Комментарий исходника

```
Add an item to the tree by its virtual path, reusing an old object if possible to ensure persistence of
selection/expansion for the widget the items are bound to
```

<a id="sym-1017951"></a>

## FPathViewData::RemoveFolderItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 343 · prototype

```
void FPathViewData::RemoveFolderItem(const TSharedRef<FTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017986)

Комментарий исходника

```
Remove the given item from the tree whether it's a root or child.
```

<a id="sym-1017952"></a>

## FPathViewData::FindTreeItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 346 · prototype

```
TSharedPtr<FTreeItem> FPathViewData::FindTreeItem(FName InVirtualPath,bool bVisibleOnly=false)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017975)

Комментарий исходника

```
Find an item with the exact virtual path
```

<a id="sym-1017953"></a>

## FPathViewData::FindBestItemForPath

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 349 · prototype

```
TSharedPtr<FTreeItem> FPathViewData::FindBestItemForPath(FStringView InVirtualPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017976)

Комментарий исходника

```
Search the tree for the item furthest from the root that matches the given path, if any
Searches all items, not just visible ones according to the current text filter
```

<a id="sym-1017954"></a>

## FPathViewData::ProcessVirtualPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 351 · prototype

```
void FPathViewData::ProcessVirtualPaths(TConstArrayView<FName> InVirtualPaths,TFunction<FContentBrowserDataCompiledFilter ()> CompiledFilterGetter)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017978)

<a id="sym-1017955"></a>

## FPathViewData::ProcessVirtualPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 352 · prototype

```
void FPathViewData::ProcessVirtualPaths(TConstArrayView<FName> InVirtualPaths,TFunction<FContentBrowserDataCompiledFilter ()> CompiledFilterGetter,TSet<TSharedRef<FTreeItem>> & OutItems)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017980)

<a id="sym-1017956"></a>

## FPathViewData::ProcessDataUpdates

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 356 · prototype

```
void FPathViewData::ProcessDataUpdates(TConstArrayView<FContentBrowserItemDataUpdate> InUpdatedItems,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017967)

Комментарий исходника

```
Apply new/modified/removed data notifications to the tree
bFlat parameter adds all items at the root of the tree as in the favorites tree
```

<a id="sym-1017957"></a>

## FPathViewData::AddFolderItemInternal

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 360 · prototype

```
TSharedRef<FTreeItem> FPathViewData::AddFolderItemInternal(FContentBrowserItemData && InItemData,TMap<FName,TSharedPtr<FTreeItem>> * OldItemsByInvariantPath)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017982)

<a id="sym-1017958"></a>

## FPathViewData::TryRemoveFolderItemInternal

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 365 · prototype

```
TSharedPtr<FTreeItem> FPathViewData::TryRemoveFolderItemInternal(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017984)

Комментарий исходника

```
Remove the given item data from the tree - if this results in an item having no data from any sources, the tree
item is removed. If the item was removed and had a parent, the parent is returned.
```

<a id="sym-1017959"></a>

## FPathViewData::TryRemoveFolderItemInternal

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 366 · prototype

```
TSharedPtr<FTreeItem> FPathViewData::TryRemoveFolderItemInternal(const FContentBrowserMinimalItemData & InKey)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017985)

<a id="sym-1017960"></a>

## FPathViewData::PassesTextFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 368 · prototype

```
bool FPathViewData::PassesTextFilter(const TSharedPtr<FTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017971)

<a id="sym-1017961"></a>

## FPathViewData::GetEmptyFolderFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 375 · prototype

```
FEmptyFolderFilter FPathViewData::GetEmptyFolderFilter(const FContentBrowserDataCompiledFilter & CompiledDataFilter) const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017962)

<a id="sym-1017962"></a>

## FPathViewData::GetEmptyFolderFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 398 · function

```
FPathViewData::FEmptyFolderFilter FPathViewData::GetEmptyFolderFilter(const FContentBrowserDataCompiledFilter & CompiledDataFilter) const
```

AST · строки 398–421

```
400 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
401 Объявляет — bool bDisplayEmpty = ContentBrowserSettings->DisplayEmptyFolders;
403 Если (FContentBrowserInstanceConfig* EditorConfig = ContentBrowserUtils::GetContentBrowserConfig(OwningContentBrowserName))
406   Записывает в bDisplayEmpty значение EditorConfig->bShowEmptyFolders
409 Объявляет — FContentBrowserFolderContentsFilter FolderFilter;
410 Если (bDisplayEmpty)
412   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
413   Записывает в FolderFilter.HideFolderIfEmptyFilter значение ContentBrowserData->CreateHideFolderIfEmptyFilter()
415 Иначе
417   Записывает в FolderFilter.ItemCategoryFilter значение CompiledDataFilter.ItemCategoryFilter
419 Объявляет — EContentBrowserIsFolderVisibleFlags FolderFlags = ContentBrowserUtils::GetIsFolderVisibleFlags(bDisplayEmpty);
420 Возвращает { MoveTemp(FolderFilter), FolderFlags }
```

<a id="sym-1017963"></a>

## FPathViewData::PopulateFullFolderTree

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 423 · function

```
void FPathViewData::PopulateFullFolderTree(const FContentBrowserDataCompiledFilter & CompiledDataFilter)
```

AST · строки 423–460

```
425 Объявляет — TMap<FName, TSharedPtr<FTreeItem>> OldItemsByInvariantPath = MoveTemp(InvariantPathToItem);
426 Вызывает RootItems.Reset()
427 Вызывает VisibleRootItems.Reset()
428 Вызывает InvariantPathToItem.Reset()
429 Вызывает VirtualPathToItem.Reset()
431 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
432 Объявляет — FEmptyFolderFilter EmptyFilter = GetEmptyFolderFilter(CompiledDataFilter);
433 Объявляет — TArray<TSharedPtr<FTreeItem>> ItemsCreated;
434 Вызывает ContentBrowserData->EnumerateItemsMatchingFilter(CompiledDataFilter, [this, CompiledDataFilter, EmptyFilter, ContentBrowserData, &OldItemsByInvariantPath](FContentBrowserItemData&& InItemData) { UContentBrowserDataSource* Source = InItemData.GetOwnerDataSource(); if (Source && !Source->IsFolderVisible(InItemData.GetVirtualPath(), EmptyFilter.FolderFlags, EmptyFilter.FolderFilter)) { UE_LOGF(LogPathView, VeryVerbose, "[%ls] Populate: skipping folder %ls:%ls that fails current pre-text filtering", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(Source->GetFName()), *WriteToString<256>(InItemData.GetVirtualPath())); return true; // continue enumerating } UE_LOGF(LogPathView, VeryVerbose, "[%ls] Populate: adding folder %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(Source->GetFName()), *WriteToString<256>(InItemData.GetVirtualPath())); AddFolderItemInternal(MoveTemp(InItemData), &OldItemsByInvariantPath); return true; })
458 Записывает в VisibleRootItems значение RootItems
459 Операция — ++Version
```

<a id="sym-1017964"></a>

## FPathViewData::PopulateFullFolderTree::__anon46e95dbf0402

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 439 · function

```
FPathViewData::PopulateFullFolderTree::__anon46e95dbf0402(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 439–457

```
435 Захват лямбды — [this, CompiledDataFilter, EmptyFilter, ContentBrowserData, &OldItemsByInvariantPath]
440 Объявляет — UContentBrowserDataSource* Source = InItemData.GetOwnerDataSource();
441 Если (Source && !Source->IsFolderVisible(InItemData.GetVirtualPath(), EmptyFilter.FolderFlags, EmptyFilter.FolderFilter))
443   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Populate: skipping folder %ls:%ls that fails current pre-text filtering", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(Source->GetFName()), *WriteToString<256>(InItemData.GetVirtualPath()))
447   Возвращает true
450 Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Populate: adding folder %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(Source->GetFName()), *WriteToString<256>(InItemData.GetVirtualPath()))
455 Вызывает AddFolderItemInternal(MoveTemp(InItemData), &OldItemsByInvariantPath)
456 Возвращает true
```

<a id="sym-1017965"></a>

## FPathViewData::PopulateWithFavorites

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 462 · function

```
void FPathViewData::PopulateWithFavorites(const FContentBrowserDataCompiledFilter & CompiledDataFilter)
```

AST · строки 462–502

```
465 Объявляет — TMap<FName, TSharedPtr<FTreeItem>> OldItemsByInvariantPath = MoveTemp(InvariantPathToItem);
466 Вызывает RootItems.Reset()
467 Вызывает VisibleRootItems.Reset()
468 Вызывает InvariantPathToItem.Reset()
469 Вызывает VirtualPathToItem.Reset()
471 Объявляет — const TArray<FString>& FavoritePaths = ContentBrowserUtils::GetFavoriteFolders();
472 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
473 Объявляет — FEmptyFolderFilter EmptyFilter = GetEmptyFolderFilter(CompiledDataFilter);
474 Перебор — for (const FString& InvariantPath : FavoritePaths)
476   Объявляет — FName VirtualPath;
477   Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(InvariantPath, VirtualPath)
478   Объявляет — const FString Path = VirtualPath.ToString();
480   Вызывает ContentBrowserData->EnumerateItemsAtPath(*Path, CompiledDataFilter.ItemTypeFilter, [this, &CompiledDataFilter, EmptyFilter, &OldItemsByInvariantPath](FContentBrowserItemData&& InItemData) { UContentBrowserDataSource* ItemDataSource = InItemData.GetOwnerDataSource(); if (!ItemDataSource->IsFolderVisible(InItemData.GetVirtualPath(), EmptyFilter.FolderFlags, EmptyFilter.FolderFilter)) { UE_LOGF(LogPathView, VeryVerbose, "Hiding folder %ls that fails current pre-text filtering", *WriteToString<256>(InItemData.GetVirtualPath())); return true; // continue enumerating } ItemDataSource->ConvertItemForFilter(InItemData, CompiledDataFilter); if (ItemDataSource->DoesItemPassFilter(InItemData, CompiledDataFilter)) { AddFolderItemInternal(MoveTemp(InItemData), &OldItemsByInvariantPath); } return true; })
501 Операция — ++Version
```

<a id="sym-1017966"></a>

## FPathViewData::PopulateWithFavorites::__anon46e95dbf0502

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 482 · function

```
FPathViewData::PopulateWithFavorites::__anon46e95dbf0502(FContentBrowserItemData&& InItemData)
```

Лямбда AST · строки 482–499

```
482 Захват лямбды — [this, &CompiledDataFilter, EmptyFilter, &OldItemsByInvariantPath]
483 Объявляет — UContentBrowserDataSource* ItemDataSource = InItemData.GetOwnerDataSource();
484 Если (!ItemDataSource->IsFolderVisible(InItemData.GetVirtualPath(), EmptyFilter.FolderFlags, EmptyFilter.FolderFilter))
486   Вызывает UE_LOGF(LogPathView, VeryVerbose, "Hiding folder %ls that fails current pre-text filtering", *WriteToString<256>(InItemData.GetVirtualPath()))
490   Возвращает true
492 Вызывает ItemDataSource->ConvertItemForFilter(InItemData, CompiledDataFilter)
493 Если (ItemDataSource->DoesItemPassFilter(InItemData, CompiledDataFilter))
495   Вызывает AddFolderItemInternal(MoveTemp(InItemData), &OldItemsByInvariantPath)
498 Возвращает true
```

<a id="sym-1017967"></a>

## FPathViewData::ProcessDataUpdates

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 504 · function

```
void FPathViewData::ProcessDataUpdates(TConstArrayView<FContentBrowserItemDataUpdate> InUpdatedItems,const FContentBrowserDataCompiledFilter & CompiledDataFilter)
```

AST · строки 504–655

```
507 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
508 Объявляет — FEmptyFolderFilter EmptyFilter = GetEmptyFolderFilter(CompiledDataFilter);
509 Объявляет — auto DoesItemPassFilter = [this, EmptyFilter, ContentBrowserData, &CompiledDataFilter]( const FContentBrowserItemData& InItemData) { UContentBrowserDataSource* ItemDataSource = InItemData.GetOwnerDataSource(); if (!ItemDataSource->DoesItemPassFilter(InItemData, CompiledDataFilter)) { UE_LOGF(LogPathView, VeryVerbose, "[%ls] Fails compiled data filter", *WriteToString<256>(OwningContentBrowserName)); return false; } if (!ContentBrowserData->IsFolderVisible(InItemData.GetVirtualPath(), EmptyFilter.FolderFlags, EmptyFilter.FolderFilter)) { UE_LOGF(LogPathView, VeryVerbose, "[%ls] Fails folder visibility filter", *WriteToString<256>(OwningContentBrowserName)); return false; } return true; };
529 Объявляет — TArray<TSharedRef<FTreeItem>> NewItems;
530 Объявляет — TArray<TSharedRef<FTreeItem>> ModifiedParents;
531 Перебор — for (const FContentBrowserItemDataUpdate& ItemDataUpdate : InUpdatedItems)
533   Объявляет — const FContentBrowserItemData& ItemDataRef = ItemDataUpdate.GetItemData();
534   Если (!ItemDataRef.IsFolder())
536     Переходит к следующей итерации — continue;
539   Объявляет — FContentBrowserItemData ItemData = ItemDataRef;
540   Вызывает ItemData.GetOwnerDataSource()->ConvertItemForFilter(ItemData, CompiledDataFilter)
542   Выбор ветви — switch (ItemDataUpdate.GetUpdateType())
544     Ветка EContentBrowserItemUpdateType::Added
545       Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Added item %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(ItemData.GetOwnerDataSource()->GetFName()), *WriteToString<256>(ItemData.GetVirtualPath()))
548       Если (DoesItemPassFilter(ItemData))
550         Вызывает NewItems.Emplace(AddFolderItemInternal(MoveTemp(ItemData), nullptr))
552       Выходит из ближайшего цикла или switch — break;
554     Ветка EContentBrowserItemUpdateType::Modified
555       Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Modified item %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(ItemData.GetOwnerDataSource()->GetFName()), *WriteToString<256>(ItemData.GetVirtualPath()))
558       Если (DoesItemPassFilter(ItemData))
560         Вызывает NewItems.Emplace(AddFolderItemInternal(MoveTemp(ItemData), nullptr))
562       Иначе
564         Объявляет — TSharedPtr<FTreeItem> Parent = TryRemoveFolderItemInternal(ItemData);
565         Если (Parent.IsValid())
567           Вызывает ModifiedParents.Emplace(Parent.ToSharedRef())
570       Выходит из ближайшего цикла или switch — break;
572     Ветка EContentBrowserItemUpdateType::Moved
574       Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Moved item %ls:%ls->%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(ItemData.GetOwnerDataSource()->GetFName()), *WriteToString<256>(ItemDataUpdate.GetPreviousVirtualPath()), *WriteToString<256>(ItemData.GetVirtualPath()))
578       Объявляет — const FContentBrowserMinimalItemData OldItemKey(ItemData.GetItemType(), ItemDataUpdate.GetPreviousVirtualPath(), ItemData.GetOwnerDataSource());
579       Объявляет — TSharedPtr<FTreeItem> Parent = TryRemoveFolderItemInternal(OldItemKey);
580       Если (DoesItemPassFilter(ItemData))
582         Вызывает NewItems.Emplace(AddFolderItemInternal(MoveTemp(ItemData), nullptr))
584       Иначе
584         Если (Parent.IsValid())
586           Вызывает ModifiedParents.Emplace(Parent.ToSharedRef())
589       Выходит из ближайшего цикла или switch — break;
591     Ветка EContentBrowserItemUpdateType::Removed
592       Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Removed item %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(ItemData.GetOwnerDataSource()->GetFName()), *WriteToString<256>(ItemData.GetVirtualPath()))
595       Вызывает TryRemoveFolderItemInternal(ItemData)
596       Выходит из ближайшего цикла или switch — break;
598     Ветка EContentBrowserItemUpdateType::Unmounted
599       Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Unmounted item %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(ItemData.GetOwnerDataSource()->GetFName()), *WriteToString<256>(ItemData.GetVirtualPath()))
602       Вызывает TryRemoveFolderItemInternal(ItemData)
603       Выходит из ближайшего цикла или switch — break;
605     Ветка default
606       Вызывает checkf(false, TEXT("Unexpected EContentBrowserItemUpdateType!"))
607       Выходит из ближайшего цикла или switch — break;
611 Операция — ++Version
613 Если (!FolderPathTextFilter.GetRawFilterText().IsEmpty())
616   Перебор — for (const TSharedRef<FTreeItem>& Parent : ModifiedParents)
618     Вызывает Parent->SetHasVisibleDescendants(false)
621   Перебор — for (const TSharedRef<FTreeItem>& Item : NewItems)
623     Объявляет — bool bVisible = PassesTextFilter(Item);
624     Вызывает Item->SetVisible(bVisible)
625     Если (bVisible)
628       Цикл — for (TSharedPtr<FTreeItem> Parent = Item->GetParent(); Parent.IsValid() && !Parent->IsVisible(); Parent = Parent->GetParent())
631         Вызывает Parent->SetHasVisibleDescendants(true)
637   Вызывает Algo::Sort(ModifiedParents, [](const TSharedRef<FTreeItem>& A, const TSharedRef<FTreeItem>& B) { return A->IsChildOf(*B); })
639   Перебор — for (const TSharedRef<FTreeItem>& Parent : ModifiedParents)
642     Если (!Parent->GetHasVisibleDescendants())
644       Объявляет — bool bVisibleChildren = Algo::AnyOf(Parent->GetChildren(), [](const TSharedPtr<FTreeItem>& Child) { return Child.IsValid() && Child->IsVisible(); });
646       Вызывает Parent->SetHasVisibleDescendants(bVisibleChildren)
650 Иначе
653   Записывает в VisibleRootItems значение RootItems
```

<a id="sym-1017968"></a>

## FPathViewData::ProcessDataUpdates::__anon46e95dbf0602

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 510 · function

```
FPathViewData::ProcessDataUpdates::__anon46e95dbf0602( const FContentBrowserItemData& InItemData)
```

Лямбда AST · строки 510–527

```
509 Захват лямбды — [this, EmptyFilter, ContentBrowserData, &CompiledDataFilter]
511 Объявляет — UContentBrowserDataSource* ItemDataSource = InItemData.GetOwnerDataSource();
512 Если (!ItemDataSource->DoesItemPassFilter(InItemData, CompiledDataFilter))
514   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Fails compiled data filter", *WriteToString<256>(OwningContentBrowserName))
516   Возвращает false
519 Если (!ContentBrowserData->IsFolderVisible(InItemData.GetVirtualPath(), EmptyFilter.FolderFlags, EmptyFilter.FolderFilter))
521   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Fails folder visibility filter", *WriteToString<256>(OwningContentBrowserName))
523   Возвращает false
526 Возвращает true
```

<a id="sym-1017969"></a>

## FPathViewData::ProcessDataUpdates::__anon46e95dbf0702

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 638 · function

```
FPathViewData::ProcessDataUpdates::__anon46e95dbf0702(const TSharedRef<FTreeItem>& A, const TSharedRef<FTreeItem>& B)
```

Лямбда AST · строки 638–638

```
638 Захват лямбды — []
638 Возвращает A->IsChildOf(*B)
```

<a id="sym-1017970"></a>

## FPathViewData::ProcessDataUpdates::__anon46e95dbf0802

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 645 · function

```
FPathViewData::ProcessDataUpdates::__anon46e95dbf0802(const TSharedPtr<FTreeItem>& Child)
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — []
645 Возвращает Child.IsValid() && Child->IsVisible()
```

<a id="sym-1017971"></a>

## FPathViewData::PassesTextFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 657 · function

```
bool FPathViewData::PassesTextFilter(const TSharedPtr<FTreeItem> & InItem)
```

AST · строки 657–662

```
659 Возвращает FolderPathTextFilter.PassesFilter(WriteToString<256>(InItem->GetItem().GetVirtualPath())) // TODO: this will not match a string like LocName1/LocName2 when both parent and child are localized || FolderPathTextFilter.PassesFilter(FStringView(InItem->GetItem().GetDisplayName().ToString()))
```

<a id="sym-1017972"></a>

## FPathViewData::ClearItemFilterState

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 664 · function

```
void FPathViewData::ClearItemFilterState()
```

AST · строки 664–674

```
666 Перебор — for (const TPair<FName, TSharedPtr<FTreeItem>>& Pair : VirtualPathToItem)
668   Объявляет — FName VirtualPath = Pair.Key;
669   Вызывает Pair.Value->SetVisible(true)
670   Вызывает Pair.Value->SetHasVisibleDescendants(true)
672 Записывает в VisibleRootItems значение RootItems
673 Операция — ++Version
```

<a id="sym-1017973"></a>

## FPathViewData::FilterFullFolderTree

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 676 · function

```
void FPathViewData::FilterFullFolderTree()
```

AST · строки 676–700

```
678 Перебор — for (const TPair<FName, TSharedPtr<FTreeItem>>& Pair : VirtualPathToItem)
680   Объявляет — FName VirtualPath = Pair.Key;
681   Вызывает Pair.Value->SetVisible(PassesTextFilter(Pair.Value))
682   Вызывает Pair.Value->SetHasVisibleDescendants(false)
686 Перебор — for (const TPair<FName, TSharedPtr<FTreeItem>>& Pair : VirtualPathToItem)
688   Если (Pair.Value->IsVisible())
690     Цикл — for (TSharedPtr<FTreeItem> Parent = Pair.Value->GetParent(); Parent.IsValid() && !Parent->IsVisible(); Parent = Parent->GetParent())
693       Вызывает Parent->SetHasVisibleDescendants(true)
697 Вызывает VisibleRootItems.Reset()
698 Вызывает Algo::CopyIf(RootItems, VisibleRootItems, UE_PROJECTION_MEMBER(FTreeItem, IsVisible))
699 Операция — ++Version
```

<a id="sym-1017974"></a>

## FPathViewData::SortRootItems

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 702 · function

```
void FPathViewData::SortRootItems()
```

AST · строки 702–706

```
704 Вызывает UE::PathView::DefaultSort(RootItems)
705 Вызывает UE::PathView::DefaultSort(VisibleRootItems)
```

<a id="sym-1017975"></a>

## FPathViewData::FindTreeItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 708 · function

```
TSharedPtr<FTreeItem> FPathViewData::FindTreeItem(FName InVirtualPath,bool bVisibleOnly)
```

AST · строки 708–719

```
710 Если (TSharedPtr<FTreeItem> Found = VirtualPathToItem.FindRef(InVirtualPath))
712   Если (bVisibleOnly && !Found->IsVisible())
714     Возвращает {}
716   Возвращает Found
718 Возвращает {}
```

<a id="sym-1017976"></a>

## FPathViewData::FindBestItemForPath

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 721 · function

```
TSharedPtr<FTreeItem> FPathViewData::FindBestItemForPath(FStringView InVirtualPath)
```

AST · строки 721–739

```
723 Если (bFlat)
725   Возвращает FindTreeItem(FName(InVirtualPath), false)
728 Объявляет — TSharedPtr<FTreeItem> Found;
729 Вызывает FPathViews::IterateAncestors(InVirtualPath, [this, &Found](FStringView Ancestor) { FName ItemName{ Ancestor }; if (TSharedPtr<FTreeItem>* Item = VirtualPathToItem.Find(ItemName)) { Found = *Item; return false; // Found the leafmost item matching this path } return true; // continue })
738 Возвращает Found
```

<a id="sym-1017977"></a>

## FPathViewData::FindBestItemForPath::__anon46e95dbf0902

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 729 · function

```
FPathViewData::FindBestItemForPath::__anon46e95dbf0902(FStringView Ancestor)
```

Лямбда AST · строки 729–737

```
729 Захват лямбды — [this, &Found]
730 Объявляет — FName ItemName{ Ancestor };
731 Если (TSharedPtr<FTreeItem>* Item = VirtualPathToItem.Find(ItemName))
733   Записывает в Found значение *Item
734   Возвращает false
736 Возвращает true
```

<a id="sym-1017978"></a>

## FPathViewData::ProcessVirtualPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 741 · function

```
void FPathViewData::ProcessVirtualPaths(TConstArrayView<FName> InVirtualPaths,TFunction<FContentBrowserDataCompiledFilter ()> CompiledFilterGetter)
```

AST · строки 741–759

```
743 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
745 Объявляет — TArray<FContentBrowserItemDataUpdate> FolderAtPath;
746 Перебор — for (const FName& Path : InVirtualPaths)
748   Вызывает ContentBrowserData->EnumerateItemsAtPath(Path, EContentBrowserItemTypeFilter::IncludeFolders, [&FolderAtPath](FContentBrowserItemData&& InItem) -> bool { FolderAtPath.Add(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(MoveTemp(InItem))); return true; })
755 Если (!FolderAtPath.IsEmpty())
757   Вызывает ProcessDataUpdates(FolderAtPath, CompiledFilterGetter())
```

<a id="sym-1017979"></a>

## FPathViewData::ProcessVirtualPaths::__anon46e95dbf0a02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 749 · function

```
bool FPathViewData::ProcessVirtualPaths::__anon46e95dbf0a02(FContentBrowserItemData&& InItem)
```

Лямбда AST · строки 749–752

```
748 Захват лямбды — [&FolderAtPath]
750 Вызывает FolderAtPath.Add(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(MoveTemp(InItem)))
751 Возвращает true
```

<a id="sym-1017980"></a>

## FPathViewData::ProcessVirtualPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 761 · function

```
void FPathViewData::ProcessVirtualPaths(TConstArrayView<FName> InVirtualPaths,TFunction<FContentBrowserDataCompiledFilter ()> CompiledFilterGetter,TSet<TSharedRef<FTreeItem>> & OutItems)
```

AST · строки 761–773

```
763 Вызывает ProcessVirtualPaths(InVirtualPaths, MoveTemp(CompiledFilterGetter))
765 Перебор — for (const FName& VirtualPath : InVirtualPaths)
767   Объявляет — TSharedPtr<FTreeItem> Item = FindTreeItem(VirtualPath);
768   Если (Item.IsValid())
770     Вызывает OutItems.Add(Item.ToSharedRef())
```

<a id="sym-1017981"></a>

## FPathViewData::AddFolderItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 775 · function

```
TSharedRef<FTreeItem> FPathViewData::AddFolderItem(FContentBrowserItemData && InItemData)
```

AST · строки 775–780

```
777 Объявляет — TSharedRef<FTreeItem> NewOrUpdatedItem = AddFolderItemInternal(MoveTemp(InItemData), nullptr);
778 Операция — ++Version
779 Возвращает NewOrUpdatedItem
```

<a id="sym-1017982"></a>

## FPathViewData::AddFolderItemInternal

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 782 · function

```
TSharedRef<FTreeItem> FPathViewData::AddFolderItemInternal(FContentBrowserItemData && InItemData,TMap<FName,TSharedPtr<FTreeItem>> * OldItemsByInvariantPath)
```

AST · строки 782–883

```
785 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
786 Объявляет — UContentBrowserDataSource* OriginalDataSource = InItemData.GetOwnerDataSource();
787 Объявляет — FName ItemVirtualPath = InItemData.GetVirtualPath();
788 Объявляет — TSharedPtr<FTreeItem> LeafItem = VirtualPathToItem.FindRef(ItemVirtualPath);
789 Если (LeafItem.IsValid())
791   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Appending data to existing item %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(OriginalDataSource->GetFName()), *WriteToString<256>(ItemVirtualPath))
798   Вызывает LeafItem->AppendItemData(InItemData)
799   Возвращает LeafItem.ToSharedRef()
802 Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Creating new tree item for %ls:%ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(OriginalDataSource->GetFName()), *WriteToString<256>(ItemVirtualPath))
807 Объявляет — FName ItemInvariantPath = InItemData.GetInvariantPath();
808 Объявляет — TStringBuilder<FName::StringBufferSize> PathBuffer(InPlace, ItemVirtualPath);
809 Записывает в LeafItem значение UE::PathView::CreateOrReuseNode(MoveTemp(InItemData), OldItemsByInvariantPath)
812 Вызывает VirtualPathToItem.Add(ItemVirtualPath, LeafItem)
813 Вызывает InvariantPathToItem.Add(ItemInvariantPath, LeafItem)
815 Если (bFlat)
817   Вызывает RootItems.Add(LeafItem)
818   Возвращает LeafItem.ToSharedRef()
821 Объявляет — TSharedRef<FTreeItem> PreviousItem = LeafItem.ToSharedRef();
824 Вызывает FPathViews::IterateAncestors(PathBuffer.ToView(), [this, &PathBuffer, &PreviousItem, OriginalDataSource, OldItemsByInvariantPath, &ContentBrowserData](FStringView PathView) { if (PathView.Len() == PathBuffer.Len()) { // This is the item returned by the data source, we already added it return true; } if (PathView == TEXTVIEW("/")) { UE_LOGF(LogPathView, VeryVerbose, "[%ls] Adding root item %ls:%.*ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(OriginalDataSource->GetFName()), PathView.Len(), PathView.GetData()); // PreviousItem must have been new, add it to the set of root items RootItems.Add(PreviousItem); return false; } FName ParentVirtualPath{ PathView }; TSharedPtr<FTreeItem> ParentItem = VirtualPathToItem.FindRef(ParentVirtualPath); bool bContinue = false; if (!ParentItem.IsValid()) { UE_LOGF(LogPathView, VeryVerbose, "[%ls] Creating placeholder or virtual parent %ls:%.*ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(OriginalDataSource->GetFName()), PathView.Len(), PathView.GetData()); // TODO: If another data source provides this path in future, can that data source become the 'primary'? FName ItemName(FPathViews::GetPathLeaf(PathView)); FName InternalPath; if (ContentBrowserData->TryConvertVirtualPath(ParentVirtualPath, InternalPath) != EContentBrowserPathType::Internal) { InternalPath = FName(); // Assuming this is a virtual path with no internal path } ParentItem = UE::PathView::CreateOrReuseNode(FContentBrowserItemData(OriginalDataSource, EContentBrowserItemFlags::Type_Folder, ParentVirtualPath, ItemName, FText(), nullptr, InternalPath ), OldItemsByInvariantPath); VirtualPathToItem.Add(ParentVirtualPath, ParentItem); // TODO: Do fully virtual paths have an invariant path? InvariantPathToItem.Add(ParentItem->GetItem().GetInvariantPath()); bContinue = true; } else { UE_LOGF(LogPathView, VeryVerbose, "[%ls] Found existing parent %.*ls", *WriteToString<256>(OwningContentBrowserName), PathView.Len(), PathView.GetData()); } ParentItem->AddChild(PreviousItem); PreviousItem = ParentItem.ToSharedRef(); return bContinue; // If we made a node here, keep checking if we need to make more parent nodes })
882 Возвращает LeafItem.ToSharedRef()
```

<a id="sym-1017983"></a>

## FPathViewData::AddFolderItemInternal::__anon46e95dbf0b02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 825 · function

```
FPathViewData::AddFolderItemInternal::__anon46e95dbf0b02(FStringView PathView)
```

Лямбда AST · строки 825–881

```
825 Захват лямбды — [this, &PathBuffer, &PreviousItem, OriginalDataSource, OldItemsByInvariantPath, &ContentBrowserData]
826 Если (PathView.Len() == PathBuffer.Len())
829   Возвращает true
831 Если (PathView == TEXTVIEW("/"))
833   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Adding root item %ls:%.*ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(OriginalDataSource->GetFName()), PathView.Len(), PathView.GetData())
839   Вызывает RootItems.Add(PreviousItem)
840   Возвращает false
842 Объявляет — FName ParentVirtualPath{ PathView };
843 Объявляет — TSharedPtr<FTreeItem> ParentItem = VirtualPathToItem.FindRef(ParentVirtualPath);
844 Объявляет — bool bContinue = false;
845 Если (!ParentItem.IsValid())
847   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Creating placeholder or virtual parent %ls:%.*ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(OriginalDataSource->GetFName()), PathView.Len(), PathView.GetData())
852   Объявляет — FName ItemName(FPathViews::GetPathLeaf(PathView));
853   Объявляет — FName InternalPath;
854   Если (ContentBrowserData->TryConvertVirtualPath(ParentVirtualPath, InternalPath) != EContentBrowserPathType::Internal)
856     Записывает в InternalPath значение FName()
858   Записывает в ParentItem значение UE::PathView::CreateOrReuseNode(FContentBrowserItemData(OriginalDataSource, EContentBrowserItemFlags::Type_Folder, ParentVirtualPath, ItemName, FText(), nullptr, InternalPath ), OldItemsByInvariantPath)
867   Вызывает VirtualPathToItem.Add(ParentVirtualPath, ParentItem)
869   Вызывает InvariantPathToItem.Add(ParentItem->GetItem().GetInvariantPath())
870   Записывает в bContinue значение true
872 Иначе
874   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Found existing parent %.*ls", *WriteToString<256>(OwningContentBrowserName), PathView.Len(), PathView.GetData())
878 Вызывает ParentItem->AddChild(PreviousItem)
879 Записывает в PreviousItem значение ParentItem.ToSharedRef()
880 Возвращает bContinue
```

<a id="sym-1017984"></a>

## FPathViewData::TryRemoveFolderItemInternal

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 885 · function

```
TSharedPtr<FTreeItem> FPathViewData::TryRemoveFolderItemInternal(const FContentBrowserItemData & InItemData)
```

AST · строки 885–888

```
887 Возвращает TryRemoveFolderItemInternal(FContentBrowserMinimalItemData(InItemData))
```

<a id="sym-1017985"></a>

## FPathViewData::TryRemoveFolderItemInternal

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 890 · function

```
TSharedPtr<FTreeItem> FPathViewData::TryRemoveFolderItemInternal(const FContentBrowserMinimalItemData & InItemKey)
```

AST · строки 890–923

```
893 Если (TSharedPtr<FTreeItem> ItemToRemove = VirtualPathToItem.FindRef(InItemKey.GetVirtualPath()))
896   Объявляет — FContentBrowserItemData OldItemData = ItemToRemove->RemoveItemData(InItemKey);
897   Если (ItemToRemove->GetItem().IsValid())
899     Возвращает {}
903   Объявляет — TSharedPtr<FTreeItem> ItemParent = ItemToRemove->GetParent();
904   Если (ItemParent.IsValid())
907     Вызывает ItemParent->RemoveChild(ItemToRemove.ToSharedRef())
909   Иначе
912     Вызывает RootItems.Remove(ItemToRemove)
913     Вызывает VisibleRootItems.Remove(ItemToRemove)
916   Вызывает VirtualPathToItem.Remove(InItemKey.GetVirtualPath())
917   Вызывает InvariantPathToItem.Remove(OldItemData.GetInvariantPath())
918   Возвращает ItemParent
922 Возвращает {}
```

<a id="sym-1017986"></a>

## FPathViewData::RemoveFolderItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 925 · function

```
void FPathViewData::RemoveFolderItem(const TSharedRef<FTreeItem> & TreeItem)
```

AST · строки 925–943

```
927 Если (TSharedPtr<FTreeItem> Parent = TreeItem->GetParent())
930   Вызывает Parent->RemoveChild(TreeItem)
932 Иначе
935   Вызывает RootItems.Remove(TreeItem)
936   Вызывает VisibleRootItems.Remove(TreeItem)
939 Вызывает VirtualPathToItem.Remove(TreeItem->GetItem().GetVirtualPath())
940 Вызывает InvariantPathToItem.Remove(TreeItem->GetItem().GetInvariantPath())
942 Операция — Version++
```

<a id="sym-1017987"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 946 · function

```
SLATE_IMPLEMENT_WIDGET(SPathView)
```

Границы Ctags · строки 946–986

```
949 Операция — struct FInvalidation { static void HandleShowRedirectorsChanged(SWidget& OwningWidget) { SPathView& PathView = static_cast<SPathView&>(OwningWidget); UE_LOGF(LogPathView, Verbose, "PathView bShowRedirectors changed to %d", PathView.bShowRedirectorsAttribute.Get()); PathView.HandleSettingChanged("ShowRedirectors"); } static void RequestTreeRefresh(SWidget& OwningWidget) { SPathView& PathView = static_cast<SPathView&>(OwningWidget); if (ensure(PathView.TreeViewPtr)) { PathView.TreeViewPtr->RequestTreeRefresh(); } } }
966 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bShowRedirectorsAttribute, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::HandleShowRedirectorsChanged))
968 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, TreeDataVersionAttribute, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::RequestTreeRefresh))
971 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bPopulationRequestedAttribute, [](const SWidget& OwningWidget) { // Invalidate Paint only if value changed to true as this is where we process the Populate return static_cast<const SPathView&>(OwningWidget).bPopulationRequestedAttribute.Get() ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::None; })
976 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bInitialPopulationRequestedAttribute, [](const SWidget& OwningWidget) { // Invalidate Paint only if value changed to true as this is where we process the Populate return static_cast<const SPathView&>(OwningWidget).bInitialPopulationRequestedAttribute.Get() ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::None; })
981 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bPopulationForSettingChangeRequestedAttribute, [](const SWidget& OwningWidget) { // Invalidate Paint only if value changed to true as this is where we process the Populate return static_cast<const SPathView&>(OwningWidget).bPopulationForSettingChangeRequestedAttribute.Get() ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::None; })
```

<a id="sym-1017988"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::HandleShowRedirectorsChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 951 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::HandleShowRedirectorsChanged(SWidget & OwningWidget)
```

AST · строки 951–956

```
953 Объявляет — SPathView& PathView = static_cast<SPathView&>(OwningWidget);
954 Вызывает UE_LOGF(LogPathView, Verbose, "PathView bShowRedirectors changed to %d", PathView.bShowRedirectorsAttribute.Get())
955 Вызывает PathView.HandleSettingChanged("ShowRedirectors")
```

<a id="sym-1017989"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::RequestTreeRefresh

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 957 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::RequestTreeRefresh(SWidget & OwningWidget)
```

AST · строки 957–964

```
959 Объявляет — SPathView& PathView = static_cast<SPathView&>(OwningWidget);
960 Если (ensure(PathView.TreeViewPtr))
962   Вызывает PathView.TreeViewPtr->RequestTreeRefresh()
```

<a id="sym-1017990"></a>

## SLATE_IMPLEMENT_WIDGET::__anon46e95dbf0c02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 972 · function

```
SLATE_IMPLEMENT_WIDGET::__anon46e95dbf0c02(const SWidget& OwningWidget)
```

Лямбда AST · строки 972–975

```
971 Захват лямбды — []
974 Возвращает static_cast<const SPathView&>(OwningWidget).bPopulationRequestedAttribute.Get() ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::None
```

<a id="sym-1017991"></a>

## SLATE_IMPLEMENT_WIDGET::__anon46e95dbf0d02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 977 · function

```
SLATE_IMPLEMENT_WIDGET::__anon46e95dbf0d02(const SWidget& OwningWidget)
```

Лямбда AST · строки 977–980

```
976 Захват лямбды — []
979 Возвращает static_cast<const SPathView&>(OwningWidget).bInitialPopulationRequestedAttribute.Get() ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::None
```

<a id="sym-1017992"></a>

## SLATE_IMPLEMENT_WIDGET::__anon46e95dbf0e02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 982 · function

```
SLATE_IMPLEMENT_WIDGET::__anon46e95dbf0e02(const SWidget& OwningWidget)
```

Лямбда AST · строки 982–985

```
981 Захват лямбды — []
984 Возвращает static_cast<const SPathView&>(OwningWidget).bPopulationForSettingChangeRequestedAttribute.Get() ? EInvalidateWidgetReason::Paint : EInvalidateWidgetReason::None
```

<a id="sym-1017993"></a>

## SPathView::FScopedSelectionChangedEvent::FScopedSelectionChangedEvent

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 988 · function

```
SPathView::FScopedSelectionChangedEvent::FScopedSelectionChangedEvent(const TSharedRef<SPathView> & InPathView,const bool InShouldEmitEvent)
```

Границы Ctags · строки 988–994

```
992 Операция — PathView->PreventTreeItemChangedDelegateCount++
993 Записывает в InitialSelectionSet значение GetSelectionSet()
```

<a id="sym-1017994"></a>

## SPathView::FScopedSelectionChangedEvent::~FScopedSelectionChangedEvent

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 996 · function

```
SPathView::FScopedSelectionChangedEvent::~FScopedSelectionChangedEvent()
```

Границы Ctags · строки 996–1012

```
998 Вызывает check(PathView->PreventTreeItemChangedDelegateCount > 0)
999 Операция — PathView->PreventTreeItemChangedDelegateCount--
1001 Если (bShouldEmitEvent)
1003   Объявляет — const TSet<FName> FinalSelectionSet = GetSelectionSet();
1004   Объявляет — const bool bHasSelectionChanges = InitialSelectionSet.Num() != FinalSelectionSet.Num() || InitialSelectionSet.Difference(FinalSelectionSet).Num() > 0;
1005   Если (bHasSelectionChanges)
1007     Объявляет — const TArray<TSharedPtr<FTreeItem>> NewSelectedItems = PathView->TreeViewPtr->GetSelectedItems();
1008     Вызывает PathView->TreeSelectionChanged(NewSelectedItems.Num() > 0 ? NewSelectedItems[0] : nullptr, ESelectInfo::Direct)
```

<a id="sym-1017995"></a>

## SPathView::FScopedSelectionChangedEvent::IsInitialSelectionEmpty

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1014 · function

```
bool SPathView::FScopedSelectionChangedEvent::IsInitialSelectionEmpty() const
```

Возвращает результат InitialSelectionSet.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1014–1017

```
1016 Возвращает InitialSelectionSet.IsEmpty()
```

<a id="sym-1017996"></a>

## SPathView::FScopedSelectionChangedEvent::GetSelectionSet

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1019 · function

```
TSet<FName> SPathView::FScopedSelectionChangedEvent::GetSelectionSet() const
```

Границы Ctags · строки 1019–1026

```
1021 Объявляет — TSet<FName> SelectionSet;
1022 Вызывает Algo::Transform(PathView->TreeViewPtr->GetSelectedItems(), SelectionSet, [](const TSharedPtr<FTreeItem>& Item) { return Item->GetItem().GetVirtualPath(); })
1025 Возвращает SelectionSet
```

<a id="sym-1017997"></a>

## SPathView::FScopedSelectionChangedEvent::GetSelectionSet::__anon46e95dbf0f02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1022 · function

```
SPathView::FScopedSelectionChangedEvent::GetSelectionSet::__anon46e95dbf0f02(const TSharedPtr<FTreeItem>& Item)
```

Лямбда AST · строки 1022–1024

```
1022 Захват лямбды — []
1023 Возвращает Item->GetItem().GetVirtualPath()
```

<a id="sym-1017998"></a>

## SPathView::SPathView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1028 · function

```
SPathView::SPathView()
```

AST · строки 1028–1035

```
1029 Инициализирует — : bShowRedirectorsAttribute(*this, false) , TreeDataVersionAttribute(*this, 0) , bPopulationRequestedAttribute(*this, false) , bInitialPopulationRequestedAttribute(*this, false) , bPopulationForSettingChangeRequestedAttribute(*this, false)
1034 Пустое тело функции.
```

<a id="sym-1017999"></a>

## SPathView::~SPathView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1037 · function

```
SPathView::~SPathView()
```

AST · строки 1037–1052

```
1039 Вызывает UE::PathView::AllPathViews.RemoveAllSwap([this](const TWeakPtr<SPathView> Weak) { return Weak.Pin().Get() == this; })
1041 Если (IContentBrowserDataModule* ContentBrowserDataModule = IContentBrowserDataModule::GetPtr())
1043   Если (UContentBrowserDataSubsystem* ContentBrowserData = ContentBrowserDataModule->GetSubsystem())
1045     Вызывает ContentBrowserData->OnItemDataUpdated().RemoveAll(this)
1046     Вызывает ContentBrowserData->OnItemDataRefreshed().RemoveAll(this)
1047     Вызывает ContentBrowserData->OnItemDataDiscoveryComplete().RemoveAll(this)
1051 Вызывает TreeData->GetFolderPathTextFilter().OnChanged().RemoveAll(this)
```

<a id="sym-1018000"></a>

## SPathView::~SPathView::__anon46e95dbf1002

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1039 · function

```
SPathView::~SPathView::__anon46e95dbf1002(const TWeakPtr<SPathView> Weak)
```

Лямбда AST · строки 1039–1039

```
1039 Захват лямбды — [this]
1039 Возвращает Weak.Pin().Get() == this
```

