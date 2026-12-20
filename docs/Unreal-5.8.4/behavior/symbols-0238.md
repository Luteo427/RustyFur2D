# Записи 237001–238000

[По модулям](README.md) · [Предыдущий том](symbols-0237.md) · [Следующий том](symbols-0239.md)

<a id="sym-237001"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView::__anoncbc7ec250602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 240 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView::__anoncbc7ec250602(RowHandle Row, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 240–248

```
239 Захват лямбды — [this]
241 Вызывает UpdateAssetPreviewTargetRow()
243 Если (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row))
246   Вызывает OnSelectionChangedDelegate.Execute(AssetViewItem, ESelectInfo::Direct)
```

<a id="sym-237002"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 256 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView()
```

AST · строки 256–286

```
258 Записывает в CustomViewType значение ETableViewMode::Tile
261 Записывает в TableViewer значение SNew(STedsTileViewer) .ItemAlignment(EListItemAlignment::LeftAligned) .TileStyle(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ContentBrowser.AssetListView.TileTableRow")) .QueryStack(RowQueryStack) .WidgetPurpose(IUiProvider::FPurposeInfo("ContentBrowser", "TileLabel", NAME_None).GeneratePurposeID()) .SelectionMode(ESelectionMode::Multi) .ItemWidth_Lambda([this] () { return GetTileViewItemWidth(); }) .ItemHeight_Lambda([this] () { return GetTileViewItemHeight(); }) .OnSelectionChanged_Lambda([this](RowHandle Row) { UpdateAssetPreviewTargetRow(); if (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row)) { // CB 2.0 TODO: Does the CB use ESelectInfo and we need to propagate it from the table viewer? OnSelectionChangedDelegate.Execute(AssetViewItem, ESelectInfo::Direct); } })
280 Объявляет — const RowHandle TileViewRowHandle = TableViewer->GetWidgetRowHandle();
281 Вызывает DataStorage->AddColumn(TileViewRowHandle, FThumbnailSizeColumn_Experimental{ .ThumbnailSize = GetThumbnailSize() })
282 Вызывает DataStorage->AddColumn(TileViewRowHandle, FSizeValueColumn_Experimental{ .SizeValue = GetThumbnailSizeValue() })
283 Вызывает DataStorage->AddColumn(TileViewRowHandle, FThumbnailEditModeColumn_Experimental{ .IsEditModeToggled = IsThumbnailEditMode })
285 Вызывает BindViewColumns()
```

<a id="sym-237003"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView::__anoncbc7ec250702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 267 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView::__anoncbc7ec250702()
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [this]
267 Возвращает GetTileViewItemWidth()
```

<a id="sym-237004"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView::__anoncbc7ec250802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 268 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView::__anoncbc7ec250802()
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [this]
268 Возвращает GetTileViewItemHeight()
```

<a id="sym-237005"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView::__anoncbc7ec250902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 270 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView::__anoncbc7ec250902(RowHandle Row)
```

Лямбда AST · строки 270–278

```
269 Захват лямбды — [this]
271 Вызывает UpdateAssetPreviewTargetRow()
273 Если (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row))
276   Вызывает OnSelectionChangedDelegate.Execute(AssetViewItem, ESelectInfo::Direct)
```

<a id="sym-237006"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 288 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns()
```

AST · строки 288–329

```
290 Если (!TableViewer)
292   Завершает вызов без значения
297 Объявляет — const RowHandle WidgetRow = TableViewer->GetWidgetRowHandle();
299 Если (FWidgetContextMenuColumn* ContextMenuColumn = DataStorage->GetColumn<FWidgetContextMenuColumn>(WidgetRow))
301   Записывает в ContextMenuColumn->OnContextMenuOpening значение MakeShared<FOnContextMenuOpening>()
302   Вызывает ContextMenuColumn->OnContextMenuOpening->BindLambda([this]() { return OnContextMenuOpenedDelegate.Execute(); })
307 Если (FWidgetRowScrolledIntoView* ScrolledIntoViewColumn = DataStorage->GetColumn<FWidgetRowScrolledIntoView>(WidgetRow))
309   Записывает в ScrolledIntoViewColumn->OnItemScrolledIntoView значение MakeShared<FWidgetRowScrolledIntoView::FOnItemScrolledIntoView>()
310   Вызывает ScrolledIntoViewColumn->OnItemScrolledIntoView->BindLambda([this](FTedsRowHandle Row, const TSharedPtr<ITableRow>& TableRow) { if (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row)) { return OnItemScrolledIntoViewDelegate.Execute(AssetViewItem, TableRow); } })
318 Если (FWidgetDoubleClickedColumn* DoubleClickedColumn = DataStorage->GetColumn<FWidgetDoubleClickedColumn>(WidgetRow))
320   Записывает в DoubleClickedColumn->OnMouseButtonDoubleClick значение MakeShared<FWidgetDoubleClickedColumn::FOnMouseButtonDoubleClick>()
321   Вызывает DoubleClickedColumn->OnMouseButtonDoubleClick->BindLambda([this](FTedsRowHandle Row) { if (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row)) { return OnItemDoubleClickedDelegate.Execute(AssetViewItem); } })
```

<a id="sym-237007"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns::__anoncbc7ec250a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 303 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns::__anoncbc7ec250a02()
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [this]
304 Возвращает OnContextMenuOpenedDelegate.Execute()
```

<a id="sym-237008"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns::__anoncbc7ec250b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 311 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns::__anoncbc7ec250b02(FTedsRowHandle Row, const TSharedPtr<ITableRow>& TableRow)
```

Лямбда AST · строки 311–316

```
310 Захват лямбды — [this]
312 Если (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row))
314   Возвращает OnItemScrolledIntoViewDelegate.Execute(AssetViewItem, TableRow)
```

<a id="sym-237009"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns::__anoncbc7ec250c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 322 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns::__anoncbc7ec250c02(FTedsRowHandle Row)
```

Лямбда AST · строки 322–327

```
321 Захват лямбды — [this]
323 Если (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row))
325   Возвращает OnItemDoubleClickedDelegate.Execute(AssetViewItem)
```

<a id="sym-237010"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateAssetPreview

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 331 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateAssetPreview()
```

AST · строки 331–338

```
333 Записывает в AssetPreviewWidget значение SNew(STedsAssetPreviewWidget)
335 Вызывает BindAssetPreviewColumns()
337 Вызывает UpdateAssetPreviewTargetRow()
```

<a id="sym-237011"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindAssetPreviewColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 340 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindAssetPreviewColumns()
```

AST · строки 340–356

```
342 Если (!AssetPreviewWidget.IsValid())
344   Завершает вызов без значения
347 Объявляет — UE::Editor::DataStorage::RowHandle AssetPreviewRowHandle = AssetPreviewWidget->GetWidgetRowHandle();
348 Если (FWidgetContextMenuColumn* ContextMenuColumn = DataStorage->GetColumn<FWidgetContextMenuColumn>(AssetPreviewRowHandle))
350   Записывает в ContextMenuColumn->OnContextMenuOpening значение MakeShared<FOnContextMenuOpening>()
351   Вызывает ContextMenuColumn->OnContextMenuOpening->BindLambda([this]() { return OnContextMenuOpenedDelegate.Execute(); })
```

<a id="sym-237012"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindAssetPreviewColumns::__anoncbc7ec250d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 352 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindAssetPreviewColumns::__anoncbc7ec250d02()
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — [this]
353 Возвращает OnContextMenuOpenedDelegate.Execute()
```

<a id="sym-237013"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateAssetPreviewTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 358 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateAssetPreviewTargetRow() const
```

AST · строки 358–381

```
360 Если (AssetPreviewWidget.IsValid())
362   Объявляет — TArray<FTedsRowHandle> SelectedItems;
363   Вызывает TableViewer->ForEachSelectedRow([this, &SelectedItems](RowHandle InRow) { SelectedItems.Add(FTedsRowHandle(InRow)); })
368   Если (SelectedItems.Num())
370     Вызывает AssetPreviewWidget->SetTargetRow(SelectedItems.Last())
372   Иначе
375     Вызывает AssetPreviewWidget->SetTargetRow(InvalidRowHandle)
379   Вызывает AssetPreviewWidget->ReconstructTedsWidget()
```

<a id="sym-237014"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateAssetPreviewTargetRow::__anoncbc7ec250e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 364 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateAssetPreviewTargetRow::__anoncbc7ec250e02(RowHandle InRow)
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [this, &SelectedItems]
365 Вызывает SelectedItems.Add(FTedsRowHandle(InRow))
```

<a id="sym-237015"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewTypeNameHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 383 · function

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewTypeNameHeight() const
```

AST · строки 383–390

```
385 Если (CurrentThumbnailSize == EThumbnailSize::Tiny)
387   Возвращает 0.f
389 Возвращает TedsTileViewTypeNameHeight
```

<a id="sym-237016"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSizeValue

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 392 · function

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSizeValue() const
```

AST · строки 392–395

```
394 Возвращает ThumbnailSizeValue
```

<a id="sym-237017"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 397 · function

```
EThumbnailSize UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSize() const
```

AST · строки 397–400

```
399 Возвращает CurrentThumbnailSize
```

<a id="sym-237018"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemWidth

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 402 · function

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemWidth() const
```

AST · строки 402–405

```
404 Возвращает GetThumbnailSizeValue() + TedsTileViewWidthPadding
```

<a id="sym-237019"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 407 · function

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemHeight() const
```

AST · строки 407–410

```
409 Возвращает GetThumbnailSizeValue() + GetTileViewTypeNameHeight() + TedsTileViewHeightPadding
```

<a id="sym-237020"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 412 · function

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemHeight() const
```

Возвращает результат GetThumbnailSizeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает GetThumbnailSizeValue()
```

<a id="sym-237021"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemPadding

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 417 · function

```
FMargin UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemPadding() const
```

AST · строки 417–420

```
419 Возвращает GetThumbnailSize() >= EThumbnailSize::Large? FMargin(0.f, TedsListViewHeightPadding) : FMargin(0.f)
```

<a id="sym-237022"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateThumbnailSize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 422 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateThumbnailSize() const
```

AST · строки 422–431

```
424 Если (TableViewer.IsValid())
426   Если (FThumbnailSizeColumn_Experimental* ThumbnailSizeColumn = DataStorage->GetColumn<FThumbnailSizeColumn_Experimental>(TableViewer->GetWidgetRowHandle()))
428     Записывает в ThumbnailSizeColumn->ThumbnailSize значение GetThumbnailSize()
```

<a id="sym-237023"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateSizeValue

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 433 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateSizeValue() const
```

AST · строки 433–442

```
435 Если (TableViewer.IsValid())
437   Если (FSizeValueColumn_Experimental* SizeValueColumn = DataStorage->GetColumn<FSizeValueColumn_Experimental>(TableViewer->GetWidgetRowHandle()))
439     Записывает в SizeValueColumn->SizeValue значение GetThumbnailSizeValue()
```

<a id="sym-237024"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateEditMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 444 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateEditMode() const
```

AST · строки 444–453

```
446 Если (TableViewer.IsValid())
448   Если (FThumbnailEditModeColumn_Experimental* ContentBrowserSettingsColumn = DataStorage->GetColumn<FThumbnailEditModeColumn_Experimental>(TableViewer->GetWidgetRowHandle()))
450     Записывает в ContentBrowserSettingsColumn->IsEditModeToggled значение IsThumbnailEditMode
```

<a id="sym-237025"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 455 · function

```
FName UE::Editor::ContentBrowser::FTestContentSource::GetName()
```

Возвращает результат FName с аргументами "TestContentSource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает FName("TestContentSource")
```

<a id="sym-237026"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 460 · function

```
FText UE::Editor::ContentBrowser::FTestContentSource::GetDisplayName()
```

Возвращает результат LOCTEXT с аргументами "TestContentSource", "Outliner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает LOCTEXT("TestContentSource", "Outliner")
```

<a id="sym-237027"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetIcon

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 465 · function

```
FSlateIcon UE::Editor::ContentBrowser::FTestContentSource::GetIcon()
```

AST · строки 465–468

```
467 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner")
```

<a id="sym-237028"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetAssetViewInitParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 470 · function

```
void UE::Editor::ContentBrowser::FTestContentSource::GetAssetViewInitParams(FTableViewerInitParams & OutInitParams)
```

AST · строки 470–489

```
472 Объявляет — using namespace UE::Editor::DataStorage::Queries;
475 Записывает в OutInitParams.QueryDescription значение Select() .Where() .All<FTypedElementClassTypeInfoColumn>() // The test content source is simply looking at all rows with type info for now .Compile()
481 Записывает в OutInitParams.Columns значение { FTypedElementLabelColumn::StaticStruct(), FTypedElementClassTypeInfoColumn::StaticStruct(), FTedsAlertColumn::StaticStruct(), FTedsChildAlertColumn::StaticStruct() }
486 Записывает в OutInitParams.CellWidgetPurpose значение IUiProvider::FPurposeID(IUiProvider::FPurposeInfo( "SceneOutliner", "Cell", NAME_None).GeneratePurposeID())
```

<a id="sym-237029"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FTedsContentBrowserViewExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 491 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FTedsContentBrowserViewExtender()
```

AST · строки 491–497

```
493 Объявляет — using namespace UE::Editor::DataStorage;
494 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
496 Записывает в RowQueryStack значение MakeShared<QueryStack::FRowArrayNode>()
```

<a id="sym-237030"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 499 · function

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateView(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

AST · строки 499–533

```
501 Выбор ветви — switch (static_cast<ETableViewerMode>(TableViewerMode))
503   Ветка ETableViewerMode::List
504     Вызывает CreateListView()
505     Выходит из ближайшего цикла или switch — break;
507   Ветка ETableViewerMode::Tile
508     Вызывает CreateTileView()
509     Выходит из ближайшего цикла или switch — break;
511   Ветка default
512     Вызывает CreateListView()
515 Вызывает CreateAssetPreview()
517 Вызывает RefreshRows(InItemsSource)
519 Возвращает SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Resizable(true) [ TableViewer->AsWidget() ] + SSplitter::Slot() .Resizable(true) [ AssetPreviewWidget.ToSharedRef() ]
```

<a id="sym-237031"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemListChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 535 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemListChanged(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

Передаёт управление RefreshRows с аргументами InItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 535–539

```
538 Вызывает RefreshRows(InItemsSource)
```

<a id="sym-237032"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetSelectedItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 541 · function

```
TArray<TSharedPtr<FAssetViewItem>> UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetSelectedItems()
```

AST · строки 541–555

```
544 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedItems;
546 Вызывает TableViewer->ForEachSelectedRow([this, &SelectedItems](RowHandle Row) { if(TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row)) { SelectedItems.Add(AssetViewItem); } })
554 Возвращает SelectedItems
```

<a id="sym-237033"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetSelectedItems::__anoncbc7ec250f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 547 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetSelectedItems::__anoncbc7ec250f02(RowHandle Row)
```

Лямбда AST · строки 547–552

```
546 Захват лямбды — [this, &SelectedItems]
548 Если (TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row))
550   Вызывает SelectedItems.Add(AssetViewItem)
```

<a id="sym-237034"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 557 · function

```
IContentBrowserViewExtender::FOnSelectionChanged & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnSelectionChanged()
```

Границы Ctags · строки 557–560

```
559 Возвращает OnSelectionChangedDelegate
```

<a id="sym-237035"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnContextMenuOpened

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 562 · function

```
FOnContextMenuOpening & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnContextMenuOpened()
```

Границы Ctags · строки 562–565

```
564 Возвращает OnContextMenuOpenedDelegate
```

<a id="sym-237036"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemScrolledIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 567 · function

```
IContentBrowserViewExtender::FOnItemScrolledIntoView & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemScrolledIntoView()
```

Границы Ctags · строки 567–570

```
569 Возвращает OnItemScrolledIntoViewDelegate
```

<a id="sym-237037"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemDoubleClicked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 572 · function

```
IContentBrowserViewExtender::FOnMouseButtonClick & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemDoubleClicked()
```

Границы Ctags · строки 572–575

```
574 Возвращает OnItemDoubleClickedDelegate
```

<a id="sym-237038"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 577 · function

```
FText UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewDisplayName()
```

Возвращает результат LOCTEXT с аргументами "TedsCBViewName", "TEDS Table View". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает LOCTEXT("TedsCBViewName", "TEDS Table View")
```

<a id="sym-237039"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewTooltipText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 582 · function

```
FText UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewTooltipText()
```

Возвращает результат LOCTEXT с аргументами "TedsCBViewTooltip", "A table viewer populated using TEDS UI and the asset registry data in TEDS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает LOCTEXT("TedsCBViewTooltip", "A table viewer populated using TEDS UI and the asset registry data in TEDS")
```

<a id="sym-237040"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FocusList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 587 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FocusList()
```

AST · строки 587–591

```
590 Вызывает FSlateApplication::Get().SetKeyboardFocus(TableViewer->AsWidget(), EFocusCause::SetDirectly)
```

<a id="sym-237041"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 593 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::SetSelection(const TSharedPtr<FAssetViewItem> & Item,bool bSelected,const ESelectInfo::Type SelectInfo)
```

AST · строки 593–609

```
595 Объявляет — RowHandle Row = GetRowFromAssetViewItem(Item);
597 Если (DataStorage->IsRowAssigned(Row))
603   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, Row, bSelected, SelectInfo](float) { TableViewer->SetSelection(Row, bSelected, SelectInfo); return false; }))
```

<a id="sym-237042"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::SetSelection::__anoncbc7ec251002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 604 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::SetSelection::__anoncbc7ec251002(float)
```

Лямбда AST · строки 604–607

```
603 Захват лямбды — [this, Row, bSelected, SelectInfo]
605 Вызывает TableViewer->SetSelection(Row, bSelected, SelectInfo)
606 Возвращает false
```

<a id="sym-237043"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RequestScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 611 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RequestScrollIntoView(const TSharedPtr<FAssetViewItem> & Item)
```

AST · строки 611–626

```
613 Объявляет — RowHandle Row = GetRowFromAssetViewItem(Item);
615 Если (DataStorage->IsRowAssigned(Row))
620   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, Row](float) { TableViewer->ScrollIntoView(Row); return false; }))
```

<a id="sym-237044"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RequestScrollIntoView::__anoncbc7ec251102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 621 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RequestScrollIntoView::__anoncbc7ec251102(float)
```

Лямбда AST · строки 621–624

```
620 Захват лямбды — [this, Row]
622 Вызывает TableViewer->ScrollIntoView(Row)
623 Возвращает false
```

<a id="sym-237045"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 628 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::ClearSelection()
```

Передаёт управление TableViewer->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает TableViewer->ClearSelection()
```

<a id="sym-237046"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::IsRightClickScrolling

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 633 · function

```
bool UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::IsRightClickScrolling()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 633–637

```
636 Возвращает false
```

<a id="sym-237047"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 640 · prototype

```
IMPLEMENT_MODULE(UE::Editor::ContentBrowser::FTedsContentBrowserModule,TedsContentBrowser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-237048"></a>

## UE::Editor::ContentBrowser::FTestContentSource::~FTestContentSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 34 · prototype

```
UE::Editor::ContentBrowser::FTestContentSource::~FTestContentSource()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237049"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 36 · prototype

```
FName UE::Editor::ContentBrowser::FTestContentSource::GetName()
```

[Разбор связанной реализации](symbols-0238.md#sym-237025)

<a id="sym-237050"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 37 · prototype

```
FText UE::Editor::ContentBrowser::FTestContentSource::GetDisplayName()
```

[Разбор связанной реализации](symbols-0238.md#sym-237026)

<a id="sym-237051"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetIcon

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 38 · prototype

```
FSlateIcon UE::Editor::ContentBrowser::FTestContentSource::GetIcon()
```

[Разбор связанной реализации](symbols-0238.md#sym-237027)

<a id="sym-237052"></a>

## UE::Editor::ContentBrowser::FTestContentSource::GetAssetViewInitParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 39 · prototype

```
void UE::Editor::ContentBrowser::FTestContentSource::GetAssetViewInitParams(FTableViewerInitParams & OutInitParams)
```

[Разбор связанной реализации](symbols-0238.md#sym-237028)

<a id="sym-237053"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FTedsContentBrowserViewExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 47 · prototype

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FTedsContentBrowserViewExtender()
```

[Разбор связанной реализации](symbols-0238.md#sym-237029)

<a id="sym-237054"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateView(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

[Разбор связанной реализации](symbols-0238.md#sym-237030)

Комментарий исходника

```
IContentBrowserViewExtender interface
```

<a id="sym-237055"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetSelectedItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 51 · prototype

```
TArray<TSharedPtr<FAssetViewItem>> UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetSelectedItems()
```

[Разбор связанной реализации](symbols-0238.md#sym-237032)

<a id="sym-237056"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 52 · prototype

```
FOnSelectionChanged & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0238.md#sym-237034)

<a id="sym-237057"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnContextMenuOpened

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 53 · prototype

```
FOnContextMenuOpening & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnContextMenuOpened()
```

[Разбор связанной реализации](symbols-0238.md#sym-237035)

<a id="sym-237058"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemScrolledIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 54 · prototype

```
FOnItemScrolledIntoView & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemScrolledIntoView()
```

[Разбор связанной реализации](symbols-0238.md#sym-237036)

<a id="sym-237059"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemDoubleClicked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 55 · prototype

```
FOnMouseButtonClick & UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-0238.md#sym-237037)

<a id="sym-237060"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 56 · prototype

```
FText UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewDisplayName()
```

[Разбор связанной реализации](symbols-0238.md#sym-237038)

<a id="sym-237061"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewTooltipText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 57 · prototype

```
FText UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetViewTooltipText()
```

[Разбор связанной реализации](symbols-0238.md#sym-237039)

<a id="sym-237062"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FocusList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 58 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::FocusList()
```

[Разбор связанной реализации](symbols-0238.md#sym-237040)

<a id="sym-237063"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 59 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::SetSelection(const TSharedPtr<FAssetViewItem> & Item,bool bSelected,const ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0238.md#sym-237041)

<a id="sym-237064"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RequestScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 60 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RequestScrollIntoView(const TSharedPtr<FAssetViewItem> & Item)
```

[Разбор связанной реализации](symbols-0238.md#sym-237043)

<a id="sym-237065"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 61 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::ClearSelection()
```

[Разбор связанной реализации](symbols-0238.md#sym-237045)

<a id="sym-237066"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::IsRightClickScrolling

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 62 · prototype

```
bool UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::IsRightClickScrolling()
```

[Разбор связанной реализации](symbols-0238.md#sym-237046)

<a id="sym-237067"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemListChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 63 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::OnItemListChanged(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

[Разбор связанной реализации](symbols-0238.md#sym-237031)

<a id="sym-237068"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RefreshRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 67 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RefreshRows(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

[Разбор связанной реализации](symbols-0237.md#sym-236994)

Комментарий исходника

```
Refresh the rows in the current view by syncing the the items source
```

<a id="sym-237069"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::AddRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 70 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::AddRow(const TSharedPtr<FAssetViewItem> & Item)
```

[Разбор связанной реализации](symbols-0237.md#sym-236995)

Комментарий исходника

```
Add a single row to the table viewer
```

<a id="sym-237070"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetAssetViewItemFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 73 · prototype

```
TSharedPtr<FAssetViewItem> UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetAssetViewItemFromRow(DataStorage::RowHandle Row)
```

Комментарий исходника

```
Get the internal FAssetViewItem from a row handle
```

<a id="sym-237071"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetRowFromAssetViewItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 75 · prototype

```
DataStorage::RowHandle UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetRowFromAssetViewItem(const TSharedPtr<FAssetViewItem> & Item)
```

[Разбор связанной реализации](symbols-0237.md#sym-236997)

<a id="sym-237072"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 79 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView()
```

[Разбор связанной реализации](symbols-0237.md#sym-236998)

Комментарий исходника

```
Update the table viewer used by the integration to use a list view
```

<a id="sym-237073"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 82 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateTileView()
```

[Разбор связанной реализации](symbols-0238.md#sym-237002)

Комментарий исходника

```
Update the table viewer used by the integration to use a tile view
```

<a id="sym-237074"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 85 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindViewColumns()
```

[Разбор связанной реализации](symbols-0238.md#sym-237006)

Комментарий исходника

```
Bind the table viewer's columns to CB delegates
```

<a id="sym-237075"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateAssetPreview

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 88 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateAssetPreview()
```

[Разбор связанной реализации](symbols-0238.md#sym-237010)

Комментарий исходника

```
Create the asset preview widget
```

<a id="sym-237076"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindAssetPreviewColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 91 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::BindAssetPreviewColumns()
```

[Разбор связанной реализации](symbols-0238.md#sym-237011)

Комментарий исходника

```
Bind the AssetPreview columns to CB delegates
```

<a id="sym-237077"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateAssetPreviewTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 94 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateAssetPreviewTargetRow() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237013)

Комментарий исходника

```
Update the AssetPreview Target Row
```

<a id="sym-237078"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewTypeNameHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 98 · prototype

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewTypeNameHeight() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237015)

Комментарий исходника

```
Get the name area total height
```

<a id="sym-237079"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSizeValue

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 101 · prototype

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSizeValue() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237016)

Комментарий исходника

```
Get the thumbnail size value
```

<a id="sym-237080"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 104 · prototype

```
EThumbnailSize UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetThumbnailSize() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237017)

Комментарий исходника

```
Get the thumbnail size
```

<a id="sym-237081"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemWidth

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 107 · prototype

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemWidth() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237018)

Комментарий исходника

```
Get the tile item width
```

<a id="sym-237082"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 110 · prototype

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetTileViewItemHeight() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237019)

Комментарий исходника

```
Get the tile item height
```

<a id="sym-237083"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 113 · prototype

```
float UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemHeight() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237020)

Комментарий исходника

```
Get the list item height
```

<a id="sym-237084"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemPadding

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 116 · prototype

```
FMargin UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetListViewItemPadding() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237021)

Комментарий исходника

```
Get the list item padding
```

<a id="sym-237085"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateThumbnailSize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 119 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateThumbnailSize() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237022)

Комментарий исходника

```
Update the thumbnail size of the Tile/Column view and broadcast the event
```

<a id="sym-237086"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateSizeValue

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 122 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateSizeValue() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237023)

Комментарий исходника

```
Update the size value of the Tile/Column view and broadcast the event
```

<a id="sym-237087"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateEditMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 125 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::UpdateEditMode() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237024)

Комментарий исходника

```
Update the EditMode value of the Tile view and broadcast the event
```

<a id="sym-237088"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::FTedsContentBrowserModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 182 · prototype

```
UE::Editor::ContentBrowser::FTedsContentBrowserModule::FTedsContentBrowserModule()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237089"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::CreateContentBrowserViewExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 184 · prototype

```
TSharedPtr<IContentBrowserViewExtender> UE::Editor::ContentBrowser::FTedsContentBrowserModule::CreateContentBrowserViewExtender()
```

[Разбор связанной реализации](symbols-0237.md#sym-236987)

<a id="sym-237090"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::RegisterTestContentSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 186 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::RegisterTestContentSource()
```

[Разбор связанной реализации](symbols-0237.md#sym-236989)

<a id="sym-237091"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::UnregisterTestContentSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 187 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::UnregisterTestContentSource()
```

[Разбор связанной реализации](symbols-0237.md#sym-236991)

<a id="sym-237092"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 190 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236992)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-237093"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.h, строка 191 · prototype

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236993)

<a id="sym-237094"></a>

## Purpose::GetPurposeNamespace

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 37 · function

```
FName Purpose::GetPurposeNamespace()
```

AST · строки 37–40

```
39 Возвращает WidgetPurposeNamespace
```

<a id="sym-237095"></a>

## Purpose::GetPurposeName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 42 · function

```
FName Purpose::GetPurposeName()
```

AST · строки 42–45

```
44 Возвращает WidgetPurposeName
```

<a id="sym-237096"></a>

## UContentBrowserTileViewWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 48 · function

```
void UContentBrowserTileViewWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 48–55

```
50 Объявляет — using namespace UE::Editor::DataStorage::Queries;
51 Вызывает DataStorageUi.RegisterWidgetPurpose( IUiProvider::FPurposeInfo(Purpose::GetPurposeNamespace(), Purpose::GetPurposeName(), NAME_None, IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("ContentBrowserTileViewWidget_PurposeDescription", "Widget that display a Tile in the Content Browser")))
```

<a id="sym-237097"></a>

## UContentBrowserTileViewWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 57 · function

```
void UContentBrowserTileViewWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 57–64

```
60 Объявляет — using namespace UE::Editor::DataStorage::Queries;
61 Вызывает DataStorageUi.RegisterWidgetFactory<FContentBrowserTileViewWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo(Purpose::GetPurposeNamespace(), Purpose::GetPurposeName(), NAME_None).GeneratePurposeID()), TColumn<FAssetTag>() || TColumn<FFolderTag>())
```

<a id="sym-237098"></a>

## FContentBrowserTileViewWidgetConstructor::FContentBrowserTileViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 66 · function

```
FContentBrowserTileViewWidgetConstructor::FContentBrowserTileViewWidgetConstructor()
```

AST · строки 66–69

```
67 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
68 Пустое тело функции.
```

<a id="sym-237099"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 71 · function

```
TSharedPtr<SWidget> FContentBrowserTileViewWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 71–263

```
76 Объявляет — using namespace UE::Editor::DataStorage;
78 Если (DataStorage->IsRowAvailable(TargetRow))
80   Объявляет — FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage);
81   Объявляет — FAttributeBinder RowBinder(TargetRow, DataStorage);
83   Объявляет — const RowHandle ParentWidgetRowHandle = TableViewerUtils::GetTableViewerUiRow(DataStorage, WidgetRow);
85   Объявляет — FAttributeBinder ParentWidgetRowBinder(ParentWidgetRowHandle, DataStorage);
87   Объявляет — constexpr float BorderPadding = 1.f;
88   Объявляет — constexpr float ShadowLeftTopPadding = 3.f;
89   Объявляет — constexpr float ShadowRightBotPadding = 4.f;
90   Объявляет — constexpr float ThumbnailBorderPadding = 0.f;
91   Объявляет — constexpr float NameAreaBoxLeftRightBotPadding = 4.f;
92   Объявляет — constexpr float NameAreaBoxTopPadding = 6.f;
93   Объявляет — constexpr float ClassNameMaxHeight = 14.f;
94   Объявляет — const FName ItemShadowBorderName = FName(TEXT("ContentBrowser.AssetTileItem.DropShadow"));
95   Объявляет — bool bIsAsset = DataStorage->HasColumns<FAssetTag>(TargetRow);
98   Объявляет — TSharedPtr<SBox> TileItem = SNew(SBox) .Padding(FMargin(BorderPadding, BorderPadding, 0.f, 1.f));
101   Объявляет — FTedsTileViewCommonArguments TedsTileViewCommonArguments { .DataStorage = DataStorage, .DataStorageUi = DataStorageUi, .TargetRow = TargetRow, .WidgetRow = WidgetRow, .ParentWidgetRowHandle = ParentWidgetRowHandle, .bIsAsset = bIsAsset, .ThumbnailWidget = SNullWidget::NullWidget, .TileItem = TileItem };
114   Объявляет — RowHandle OutThumbnailWidgetRowHandle;
115   Объявляет — TSharedPtr<SWidget> ThumbnailWidget = CreateThumbnailWidget(TedsTileViewCommonArguments, OutThumbnailWidgetRowHandle);
116   Если (!ThumbnailWidget.IsValid())
118     Записывает в ThumbnailWidget значение SNullWidget::NullWidget
120   Иначе
122     Объявляет — FAttributeBinder ThumbnailWidgetBinder(OutThumbnailWidgetRowHandle, DataStorage);
123     Вызывает TileItem->SetToolTip(ThumbnailWidgetBinder.BindData(&FLocalWidgetTooltipColumn_Experimental::Tooltip))
127   Объявляет — RowHandle OutItemTypeWidgetRowHandle;
128   Объявляет — TSharedPtr<SWidget> ItemTypeWidget = CreateItemTypeWidget(TedsTileViewCommonArguments, OutItemTypeWidgetRowHandle);
129   Если (!ItemTypeWidget.IsValid())
131     Записывает в ItemTypeWidget значение SNullWidget::NullWidget
134   Записывает в TedsTileViewCommonArguments.ThumbnailWidget значение ThumbnailWidget
136   Вызывает TileItem->SetContent( SNew(SBorder) .Padding(FMargin(ShadowLeftTopPadding, ShadowLeftTopPadding, ShadowRightBotPadding, ShadowRightBotPadding)) .BorderImage_Lambda([this, ItemShadowBorderName, TedsTileViewCommonArguments] () { if (TedsTileViewCommonArguments.bIsAsset) { return FAppStyle::GetBrush(ItemShadowBorderName); } return GetFolderBackgroundShadowImage(TedsTileViewCommonArguments); }) [ SNew(SBorder) .Padding(ThumbnailBorderPadding) .BorderImage_Lambda([this, TedsTileViewCommonArguments] () { if (TedsTileViewCommonArguments.bIsAsset) { return GetNameAreaBackgroundImage(TedsTileViewCommonArguments); } return GetFolderBackgroundImage(TedsTileViewCommonArguments); }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) //Thumbnail + SOverlay::Slot() .Padding(bIsAsset ? 0.f : FMargin(2.f, 2.f, 2.f, 2.f)) [ SNew(SBorder) .Padding(0.f) .BorderImage_Lambda([this, TedsTileViewCommonArguments] (){ return GetFolderSlotBorder(TedsTileViewCommonArguments); }) [ ThumbnailWidget.ToSharedRef() ] ] // Overlay name for tiny folders + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.f, 0.f) [ SNew(SBorder) .Padding(4.f, 2.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.AssetTileItem.TinyFolderTextBorder")) .Visibility(ParentWidgetRowBinder.BindData(&FThumbnailSizeColumn_Experimental::ThumbnailSize, [bIsAsset] (EThumbnailSize InThumbnailSize) { return !bIsAsset && InThumbnailSize == EThumbnailSize::Tiny ? EVisibility::Visible : EVisibility::Collapsed; })) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(RowBinder.BindData(&FAssetNameColumn::Name, [] (FName InName) { return FText::FromString(TedsAssetDataHelper::RemoveSlashFromStart(InName.ToString())); })) ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBox) .Padding(FMargin(NameAreaBoxLeftRightBotPadding, NameAreaBoxTopPadding, NameAreaBoxLeftRightBotPadding, NameAreaBoxLeftRightBotPadding)) .Visibility(ParentWidgetRowBinder.BindData(&FThumbnailSizeColumn_Experimental::ThumbnailSize, [] (EThumbnailSize InThumbnailSize) { return InThumbnailSize == EThumbnailSize::Tiny ? EVisibility::Collapsed : EVisibility::Visible; })) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(!bIsAsset ? HAlign_Center : HAlign_Fill) [ SNew(SBox) .VAlign(VAlign_Top) .HeightOverride(GetNameAreaMaxDesiredHeight()) [ SNew(SInlineEditableTextBlock) .Font(GetThumbnailFont()) .Text(RowBinder.BindData(&FAssetNameColumn::Name, [] (FName InName) { return FText::FromString(TedsAssetDataHelper::RemoveSlashFromStart(InName.ToString())); })) // TODO: Renaming logic for later, this should be synced between the actual AssetData and TEDS // .OnBeginTextEdit() // .OnTextCommitted() // .OnVerifyTextChanged() // .HighlightText(InArgs._HighlightText) .IsSelected(WidgetRowBinder.BindEvent(&FExternalWidgetExclusiveSelectionColumn::IsSelectedExclusively)) // TODO: need to check if in EditMode if valid if temporary and if can be renamed, for now true by default need to be changed when the rename logic is ready .IsReadOnly(true) // TODO: CB TileView instead of setting this to true is updating this on the tick only when needed, see: SAssetViewItem::Tick .AutoWrapNonEditText(true) .LineBreakPolicy(FBreakIterator::CreateCamelCaseBreakIterator()) .OverflowPolicy(ETextOverflowPolicy::MultilineEllipsis) .ColorAndOpacity_Lambda([this, TedsTileViewCommonArguments] () { return GetNameAreaTextColor(TedsTileViewCommonArguments); }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(ClassNameMaxHeight) .VAlign(VAlign_Bottom) [ ItemTypeWidget.ToSharedRef() ] ] ] ] ] ] )
259   Возвращает TileItem
262 Возвращает SNullWidget::NullWidget
262 Операция — ;
```

<a id="sym-237100"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 140 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20102()
```

Лямбда AST · строки 140–146

```
139 Захват лямбды — [this, ItemShadowBorderName, TedsTileViewCommonArguments]
141 Если (TedsTileViewCommonArguments.bIsAsset)
143   Возвращает FAppStyle::GetBrush(ItemShadowBorderName)
145 Возвращает GetFolderBackgroundShadowImage(TedsTileViewCommonArguments)
```

<a id="sym-237101"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 151 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20202()
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — [this, TedsTileViewCommonArguments]
152 Если (TedsTileViewCommonArguments.bIsAsset)
154   Возвращает GetNameAreaBackgroundImage(TedsTileViewCommonArguments)
156 Возвращает GetFolderBackgroundImage(TedsTileViewCommonArguments)
```

<a id="sym-237102"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 172 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20302()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [this, TedsTileViewCommonArguments]
172 Возвращает GetFolderSlotBorder(TedsTileViewCommonArguments)
```

<a id="sym-237103"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 188 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20402(EThumbnailSize InThumbnailSize)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [bIsAsset]
189 Возвращает !bIsAsset && InThumbnailSize == EThumbnailSize::Tiny ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-237104"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 196 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20502(FName InName)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Возвращает FText::FromString(TedsAssetDataHelper::RemoveSlashFromStart(InName.ToString()))
```

<a id="sym-237105"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 209 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20602(EThumbnailSize InThumbnailSize)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — []
210 Возвращает InThumbnailSize == EThumbnailSize::Tiny ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-237106"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 224 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20702(FName InName)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — []
225 Возвращает FText::FromString(TedsAssetDataHelper::RemoveSlashFromStart(InName.ToString()))
```

<a id="sym-237107"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 239 · function

```
FContentBrowserTileViewWidgetConstructor::CreateWidget::__anonf53b69a20802()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this, TedsTileViewCommonArguments]
239 Возвращает GetNameAreaTextColor(TedsTileViewCommonArguments)
```

<a id="sym-237108"></a>

## FContentBrowserTileViewWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 265 · function

```
TConstArrayView<const UScriptStruct * > FContentBrowserTileViewWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 265–269

```
267 Объявляет — static UE::Editor::DataStorage::TTypedElementColumnTypeList<FSizeValueColumn_Experimental, FThumbnailSizeColumn_Experimental> Columns;
268 Возвращает Columns
```

<a id="sym-237109"></a>

## FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundShadowImage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 271 · function

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundShadowImage(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 271–292

```
273 Если (!InTedsTileViewCommonArguments.DataStorage)
275   Возвращает FStyleDefaults::GetNoBrush()
278 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
280 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
282 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
283 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver*/;
285 Если (bIsSelected || bIsHoveredOrDraggedOver)
287   Объявляет — static const FName DropShadowName("ContentBrowser.AssetTileItem.DropShadow");
288   Возвращает FAppStyle::Get().GetBrush(DropShadowName)
291 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-237110"></a>

## FContentBrowserTileViewWidgetConstructor::GetFolderSlotBorder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 294 · function

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetFolderSlotBorder(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 294–315

```
296 Если (!InTedsTileViewCommonArguments.DataStorage)
298   Возвращает FStyleDefaults::GetNoBrush()
301 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
303 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
305 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
306 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver*/;
308 Если (bIsSelected || bIsHoveredOrDraggedOver)
310   Объявляет — static const FLazyName SelectedOrHovered("ContentBrowser.AssetTileItem.FolderAreaBackground");
311   Возвращает FAppStyle::Get().GetBrush(SelectedOrHovered)
314 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-237111"></a>

## FContentBrowserTileViewWidgetConstructor::GetNameAreaBackgroundImage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 317 · function

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetNameAreaBackgroundImage(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 317–361

```
319 Если (!InTedsTileViewCommonArguments.DataStorage)
321   Возвращает FStyleDefaults::GetNoBrush()
324 Если (const FThumbnailSizeColumn_Experimental* ThumbnailSizeColumn = InTedsTileViewCommonArguments.DataStorage->GetColumn<FThumbnailSizeColumn_Experimental>(InTedsTileViewCommonArguments.ParentWidgetRowHandle))
326   Если (ThumbnailSizeColumn->ThumbnailSize == EThumbnailSize::Tiny)
328     Возвращает FStyleDefaults::GetNoBrush()
332 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
334 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
336 Объявляет — const static FLazyName SelectedHover = "ContentBrowser.AssetTileItem.AssetContentSelectedHoverBackground";
337 Объявляет — const static FLazyName Selected = "ContentBrowser.AssetTileItem.AssetContentSelectedBackground";
338 Объявляет — const static FLazyName Hovered = "ContentBrowser.AssetTileItem.AssetContentHoverBackground";
339 Объявляет — const static FLazyName Normal = "ContentBrowser.AssetTileItem.AssetContent";
341 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
343 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver || (InThumbnailWidget.IsValid() && InThumbnailWidget->IsHovered())*/;
344 Если (bIsSelected && bIsHoveredOrDraggedOver)
346   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
348 Иначе
348   Если (bIsSelected)
350     Возвращает FAppStyle::Get().GetBrush(Selected)
352   Иначе
352     Если (bIsHoveredOrDraggedOver && InTedsTileViewCommonArguments.bIsAsset)
354       Возвращает FAppStyle::Get().GetBrush(Hovered)
356     Иначе
356       Если (InTedsTileViewCommonArguments.bIsAsset)
358         Возвращает FAppStyle::Get().GetBrush(Normal)
360 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-237112"></a>

## FContentBrowserTileViewWidgetConstructor::GetThumbnailFont

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 363 · function

```
FSlateFontInfo FContentBrowserTileViewWidgetConstructor::GetThumbnailFont() const
```

AST · строки 363–367

```
365 Объявляет — const static FLazyName RegularFont("ContentBrowser.AssetTileViewNameFont");
366 Возвращает FAppStyle::GetFontStyle(RegularFont)
```

<a id="sym-237113"></a>

## FContentBrowserTileViewWidgetConstructor::GetNameAreaTextColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 369 · function

```
FSlateColor FContentBrowserTileViewWidgetConstructor::GetNameAreaTextColor(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 369–389

```
371 Если (!InTedsTileViewCommonArguments.DataStorage)
373   Возвращает FSlateColor::UseForeground()
376 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
378 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
380 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
382 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver || (InThumbnailWidget.IsValid() && InThumbnailWidget->IsHovered())*/;
383 Если (bIsSelected || bIsHoveredOrDraggedOver)
385   Возвращает FStyleColors::White
388 Возвращает FSlateColor::UseForeground()
```

<a id="sym-237114"></a>

## FContentBrowserTileViewWidgetConstructor::GetAssetThumbnailBorderOverride

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 391 · function

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetAssetThumbnailBorderOverride(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 391–427

```
393 Если (!InTedsTileViewCommonArguments.DataStorage)
395   Возвращает FAppStyle::GetNoBrush()
398 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
400 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
402 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
404 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver || (InThumbnailWidget.IsValid() && InThumbnailWidget->IsHovered())*/;
405 Если (bIsSelected && bIsHoveredOrDraggedOver)
407   Объявляет — static const FLazyName SelectedHover("ContentBrowser.AssetTileItem.AssetBorderSelectedHoverBackground");
408   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
410 Иначе
410   Если (bIsSelected)
412     Объявляет — static const FLazyName Selected("ContentBrowser.AssetTileItem.AssetBorderSelectedBackground");
413     Возвращает FAppStyle::Get().GetBrush(Selected)
415   Иначе
415     Если (bIsHoveredOrDraggedOver && InTedsTileViewCommonArguments.bIsAsset)
417       Объявляет — static const FLazyName Hovered("ContentBrowser.AssetTileItem.AssetBorderHoverBackground");
418       Возвращает FAppStyle::Get().GetBrush(Hovered)
420     Иначе
420       Если (InTedsTileViewCommonArguments.bIsAsset)
422         Объявляет — static const FLazyName Normal("AssetThumbnail.AssetBorder");
423         Возвращает FAppStyle::Get().GetBrush(Normal)
426 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-237115"></a>

## FContentBrowserTileViewWidgetConstructor::GetNameAreaMaxDesiredHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 429 · function

```
FOptionalSize FContentBrowserTileViewWidgetConstructor::GetNameAreaMaxDesiredHeight() const
```

AST · строки 429–433

```
431 Объявляет — constexpr int32 MaxHeightNameArea = 42;
432 Возвращает MaxHeightNameArea
```

<a id="sym-237116"></a>

## FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 435 · function

```
EVisibility FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelVisibility(bool bIsAsset) const
```

AST · строки 435–438

```
437 Возвращает !bIsAsset ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-237117"></a>

## FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelTextColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 440 · function

```
FSlateColor FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelTextColor(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 440–460

```
442 Если (!InTedsTileViewCommonArguments.DataStorage)
444   Возвращает FStyleColors::Hover2
447 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
449 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
451 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
453 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver || (InThumbnailWidget.IsValid() && InThumbnailWidget->IsHovered())*/;
454 Если (bIsSelected || bIsHoveredOrDraggedOver)
456   Возвращает FStyleColors::White
459 Возвращает FStyleColors::Hover2
```

<a id="sym-237118"></a>

## FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundImage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 462 · function

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundImage(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

AST · строки 462–493

```
464 Если (!InTedsTileViewCommonArguments.DataStorage)
466   Возвращает FStyleDefaults::GetNoBrush()
469 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(InTedsTileViewCommonArguments.WidgetRow, InTedsTileViewCommonArguments.DataStorage);
471 Объявляет — FIsSelected IsSelected = WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected);
473 Объявляет — const bool bIsSelected = IsSelected.IsBound() ? IsSelected.Execute() : false;
474 Объявляет — const bool bIsHoveredOrDraggedOver = (InTedsTileViewCommonArguments.TileItem.IsValid() && InTedsTileViewCommonArguments.TileItem->IsHovered()) /*|| bDraggedOver*/;
476 Если (bIsSelected && bIsHoveredOrDraggedOver)
478   Объявляет — static const FName SelectedHoverBackground("ContentBrowser.AssetTileItem.FolderAreaSelectedHoverBackground");
479   Возвращает FAppStyle::Get().GetBrush(SelectedHoverBackground)
481 Иначе
481   Если (bIsSelected)
483     Объявляет — static const FName SelectedBackground("ContentBrowser.AssetTileItem.FolderAreaSelectedBackground");
484     Возвращает FAppStyle::Get().GetBrush(SelectedBackground)
486   Иначе
486     Если (bIsHoveredOrDraggedOver)
488       Объявляет — static const FName HoveredBackground("ContentBrowser.AssetTileItem.FolderAreaHoveredBackground");
489       Возвращает FAppStyle::Get().GetBrush(HoveredBackground)
492 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-237119"></a>

## FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 495 · function

```
TSharedPtr<SWidget> FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget(FTedsTileViewCommonArguments InTedsTileViewCommonArguments,UE::Editor::DataStorage::RowHandle & OutThumbnailWidgetRowHandle) const
```

AST · строки 495–570

```
497 Объявляет — using namespace UE::Editor::DataStorage;
499 Объявляет — IUiProvider::FWidgetConstructorPtr OutThumbnailWidgetConstructorPtr;
501 Объявляет — auto AssignThumbnailWidgetToColumn = [&OutThumbnailWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutThumbnailWidgetConstructorPtr = WidgetConstructor; return false; };
507 Объявляет — UE::Editor::DataStorage::FMetaData ThumbnailMeta;
508 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName(), true)
509 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName(), true)
510 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName(), false)
512 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName(), false)
515 Если (!InTedsTileViewCommonArguments.bIsAsset)
517   Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailSizeOffsetMetaDataName(), -4.f)
519 Объявляет — const FGenericMetaDataView ThumbnailMetaView = FGenericMetaDataView(ThumbnailMeta);
522 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ThumbnailColumns;
523 Вызывает InTedsTileViewCommonArguments.DataStorage->ListColumns(InTedsTileViewCommonArguments.TargetRow, [&ThumbnailColumns](const UScriptStruct& ColumnType) { ThumbnailColumns.Emplace(&ColumnType); return true; })
528 Объявляет — const IUiProvider::FPurposeID ThumbnailPurposeID = IUiProvider::FPurposeInfo("ContentBrowser", "Thumbnail", NAME_None).GeneratePurposeID();
529 Объявляет — const RowHandle ThumbnailPurposeRowHandle = InTedsTileViewCommonArguments.DataStorageUi->FindPurpose(ThumbnailPurposeID);
531 Вызывает InTedsTileViewCommonArguments.DataStorageUi->CreateWidgetConstructors(ThumbnailPurposeRowHandle, IUiProvider::EMatchApproach::LongestMatch, ThumbnailColumns, ThumbnailMetaView, AssignThumbnailWidgetToColumn)
534 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = SNullWidget::NullWidget;
535 Если (OutThumbnailWidgetConstructorPtr)
537   Записывает в OutThumbnailWidgetRowHandle значение InTedsTileViewCommonArguments.DataStorage->AddRow(InTedsTileViewCommonArguments.DataStorage->FindTable(TedsAssetDataHelper::TableView::GetWidgetTableName()))
538   Если (OutThumbnailWidgetRowHandle != InvalidRowHandle)
541     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutThumbnailWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = InTedsTileViewCommonArguments.TargetRow })
544     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutThumbnailWidgetRowHandle, FTableRowParentColumn{ .Parent = InTedsTileViewCommonArguments.ParentWidgetRowHandle })
547     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutThumbnailWidgetRowHandle, FWidgetPaddingColumn_Experimental{ .Padding = InTedsTileViewCommonArguments.bIsAsset ? FMargin(0.f) : FMargin(5.f) })
551     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutThumbnailWidgetRowHandle, FOnGetWidgetSlateBrushColumn_Experimental { .OnGetWidgetSlateBrush = MakeShared<FOnGetWidgetSlateBrush>(FOnGetWidgetSlateBrush::CreateLambda([this, InTedsTileViewCommonArguments] () { return GetAssetThumbnailBorderOverride(InTedsTileViewCommonArguments); })) })
557     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutThumbnailWidgetRowHandle, FLocalWidgetTooltipColumn_Experimental::StaticStruct())
560     Если (FSizeValueColumn_Experimental* TileItemSizeColumn = InTedsTileViewCommonArguments.DataStorage->GetColumn<FSizeValueColumn_Experimental>(InTedsTileViewCommonArguments.WidgetRow))
562       Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutThumbnailWidgetRowHandle, FSizeValueColumn_Experimental{ .SizeValue = TileItemSizeColumn->SizeValue })
565     Записывает в ThumbnailWidget значение InTedsTileViewCommonArguments.DataStorageUi->ConstructWidget(OutThumbnailWidgetRowHandle, *OutThumbnailWidgetConstructorPtr, ThumbnailMetaView)
569 Возвращает ThumbnailWidget
```

<a id="sym-237120"></a>

## FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget::__anonf53b69a20902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 502 · function

```
FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget::__anonf53b69a20902(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 502–505

```
501 Захват лямбды — [&OutThumbnailWidgetConstructorPtr]
503 Записывает в OutThumbnailWidgetConstructorPtr значение WidgetConstructor
504 Возвращает false
```

<a id="sym-237121"></a>

## FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget::__anonf53b69a20a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 524 · function

```
FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget::__anonf53b69a20a02(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 524–527

```
523 Захват лямбды — [&ThumbnailColumns]
525 Вызывает ThumbnailColumns.Emplace(&ColumnType)
526 Возвращает true
```

<a id="sym-237122"></a>

## FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget::__anonf53b69a20b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 553 · function

```
FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget::__anonf53b69a20b02()
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — [this, InTedsTileViewCommonArguments]
553 Возвращает GetAssetThumbnailBorderOverride(InTedsTileViewCommonArguments)
```

<a id="sym-237123"></a>

## FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 572 · function

```
TSharedPtr<SWidget> FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget(FTedsTileViewCommonArguments InTedsTileViewCommonArguments,UE::Editor::DataStorage::RowHandle & OutItemTypeWidgetRowHandle) const
```

AST · строки 572–618

```
574 Объявляет — using namespace UE::Editor::DataStorage;
576 Объявляет — IUiProvider::FWidgetConstructorPtr OutItemTypeWidgetConstructorPtr;
578 Объявляет — auto AssignItemTypeWidgetToColumn = [&OutItemTypeWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutItemTypeWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
584 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ItemTypeColumns = GetItemTypeColumns();
586 Объявляет — const RowHandle DefaultPurposeRowHandle = InTedsTileViewCommonArguments.DataStorageUi->FindPurpose(InTedsTileViewCommonArguments.DataStorageUi->GetGeneralWidgetPurposeID());
587 Вызывает InTedsTileViewCommonArguments.DataStorageUi->CreateWidgetConstructors(DefaultPurposeRowHandle, IUiProvider::EMatchApproach::ExactMatch, ItemTypeColumns, FMetaDataView(), AssignItemTypeWidgetToColumn)
589 Объявляет — TSharedPtr<SWidget> ItemTypeWidget = SNullWidget::NullWidget;
590 Если (OutItemTypeWidgetConstructorPtr)
592   Записывает в OutItemTypeWidgetRowHandle значение InTedsTileViewCommonArguments.DataStorage->AddRow(InTedsTileViewCommonArguments.DataStorage->FindTable(TedsAssetDataHelper::TableView::GetWidgetTableName()))
593   Если (OutItemTypeWidgetRowHandle != InvalidRowHandle)
596     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutItemTypeWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = InTedsTileViewCommonArguments.TargetRow })
599     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutItemTypeWidgetRowHandle, FFontStyleColumn_Experimental{ .FontInfo = FAppStyle::GetFontStyle("ContentBrowser.AssetTileViewClassNameFont") })
602     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutItemTypeWidgetRowHandle, FWidgetVisibilityColumn_Experimental{ .Visibility = GetAssetClassLabelVisibility(InTedsTileViewCommonArguments.bIsAsset) })
605     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutItemTypeWidgetRowHandle, FTextOverflowPolicyColumn_Experimental{ .OverflowPolicy = ETextOverflowPolicy::Ellipsis })
609     Вызывает InTedsTileViewCommonArguments.DataStorage->AddColumn(OutItemTypeWidgetRowHandle, FOnGetWidgetColorAndOpacityColumn_Experimental { .OnGetWidgetColorAndOpacity = MakeShared<FOnGetWidgetColorAndOpacity>(FOnGetWidgetColorAndOpacity::CreateLambda([this, InTedsTileViewCommonArguments] { return GetAssetClassLabelTextColor(InTedsTileViewCommonArguments); })) })
614     Записывает в ItemTypeWidget значение InTedsTileViewCommonArguments.DataStorageUi->ConstructWidget(OutItemTypeWidgetRowHandle, *OutItemTypeWidgetConstructorPtr, FMetaDataView())
617 Возвращает ItemTypeWidget
```

<a id="sym-237124"></a>

## FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget::__anonf53b69a20c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 579 · function

```
FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget::__anonf53b69a20c02(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 579–582

```
578 Захват лямбды — [&OutItemTypeWidgetConstructorPtr]
580 Записывает в OutItemTypeWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
580 Операция — ;
581 Возвращает false
```

<a id="sym-237125"></a>

## FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget::__anonf53b69a20d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 611 · function

```
FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget::__anonf53b69a20d02
```

Лямбда AST · строки 611–611

```
611 Захват лямбды — [this, InTedsTileViewCommonArguments]
611 Возвращает GetAssetClassLabelTextColor(InTedsTileViewCommonArguments)
```

<a id="sym-237126"></a>

## FContentBrowserTileViewWidgetConstructor::GetItemTypeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.cpp, строка 620 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FContentBrowserTileViewWidgetConstructor::GetItemTypeColumns() const
```

AST · строки 620–624

```
622 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> ItemTypeColumns({ TWeakObjectPtr(FAssetClassColumn::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()) });
623 Возвращает ItemTypeColumns
```

<a id="sym-237127"></a>

## Purpose::GetPurposeNamespace

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 22 · prototype

```
FName Purpose::GetPurposeNamespace()
```

[Разбор связанной реализации](symbols-0238.md#sym-237094)

<a id="sym-237128"></a>

## Purpose::GetPurposeName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 23 · prototype

```
FName Purpose::GetPurposeName()
```

[Разбор связанной реализации](symbols-0238.md#sym-237095)

<a id="sym-237129"></a>

## UContentBrowserTileViewWidgetFactory::~UContentBrowserTileViewWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 32 · prototype

```
UContentBrowserTileViewWidgetFactory::~UContentBrowserTileViewWidgetFactory()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237130"></a>

## UContentBrowserTileViewWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 34 · prototype

```
void UContentBrowserTileViewWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237096)

<a id="sym-237131"></a>

## UContentBrowserTileViewWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 36 · prototype

```
void UContentBrowserTileViewWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237097)

<a id="sym-237132"></a>

## FContentBrowserTileViewWidgetConstructor::FContentBrowserTileViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 47 · prototype

```
FContentBrowserTileViewWidgetConstructor::FContentBrowserTileViewWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237098)

<a id="sym-237133"></a>

## FContentBrowserTileViewWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 49 · prototype

```
TSharedPtr<SWidget> FContentBrowserTileViewWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0238.md#sym-237099)

<a id="sym-237134"></a>

## FContentBrowserTileViewWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 56 · prototype

```
TConstArrayView<const UScriptStruct * > FContentBrowserTileViewWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237108)

<a id="sym-237135"></a>

## FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundShadowImage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 74 · prototype

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundShadowImage(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237109)

Комментарий исходника

```
Get the folder shadow image
```

<a id="sym-237136"></a>

## FContentBrowserTileViewWidgetConstructor::GetFolderSlotBorder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 77 · prototype

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetFolderSlotBorder(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237110)

Комментарий исходника

```
Get the folder image slot border
```

<a id="sym-237137"></a>

## FContentBrowserTileViewWidgetConstructor::GetAssetThumbnailBorderOverride

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 80 · prototype

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetAssetThumbnailBorderOverride(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237114)

Комментарий исходника

```
Get the asset thumbnail border to use
```

<a id="sym-237138"></a>

## FContentBrowserTileViewWidgetConstructor::GetNameAreaBackgroundImage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 83 · prototype

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetNameAreaBackgroundImage(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237111)

Комментарий исходника

```
Get the name are background image
```

<a id="sym-237139"></a>

## FContentBrowserTileViewWidgetConstructor::GetThumbnailFont

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 86 · prototype

```
FSlateFontInfo FContentBrowserTileViewWidgetConstructor::GetThumbnailFont() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237112)

Комментарий исходника

```
Get the font to use for the thumbnail label
```

<a id="sym-237140"></a>

## FContentBrowserTileViewWidgetConstructor::GetNameAreaTextColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 89 · prototype

```
FSlateColor FContentBrowserTileViewWidgetConstructor::GetNameAreaTextColor(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237113)

Комментарий исходника

```
Get the name area text color
```

<a id="sym-237141"></a>

## FContentBrowserTileViewWidgetConstructor::GetNameAreaMaxDesiredHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 92 · prototype

```
FOptionalSize FContentBrowserTileViewWidgetConstructor::GetNameAreaMaxDesiredHeight() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237115)

Комментарий исходника

```
Get the maximum height for the name area
```

<a id="sym-237142"></a>

## FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 95 · prototype

```
EVisibility FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelVisibility(bool bIsAsset) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237116)

Комментарий исходника

```
Gets the visibility of the asset class label in thumbnails
```

<a id="sym-237143"></a>

## FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelTextColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 98 · prototype

```
FSlateColor FContentBrowserTileViewWidgetConstructor::GetAssetClassLabelTextColor(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237117)

Комментарий исходника

```
Gets the color and opacity of the asset class type
```

<a id="sym-237144"></a>

## FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundImage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 101 · prototype

```
const FSlateBrush * FContentBrowserTileViewWidgetConstructor::GetFolderBackgroundImage(FTedsTileViewCommonArguments InTedsTileViewCommonArguments) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237118)

Комментарий исходника

```
Gets the background image for folders
```

<a id="sym-237145"></a>

## FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 104 · prototype

```
TSharedPtr<SWidget> FContentBrowserTileViewWidgetConstructor::CreateThumbnailWidget(FTedsTileViewCommonArguments InTedsTileViewCommonArguments,UE::Editor::DataStorage::RowHandle & OutThumbnailWidgetRowHandle) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237119)

Комментарий исходника

```
Create the thumbnail widget through TEDS
```

<a id="sym-237146"></a>

## FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 107 · prototype

```
TSharedPtr<SWidget> FContentBrowserTileViewWidgetConstructor::CreateItemTypeWidget(FTedsTileViewCommonArguments InTedsTileViewCommonArguments,UE::Editor::DataStorage::RowHandle & OutItemTypeWidgetRowHandle) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237123)

Комментарий исходника

```
Create the item type widget through TEDS
```

<a id="sym-237147"></a>

## FContentBrowserTileViewWidgetConstructor::GetItemTypeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/ContentBrowserTileViewWidget.h, строка 110 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FContentBrowserTileViewWidgetConstructor::GetItemTypeColumns() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237126)

Комментарий исходника

```
Get the ItemType columns
```

<a id="sym-237148"></a>

## STableViewerWrapper::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 23 · function

```
STableViewerWrapper::SLATE_BEGIN_ARGS(STableViewerWrapper)
```

AST · строки 23–25

```
24 Инициализирует — : _InitParams()
25 Пустое тело функции.
```

<a id="sym-237149"></a>

## STableViewerWrapper::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 26 · function

```
STableViewerWrapper::SLATE_ARGUMENT(UE::Editor::ContentBrowser::FTableViewerInitParams,InitParams)
```

Границы Ctags · строки 26–68

```
32 Объявляет — using namespace UE::Editor::DataStorage;
33 Записывает в Storage значение Arguments._Storage
35 Объявляет — TSharedRef<QueryStack::FQueryNode> QueryNode = MakeShared<QueryStack::FQueryNode>(*Storage, Arguments._InitParams.QueryDescription);
38 Записывает в RowView значение MakeShared<QueryStack::FRowQueryResultsNode>(*Storage, QueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
40 Объявляет — TSharedPtr<SWidget> ChildWidget;
42 Выбор ветви — switch (Arguments._InitParams.TableViewMode)
44   Ветка ETableViewMode::Type::List
45     Записывает в ChildWidget значение SNew(UE::Editor::DataStorage::STedsTableViewer) .QueryStack(RowView) .CellWidgetPurpose(Arguments._InitParams.CellWidgetPurpose) .Columns(Arguments._InitParams.Columns) .ListSelectionMode(ESelectionMode::Multi)
50     Выходит из ближайшего цикла или switch — break;
51   Ветка ETableViewMode::Type::Tile
52     Записывает в ChildWidget значение SNew(UE::Editor::DataStorage::STedsTileViewer) .QueryStack(RowView) .WidgetPurpose(Arguments._InitParams.CellWidgetPurpose) .Columns(Arguments._InitParams.Columns) .SelectionMode(ESelectionMode::Multi)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка ETableViewMode::Type::Tree
60   Ветка default
61     Записывает в ChildWidget значение SNullWidget::NullWidget
64 Операция — ChildSlot [ ChildWidget.ToSharedRef() ]
```

<a id="sym-237150"></a>

## STableViewerWrapper::~STableViewerWrapper

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 70 · function

```
STableViewerWrapper::~STableViewerWrapper()
```

Передаёт управление Storage->UnregisterQuery с аргументами QueryHandle. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Storage->UnregisterQuery(QueryHandle)
```

<a id="sym-237151"></a>

## UContentBrowserAssetViewWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 91 · function

```
void UContentBrowserAssetViewWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 91–97

```
93 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("ContentBrowser", "AssetView", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByName, LOCTEXT("ContentBrowserAssetView_PurposeDescription", "Widget that displays a table viewer in the content browser")))
```

<a id="sym-237152"></a>

## UContentBrowserAssetViewWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 99 · function

```
void UContentBrowserAssetViewWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 99–104

```
102 Объявляет — using namespace UE::Editor::DataStorage::Queries;
103 Вызывает DataStorageUi.RegisterWidgetFactory<FContentBrowserAssetViewWidgetConstructor>(DataStorageUi.FindPurpose(TedsContentBrowser::Private::Purpose))
```

<a id="sym-237153"></a>

## FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 106 · function

```
FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor()
```

AST · строки 106–109

```
107 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
108 Пустое тело функции.
```

<a id="sym-237154"></a>

## FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 111 · function

```
FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor(const UScriptStruct * TypeInfo)
```

AST · строки 111–114

```
112 Инициализирует — : FSimpleWidgetConstructor(TypeInfo)
113 Пустое тело функции.
```

<a id="sym-237155"></a>

## FContentBrowserAssetViewWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.cpp, строка 116 · function

```
TSharedPtr<SWidget> FContentBrowserAssetViewWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 116–137

```
120 Объявляет — using namespace UE::Editor::DataStorage::Queries;
122 Если (FContentSourceColumn* ContentSourceColumn = DataStorage->GetColumn<FContentSourceColumn>(WidgetRow))
124   Если (TSharedPtr<UE::Editor::ContentBrowser::IContentSource> ContentSourcePtr = ContentSourceColumn->ContentSource.Pin())
126     Объявляет — UE::Editor::ContentBrowser::FTableViewerInitParams InitParams;
127     Вызывает ContentSourcePtr->GetAssetViewInitParams(InitParams)
129     Возвращает SNew(STableViewerWrapper) .InitParams(InitParams) .Storage(DataStorage)
136 Возвращает SNullWidget::NullWidget
```

<a id="sym-237156"></a>

## UContentBrowserAssetViewWidgetFactory::~UContentBrowserAssetViewWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 20 · prototype

```
UContentBrowserAssetViewWidgetFactory::~UContentBrowserAssetViewWidgetFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237157"></a>

## UContentBrowserAssetViewWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 22 · prototype

```
void UContentBrowserAssetViewWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237151)

<a id="sym-237158"></a>

## UContentBrowserAssetViewWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 24 · prototype

```
void UContentBrowserAssetViewWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237152)

<a id="sym-237159"></a>

## FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 35 · prototype

```
FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237153)

<a id="sym-237160"></a>

## FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 36 · prototype

```
FContentBrowserAssetViewWidgetConstructor::FContentBrowserAssetViewWidgetConstructor(const UScriptStruct * TypeInfo)
```

[Разбор связанной реализации](symbols-0238.md#sym-237154)

<a id="sym-237161"></a>

## FContentBrowserAssetViewWidgetConstructor::~FContentBrowserAssetViewWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 37 · prototype

```
FContentBrowserAssetViewWidgetConstructor::~FContentBrowserAssetViewWidgetConstructor()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237162"></a>

## FContentBrowserAssetViewWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/Widgets/TedsContentBrowserAssetViewWidget.h, строка 39 · prototype

```
TSharedPtr<SWidget> FContentBrowserAssetViewWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0238.md#sym-237155)

<a id="sym-237163"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::ColumnComboItem::operator ==

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 22 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::ColumnComboItem::operator ==(const ColumnComboItem & Rhs) const
```

Результат определяет оператор == для левого операнда Entry и правого операнда Rhs.Entry.

AST · строки 22–25

```
24 Возвращает Entry == Rhs.Entry
```

<a id="sym-237164"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 28 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & QueryEditorModel)
```

AST · строки 28–109

```
30 Вызывает ComboItems.Reset()
31 Записывает в Model значение &QueryEditorModel
33 Записывает в HierarchyComboWidget значение SNew(SHierarchyComboWidget, *Model)
35 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ CreateToolbar() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SConditionCollectionViewWidget, *Model, EOperatorType::Select) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConditionComboWidget, *Model, EOperatorType::Select) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SConditionCollectionViewWidget, *Model, EOperatorType::All) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConditionComboWidget, *Model, EOperatorType::All) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SConditionCollectionViewWidget, *Model, EOperatorType::Any) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConditionComboWidget, *Model, EOperatorType::Any) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SConditionCollectionViewWidget, *Model, EOperatorType::None) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConditionComboWidget, *Model, EOperatorType::None) ] ] +SVerticalBox::Slot() [ SAssignNew(ResultsView, SResultsView, *Model) ] ] ]
```

<a id="sym-237165"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 111 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar()
```

AST · строки 111–165

```
114 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
116 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SQueryEditorWidget::GetViewModesMenuWidget), TAttribute<FText>::CreateSP(this, &SQueryEditorWidget::GetCurrentViewModeText), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateSP(this, &SQueryEditorWidget::GetCurrentViewModeIcon), /*bInSimpleComboBox*/ false)
124 Если (HierarchyComboWidget)
126   Вызывает ToolBarBuilder.AddWidget( HierarchyComboWidget.ToSharedRef(), NAME_None, // default value true, // default value HAlign_Fill, // default value FNewMenuDelegate(), // default value TAttribute<EVisibility>::CreateLambda([this]() { // Only show the hierarchy combo box if we are using the hierarchy viewer return ResultsView && ResultsView->GetViewMode() == ETableViewMode::Tree ? EVisibility::Visible : EVisibility::Collapsed; }))
139 Вызывает ToolBarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(8.f, 0.f)) [ SNew(SCheckBox) .ForegroundColor(FSlateColor::UseForeground()) .IsChecked_Lambda([this]() { return Model && Model->GetShowHiddenRows() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (Model) { Model->SetShowHiddenRows(NewState == ECheckBoxState::Checked); } }) .ToolTipText(LOCTEXT("ShowHiddenRowsTooltip", "Show rows tagged with FHideRowFromUITag that are normally hidden from UI viewers")) [ SNew(STextBlock) .Text(LOCTEXT("ShowHiddenRows", "Show Hidden Rows")) ] ])
164 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-237166"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar::__anonf92c376f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 133 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar::__anonf92c376f0102()
```

Лямбда AST · строки 133–136

```
132 Захват лямбды — [this]
135 Возвращает ResultsView && ResultsView->GetViewMode() == ETableViewMode::Tree ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-237167"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar::__anonf92c376f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 147 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar::__anonf92c376f0202()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [this]
148 Возвращает Model && Model->GetShowHiddenRows() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-237168"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar::__anonf92c376f0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 151 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar::__anonf92c376f0302(ECheckBoxState NewState)
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [this]
152 Если (Model)
154   Вызывает Model->SetShowHiddenRows(NewState == ECheckBoxState::Checked)
```

<a id="sym-237169"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 167 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget()
```

AST · строки 167–199

```
169 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
172 Вызывает MenuBuilder.AddMenuEntry( GetViewModeAsText(ETableViewMode::List), FText::GetEmpty(), GetViewModeAsIcon(ETableViewMode::List), FUIAction(FExecuteAction::CreateLambda([this]() { if (ResultsView) { ResultsView->SetViewMode(ETableViewMode::List); } })) )
185 Вызывает MenuBuilder.AddMenuEntry( GetViewModeAsText(ETableViewMode::Tree), FText::GetEmpty(), GetViewModeAsIcon(ETableViewMode::Tree), FUIAction(FExecuteAction::CreateLambda([this]() { if (ResultsView) { ResultsView->SetViewMode(ETableViewMode::Tree); } })) )
198 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-237170"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget::__anonf92c376f0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 177 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget::__anonf92c376f0402()
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — [this]
178 Если (ResultsView)
180   Вызывает ResultsView->SetViewMode(ETableViewMode::List)
```

<a id="sym-237171"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget::__anonf92c376f0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 190 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget::__anonf92c376f0502()
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [this]
191 Если (ResultsView)
193   Вызывает ResultsView->SetViewMode(ETableViewMode::Tree)
```

<a id="sym-237172"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 201 · function

```
FText UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeText() const
```

AST · строки 201–204

```
203 Возвращает ResultsView ? GetViewModeAsText(ResultsView->GetViewMode()) : FText::GetEmpty()
```

<a id="sym-237173"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeIcon

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 206 · function

```
FSlateIcon UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeIcon() const
```

AST · строки 206–209

```
208 Возвращает ResultsView ? GetViewModeAsIcon(ResultsView->GetViewMode()) : FSlateIcon()
```

<a id="sym-237174"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 211 · function

```
FText UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsText(ETableViewMode::Type InViewMode)
```

AST · строки 211–224

```
213 Выбор ветви — switch (InViewMode)
215   Ветка ETableViewMode::List
216     Возвращает LOCTEXT("ListViewMode", "List View")
217   Ветка ETableViewMode::Tile
218     Возвращает LOCTEXT("TileViewMode", "Tile View")
219   Ветка ETableViewMode::Tree
220     Возвращает LOCTEXT("TreeViewMode", "Hierarchy View")
221   Ветка default
222     Возвращает FText::GetEmpty()
```

<a id="sym-237175"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsIcon

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.cpp, строка 226 · function

```
FSlateIcon UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsIcon(ETableViewMode::Type InViewMode)
```

AST · строки 226–239

```
228 Выбор ветви — switch (InViewMode)
230   Ветка ETableViewMode::List
231     Возвращает FSlateIcon("UMGStyle", "ClassIcon.ListView")
232   Ветка ETableViewMode::Tile
233     Возвращает FSlateIcon("UMGStyle", "ClassIcon.TileView")
234   Ветка ETableViewMode::Tree
235     Возвращает FSlateIcon("UMGStyle", "ClassIcon.TreeView")
236   Ветка default
237     Возвращает FSlateIcon()
```

<a id="sym-237176"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 21 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::SLATE_BEGIN_ARGS(SQueryEditorWidget)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-237177"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 24 · prototype

```
UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237178"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::CreateToolbar()
```

[Разбор связанной реализации](symbols-0238.md#sym-237165)

<a id="sym-237179"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModesMenuWidget()
```

[Разбор связанной реализации](symbols-0238.md#sym-237169)

<a id="sym-237180"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 37 · prototype

```
FText UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeText() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237172)

<a id="sym-237181"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 38 · prototype

```
FText UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsText(ETableViewMode::Type InViewMode)
```

[Разбор связанной реализации](symbols-0238.md#sym-237174)

<a id="sym-237182"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeIcon

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 39 · prototype

```
FSlateIcon UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetCurrentViewModeIcon() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237173)

<a id="sym-237183"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsIcon

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditor.h, строка 40 · prototype

```
FSlateIcon UE::Editor::DataStorage::Debug::QueryEditor::SQueryEditorWidget::GetViewModeAsIcon(ETableViewMode::Type InViewMode)
```

[Разбор связанной реализации](symbols-0238.md#sym-237175)

<a id="sym-237184"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::operator ==

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 12 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::operator ==(const FConditionEntryHandle & Rhs) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Rhs.Id.

AST · строки 12–15

```
14 Возвращает Id == Rhs.Id
```

<a id="sym-237185"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::IsValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 17 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда NAME_None.

AST · строки 17–20

```
19 Возвращает Id != NAME_None
```

<a id="sym-237186"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 22 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::Reset()
```

Выполняет присваивание Id из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в Id значение NAME_None
```

<a id="sym-237187"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FTedsQueryEditorModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 27 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FTedsQueryEditorModel(ICoreProvider & InDataStorageProvider)
```

AST · строки 27–30

```
28 Инициализирует — : EditorDataStorageProvider(InDataStorageProvider)
29 Пустое тело функции.
```

<a id="sym-237188"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 32 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::Reset()
```

AST · строки 32–36

```
34 Вызывает RegenerateColumnsList()
35 Вызывает ModelChangedDelegate.Broadcast()
```

<a id="sym-237189"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 38 · function

```
ICoreProvider & UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface()
```

Границы Ctags · строки 38–41

```
40 Возвращает EditorDataStorageProvider
```

<a id="sym-237190"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 43 · function

```
const ICoreProvider & UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface() const
```

Границы Ctags · строки 43–46

```
45 Возвращает EditorDataStorageProvider
```

<a id="sym-237191"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 48 · function

```
FQueryDescription UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription()
```

AST · строки 48–115

```
50 Объявляет — FQueryDescription Description;
52 Перебор — for (const FConditionEntryInternal& Entry : Conditions)
54   Объявляет — const UScriptStruct* Target = Entry.Struct;
56   Объявляет — auto ValidateCondition = [&Entry, Target = Entry.Struct]() { switch(Entry.OperatorType) { case EOperatorType::Select: case EOperatorType::All: case EOperatorType::Any: case EOperatorType::None: break; case EOperatorType::Unset: case EOperatorType::Invalid: default: return false; }; if (Target == nullptr) { return false; } return true; };
78   Если (ValidateCondition())
80     Если (Entry.OperatorType == EOperatorType::Select)
82       Вызывает Description.SelectionMetaData.Emplace(FColumnMetaData())
83       Вызывает Description.SelectionAccessTypes.Add(EQueryAccessType::ReadOnly)
84       Вызывает Description.SelectionTypes.Add(Target)
86     Иначе
88       Объявляет — FQueryDescription::EOperatorType OperatorType = [](const FConditionEntryInternal& Entry) { switch(Entry.OperatorType) { case EOperatorType::All: return FQueryDescription::EOperatorType::SimpleAll; case EOperatorType::Any: return FQueryDescription::EOperatorType::SimpleAny; case EOperatorType::None: return FQueryDescription::EOperatorType::SimpleNone; case EOperatorType::Invalid: case EOperatorType::Unset: default: check(false); return FQueryDescription::EOperatorType::Max; } }(Entry);
106       Вызывает Description.ConditionTypes.Add(OperatorType)
107       Записывает в Description.ConditionOperators.AddZeroed_GetRef().Type значение Target
112 Записывает в Description.Action значение FQueryDescription::EActionType::Select
114 Возвращает Description
```

<a id="sym-237192"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription::__anon63d48a600102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 57 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription::__anon63d48a600102()
```

Лямбда AST · строки 57–76

```
56 Захват лямбды — [&Entry, Target = Entry.Struct]
58 Выбор ветви — switch(Entry.OperatorType)
60   Ветка EOperatorType::Select
61   Ветка EOperatorType::All
62   Ветка EOperatorType::Any
63   Ветка EOperatorType::None
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EOperatorType::Unset
66   Ветка EOperatorType::Invalid
67   Ветка default
68     Возвращает false
69 Операция — ;
71 Если (Target == nullptr)
73   Возвращает false
75 Возвращает true
```

<a id="sym-237193"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription::__anon63d48a600202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 89 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription::__anon63d48a600202(const FConditionEntryInternal& Entry)
```

Лямбда AST · строки 89–104

```
88 Захват лямбды — []
90 Выбор ветви — switch(Entry.OperatorType)
92   Ветка EOperatorType::All
93     Возвращает FQueryDescription::EOperatorType::SimpleAll
94   Ветка EOperatorType::Any
95     Возвращает FQueryDescription::EOperatorType::SimpleAny
96   Ветка EOperatorType::None
97     Возвращает FQueryDescription::EOperatorType::SimpleNone
98   Ветка EOperatorType::Invalid
99   Ветка EOperatorType::Unset
100   Ветка default
101     Вызывает check(false)
102     Возвращает FQueryDescription::EOperatorType::Max
```

<a id="sym-237194"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateNoSelectQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 117 · function

```
FQueryDescription UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateNoSelectQueryDescription()
```

AST · строки 117–137

```
119 Объявляет — FQueryDescription Description = GenerateQueryDescription();
122 Объявляет — const int32 SelectionTypeCount = Description.SelectionTypes.Num();
124 Цикл — for (int32 Index = 0; Index < SelectionTypeCount; ++Index)
126   Записывает в Description.ConditionOperators.AddZeroed_GetRef().Type значение Description.SelectionTypes[Index]
127   Вызывает Description.ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleAll)
130 Вызывает Description.SelectionTypes.Empty()
131 Вызывает Description.SelectionMetaData.Empty()
132 Вызывает Description.SelectionAccessTypes.Empty()
134 Записывает в Description.Action значение FQueryDescription::EActionType::Count
136 Возвращает Description
```

<a id="sym-237195"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CountConditionsOfOperator

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 139 · function

```
int32 UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CountConditionsOfOperator(EOperatorType OperatorType) const
```

AST · строки 139–150

```
141 Объявляет — int32 Count = 0;
142 Перебор — for (const FConditionEntryInternal& Entry : Conditions)
144   Если (OperatorType == Entry.OperatorType)
146     Операция — ++Count
149 Возвращает Count
```

<a id="sym-237196"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 152 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition(TFunctionRef<void (const FTedsQueryEditorModel & Model,FConditionEntryHandle Handle)> Function) const
```

AST · строки 152–160

```
154 Перебор — for (const FConditionEntryInternal& Entry : Conditions)
156   Объявляет — FConditionEntryHandle Handle;
157   Записывает в Handle.Id значение Entry.Id
158   Вызывает Function(*this, Handle)
```

<a id="sym-237197"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 162 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition(TFunctionRef<void (FTedsQueryEditorModel & Model,FConditionEntryHandle Handle)> Function)
```

AST · строки 162–170

```
164 Перебор — for (FConditionEntryInternal& Entry : Conditions)
166   Объявляет — FConditionEntryHandle Handle;
167   Записывает в Handle.Id значение Entry.Id
168   Вызывает Function(*this, Handle)
```

<a id="sym-237198"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateValidOperatorChoices

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 172 · function

```
EErrorCode UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateValidOperatorChoices(EOperatorType OperatorType,TFunctionRef<void (const FTedsQueryEditorModel & Model,const FConditionEntryHandle Handle)> Function)
```

AST · строки 172–231

```
178 Объявляет — int32 AnyCount = 0;
179 Объявляет — int32 AllCount = 0;
180 Объявляет — int32 SelectCount = 0;
181 Перебор — for (const FConditionEntryInternal& Entry : Conditions)
183   Если (Entry.OperatorType == EOperatorType::All)
185     Операция — ++AllCount
187   Если (Entry.OperatorType == EOperatorType::Any)
189     Операция — ++AnyCount
191   Если (Entry.OperatorType == EOperatorType::Select)
193     Операция — ++SelectCount
199 Если (OperatorType == EOperatorType::None)
201   Если (AllCount == 0 && AnyCount == 0 && SelectCount == 0)
203     Возвращает EErrorCode::ConstraintViolation
207 Объявляет — const UScriptStruct* TagType = FTag::StaticStruct();
208 Перебор — for (FConditionEntryInternal& Entry : Conditions)
210   Если (Entry.OperatorType == EOperatorType::Unset)
213     Если (OperatorType == EOperatorType::Select && (Entry.Struct->IsChildOf(TagType) || ColumnUtils::IsDynamicTemplate(Entry.Struct)))
216       Переходит к следующей итерации — continue;
219     Если (OperatorType == EOperatorType::All && ColumnUtils::IsDynamicTemplate(Entry.Struct))
221       Переходит к следующей итерации — continue;
224     Объявляет — FConditionEntryHandle Handle;
225     Записывает в Handle.Id значение Entry.Id
226     Вызывает Function(*this, Handle)
230 Возвращает EErrorCode::Success
```

<a id="sym-237199"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetOperatorType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 233 · function

```
EOperatorType UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetOperatorType(FConditionEntryHandle Handle) const
```

AST · строки 233–241

```
235 Объявляет — const FConditionEntryInternal* Entry = FindEntryByHandle(Handle);
236 Если (Entry)
238   Возвращает Entry->OperatorType
240 Возвращает EOperatorType::Invalid
```

<a id="sym-237200"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CanSetOperatorType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 243 · function

```
TPair<bool,EErrorCode> UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CanSetOperatorType(FConditionEntryHandle Handle,EOperatorType OperatorType)
```

AST · строки 243–301

```
245 Объявляет — const FConditionEntryInternal* ThisEntry = FindEntryByHandle(Handle);
246 Если (nullptr == ThisEntry)
248   Возвращает {false, EErrorCode::DoesNotExist}
251 Объявляет — int32 SelectCount = 0;
252 Объявляет — int32 AnyCount = 0;
253 Объявляет — int32 AllCount = 0;
254 Объявляет — int32 NoneCount = 0;
256 Перебор — for (const FConditionEntryInternal& Entry : Conditions)
258   Если (Entry.OperatorType == EOperatorType::Select)
260     Операция — ++SelectCount
262   Если (Entry.OperatorType == EOperatorType::All)
264     Операция — ++AllCount
266   Если (Entry.OperatorType == EOperatorType::Any)
268     Операция — ++AnyCount
270   Если (Entry.OperatorType == EOperatorType::None)
272     Операция — ++NoneCount
278 Если (OperatorType == EOperatorType::None)
280   Если (AllCount == 0 && AnyCount == 0 && SelectCount == 0)
282     Возвращает {false, EErrorCode::ConstraintViolation}
288 Если (OperatorType == EOperatorType::Unset)
290   Если (ThisEntry->OperatorType != EOperatorType::None)
292     Если ((AllCount + AnyCount + SelectCount) == 1 && NoneCount > 0)
294       Возвращает {false, EErrorCode::ConstraintViolation}
299 Возвращает {true, EErrorCode::Success}
```

<a id="sym-237201"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetOperatorType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 303 · function

```
EErrorCode UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetOperatorType(FConditionEntryHandle Handle,EOperatorType OperatorType)
```

AST · строки 303–322

```
306 Объявляет — FConditionEntryInternal* Entry = Conditions.FindByPredicate([Handle](const FConditionEntryInternal& Entry){ return Entry.Id == Handle.Id; });
307 Если (Entry == nullptr)
309   Возвращает EErrorCode::InvalidParameter
312 Объявляет — const EOperatorType PreviousType = Entry->OperatorType;
313 Записывает в Entry->OperatorType значение OperatorType
315 Если (PreviousType != OperatorType)
317   Операция — ++CurrentVersion
318   Вызывает ModelChangedDelegate.Broadcast()
321 Возвращает EErrorCode::Success
```

<a id="sym-237202"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetOperatorType::__anon63d48a600302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 306 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetOperatorType::__anon63d48a600302(const FConditionEntryInternal& Entry)
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — [Handle]
306 Возвращает Entry.Id == Handle.Id
```

<a id="sym-237203"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetColumnScriptStruct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 324 · function

```
const UScriptStruct * UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetColumnScriptStruct(FConditionEntryHandle Handle) const
```

AST · строки 324–332

```
326 Объявляет — const FConditionEntryInternal* Entry = Conditions.FindByPredicate([Handle](const FConditionEntryInternal& Entry){ return Entry.Id == Handle.Id; });
327 Если (Entry == nullptr)
329   Возвращает nullptr
331 Возвращает Entry->Struct
```

<a id="sym-237204"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetColumnScriptStruct::__anon63d48a600402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 326 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetColumnScriptStruct::__anon63d48a600402(const FConditionEntryInternal& Entry)
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [Handle]
326 Возвращает Entry.Id == Handle.Id
```

<a id="sym-237205"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 334 · function

```
FTedsQueryEditorModel::FConditionEntryInternal * UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle(FConditionEntryHandle Handle)
```

AST · строки 334–337

```
336 Возвращает Conditions.FindByPredicate([Handle](const FConditionEntryInternal& Entry){ return Entry.Id == Handle.Id; })
```

<a id="sym-237206"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle::__anon63d48a600502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 336 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle::__anon63d48a600502(const FConditionEntryInternal& Entry)
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [Handle]
336 Возвращает Entry.Id == Handle.Id
```

<a id="sym-237207"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 339 · function

```
const FTedsQueryEditorModel::FConditionEntryInternal * UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle(FConditionEntryHandle Handle) const
```

AST · строки 339–342

```
341 Возвращает Conditions.FindByPredicate([Handle](const FConditionEntryInternal& Entry){ return Entry.Id == Handle.Id; })
```

<a id="sym-237208"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle::__anon63d48a600602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 341 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle::__anon63d48a600602(const FConditionEntryInternal& Entry)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [Handle]
341 Возвращает Entry.Id == Handle.Id
```

<a id="sym-237209"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 344 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList()
```

AST · строки 344–423

```
346 Объявляет — TArray<const UScriptStruct*> Columns;
347 Объявляет — TArray<const UScriptStruct*> Tags;
349 Объявляет — const UScriptStruct* ColumnType = FColumn::StaticStruct();
350 Объявляет — const UScriptStruct* TagType = FTag::StaticStruct();
352 Цикл — for(TObjectIterator< const UScriptStruct > It; It; ++It)
354   Объявляет — const UScriptStruct* Struct = *It;
356   Если (Struct->IsChildOf(ColumnType) && Struct != ColumnType)
358     Вызывает Columns.Add(Struct)
360   Если (Struct->IsChildOf(TagType) && Struct != TagType)
362     Вызывает Tags.Add(Struct)
367 Объявляет — TMap<FName, EOperatorType> PreviousValidOperators;
369 Вызывает ForEachCondition([&PreviousValidOperators](FTedsQueryEditorModel& Model, FConditionEntryHandle Handle) { switch(EOperatorType Operator = Model.GetOperatorType(Handle)) { case EOperatorType::Select: case EOperatorType::All: case EOperatorType::Any: case EOperatorType::None: PreviousValidOperators.Emplace(Handle.Id, Operator); break; case EOperatorType::Unset: case EOperatorType::Invalid: default: return; }; })
386 Вызывает Conditions.Empty()
387 Вызывает Conditions.Reserve(Columns.Num() + Tags.Num())
389 Объявляет — auto GetPreviousOperator = [PreviousValidOperators] (const UScriptStruct* Column) { if (const EOperatorType* PreviousOp = PreviousValidOperators.Find(Column->GetFName())) { return *PreviousOp; } return EOperatorType::Unset; };
399 Перебор — for (const UScriptStruct* Column : Columns)
401   Объявляет — EOperatorType Operator = GetPreviousOperator(Column);
403   Вызывает Conditions.Emplace( FConditionEntryInternal { .Id = Column->GetFName(), .Struct = Column, .OperatorType = Operator })
411 Перебор — for (const UScriptStruct* Tag : Tags)
413   Объявляет — EOperatorType Operator = GetPreviousOperator(Tag);
415   Вызывает Conditions.Emplace( FConditionEntryInternal { .Id = Tag->GetFName(), .Struct = Tag, .OperatorType = Operator })
```

<a id="sym-237210"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList::__anon63d48a600702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 370 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList::__anon63d48a600702(FTedsQueryEditorModel& Model, FConditionEntryHandle Handle)
```

Лямбда AST · строки 370–384

```
369 Захват лямбды — [&PreviousValidOperators]
371 Выбор ветви — switch(EOperatorType Operator = Model.GetOperatorType(Handle))
373   Ветка EOperatorType::Select
374   Ветка EOperatorType::All
375   Ветка EOperatorType::Any
376   Ветка EOperatorType::None
377     Вызывает PreviousValidOperators.Emplace(Handle.Id, Operator)
378     Выходит из ближайшего цикла или switch — break;
379   Ветка EOperatorType::Unset
380   Ветка EOperatorType::Invalid
381   Ветка default
382     Завершает вызов без значения
383 Операция — ;
```

<a id="sym-237211"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList::__anon63d48a600802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 390 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList::__anon63d48a600802(const UScriptStruct* Column)
```

Лямбда AST · строки 390–397

```
389 Захват лямбды — [PreviousValidOperators]
391 Если (const EOperatorType* PreviousOp = PreviousValidOperators.Find(Column->GetFName()))
393   Возвращает *PreviousOp
396 Возвращает EOperatorType::Unset
```

<a id="sym-237212"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 425 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetHierarchy(const FName & InHierarchy)
```

AST · строки 425–430

```
427 Записывает в CurrentHierarchy значение InHierarchy
428 Вызывает CurrentRelationType.Reset()
429 Вызывает TableViewerRefreshRequiredDelegate.Broadcast()
```

<a id="sym-237213"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetShowHiddenRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 432 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetShowHiddenRows(bool bInShowHiddenRows)
```

AST · строки 432–436

```
434 Записывает в bShowHiddenRows значение bInShowHiddenRows
435 Вызывает TableViewerRefreshRequiredDelegate.Broadcast()
```

<a id="sym-237214"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetShowHiddenRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 438 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetShowHiddenRows() const
```

AST · строки 438–441

```
440 Возвращает bShowHiddenRows
```

<a id="sym-237215"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetRelationType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 443 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetRelationType(RelationTypeHandle InRelationType)
```

AST · строки 443–448

```
445 Записывает в CurrentRelationType значение InRelationType
446 Записывает в CurrentHierarchy значение NAME_None
447 Вызывает TableViewerRefreshRequiredDelegate.Broadcast()
```

<a id="sym-237216"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::HasRelationType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 450 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::HasRelationType() const
```

Возвращает результат CurrentRelationType.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает CurrentRelationType.IsSet()
```

<a id="sym-237217"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetRelationType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 455 · function

```
RelationTypeHandle UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetRelationType() const
```

Возвращает результат CurrentRelationType.Get с аргументами InvalidRelationTypeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает CurrentRelationType.Get(InvalidRelationTypeHandle)
```

<a id="sym-237218"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchyName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 460 · function

```
FName UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchyName() const
```

AST · строки 460–463

```
462 Возвращает CurrentHierarchy
```

<a id="sym-237219"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.cpp, строка 465 · function

```
FHierarchyHandle UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchy() const
```

Возвращает результат EditorDataStorageProvider.FindHierarchyByName с аргументами CurrentHierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает EditorDataStorageProvider.FindHierarchyByName(CurrentHierarchy)
```

<a id="sym-237220"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::FConditionEntryHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 38 · prototype

```
UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::FConditionEntryHandle()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237221"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::operator ==

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 39 · prototype

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::operator ==(const FConditionEntryHandle & Rhs) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237184)

<a id="sym-237222"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::IsValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 40 · prototype

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237185)

<a id="sym-237223"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 41 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FConditionEntryHandle::Reset()
```

[Разбор связанной реализации](symbols-0238.md#sym-237186)

<a id="sym-237224"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 50 · prototype

```
UE::Editor::DataStorage::Debug::QueryEditor::DECLARE_MULTICAST_DELEGATE(FTedsQueryEditorModel_ModelChanged)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FTedsQueryEditorModel_ModelChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-237225"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FTedsQueryEditorModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 55 · prototype

```
UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FTedsQueryEditorModel(ICoreProvider & InDataStorageProvider)
```

[Разбор связанной реализации](symbols-0238.md#sym-237187)

<a id="sym-237226"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 57 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::Reset()
```

[Разбор связанной реализации](symbols-0238.md#sym-237188)

<a id="sym-237227"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 58 · prototype

```
ICoreProvider & UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface()
```

[Разбор связанной реализации](symbols-0238.md#sym-237189)

<a id="sym-237228"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 59 · prototype

```
const ICoreProvider & UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetTedsInterface() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237190)

<a id="sym-237229"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 61 · prototype

```
FQueryDescription UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateQueryDescription()
```

[Разбор связанной реализации](symbols-0238.md#sym-237191)

<a id="sym-237230"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateNoSelectQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 65 · prototype

```
FQueryDescription UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateNoSelectQueryDescription()
```

[Разбор связанной реализации](symbols-0238.md#sym-237194)

Комментарий исходника

```
Special function to generate a description that puts the Select elements as All Conditions
This is helpful for using a Count query type or for the TableViewer which requires
the row query to have no select items
```

<a id="sym-237231"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CountConditionsOfOperator

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 67 · prototype

```
int32 UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CountConditionsOfOperator(EOperatorType OperatorType) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237195)

<a id="sym-237232"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 73 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition(TFunctionRef<void (const FTedsQueryEditorModel & Model,FConditionEntryHandle Handle)> Function) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237196)

Комментарий исходника

```
Runs given function over all conditions that match the condition type
The order of the conditions is not guaranteeds to be the same each run.
```

<a id="sym-237233"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 75 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::ForEachCondition(TFunctionRef<void (FTedsQueryEditorModel & Model,FConditionEntryHandle Handle)> Function)
```

[Разбор связанной реализации](symbols-0238.md#sym-237197)

<a id="sym-237234"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateValidOperatorChoices

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 77 · prototype

```
EErrorCode UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GenerateValidOperatorChoices(EOperatorType OperatorType,TFunctionRef<void (const FTedsQueryEditorModel & Model,const FConditionEntryHandle Handle)> Function)
```

[Разбор связанной реализации](symbols-0238.md#sym-237198)

<a id="sym-237235"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetOperatorType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 79 · prototype

```
EOperatorType UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetOperatorType(FConditionEntryHandle Handle) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237199)

<a id="sym-237236"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CanSetOperatorType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 80 · prototype

```
TPair<bool,EErrorCode> UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::CanSetOperatorType(FConditionEntryHandle Handle,EOperatorType OperatorType)
```

[Разбор связанной реализации](symbols-0238.md#sym-237200)

<a id="sym-237237"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetOperatorType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 90 · prototype

```
EErrorCode UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetOperatorType(FConditionEntryHandle Handle,EOperatorType OperatorType)
```

[Разбор связанной реализации](symbols-0238.md#sym-237201)

Комментарий исходника

```
@param OperatorType
@param ColumnType - Column or tag type
@return
Success - Column or tag added to collection
DuplicateInSameCondition - Column or tag already present in condition collection
ExistsInOtherCondition - Column or tag present in a different condition collection
InvalidParameter - Column or tag cannot be added to condition collection
```

<a id="sym-237238"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetColumnScriptStruct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 92 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetColumnScriptStruct(FConditionEntryHandle Handle) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237203)

<a id="sym-237239"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetModelChangedDelegate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 94 · function

```
FTedsQueryEditorModel_ModelChanged & UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetModelChangedDelegate()
```

Границы Ctags · строки 94–94

```
94 Возвращает ModelChangedDelegate
```

<a id="sym-237240"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::OnTableViewerRefreshRequired

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 97 · function

```
FTedsQueryEditorModel_ModelChanged & UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::OnTableViewerRefreshRequired()
```

Границы Ctags · строки 97–97

```
97 Возвращает TableViewerRefreshRequiredDelegate
```

<a id="sym-237241"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetShowHiddenRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 99 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetShowHiddenRows(bool bInShowHiddenRows)
```

[Разбор связанной реализации](symbols-0238.md#sym-237213)

<a id="sym-237242"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetShowHiddenRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 100 · prototype

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetShowHiddenRows() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237214)

<a id="sym-237243"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 102 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::RegenerateColumnsList()
```

[Разбор связанной реализации](symbols-0238.md#sym-237209)

<a id="sym-237244"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 104 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetHierarchy(const FName & InHierarchy)
```

[Разбор связанной реализации](symbols-0238.md#sym-237212)

<a id="sym-237245"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchyName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 105 · prototype

```
FName UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchyName() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237218)

<a id="sym-237246"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 106 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237219)

<a id="sym-237247"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetRelationType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 109 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::SetRelationType(RelationTypeHandle InRelationType)
```

[Разбор связанной реализации](symbols-0238.md#sym-237215)

Комментарий исходника

```
Relation-type hierarchy selection (mutually exclusive with SetHierarchy)
```

<a id="sym-237248"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::HasRelationType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 110 · prototype

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::HasRelationType() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237216)

<a id="sym-237249"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetRelationType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 111 · prototype

```
RelationTypeHandle UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::GetRelationType() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237217)

<a id="sym-237250"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FConditionEntryInternal::operator ==

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 123 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FConditionEntryInternal::operator ==(const FConditionEntryHandle & Rhs) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Rhs.Id.

AST · строки 123–123

```
123 Возвращает Id == Rhs.Id
```

<a id="sym-237251"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 126 · prototype

```
FConditionEntryInternal * UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle(FConditionEntryHandle Handle)
```

[Разбор связанной реализации](symbols-0238.md#sym-237205)

<a id="sym-237252"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/QueryEditor/TedsQueryEditorModel.h, строка 127 · prototype

```
const FConditionEntryInternal * UE::Editor::DataStorage::Debug::QueryEditor::FTedsQueryEditorModel::FindEntryByHandle(FConditionEntryHandle Handle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-237253"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::~STedsDebugger

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 41 · function

```
UE::Editor::DataStorage::Debug::STedsDebugger::~STedsDebugger()
```

AST · строки 41–47

```
43 Если (AreEditorDataStorageFeaturesEnabled())
45   Вызывает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)->UnregisterQuery(TableViewerQuery)
```

<a id="sym-237254"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 49 · function

```
void UE::Editor::DataStorage::Debug::STedsDebugger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 49–125

```
52 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
53 Вызывает TabManager->SetAllowWindowMenuBar(true)
55 Вызывает Models.SetNum(MaxQueryEditorTabs)
58 Вызывает RegisterTabSpawners()
61 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("TedsDebuggerLayout_v1.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(Private::ToolbarTabName, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(GetQueryTabName(EQueryEditorTabs::QueryEditorOne), ETabState::OpenedTab) ->AddTab(GetQueryTabName(EQueryEditorTabs::QueryEditorTwo), ETabState::ClosedTab) ->AddTab(GetQueryTabName(EQueryEditorTabs::QueryEditorThree), ETabState::ClosedTab) ->AddTab(GetQueryTabName(EQueryEditorTabs::QueryEditorFour), ETabState::ClosedTab) ->AddTab(Private::TableTabName, ETabState::OpenedTab) ->AddTab(Private::DiscoveryTabName, ETabState::OpenedTab) ->AddTab(Private::ContextHierarchyTabName, ETabState::OpenedTab) ->SetHideTabWell(false) ->SetForegroundTab(GetQueryTabName(EQueryEditorTabs::QueryEditorOne)) ) ) );
92 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
94 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ]
99 Вызывает TabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
112 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
114 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &STedsDebugger::FillWindowMenu), "Window" )
121 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
124 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
```

<a id="sym-237255"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::Construct::__anon123edd5e0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 102 · function

```
UE::Editor::DataStorage::Debug::STedsDebugger::Construct::__anon123edd5e0102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 102–107

```
101 Захват лямбды — []
103 Если (InLayout->GetPrimaryArea().Pin().IsValid())
105   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-237256"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::FillWindowMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 127 · function

```
void UE::Editor::DataStorage::Debug::STedsDebugger::FillWindowMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 127–133

```
129 Если (TabManager)
131   Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-237257"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::FindQueryEditorModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 135 · function

```
QueryEditor::FTedsQueryEditorModel * UE::Editor::DataStorage::Debug::STedsDebugger::FindQueryEditorModel(const EQueryEditorTabs QueryTabIdentifier)
```

AST · строки 135–148

```
137 Если (AreEditorDataStorageFeaturesEnabled(); ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
139   Объявляет — TUniquePtr<QueryEditor::FTedsQueryEditorModel>& Model = Models[static_cast<int32>(QueryTabIdentifier)];
140   Если (!Model)
142     Записывает в Model значение MakeUnique<QueryEditor::FTedsQueryEditorModel>(*DataStorageInterface)
144   Возвращает Model.Get()
147 Возвращает nullptr
```

<a id="sym-237258"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::GetQueryTabName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 150 · function

```
FName UE::Editor::DataStorage::Debug::STedsDebugger::GetQueryTabName(const EQueryEditorTabs QueryTabIdentifier)
```

AST · строки 150–154

```
153 Возвращает FName(TEXT("QueryEditorTab"), static_cast<int32>(QueryTabIdentifier))
```

<a id="sym-237259"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 156 · function

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnToolbar(const FSpawnTabArgs & Args)
```

AST · строки 156–167

```
159 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
161 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ShouldAutosize(true) [ ToolBarBuilder.MakeWidget() ]
```

<a id="sym-237260"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnQueryEditorTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 169 · function

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnQueryEditorTab(const FSpawnTabArgs & Args,const EQueryEditorTabs QueryTabIdentifier)
```

AST · строки 169–191

```
171 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(FText::Format(LOCTEXT("TedsDebugger_QueryEditorDisplayName", "Query Editor {0}"), FText::AsNumber(static_cast<int32>(QueryTabIdentifier) + 1)));
175 Если (QueryEditor::FTedsQueryEditorModel* QueryEditorModel = FindQueryEditorModel(QueryTabIdentifier))
177   Вызывает QueryEditorModel->Reset()
179   Объявляет — TSharedRef<QueryEditor::SQueryEditorWidget> QueryEditorWidget = SNew(QueryEditor::SQueryEditorWidget, *QueryEditorModel);
181   Вызывает DockTab->SetContent(QueryEditorWidget)
183 Иначе
185   Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Text(LOCTEXT("TedsDebuggerModule_CannotLoadQueryEditor", "Cannot load Query Editor - Invalid Model"));
187   Вызывает DockTab->SetContent(TextBlock)
190 Возвращает DockTab
```

<a id="sym-237261"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnTableTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 193 · function

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnTableTab(const FSpawnTabArgs & Args)
```

AST · строки 193–201

```
195 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TedsDebugger_TableDisplayName", "Tables"));
199 Вызывает DockTab->SetContent(SNew(STableDebuggerTab))
200 Возвращает DockTab
```

<a id="sym-237262"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnDiscoverTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 203 · function

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnDiscoverTab(const FSpawnTabArgs & Args)
```

AST · строки 203–211

```
205 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TedsDebugger_DiscoverDisplayName", "Discover"));
209 Вызывает DockTab->SetContent(SNew(SDiscoveryDebuggerTab))
210 Возвращает DockTab
```

<a id="sym-237263"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnContextHierarchyTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 213 · function

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnContextHierarchyTab(const FSpawnTabArgs & Args)
```

AST · строки 213–221

```
215 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TedsDebugger_ContextHierarchyDisplayName", "Scope Hierarchy"));
219 Вызывает DockTab->SetContent(SNew(SScopeHierarchyTab))
220 Возвращает DockTab
```

<a id="sym-237264"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::RegisterTabSpawners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.cpp, строка 223 · function

```
void UE::Editor::DataStorage::Debug::STedsDebugger::RegisterTabSpawners()
```

AST · строки 223–291

```
225 Объявляет — const TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("TedsDebuggerGroupName", "Teds Debugger"));
227 Объявляет — const FText QueryEditorTooltip = LOCTEXT("TedsDebugger_QueryEditorToolTip", "Open a Query Editor tab. Use this to create and view individual queries.");
229 Вызывает TabManager->RegisterTabSpawner( Private::ToolbarTabName, FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnToolbar)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_ToolbarDisplayName", "Toolbar")) .SetAutoGenerateMenuEntry(false)
236 Вызывает TabManager->RegisterTabSpawner( GetQueryTabName(EQueryEditorTabs::QueryEditorOne), FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnQueryEditorTab, EQueryEditorTabs::QueryEditorOne)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_QueryEditorDisplayNameOne", "Query Editor 1")) .SetTooltipText(QueryEditorTooltip) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"))
244 Вызывает TabManager->RegisterTabSpawner( GetQueryTabName(EQueryEditorTabs::QueryEditorTwo), FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnQueryEditorTab, EQueryEditorTabs::QueryEditorTwo)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_QueryEditorDisplayNameTwo", "Query Editor 2")) .SetTooltipText(QueryEditorTooltip) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"))
252 Вызывает TabManager->RegisterTabSpawner( GetQueryTabName(EQueryEditorTabs::QueryEditorThree), FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnQueryEditorTab, EQueryEditorTabs::QueryEditorThree)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_QueryEditorDisplayNameThree", "Query Editor 3")) .SetTooltipText(QueryEditorTooltip) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"))
260 Вызывает TabManager->RegisterTabSpawner( GetQueryTabName(EQueryEditorTabs::QueryEditorFour), FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnQueryEditorTab, EQueryEditorTabs::QueryEditorFour)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_QueryEditorDisplayNameFour", "Query Editor 4")) .SetTooltipText(QueryEditorTooltip) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"))
268 Вызывает TabManager->RegisterTabSpawner( Private::TableTabName, FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnTableTab)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_TableDisplayName", "Tables")) .SetTooltipText(LOCTEXT("TedsDebugger_TableToolTip", "Opens the Tables tab. Contains tooling to inspect tables in the data storage.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.TableTreeView"))
276 Вызывает TabManager->RegisterTabSpawner( Private::DiscoveryTabName, FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnDiscoverTab)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_DiscoverDisplayName", "Discover")) .SetTooltipText(LOCTEXT("TedsDebugger_DiscoverToolTip", "Opens the Discover tab. Contains special searching functionality to explore TEDS data without a query.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"))
284 Вызывает TabManager->RegisterTabSpawner( Private::ContextHierarchyTabName, FOnSpawnTab::CreateRaw(this, &STedsDebugger::SpawnContextHierarchyTab)) .SetGroup(AppMenuGroup) .SetDisplayName(LOCTEXT("TedsDebugger_ContextHierarchyDisplayName", "Scope Hierarchy")) .SetTooltipText(LOCTEXT("TedsDebugger_ContextHierarchyToolTip", "Shows the ECP scope row hierarchy and lets you inspect creation callstacks and visible columns.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Hierarchy"))
```

<a id="sym-237265"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 21 · function

```
UE::Editor::DataStorage::Debug::STedsDebugger::SLATE_BEGIN_ARGS(STedsDebugger)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-237266"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::STedsDebugger

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 27 · prototype

```
UE::Editor::DataStorage::Debug::STedsDebugger::STedsDebugger()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237267"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 37 · prototype

```
void UE::Editor::DataStorage::Debug::STedsDebugger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237254)

Комментарий исходника

```
Constructs the debugger.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
```

<a id="sym-237268"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::FindQueryEditorModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 39 · prototype

```
QueryEditor::FTedsQueryEditorModel * UE::Editor::DataStorage::Debug::STedsDebugger::FindQueryEditorModel(const EQueryEditorTabs QueryTabIdentifier)
```

[Разбор связанной реализации](symbols-0238.md#sym-237257)

<a id="sym-237269"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::GetQueryTabName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 40 · prototype

```
FName UE::Editor::DataStorage::Debug::STedsDebugger::GetQueryTabName(const EQueryEditorTabs QueryTabIdentifier)
```

[Разбор связанной реализации](symbols-0238.md#sym-237258)

<a id="sym-237270"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 41 · prototype

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnToolbar(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0238.md#sym-237259)

<a id="sym-237271"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnQueryEditorTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 42 · prototype

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnQueryEditorTab(const FSpawnTabArgs & Args,const EQueryEditorTabs QueryTabIdentifier)
```

[Разбор связанной реализации](symbols-0238.md#sym-237260)

<a id="sym-237272"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnTableTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 43 · prototype

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnTableTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0238.md#sym-237261)

<a id="sym-237273"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnDiscoverTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 44 · prototype

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnDiscoverTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0238.md#sym-237262)

<a id="sym-237274"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::SpawnContextHierarchyTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 45 · prototype

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::STedsDebugger::SpawnContextHierarchyTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0238.md#sym-237263)

<a id="sym-237275"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::FillWindowMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 46 · prototype

```
void UE::Editor::DataStorage::Debug::STedsDebugger::FillWindowMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0238.md#sym-237256)

<a id="sym-237276"></a>

## UE::Editor::DataStorage::Debug::STedsDebugger::RegisterTabSpawners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/STedsDebugger.h, строка 48 · prototype

```
void UE::Editor::DataStorage::Debug::STedsDebugger::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0238.md#sym-237264)

<a id="sym-237277"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.cpp, строка 22 · function

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::StartupModule()
```

AST · строки 22–29

```
24 Вызывает IModuleInterface::StartupModule()
26 Вызывает FModuleManager::Get().LoadModule(TEXT("TypedElementFramework"))
28 Вызывает RegisterTabSpawners()
```

<a id="sym-237278"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.cpp, строка 31 · function

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::ShutdownModule()
```

AST · строки 31–36

```
33 Вызывает UnregisterTabSpawners()
35 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-237279"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::RegisterTabSpawners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.cpp, строка 38 · function

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::RegisterTabSpawners()
```

AST · строки 38–47

```
40 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( Private::TedsDebuggerTableName, FOnSpawnTab::CreateRaw(this, &FTedsDebuggerModule::OpenTedsDebuggerTab)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetDisplayName(LOCTEXT("TedsDebugger_QueryEditorDisplayName", "TEDS Debugger")) .SetTooltipText(LOCTEXT("TedsDebugger_QueryEditorToolTip", "Opens the TEDS Debugger")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"))
```

<a id="sym-237280"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::UnregisterTabSpawners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.cpp, строка 49 · function

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::UnregisterTabSpawners() const
```

AST · строки 49–55

```
51 Если (FSlateApplication::IsInitialized())
53   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(Private::TedsDebuggerTableName)
```

<a id="sym-237281"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::OpenTedsDebuggerTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.cpp, строка 57 · function

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::FTedsDebuggerModule::OpenTedsDebuggerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 57–69

```
59 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab);
62 Объявляет — const TSharedRef<STedsDebugger> TedsDebuggerWidget = SNew(STedsDebugger, MajorTab, SpawnTabArgs.GetOwnerWindow());
64 Записывает в TedsDebuggerInstance значение TedsDebuggerWidget
66 Вызывает MajorTab->SetContent(TedsDebuggerWidget)
68 Возвращает MajorTab
```

<a id="sym-237282"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.cpp, строка 72 · prototype

```
IMPLEMENT_MODULE(UE::Editor::DataStorage::Debug::FTedsDebuggerModule,TedsDebugger)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-237283"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::FTedsDebuggerModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.h, строка 28 · prototype

```
UE::Editor::DataStorage::Debug::FTedsDebuggerModule::FTedsDebuggerModule()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237284"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.h, строка 31 · prototype

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0238.md#sym-237277)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-237285"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.h, строка 32 · prototype

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0238.md#sym-237278)

<a id="sym-237286"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::RegisterTabSpawners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.h, строка 35 · prototype

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0238.md#sym-237279)

<a id="sym-237287"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::UnregisterTabSpawners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.h, строка 36 · prototype

```
void UE::Editor::DataStorage::Debug::FTedsDebuggerModule::UnregisterTabSpawners() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237280)

<a id="sym-237288"></a>

## UE::Editor::DataStorage::Debug::FTedsDebuggerModule::OpenTedsDebuggerTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/TedsDebuggerModule.h, строка 38 · prototype

```
TSharedRef<SDockTab> UE::Editor::DataStorage::Debug::FTedsDebuggerModule::OpenTedsDebuggerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0238.md#sym-237281)

<a id="sym-237289"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::Private::GetOperatorTypeText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 18 · function

```
FText UE::Editor::DataStorage::Debug::QueryEditor::Private::GetOperatorTypeText(EOperatorType OperatorType)
```

AST · строки 18–36

```
20 Выбор ветви — switch (OperatorType)
22   Ветка EOperatorType::Select
23     Возвращает FText::FromStringView(TEXT("Select<"))
24   Ветка EOperatorType::All
25     Возвращает FText::FromStringView(TEXT("All<"))
26   Ветка EOperatorType::Any
27     Возвращает FText::FromStringView(TEXT("Any<"))
28   Ветка EOperatorType::None
29     Возвращает FText::FromStringView(TEXT("None<"))
30   Ветка EOperatorType::Unset
31     Возвращает FText::FromStringView(TEXT("Unset<"))
32   Ветка EOperatorType::Invalid
33   Ветка default
34     Возвращает FText::FromStringView(TEXT("Invalid<"))
```

<a id="sym-237290"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::~SConditionCollectionViewWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 39 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::~SConditionCollectionViewWidget()
```

AST · строки 39–42

```
41 Вызывает Model->GetModelChangedDelegate().Remove(OnModelChangedDelegate)
```

<a id="sym-237291"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 44 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel,QueryEditor::EOperatorType InOperatorType)
```

AST · строки 44–96

```
49 Записывает в Model значение &InModel
50 Записывает в OperatorType значение InOperatorType
52 Записывает в OnModelChangedDelegate значение Model->GetModelChangedDelegate().AddRaw(this, &SConditionCollectionViewWidget::OnModelChanged)
54 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0, 3.0, 3.0, 4.0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(Private::GetOperatorTypeText(OperatorType)) ] ] +SHorizontalBox::Slot() [ SAssignNew(ColumnButtonWrap, SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .FillEmptySpace(false) [ SNullWidget::NullWidget ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TedsQueryEditor_OpType_>", ">")) ] ] ] ]
95 Вызывает SetCanTick(true)
```

<a id="sym-237292"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 98 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 98–172

```
100 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
102 Вызывает ColumnButtonWrap->ClearChildren()
103 Вызывает SetCanTick(false)
105 Записывает в ButtonStyle значение FButtonStyle(FCoreStyle::Get().GetWidgetStyle< FButtonStyle >( "Button" )) .SetHoveredForeground(FSlateColor(FLinearColor(0.9f, 0.0f, 0.0f, 1.0f)))
108 Если (Model->CountConditionsOfOperator(OperatorType) != 0)
110   Вызывает Model->ForEachCondition([this](FTedsQueryEditorModel&, FConditionEntryHandle Handle) { if (Model->GetOperatorType(Handle) != OperatorType) { return; } // TODO Add styling to the button to go red and put an "X" to signal clicking // will remove the column const UScriptStruct* Type = Model->GetColumnScriptStruct(Handle); FText TempName = FText::FromString(Type->GetName()); TSharedRef<STextBlock> TextNameOfColumn = SNew(STextBlock) .Text(TempName); TSharedRef<SOverlay> ButtonContent = SNew(SOverlay); TSharedRef<SButton> Button = SNew(SButton) .Text(TempName) .OnClicked_Lambda( [this, Handle]() -> FReply { Model->SetOperatorType(Handle, EOperatorType::Unset); return FReply::Handled(); }) .IsEnabled_Lambda( [this, Handle]() -> bool { return Model->CanSetOperatorType(Handle, EOperatorType::Unset).Key; }) .Content() [ TextNameOfColumn ]; STextBlock* TextBlockPtr = &TextNameOfColumn.Get(); Button->SetOnHovered(FSimpleDelegate::CreateLambda([TextBlockPtr]() { TextBlockPtr->SetVisibility(EVisibility::Hidden); })); Button->SetOnUnhovered(FSimpleDelegate::CreateLambda([TextBlockPtr, TempName]() { TextBlockPtr->SetVisibility(EVisibility::Visible); })); ButtonContent->AddSlot() [ Button ]; ColumnButtonWrap->AddSlot() [ ButtonContent ]; })
164 Иначе
166   Операция — ColumnButtonWrap->AddSlot() [ SNullWidget::NullWidget ]
```

<a id="sym-237293"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 111 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102(FTedsQueryEditorModel&, FConditionEntryHandle Handle)
```

Лямбда AST · строки 111–162

```
110 Захват лямбды — [this]
112 Если (Model->GetOperatorType(Handle) != OperatorType)
114   Завершает вызов без значения
118 Объявляет — const UScriptStruct* Type = Model->GetColumnScriptStruct(Handle);
119 Объявляет — FText TempName = FText::FromString(Type->GetName());
121 Объявляет — TSharedRef<STextBlock> TextNameOfColumn = SNew(STextBlock) .Text(TempName);
124 Объявляет — TSharedRef<SOverlay> ButtonContent = SNew(SOverlay);
126 Объявляет — TSharedRef<SButton> Button = SNew(SButton) .Text(TempName) .OnClicked_Lambda( [this, Handle]() -> FReply { Model->SetOperatorType(Handle, EOperatorType::Unset); return FReply::Handled(); }) .IsEnabled_Lambda( [this, Handle]() -> bool { return Model->CanSetOperatorType(Handle, EOperatorType::Unset).Key; }) .Content() [ TextNameOfColumn ];
141 Объявляет — STextBlock* TextBlockPtr = &TextNameOfColumn.Get();
142 Вызывает Button->SetOnHovered(FSimpleDelegate::CreateLambda([TextBlockPtr]() { TextBlockPtr->SetVisibility(EVisibility::Hidden); }))
146 Вызывает Button->SetOnUnhovered(FSimpleDelegate::CreateLambda([TextBlockPtr, TempName]() { TextBlockPtr->SetVisibility(EVisibility::Visible); }))
152 Операция — ButtonContent->AddSlot() [ Button ]
157 Операция — ColumnButtonWrap->AddSlot() [ ButtonContent ]
```

<a id="sym-237294"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 129 · function

```
FReply UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0202()
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [this, Handle]
130 Вызывает Model->SetOperatorType(Handle, EOperatorType::Unset)
131 Возвращает FReply::Handled()
```

<a id="sym-237295"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 134 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0302()
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this, Handle]
135 Возвращает Model->CanSetOperatorType(Handle, EOperatorType::Unset).Key
```

<a id="sym-237296"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 143 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0402()
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [TextBlockPtr]
144 Вызывает TextBlockPtr->SetVisibility(EVisibility::Hidden)
```

<a id="sym-237297"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 147 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick::__anona0f9608a0102::__anona0f9608a0502()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [TextBlockPtr, TempName]
148 Вызывает TextBlockPtr->SetVisibility(EVisibility::Visible)
```

<a id="sym-237298"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.cpp, строка 174 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::OnModelChanged()
```

AST · строки 174–178

```
176 Вызывает SetCanTick(true)
177 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-237299"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.h, строка 19 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::SLATE_BEGIN_ARGS(SConditionCollectionViewWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-237300"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::~SConditionCollectionViewWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.h, строка 22 · prototype

```
SLATE_END_ARGS () UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::~SConditionCollectionViewWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-237301"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.h, строка 23 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel,EOperatorType InOperatorType)
```

Реализация для этой записи пока не установлена.

<a id="sym-237302"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.h, строка 24 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0238.md#sym-237292)

<a id="sym-237303"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionCollectionViewWidget.h, строка 28 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionCollectionViewWidget::OnModelChanged()
```

[Разбор связанной реализации](symbols-0238.md#sym-237298)

<a id="sym-237304"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionSelectionCollectionWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionCollectionWidget.cpp, строка 6 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionSelectionCollectionWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel)
```

AST · строки 6–9

```
8 Записывает в Model значение &InModel
```

<a id="sym-237305"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionSelectionCollectionWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionCollectionWidget.h, строка 16 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionSelectionCollectionWidget::SLATE_BEGIN_ARGS(SConditionSelectionCollectionWidget)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-237306"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionSelectionCollectionWidget::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionCollectionWidget.h, строка 17 · prototype

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionSelectionCollectionWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237307"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FComboItem::IsValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 21 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FComboItem::IsValid() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает Handle.IsValid()
```

<a id="sym-237308"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FComboItem::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 22 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FComboItem::Reset()
```

Передаёт управление Handle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает Handle.Reset()
```

<a id="sym-237309"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnConditionCollectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 25 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnConditionCollectionChanged()
```

AST · строки 25–29

```
27 Вызывает PopulateComboItems()
28 Вызывает FilterComboItems()
```

<a id="sym-237310"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::~SConditionComboWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 31 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::~SConditionComboWidget()
```

AST · строки 31–34

```
33 Вызывает Model->GetModelChangedDelegate().Remove(ConditionCollectionChangedHandle)
```

<a id="sym-237311"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 36 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel,QueryEditor::EOperatorType InConditionType)
```

AST · строки 36–96

```
38 Записывает в Model значение &InModel
40 Вызывает check(InConditionType != EOperatorType::Invalid)
41 Записывает в ConditionType значение InConditionType
43 Записывает в ConditionCollectionChangedHandle значение Model->GetModelChangedDelegate().AddRaw(this, &SConditionComboWidget::OnConditionCollectionChanged)
47 Записывает в ComboBoxMenuContent значение SNew(SBox) .MinDesiredWidth(400.0f) .MaxDesiredHeight(500.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Fill) .Padding(4.0f, 2.0f) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SConditionComboWidget::OnSearchBoxTextChanged) .OnTextCommitted(this, &SConditionComboWidget::OnSearchBoxTextCommitted) ] +SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(ComboListView, SListView<TSharedPtr<FComboItem>>) .ListItemsSource(&FilteredComboItems) .OnSelectionChanged(this, &SConditionComboWidget::OnSelectionChanged) .OnGenerateRow(this, &SConditionComboWidget::GenerateMenuItemRow) .OnKeyDownHandler(this, &SConditionComboWidget::OnKeyDownHandler) .SelectionMode(ESelectionMode::Single) ] ]
74 Вызывает SComboButton::Construct(SComboButton::FArguments() .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox").ComboButtonStyle) .ButtonContent() [ SNew(STextBlock) .Text(FText::FromString("+")) ] .MenuContent() [ ComboBoxMenuContent.ToSharedRef() ] .CollapseMenuOnParentFocus(true) .OnComboBoxOpened_Lambda([this]() { Model->RegenerateColumnsList(); PopulateComboItems(); SearchBox->SetText(FText::GetEmpty()); }) )
93 Вызывает SetMenuContentWidgetToFocus(SearchBox)
95 Вызывает PopulateComboItems()
```

<a id="sym-237312"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::Construct::__anonb24572f90102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 87 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::Construct::__anonb24572f90102()
```

Лямбда AST · строки 87–91

```
86 Захват лямбды — [this]
88 Вызывает Model->RegenerateColumnsList()
89 Вызывает PopulateComboItems()
90 Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-237313"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 98 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems()
```

AST · строки 98–120

```
100 Вызывает ComboItems.Reset()
101 Вызывает FilteredComboItems.Reset()
102 Вызывает Model->GenerateValidOperatorChoices(ConditionType, [this](const FTedsQueryEditorModel&, const QueryEditor::FConditionEntryHandle& Handle) { FComboItem ComboItem; ComboItem.Handle = Handle; ComboItems.Emplace(MakeShared<FComboItem>(ComboItem)); })
111 Вызывает Algo::Sort(ComboItems, [this](TSharedPtr<FComboItem>& A, TSharedPtr<FComboItem>& B)->bool { const UScriptStruct* AStruct = Model->GetColumnScriptStruct(A->Handle); const UScriptStruct* BStruct = Model->GetColumnScriptStruct(B->Handle); return AStruct->GetFName().Compare(BStruct->GetFName()) < 0; })
118 Вызывает FilteredComboItems.Append(ComboItems)
119 Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-237314"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems::__anonb24572f90202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 103 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems::__anonb24572f90202(const FTedsQueryEditorModel&, const QueryEditor::FConditionEntryHandle& Handle)
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [this]
104 Объявляет — FComboItem ComboItem;
105 Записывает в ComboItem.Handle значение Handle
106 Вызывает ComboItems.Emplace(MakeShared<FComboItem>(ComboItem))
```

<a id="sym-237315"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems::__anonb24572f90302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 112 · function

```
bool UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems::__anonb24572f90302(TSharedPtr<FComboItem>& A, TSharedPtr<FComboItem>& B)
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [this]
113 Объявляет — const UScriptStruct* AStruct = Model->GetColumnScriptStruct(A->Handle);
114 Объявляет — const UScriptStruct* BStruct = Model->GetColumnScriptStruct(B->Handle);
115 Возвращает AStruct->GetFName().Compare(BStruct->GetFName()) < 0
```

<a id="sym-237316"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FilterComboItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 122 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FilterComboItems()
```

AST · строки 122–161

```
125 Вызывает FilteredComboItems.Reset()
127 Если (SearchText.IsEmpty())
129   Вызывает FilteredComboItems.Append(ComboItems)
131 Иначе
133   Объявляет — TArray<FString> SearchTokens;
134   Вызывает SearchText.ToString().ParseIntoArrayWS(SearchTokens)
136   Перебор — for (TSharedPtr<FComboItem> ComboItem : ComboItems)
138     Если (const UScriptStruct* ColumnType = Model->GetColumnScriptStruct(ComboItem->Handle))
140       Объявляет — const FString ColumnName = ColumnType->GetName();
142       Объявляет — bool bAllTokensMatch = true;
143       Перебор — for (const FString& SearchToken : SearchTokens)
145         Если (ColumnName.IsEmpty() || !ColumnName.Contains(SearchToken, ESearchCase::Type::IgnoreCase))
147           Записывает в bAllTokensMatch значение false
148           Выходит из ближайшего цикла или switch — break;
152       Если (bAllTokensMatch)
154         Вызывает FilteredComboItems.Add(ComboItem)
160 Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-237317"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnKeyDownHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 164 · function

```
FReply UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 164–182

```
166 Если (InKeyEvent.GetKey() == EKeys::Enter && FilteredComboItems.Num() > 0)
168   Если (ComboListView->GetNumItemsSelected() > 0)
171     Вызывает SelectItem(ComboListView->GetSelectedItems()[0])
173   Иначе
175     Вызывает SelectItem(FilteredComboItems[0])
178   Возвращает FReply::Handled()
181 Возвращает FReply::Unhandled()
```

<a id="sym-237318"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 185 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSelectionChanged(TSharedPtr<FComboItem> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 185–191

```
187 Если (NewSelection && SelectInfo == ESelectInfo::OnMouseClick)
189   Вызывает SelectItem(NewSelection)
```

<a id="sym-237319"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnGenerateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 193 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnGenerateWidget(TSharedPtr<FComboItem> Item)
```

AST · строки 193–200

```
195 Объявляет — const UScriptStruct* ColumnType = Model->GetColumnScriptStruct(Item->Handle);
196 Объявляет — const FText ColumnName = ColumnType ? FText::FromString(ColumnType->GetName()) : LOCTEXT("UnknownColumnName", "Unknown Column Type");
198 Возвращает SNew(STextBlock) .Text(ColumnName)
```

<a id="sym-237320"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::GenerateMenuItemRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 202 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::GenerateMenuItemRow(TSharedPtr<FComboItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 202–210

```
204 Возвращает SNew(SComboRow<TSharedPtr<FComboItem>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) .Padding(FMargin(8.0f, 3.f)) [ OnGenerateWidget(InItem) ]
```

<a id="sym-237321"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 212 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 212–216

```
214 Записывает в SearchText значение InSearchText
215 Вызывает FilterComboItems()
```

<a id="sym-237322"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextCommitted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 219 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

AST · строки 219–225

```
221 Если ((InCommitType == ETextCommit::Type::OnEnter) && FilteredComboItems.Num() > 0)
223   Вызывает SelectItem(FilteredComboItems[0])
```

<a id="sym-237323"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::SelectItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.cpp, строка 227 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::SelectItem(TSharedPtr<FComboItem> InItem)
```

AST · строки 227–235

```
229 Объявляет — EErrorCode ErrorCode = Model->SetOperatorType(InItem->Handle, ConditionType);
230 Если (ErrorCode != EErrorCode::Success)
232   Вызывает UE_LOGF(LogEditorDataStorage, Error, "Could not set model condition: [%d]", static_cast<int>(ErrorCode))
234 Вызывает ComboListView->ClearSelection()
```

<a id="sym-237324"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 20 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::SLATE_BEGIN_ARGS(SConditionComboWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-237325"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::~SConditionComboWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 23 · prototype

```
SLATE_END_ARGS () UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::~SConditionComboWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-237326"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnConditionCollectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 24 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnConditionCollectionChanged()
```

[Разбор связанной реализации](symbols-0238.md#sym-237309)

<a id="sym-237327"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 25 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel,QueryEditor::EOperatorType InConditionType)
```

[Разбор связанной реализации](symbols-0238.md#sym-237311)

<a id="sym-237328"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 30 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::PopulateComboItems()
```

[Разбор связанной реализации](symbols-0238.md#sym-237313)

<a id="sym-237329"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FilterComboItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 31 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::FilterComboItems()
```

[Разбор связанной реализации](symbols-0238.md#sym-237316)

<a id="sym-237330"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 33 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSelectionChanged(TSharedPtr<FComboItem> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0238.md#sym-237318)

<a id="sym-237331"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnKeyDownHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 34 · prototype

```
FReply UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237317)

<a id="sym-237332"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnGenerateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnGenerateWidget(TSharedPtr<FComboItem> Item)
```

[Разбор связанной реализации](symbols-0238.md#sym-237319)

<a id="sym-237333"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::GenerateMenuItemRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 36 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::GenerateMenuItemRow(TSharedPtr<FComboItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0238.md#sym-237320)

<a id="sym-237334"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 38 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0238.md#sym-237321)

<a id="sym-237335"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextCommitted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 39 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::OnSearchBoxTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0238.md#sym-237322)

<a id="sym-237336"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::SelectItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsConditionSelectionComboWidget.h, строка 41 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SConditionComboWidget::SelectItem(TSharedPtr<FComboItem> InItem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237323)

<a id="sym-237337"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 9 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel)
```

AST · строки 9–63

```
11 Записывает в Model значение &InModel
13 Вызывает GenerateHierarchyList()
15 Операция — ChildSlot [ SAssignNew(SearchableComboBox, SSearchableComboBox) .OptionsSource(&Hierarchies) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> SelectedItem, ESelectInfo::Type SelectInfo) { if (!SelectedItem) { return; } if (const RelationTypeHandle* Handle = RelationHandleByDisplayName.Find(*SelectedItem)) { Model->SetRelationType(*Handle); } else { Model->SetHierarchy(FName(*SelectedItem)); } }) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock) .Text(FText::FromString(InItem.IsValid() ? *InItem : FString())); }) .OnComboBoxOpening_Lambda([this]() { GenerateHierarchyList(); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { if (Model->HasRelationType()) { const RelationTypeHandle SelectedHandle = Model->GetRelationType(); for (const TTuple<FString, RelationTypeHandle>& Pair : RelationHandleByDisplayName) { if (Pair.Value == SelectedHandle) { return FText::FromString(Pair.Key); } } } return FText::FromName(Model->GetHierarchyName()); }) ] ]
```

<a id="sym-237338"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 20 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910102(TSharedPtr<FString> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 20–33

```
19 Захват лямбды — [this]
21 Если (!SelectedItem)
23   Завершает вызов без значения
25 Если (const RelationTypeHandle* Handle = RelationHandleByDisplayName.Find(*SelectedItem))
27   Вызывает Model->SetRelationType(*Handle)
29 Иначе
31   Вызывает Model->SetHierarchy(FName(*SelectedItem))
```

<a id="sym-237339"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 35 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910202(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — []
36 Возвращает SNew(STextBlock) .Text(FText::FromString(InItem.IsValid() ? *InItem : FString()))
```

<a id="sym-237340"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 40 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910302()
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [this]
41 Вызывает GenerateHierarchyList()
```

<a id="sym-237341"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 47 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::Construct::__anoncbc611910402()
```

Лямбда AST · строки 47–60

```
46 Захват лямбды — [this]
48 Если (Model->HasRelationType())
50   Объявляет — const RelationTypeHandle SelectedHandle = Model->GetRelationType();
51   Перебор — for (const TTuple<FString, RelationTypeHandle>& Pair : RelationHandleByDisplayName)
53     Если (Pair.Value == SelectedHandle)
55       Возвращает FText::FromString(Pair.Key)
59 Возвращает FText::FromName(Model->GetHierarchyName())
```

<a id="sym-237342"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 65 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList()
```

AST · строки 65–85

```
67 Вызывает Hierarchies.Empty()
68 Вызывает RelationHandleByDisplayName.Empty()
70 Вызывает Model->GetTedsInterface().ListHierarchyNames([this](const FName& HierarchyName) { Hierarchies.Add(MakeShared<FString>(HierarchyName.ToString())); })
75 Вызывает Model->GetTedsInterface().ListRelationTypes([this](RelationTypeHandle Handle, const FName& Name) { const FTedsRelationTraits* Traits = Model->GetTedsInterface().GetRelationTypeTraits(Handle); if (Traits && Traits->HierarchyMode != EHierarchyMode::Disabled) { FString DisplayName = Name.ToString() + TEXT(" (relation)"); RelationHandleByDisplayName.Add(DisplayName, Handle); Hierarchies.Add(MakeShared<FString>(MoveTemp(DisplayName))); } })
```

<a id="sym-237343"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList::__anoncbc611910502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 71 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList::__anoncbc611910502(const FName& HierarchyName)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Вызывает Hierarchies.Add(MakeShared<FString>(HierarchyName.ToString()))
```

<a id="sym-237344"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList::__anoncbc611910602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.cpp, строка 76 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList::__anoncbc611910602(RelationTypeHandle Handle, const FName& Name)
```

Лямбда AST · строки 76–84

```
75 Захват лямбды — [this]
77 Объявляет — const FTedsRelationTraits* Traits = Model->GetTedsInterface().GetRelationTypeTraits(Handle);
78 Если (Traits && Traits->HierarchyMode != EHierarchyMode::Disabled)
80   Объявляет — FString DisplayName = Name.ToString() + TEXT(" (relation)");
81   Вызывает RelationHandleByDisplayName.Add(DisplayName, Handle)
82   Вызывает Hierarchies.Add(MakeShared<FString>(MoveTemp(DisplayName)))
```

<a id="sym-237345"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.h, строка 13 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::SLATE_BEGIN_ARGS(SHierarchyComboWidget)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-237346"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.h, строка 14 · prototype

```
UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237347"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsHierarchySelectionComboWidget.h, строка 19 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SHierarchyComboWidget::GenerateHierarchyList()
```

[Разбор связанной реализации](symbols-0238.md#sym-237342)

<a id="sym-237348"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::~SResultsView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 32 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::~SResultsView()
```

AST · строки 32–45

```
34 Вызывает Model->GetModelChangedDelegate().Remove(ModelChangedDelegateHandle)
35 Вызывает Model->OnTableViewerRefreshRequired().Remove(TableViewerRefreshRequiredDelegateHandle)
37 Если (CountQueryHandle != InvalidQueryHandle)
39   Если (ICoreProvider* TedsInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
41     Вызывает TedsInterface->UnregisterQuery(CountQueryHandle)
43   Записывает в CountQueryHandle значение InvalidQueryHandle
```

<a id="sym-237349"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 47 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel)
```

AST · строки 47–123

```
49 Объявляет — using namespace UE::Editor::DataStorage::QueryStack;
51 Записывает в Model значение &InModel
52 Записывает в ModelChangedDelegateHandle значение Model->GetModelChangedDelegate().AddRaw(this, &SResultsView::OnModelChanged)
53 Записывает в TableViewerRefreshRequiredDelegateHandle значение Model->OnTableViewerRefreshRequired().AddRaw(this, &SResultsView::OnTableViewerRefreshRequired)
55 Записывает в UiProvider значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
56 Вызывает checkf(UiProvider, TEXT("Cannot create SResultsView without TEDS UI"))
59 Вызывает CreateRowHandleColumn()
61 Записывает в QueryNode значение MakeShared<FQueryNode>(Model->GetTedsInterface())
63 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SSplitter) +SSplitter::Slot() .Value(0.5f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBoxSlot, SBorder) [ CreateSearchBox() ] ] +SVerticalBox::Slot() .FillContentHeight(1.0f) [ SAssignNew(TableViewerSlot, SBorder) [ CreateTableViewer() ] ] ] +SSplitter::Slot() .Value(0.5f) [ SAssignNew(RowDetailsNavigator, SRowDetailsNavigator) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text_Lambda([this]() { ICoreProvider& TedsInterface = Model->GetTedsInterface(); FQueryResult QueryResult = TedsInterface.RunQuery(CountQueryHandle); if (QueryResult.Completed == FQueryResult::ECompletion::Fully) { FString String = FString::Printf(TEXT("Element Count: %u"), QueryResult.Count.load()); return FText::FromString(String); } else { return FText::FromString(TEXT("Invalid query")); } }) ] ]
117 Записывает в RowQueryStack значение MakeShared<FRowMonitorNode>(Model->GetTedsInterface(), RowQueryStack, QueryNode)
119 Если (RowHandleColumn)
121   Вызывает TableViewer->AddCustomRowWidget(RowHandleColumn.ToSharedRef())
```

<a id="sym-237350"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Construct::__anon94507d020102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 101 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Construct::__anon94507d020102()
```

Лямбда AST · строки 101–113

```
100 Захват лямбды — [this]
102 Объявляет — ICoreProvider& TedsInterface = Model->GetTedsInterface();
103 Объявляет — FQueryResult QueryResult = TedsInterface.RunQuery(CountQueryHandle);
104 Если (QueryResult.Completed == FQueryResult::ECompletion::Fully)
106   Объявляет — FString String = FString::Printf(TEXT("Element Count: %u"), QueryResult.Count.load());
107   Возвращает FText::FromString(String)
109 Иначе
111   Возвращает FText::FromString(TEXT("Invalid query"))
```

<a id="sym-237351"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 125 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 125–178

```
127 Объявляет — using namespace UE::Editor::DataStorage::Queries;
129 Объявляет — ICoreProvider& TedsInterface = Model->GetTedsInterface();
131 Если (bModelDirty)
134   Объявляет — FQueryDescription CountQueryDescription = Model->GenerateNoSelectQueryDescription();
136   Если (CountQueryHandle != InvalidQueryHandle)
138     Вызывает TedsInterface.UnregisterQuery(CountQueryHandle)
139     Записывает в CountQueryHandle значение InvalidQueryHandle
141   Записывает в CountQueryHandle значение TedsInterface.RegisterQuery(MoveTemp(CountQueryDescription))
145   Объявляет — FQueryDescription TableViewerQueryDescription = Model->GenerateQueryDescription();
147   Объявляет — RowHandle GeneralPurposeRowHandle = UiProvider->FindPurpose(UiProvider->GetGeneralWidgetPurposeID());
148   Объявляет — RowHandle DefaultPurposeRowHandle = UiProvider->FindPurpose(UiProvider->GetDefaultWidgetPurposeID());
151   Вызывает TedsInterface.SetParentRow(UiProvider->GetWidgetPurposeHierarchyHandle(), GeneralPurposeRowHandle, DefaultPurposeRowHandle)
154   Вызывает TableViewer->SetColumns(TArray<TWeakObjectPtr<const UScriptStruct>>(TableViewerQueryDescription.SelectionTypes))
157   Вызывает TedsInterface.SetParentRow(UiProvider->GetWidgetPurposeHierarchyHandle(), GeneralPurposeRowHandle, InvalidRowHandle)
160   Если (RowHandleColumn)
162     Вызывает TableViewer->AddCustomRowWidget(RowHandleColumn.ToSharedRef())
166   Если (TableViewerQueryDescription.ConditionTypes.Num() || TableViewerQueryDescription.SelectionTypes.Num())
168     Вызывает QueryNode->SetQuery(MoveTemp(TableViewerQueryDescription))
170   Иначе
172     Вызывает QueryNode->ClearQuery()
176   Записывает в bModelDirty значение false
```

<a id="sym-237352"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::GetViewMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 180 · function

```
ETableViewMode::Type UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::GetViewMode() const
```

AST · строки 180–183

```
182 Возвращает ResultsViewMode
```

<a id="sym-237353"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::SetViewMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 185 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::SetViewMode(ETableViewMode::Type InViewMode)
```

AST · строки 185–190

```
187 Записывает в ResultsViewMode значение InViewMode
188 Вызывает TableViewerSlot->SetContent(CreateTableViewer())
189 Вызывает SearchBoxSlot->SetContent(CreateSearchBox())
```

<a id="sym-237354"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 192 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnModelChanged()
```

AST · строки 192–196

```
194 Записывает в bModelDirty значение true
195 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-237355"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnTableViewerRefreshRequired

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 198 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnTableViewerRefreshRequired()
```

AST · строки 198–205

```
200 Если (!Model->HasRelationType())
202   Записывает в HierarchyHandle значение Model->GetHierarchy()
204 Вызывает TableViewerSlot->SetContent(CreateTableViewer())
```

<a id="sym-237356"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 207 · function

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateRowHandleColumn()
```

AST · строки 207–218

```
209 Объявляет — auto AssignWidgetToColumn = [this](IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { RowHandleColumn = MakeShared<FTedsTableViewerColumn>(TEXT("Row Handle"), WidgetConstructor); return false; };
215 Вызывает UiProvider->CreateWidgetConstructors( UiProvider->FindPurpose(IUiProvider::FPurposeInfo("General", "Cell", "RowHandle").GeneratePurposeID()), FMetaDataView(), AssignWidgetToColumn)
```

<a id="sym-237357"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateRowHandleColumn::__anon94507d020202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 210 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateRowHandleColumn::__anon94507d020202(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [this]
211 Записывает в RowHandleColumn значение MakeShared<FTedsTableViewerColumn>(TEXT("Row Handle"), WidgetConstructor)
212 Возвращает false
```

<a id="sym-237358"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 220 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer()
```

AST · строки 220–300

```
222 Объявляет — TSharedPtr<FMetaData> DebuggerMetaData = MakeShared<FMetaData>();
223 Вызывает DebuggerMetaData->AddOrSetMutableData("bUseDisplayNameTooltip", false)
225 Выбор ветви — switch (ResultsViewMode)
227   Ветка ETableViewMode::List
228     Записывает в TableViewer значение SNew(STedsTableViewer) .QueryStack(RowQueryStack) .GenericMetaData(DebuggerMetaData) .ShowHiddenRows(Model->GetShowHiddenRows()) .EmptyRowsMessage(LOCTEXT("EmptyRowsMessage", "The provided query has no results.")) .OnSelectionChanged(STedsTableViewer::FOnSelectionChanged::CreateLambda( [this](RowHandle SelectedRow, ESelectInfo::Type SelectInfo) { if(RowDetailsNavigator) { if(SelectedRow != InvalidRowHandle) { RowDetailsNavigator->SetRow(SelectedRow); } else { RowDetailsNavigator->ClearRow(); } } }))
248     Выходит из ближайшего цикла или switch — break;
250   Ветка ETableViewMode::Tree
252     Если (Model->HasRelationType())
254       Записывает в HierarchyData значение MakeShared<FRelationTypeHierarchyViewerData>(Model->GetRelationType())
256     Иначе
258       Записывает в HierarchyData значение MakeShared<FHierarchyViewerData>(Model->GetTedsInterface(), HierarchyHandle)
261     Записывает в TableViewer значение SNew(SHierarchyViewer, HierarchyData) .AllNodeProvider(RowQueryStack) .GenericMetaData(DebuggerMetaData) .ShowHiddenRows(Model->GetShowHiddenRows()) .EmptyRowsMessage(LOCTEXT("EmptyRowsMessage", "The provided query has no results.")) .OnSelectionChanged(STedsTableViewer::FOnSelectionChanged::CreateLambda( [this](RowHandle SelectedRow, ESelectInfo::Type SelectInfo) { if(RowDetailsNavigator) { if(SelectedRow != InvalidRowHandle) { RowDetailsNavigator->SetRow(SelectedRow); } else { RowDetailsNavigator->ClearRow(); } } }))
282     Выходит из ближайшего цикла или switch — break;
285   Ветка ETableViewMode::Tile
286     Операция — [[fallthrough]];
287   Ветка default
288     Вызывает checkf(false, TEXT("Unknown view mode requested! Make sure the options in the UI to select view modes matches the implementation"))
289     Возвращает SNullWidget::NullWidget
292 Если (RowDetailsNavigator)
294   Вызывает RowDetailsNavigator->ClearRow()
297 Записывает в bModelDirty значение true
299 Возвращает TableViewer->AsWidget()
```

<a id="sym-237359"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer::__anon94507d020302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 235 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer::__anon94507d020302(RowHandle SelectedRow, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 235–247

```
234 Захват лямбды — [this]
236 Если (RowDetailsNavigator)
238   Если (SelectedRow != InvalidRowHandle)
240     Вызывает RowDetailsNavigator->SetRow(SelectedRow)
242   Иначе
244     Вызывает RowDetailsNavigator->ClearRow()
```

<a id="sym-237360"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer::__anon94507d020402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 269 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer::__anon94507d020402(RowHandle SelectedRow, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 269–281

```
268 Захват лямбды — [this]
270 Если (RowDetailsNavigator)
272   Если (SelectedRow != InvalidRowHandle)
274     Вызывает RowDetailsNavigator->SetRow(SelectedRow)
276   Иначе
278     Вызывает RowDetailsNavigator->ClearRow()
```

<a id="sym-237361"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateSearchBox

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.cpp, строка 302 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateSearchBox()
```

AST · строки 302–314

```
305 Объявляет — STedsSearchBox::ESearchableQueryFlags QueryFlags = (ResultsViewMode == ETableViewMode::Tree) ? STedsSearchBox::ESearchableQueryFlags::ForceRefreshOnUpdate : STedsSearchBox::ESearchableQueryFlags::RefreshOnUpdate;
310 Возвращает SNew(STedsSearchBox) .InSearchableQueryNode(QueryNode) .InSearchableQueryFlags(QueryFlags) .OutSearchNode(&RowQueryStack)
```

<a id="sym-237362"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 38 · function

```
UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::SLATE_BEGIN_ARGS(SResultsView)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-237363"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::~SResultsView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 41 · prototype

```
SLATE_END_ARGS () UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::~SResultsView()
```

Реализация для этой записи пока не установлена.

<a id="sym-237364"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 42 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Construct(const FArguments & InArgs,FTedsQueryEditorModel & InModel)
```

[Разбор связанной реализации](symbols-0238.md#sym-237349)

<a id="sym-237365"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 43 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0238.md#sym-237351)

<a id="sym-237366"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::GetViewMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 45 · prototype

```
ETableViewMode::Type UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::GetViewMode() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237352)

<a id="sym-237367"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::SetViewMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 46 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::SetViewMode(ETableViewMode::Type InViewMode)
```

[Разбор связанной реализации](symbols-0238.md#sym-237353)

<a id="sym-237368"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 50 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnModelChanged()
```

[Разбор связанной реализации](symbols-0238.md#sym-237354)

<a id="sym-237369"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnTableViewerRefreshRequired

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 51 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::OnTableViewerRefreshRequired()
```

[Разбор связанной реализации](symbols-0238.md#sym-237355)

<a id="sym-237370"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 52 · prototype

```
void UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateRowHandleColumn()
```

[Разбор связанной реализации](symbols-0238.md#sym-237356)

<a id="sym-237371"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateTableViewer()
```

[Разбор связанной реализации](symbols-0238.md#sym-237358)

<a id="sym-237372"></a>

## UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateSearchBox

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/QueryEditor/TedsQueryEditorResultsView.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::QueryEditor::SResultsView::CreateSearchBox()
```

[Разбор связанной реализации](symbols-0238.md#sym-237361)

<a id="sym-237373"></a>

## UE::Editor::DataStorage::Debug::Private::OnNavigateHyperlink

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 26 · function

```
void UE::Editor::DataStorage::Debug::Private::OnNavigateHyperlink(ICoreProvider * DataStorage,RowHandle TargetRowHandle,RowHandle UiRowHandle)
```

AST · строки 26–54

```
28 Объявляет — const FSceneOutlinerColumn* TedsOutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(UiRowHandle);
30 Если (!TedsOutlinerColumn)
32   Завершает вызов без значения
35 Объявляет — TSharedPtr<ISceneOutliner> OwningTableViewer = TedsOutlinerColumn->Outliner.Pin();
37 Если (!OwningTableViewer)
39   Завершает вызов без значения
43 Если (FSceneOutlinerTreeItemPtr TreeItem = OwningTableViewer->GetTreeItem(TargetRowHandle))
45   Вызывает OwningTableViewer->SetSelection([TreeItem](ISceneOutlinerTreeItem& Item) { return Item.GetID() == TreeItem->GetID(); })
50   Вызывает OwningTableViewer->FrameSelectedItems()
52   Завершает вызов без значения
```

<a id="sym-237374"></a>

## UE::Editor::DataStorage::Debug::Private::OnNavigateHyperlink::__anona3de2b270102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 46 · function

```
UE::Editor::DataStorage::Debug::Private::OnNavigateHyperlink::__anona3de2b270102(ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [TreeItem]
47 Возвращает Item.GetID() == TreeItem->GetID()
```

<a id="sym-237375"></a>

## URowReferenceWidgetFactory::~URowReferenceWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 58 · function

```
URowReferenceWidgetFactory::~URowReferenceWidgetFactory()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-237376"></a>

## URowReferenceWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 62 · function

```
void URowReferenceWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 62–75

```
65 Объявляет — using namespace UE::Editor::DataStorage::Queries;
68 Вызывает DataStorageUi.RegisterWidgetFactory<FRowReferenceWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FTypedElementRowReferenceColumn>())
72 Вызывает DataStorageUi.RegisterWidgetFactory<FRowReferenceWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementRowReferenceColumn>())
```

<a id="sym-237377"></a>

## FRowReferenceWidgetConstructor::FRowReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 77 · function

```
FRowReferenceWidgetConstructor::FRowReferenceWidgetConstructor()
```

AST · строки 77–80

```
78 Инициализирует — : Super(FRowReferenceWidgetConstructor::StaticStruct())
79 Пустое тело функции.
```

<a id="sym-237378"></a>

## FRowReferenceWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 82 · function

```
TSharedPtr<SWidget> FRowReferenceWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 82–115

```
87 Объявляет — using namespace UE::Editor::DataStorage;
89 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
91 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
92 Вызывает NumberFormattingOptions.SetUseGrouping(false)
94 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(Binder.BindData(&FTypedElementRowReferenceColumn::Row, [NumberFormattingOptions] (const RowHandle& Row) { return FText::AsNumber(Row, &NumberFormattingOptions); })) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .ToolTipText(Binder.BindData(&FTypedElementRowReferenceColumn::Row, [DataStorage] (const RowHandle& Row) { if (FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(Row)) { return FText::FromString(LabelColumn->Label); } return FText::GetEmpty(); })) .OnNavigate(FSimpleDelegate::CreateStatic(&Debug::Private::OnNavigateHyperlink, DataStorage, TargetRow, WidgetRow)) ]
```

<a id="sym-237379"></a>

## FRowReferenceWidgetConstructor::CreateWidget::__anona3de2b270202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 100 · function

```
FRowReferenceWidgetConstructor::CreateWidget::__anona3de2b270202(const RowHandle& Row)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [NumberFormattingOptions]
101 Возвращает FText::AsNumber(Row, &NumberFormattingOptions)
```

<a id="sym-237380"></a>

## FRowReferenceWidgetConstructor::CreateWidget::__anona3de2b270302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.cpp, строка 105 · function

```
FRowReferenceWidgetConstructor::CreateWidget::__anona3de2b270302(const RowHandle& Row)
```

Лямбда AST · строки 105–112

```
104 Захват лямбды — [DataStorage]
106 Если (FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(Row))
108   Возвращает FText::FromString(LabelColumn->Label)
111 Возвращает FText::GetEmpty()
```

<a id="sym-237381"></a>

## URowReferenceWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.h, строка 23 · prototype

```
void URowReferenceWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237376)

<a id="sym-237382"></a>

## FRowReferenceWidgetConstructor::FRowReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.h, строка 33 · prototype

```
FRowReferenceWidgetConstructor::FRowReferenceWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237377)

<a id="sym-237383"></a>

## FRowReferenceWidgetConstructor::~FRowReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.h, строка 34 · prototype

```
FRowReferenceWidgetConstructor::~FRowReferenceWidgetConstructor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237384"></a>

## FRowReferenceWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/RowReferenceWidget.h, строка 36 · prototype

```
TSharedPtr<SWidget> FRowReferenceWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0238.md#sym-237378)

<a id="sym-237385"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 38 · function

```
void UE::Editor::DataStorage::Debug::SScopeHierarchyTab::Construct(const FArguments & InArgs)
```

AST · строки 38–62

```
40 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
41 Вызывает checkf(Storage, TEXT("Cannot create the Scope Hierarchy Tab without TEDS Core"))
42 Записывает в DataStorageUi значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
44 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SNew(SSplitter) +SSplitter::Slot() .Value(0.5f) [ CreateHierarchyViewer() ] +SSplitter::Slot() .Value(0.5f) [ CreateDetailsPanel() ] ] ]
```

<a id="sym-237386"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateHierarchyViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 64 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateHierarchyViewer()
```

AST · строки 64–104

```
67 Объявляет — FQueryDescription QueryDesc = Queries::Select() .ReadOnly<FScopeRowSourceInfo>() .Where() .All<FDataStorageScopeDataTag>() .Compile();
73 Записывает в ContextQueryNode значение MakeShared<QueryStack::FQueryNode>(*Storage, MoveTemp(QueryDesc))
74 Записывает в ScopeRowsNode значение MakeShared<QueryStack::FRowQueryResultsNode>( *Storage, ContextQueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::RefreshOnUpdate)
76 Вызывает ScopeRowsNode->Refresh()
79 Объявляет — FHierarchyHandle HierarchyHandle = Storage->GetScopeHierarchy();
80 Если (Storage->IsValidHierarchyHandle(HierarchyHandle))
82   Записывает в HierarchyData значение MakeShared<FHierarchyViewerData>(*Storage, HierarchyHandle)
85 Записывает в HierarchyViewer значение SNew(SHierarchyViewer, HierarchyData) .TableViewerIdentifier(TEXT("ScopeHierarchyViewer")) .AllNodeProvider(ScopeRowsNode) .Columns({}) .ExpandNewRows(true) .EmptyRowsMessage(LOCTEXT("EmptyRowsMessage", "No scope rows found. Is TEDS initialized?")) .OnSelectionChanged( SHierarchyViewer::FOnSelectionChanged::CreateSP(this, &SScopeHierarchyTab::OnHierarchySelectionChanged))
97 Объявляет — IUiProvider::FWidgetConstructorPtr LabelConstructor = MakeShared<FScopeRowLabelWidgetConstructor>();
98 Объявляет — TSharedRef<FTedsTableViewerColumn> LabelColumn = MakeShared<FTedsTableViewerColumn>(TEXT("Scope Row"), LabelConstructor);
100 Вызывает HierarchyViewer->AddCustomRowWidget(LabelColumn)
103 Возвращает HierarchyViewer.ToSharedRef()
```

<a id="sym-237387"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateDetailsPanel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 106 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateDetailsPanel()
```

AST · строки 106–179

```
108 Возвращает SNew(SVerticalBox) // Callstack header + copy button +SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CallstackHeader", "Creation Callstack")) .Font(FAppStyle::GetFontStyle("BoldFont")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("CopyCallstackTooltip", "Copy callstack to clipboard")) .OnClicked(this, &SScopeHierarchyTab::CopyCallstackToClipboard) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] // Callstack text (read-only, selectable, no wrap, horizontal scroll) +SVerticalBox::Slot() .FillHeight(0.5f) .Padding(4.f) [ SAssignNew(CallstackTextBox, SMultiLineEditableTextBox) .IsReadOnly(true) .Text(LOCTEXT("NoSelection", "Select a scope row to view details.")) .AutoWrapText(false) .Font(FCoreStyle::GetDefaultFontStyle("Mono", 9)) .AlwaysShowScrollbars(true) ] // Visible columns header +SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("VisibleColumnsHeader", "Visible Columns")) .Font(FAppStyle::GetFontStyle("BoldFont")) ] // Visible columns list +SVerticalBox::Slot() .FillHeight(0.5f) .Padding(4.f) [ SAssignNew(ColumnListView, SListView<FScopeColumnItemPtr>) .ListItemsSource(&ColumnItems) .OnGenerateRow(this, &SScopeHierarchyTab::MakeColumnListRow) .HeaderRow( SNew(SHeaderRow) +SHeaderRow::Column(TEXT("Origin")) .DefaultLabel(FText()) .FixedWidth(24.f) +SHeaderRow::Column(TEXT("ColumnType")) .DefaultLabel(LOCTEXT("ColumnTypeHeader", "Column")) .FillWidth(0.3f) +SHeaderRow::Column(TEXT("Value")) .DefaultLabel(LOCTEXT("ValueHeader", "Value")) .FillWidth(0.7f) ) ]
```

<a id="sym-237388"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::OnHierarchySelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 181 · function

```
void UE::Editor::DataStorage::Debug::SScopeHierarchyTab::OnHierarchySelectionChanged(RowHandle Row,ESelectInfo::Type SelectInfo)
```

AST · строки 181–194

```
183 Если (Storage->IsRowAvailable(Row))
185   Вызывает RebuildDetailsForRow(Row)
187 Иначе
189   Вызывает CachedCallstackString.Empty()
190   Вызывает CallstackTextBox->SetText(LOCTEXT("NoSelection", "Select a scope row to view details."))
191   Вызывает ColumnItems.Empty()
192   Вызывает ColumnListView->RequestListRefresh()
```

<a id="sym-237389"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::RebuildDetailsForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 196 · function

```
void UE::Editor::DataStorage::Debug::SScopeHierarchyTab::RebuildDetailsForRow(RowHandle Row)
```

AST · строки 196–248

```
199 Вызывает CachedCallstackString.Empty()
200 Если (const FScopeRowSourceInfo* SourceInfo = Storage->GetScopeData<FScopeRowSourceInfo>(Row))
203   Объявляет — ANSICHAR LineBuffer[1024];
204   Цикл — for (int32 i = 1; i < SourceInfo->CallstackDepth; ++i)
206     Записывает в LineBuffer[0] значение 0
207     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( i, SourceInfo->Callstack[i], LineBuffer, UE_ARRAY_COUNT(LineBuffer))
209     Если (CachedCallstackString.Len() > 0)
211       Обновляет CachedCallstackString операцией += с TEXT("\n")
213     Обновляет CachedCallstackString операцией += с ANSI_TO_TCHAR(LineBuffer)
215   Вызывает CallstackTextBox->SetText(FText::FromString(CachedCallstackString))
217 Иначе
219   Вызывает CallstackTextBox->SetText(LOCTEXT("NoCallstack", "No callstack info available for this row."))
223 Вызывает ColumnItems.Empty()
224 Объявляет — TArray<const UScriptStruct*> VisibleColumns = Storage->GetAllVisibleScopeColumns(Row);
225 Перебор — for (const UScriptStruct* ColumnType : VisibleColumns)
227   Объявляет — auto Item = MakeShared<FScopeColumnItem>();
228   Записывает в Item->TypeName значение ColumnType ? ColumnType->GetName() : TEXT("(null)")
229   Записывает в Item->OwnerRow значение Row
230   Записывает в Item->bInherited значение !Storage->HasColumns(Row, TConstArrayView<const UScriptStruct*>(&ColumnType, 1))
231   Записывает в Item->ColumnType значение ColumnType
233   Если (DataStorageUi && ColumnType)
235     Вызывает DataStorageUi->CreateWidgetConstructors( DataStorageUi->FindPurpose(DataStorageUi->GetDefaultWidgetPurposeID()), FMetaDataView(), [&Item](IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { Item->WidgetConstructor = MoveTemp(Constructor); return false; })
245   Вызывает ColumnItems.Add(Item)
247 Вызывает ColumnListView->RequestListRefresh()
```

<a id="sym-237390"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::RebuildDetailsForRow::__anond4e5093f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 239 · function

```
UE::Editor::DataStorage::Debug::SScopeHierarchyTab::RebuildDetailsForRow::__anond4e5093f0202(IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 239–242

```
238 Захват лямбды — [&Item]
240 Записывает в Item->WidgetConstructor значение MoveTemp(Constructor)
241 Возвращает false
```

<a id="sym-237391"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CopyCallstackToClipboard

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 250 · function

```
FReply UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CopyCallstackToClipboard()
```

AST · строки 250–257

```
252 Если (!CachedCallstackString.IsEmpty())
254   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CachedCallstackString)
256 Возвращает FReply::Handled()
```

<a id="sym-237392"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 259 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow(FScopeColumnItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 259–364

```
262 Операция — class SColumnRow : public SMultiColumnTableRow<FScopeColumnItemPtr> { public: SLATE_BEGIN_ARGS(SColumnRow) {} SLATE_ARGUMENT(FScopeColumnItemPtr, Item) SLATE_ARGUMENT(ICoreProvider*, DataStorage) SLATE_ARGUMENT(IUiProvider*, DataStorageUi) SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<STableViewBase>& InOwnerTable) { RowItem = InArgs._Item; DataStorage = InArgs._DataStorage; DataStorageUi = InArgs._DataStorageUi; SMultiColumnTableRow::Construct(FSuperRowType::FArguments(), InOwnerTable); } TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == TEXT("Origin")) { const FName BrushName = RowItem->bInherited ? TEXT("Icons.ArrowDown") : TEXT("Icons.FilledCircle"); const FText Tooltip = RowItem->bInherited ? FText::Format(LOCTEXT("InheritedTooltip", "Inherited from row {0}"), FText::FromString(LexToString(RowItem->OwnerRow))) : LOCTEXT("OwnTooltip", "Owned by this row"); return SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FAppStyle::GetBrush(BrushName)) .ColorAndOpacity(RowItem->bInherited ? FSlateColor(FLinearColor(0.5f, 0.5f, 0.8f)) : FSlateColor(FLinearColor(0.2f, 0.8f, 0.2f))) .ToolTipText(Tooltip) ]; } if (ColumnName == TEXT("ColumnType")) { return SNew(STextBlock).Text(FText::FromString(RowItem->TypeName)); } if (ColumnName == TEXT("Value")) { return SNew(STextBlock) .Text_Lambda([WeakThis = TWeakPtr<SColumnRow>(StaticCastSharedRef<SColumnRow>(this->AsShared()))]() { if (TSharedPtr<SColumnRow> ColumnRowWidget = WeakThis.Pin()) { if (!ColumnRowWidget->RowItem.IsValid()) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } ICoreProvider* DataStorage = ColumnRowWidget->DataStorage; RowHandle ScopeRow = ColumnRowWidget->RowItem->OwnerRow; if (!DataStorage || !DataStorage->IsRowAvailable(ScopeRow)) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } TStrongObjectPtr<const UScriptStruct> TypeInfo = ColumnRowWidget->RowItem->ColumnType.Pin(); if (!TypeInfo) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } // Tags have no data — show blank if (TypeInfo->IsChildOf(FEditorDataStorageTag::StaticStruct())) { return FText::GetEmpty(); } const void* Data = DataStorage->GetScopeDataRaw(ScopeRow, TypeInfo.Get()); if (!Data) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } FString Label; TypeInfo->ExportText(Label, Data, Data, nullptr, PPF_None, nullptr); return FText::FromString(Label); } return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); }); } return SNullWidget::NullWidget; } private: FScopeColumnItemPtr RowItem; ICoreProvider* DataStorage = nullptr; IUiProvider* DataStorageUi = nullptr; }
363 Возвращает SNew(SColumnRow, OwnerTable).Item(Item).DataStorage(Storage).DataStorageUi(DataStorageUi)
```

<a id="sym-237393"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 265 · function

```
UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::SLATE_BEGIN_ARGS(SColumnRow)
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-237394"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 266 · function

```
UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::SLATE_ARGUMENT(FScopeColumnItemPtr,Item)
```

Границы Ctags · строки 266–277

```
273 Записывает в RowItem значение InArgs._Item
274 Записывает в DataStorage значение InArgs._DataStorage
275 Записывает в DataStorageUi значение InArgs._DataStorageUi
276 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-237395"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 279 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 279–355

```
281 Если (ColumnName == TEXT("Origin"))
283   Объявляет — const FName BrushName = RowItem->bInherited ? TEXT("Icons.ArrowDown") : TEXT("Icons.FilledCircle");
287   Объявляет — const FText Tooltip = RowItem->bInherited ? FText::Format(LOCTEXT("InheritedTooltip", "Inherited from row {0}"), FText::FromString(LexToString(RowItem->OwnerRow))) : LOCTEXT("OwnTooltip", "Owned by this row");
292   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FAppStyle::GetBrush(BrushName)) .ColorAndOpacity(RowItem->bInherited ? FSlateColor(FLinearColor(0.5f, 0.5f, 0.8f)) : FSlateColor(FLinearColor(0.2f, 0.8f, 0.2f))) .ToolTipText(Tooltip) ]
306 Если (ColumnName == TEXT("ColumnType"))
308   Возвращает SNew(STextBlock).Text(FText::FromString(RowItem->TypeName))
310 Если (ColumnName == TEXT("Value"))
312   Возвращает SNew(STextBlock) .Text_Lambda([WeakThis = TWeakPtr<SColumnRow>(StaticCastSharedRef<SColumnRow>(this->AsShared()))]() { if (TSharedPtr<SColumnRow> ColumnRowWidget = WeakThis.Pin()) { if (!ColumnRowWidget->RowItem.IsValid()) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } ICoreProvider* DataStorage = ColumnRowWidget->DataStorage; RowHandle ScopeRow = ColumnRowWidget->RowItem->OwnerRow; if (!DataStorage || !DataStorage->IsRowAvailable(ScopeRow)) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } TStrongObjectPtr<const UScriptStruct> TypeInfo = ColumnRowWidget->RowItem->ColumnType.Pin(); if (!TypeInfo) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } // Tags have no data — show blank if (TypeInfo->IsChildOf(FEditorDataStorageTag::StaticStruct())) { return FText::GetEmpty(); } const void* Data = DataStorage->GetScopeDataRaw(ScopeRow, TypeInfo.Get()); if (!Data) { return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); } FString Label; TypeInfo->ExportText(Label, Data, Data, nullptr, PPF_None, nullptr); return FText::FromString(Label); } return LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row"); })
354 Возвращает SNullWidget::NullWidget
```

<a id="sym-237396"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::GenerateWidgetForColumn::__anond4e5093f0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.cpp, строка 314 · function

```
UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow::SColumnRow::GenerateWidgetForColumn::__anond4e5093f0302()
```

Лямбда AST · строки 314–352

```
313 Захват лямбды — [WeakThis = TWeakPtr<SColumnRow>(StaticCastSharedRef<SColumnRow>(this->AsShared()))]
315 Если (TSharedPtr<SColumnRow> ColumnRowWidget = WeakThis.Pin())
317   Если (!ColumnRowWidget->RowItem.IsValid())
319     Возвращает LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row")
321   Объявляет — ICoreProvider* DataStorage = ColumnRowWidget->DataStorage;
322   Объявляет — RowHandle ScopeRow = ColumnRowWidget->RowItem->OwnerRow;
323   Если (!DataStorage || !DataStorage->IsRowAvailable(ScopeRow))
325     Возвращает LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row")
328   Объявляет — TStrongObjectPtr<const UScriptStruct> TypeInfo = ColumnRowWidget->RowItem->ColumnType.Pin();
329   Если (!TypeInfo)
331     Возвращает LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row")
335   Если (TypeInfo->IsChildOf(FEditorDataStorageTag::StaticStruct()))
337     Возвращает FText::GetEmpty()
340   Объявляет — const void* Data = DataStorage->GetScopeDataRaw(ScopeRow, TypeInfo.Get());
341   Если (!Data)
343     Возвращает LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row")
346   Объявляет — FString Label;
347   Вызывает TypeInfo->ExportText(Label, Data, Data, nullptr, PPF_None, nullptr)
348   Возвращает FText::FromString(Label)
351 Возвращает LOCTEXT("ColumnNotFoundTextEarly", "Column not found on row")
```

<a id="sym-237397"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 43 · function

```
UE::Editor::DataStorage::Debug::SScopeHierarchyTab::SLATE_BEGIN_ARGS(SScopeHierarchyTab)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-237398"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 44 · prototype

```
UE::Editor::DataStorage::Debug::SScopeHierarchyTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237399"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateHierarchyViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateHierarchyViewer()
```

[Разбор связанной реализации](symbols-0238.md#sym-237386)

<a id="sym-237400"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateDetailsPanel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CreateDetailsPanel()
```

[Разбор связанной реализации](symbols-0238.md#sym-237387)

<a id="sym-237401"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::OnHierarchySelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 51 · prototype

```
void UE::Editor::DataStorage::Debug::SScopeHierarchyTab::OnHierarchySelectionChanged(RowHandle Row,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0238.md#sym-237388)

<a id="sym-237402"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::RebuildDetailsForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 52 · prototype

```
void UE::Editor::DataStorage::Debug::SScopeHierarchyTab::RebuildDetailsForRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0238.md#sym-237389)

<a id="sym-237403"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CopyCallstackToClipboard

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 53 · prototype

```
FReply UE::Editor::DataStorage::Debug::SScopeHierarchyTab::CopyCallstackToClipboard()
```

[Разбор связанной реализации](symbols-0238.md#sym-237391)

<a id="sym-237404"></a>

## UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SScopeHierarchyTab.h, строка 55 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::SScopeHierarchyTab::MakeColumnListRow(FScopeColumnItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0238.md#sym-237392)

<a id="sym-237405"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 17 · function

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::Construct(const FArguments & InArgs)
```

AST · строки 17–64

```
19 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
20 Записывает в UiProvider значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
21 Вызывает checkf(Storage && UiProvider, TEXT("Cannot create the Discovery Tab without TEDS Core or TEDS UI"))
23 Вызывает SetRowQueryStack()
25 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ CreateToolbar() ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 4.0f) [ SNew(SSplitter) +SSplitter::Slot() .Value(0.5f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ CreateSearchBox() ] +SVerticalBox::Slot() .FillContentHeight(1.0f) [ CreateTableViewer() ] ] +SSplitter::Slot() .Value(0.5f) [ SAssignNew(RowDetailsWidget, SRowDetails) ] ] ] ]
```

<a id="sym-237406"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 66 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateToolbar()
```

AST · строки 66–79

```
68 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
70 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SDiscoveryDebuggerTab::GetSearchModesMenuWidget), TAttribute<FText>::CreateSP(this, &SDiscoveryDebuggerTab::GetCurrentSearchModeAsText), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), false)
78 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-237407"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 81 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget()
```

AST · строки 81–112

```
83 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
85 Вызывает MenuBuilder.AddMenuEntry( GetSearchModeAsText(ESearchMode::RowHandle), LOCTEXT("RowHandleSearchTooltip", "Search for a specific Row Handle and observe its properties"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SearchMode = ESearchMode::RowHandle; if (ColumnSearchNode) { ColumnSearchNode->ClearSearch(); } SetRowQueryStack(); })) )
100 Вызывает MenuBuilder.AddMenuEntry( GetSearchModeAsText(ESearchMode::Column), LOCTEXT("ColumnSearchTooltip", "Search on all rows and their columns tagged as searchable"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { SearchMode = ESearchMode::Column; SetRowQueryStack(); })) )
111 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-237408"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget::__anon2b898efc0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 90 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget::__anon2b898efc0102()
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [this]
91 Записывает в SearchMode значение ESearchMode::RowHandle
92 Если (ColumnSearchNode)
94   Вызывает ColumnSearchNode->ClearSearch()
96 Вызывает SetRowQueryStack()
```

<a id="sym-237409"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget::__anon2b898efc0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 105 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget::__anon2b898efc0202()
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — [this]
106 Записывает в SearchMode значение ESearchMode::Column
107 Вызывает SetRowQueryStack()
```

<a id="sym-237410"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetCurrentSearchModeAsText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 114 · function

```
FText UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetCurrentSearchModeAsText() const
```

Возвращает результат GetSearchModeAsText с аргументами SearchMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает GetSearchModeAsText(SearchMode)
```

<a id="sym-237411"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModeAsText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 119 · function

```
FText UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModeAsText(const ESearchMode InSearchMode)
```

AST · строки 119–130

```
121 Если (InSearchMode == ESearchMode::RowHandle)
123   Возвращает LOCTEXT("RowHandleComboBoxText", "Row Handle Search")
125 Иначе
125   Если (InSearchMode == ESearchMode::Column)
127     Возвращает LOCTEXT("ColumnSearchComboBoxText", "Column Search")
129 Возвращает FText()
```

<a id="sym-237412"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::InitColumnSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 132 · function

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::InitColumnSearch()
```

AST · строки 132–147

```
135 Если (!ColumnSearchNode)
139   Записывает в ColumnSearchNode значение MakeShared<QueryStack::FColumnsSearchNode>(*Storage, QueryStack::FColumnsSearchNode::ESyncActions::Refresh)
142   Вызывает QueryStack::Searching::ListSearchableColumns([this](const UScriptStruct* Column) { ColumnSearchNode->RegisterColumn(Column); })
```

<a id="sym-237413"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::InitColumnSearch::__anon2b898efc0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 143 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::InitColumnSearch::__anon2b898efc0302(const UScriptStruct* Column)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this]
144 Вызывает ColumnSearchNode->RegisterColumn(Column)
```

<a id="sym-237414"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SetRowQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 149 · function

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SetRowQueryStack()
```

AST · строки 149–191

```
151 Объявляет — RowHandle SearchedRowHandle = InvalidRowHandle;
152 Объявляет — const FString SearchString = SearchText.ToString();
153 Если (SearchMode == ESearchMode::RowHandle)
155   Объявляет — FRowHandleArray Rows;
156   Вызывает LexFromString(SearchedRowHandle, *SearchString)
157   Если (Storage->IsRowAvailable(SearchedRowHandle))
159     Вызывает Rows.Add(SearchedRowHandle)
162   Записывает в RowQueryStack значение MakeShared<QueryStack::FRowArrayNode>(Rows)
164 Иначе
164   Если (SearchMode == ESearchMode::Column)
167     Вызывает InitColumnSearch()
168     Если (ColumnSearchNode.IsValid())
170       Записывает в RowQueryStack значение ColumnSearchNode
171       Если (SearchString.IsEmpty())
173         Вызывает ColumnSearchNode->ClearSearch()
175       Иначе
177         Вызывает ColumnSearchNode->StartSearch(*SearchString)
182 Если (TableViewer)
184   Вызывает TableViewer->SetQueryStack(RowQueryStack)
185   Вызывает TableViewer->SetSelection(SearchedRowHandle, true, ESelectInfo::Direct)
186   Если (SearchedRowHandle == InvalidRowHandle && RowDetailsWidget)
188     Вызывает RowDetailsWidget->ClearRow()
```

<a id="sym-237415"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 193 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateTableViewer()
```

AST · строки 193–222

```
195 Вызывает CreateRowHandleColumn()
197 Записывает в TableViewer значение SNew(STedsTableViewer) .QueryStack(RowQueryStack) .EmptyRowsMessage(LOCTEXT("EmptyRowsMessage", "No results for the current search.")) .OnSelectionChanged(STedsTableViewer::FOnSelectionChanged::CreateLambda( [this](RowHandle SelectedRow, ESelectInfo::Type SelectInfo) { if(RowDetailsWidget) { if(SelectedRow != InvalidRowHandle) { RowDetailsWidget->SetRow(SelectedRow); } else { RowDetailsWidget->ClearRow(); } } }))
216 Если (RowHandleColumn)
218   Вызывает TableViewer->AddCustomRowWidget(RowHandleColumn.ToSharedRef())
221 Возвращает TableViewer->AsWidget()
```

<a id="sym-237416"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateTableViewer::__anon2b898efc0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 202 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateTableViewer::__anon2b898efc0402(RowHandle SelectedRow, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 202–214

```
201 Захват лямбды — [this]
203 Если (RowDetailsWidget)
205   Если (SelectedRow != InvalidRowHandle)
207     Вызывает RowDetailsWidget->SetRow(SelectedRow)
209   Иначе
211     Вызывает RowDetailsWidget->ClearRow()
```

<a id="sym-237417"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 224 · function

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateRowHandleColumn()
```

AST · строки 224–235

```
226 Объявляет — auto AssignWidgetToColumn = [this](IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { RowHandleColumn = MakeShared<FTedsTableViewerColumn>(TEXT("Row Handle"), WidgetConstructor); return false; };
232 Вызывает UiProvider->CreateWidgetConstructors( UiProvider->FindPurpose(IUiProvider::FPurposeInfo("General", "Cell", "RowHandle").GeneratePurposeID()), FMetaDataView(), AssignWidgetToColumn)
```

<a id="sym-237418"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateRowHandleColumn::__anon2b898efc0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 227 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateRowHandleColumn::__anon2b898efc0502(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [this]
228 Записывает в RowHandleColumn значение MakeShared<FTedsTableViewerColumn>(TEXT("Row Handle"), WidgetConstructor)
229 Возвращает false
```

<a id="sym-237419"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateSearchBox

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 237 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateSearchBox()
```

AST · строки 237–274

```
239 Записывает в SearchBox значение SNew(SSearchBox) .SelectAllTextWhenFocused(true) .DelayChangeNotificationsWhileTyping(false) .OnTextChanged_Lambda([this](const FText& InText) { SearchText = InText; if (SearchText.IsEmpty()) { if (TableViewer) { TableViewer->ClearSelection(); } if (RowDetailsWidget) { RowDetailsWidget->ClearRow(); } if (ColumnSearchNode) { ColumnSearchNode->ClearSearch(); } } if (SearchMode == ESearchMode::RowHandle) { SetRowQueryStack(); } else if (SearchMode == ESearchMode::Column && ColumnSearchNode && !SearchText.IsEmpty()) { ColumnSearchNode->StartSearch(*SearchText.ToString()); } }) .HintText(LOCTEXT("SearchBox_Hint", "Search for TEDS data..."))
273 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-237420"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateSearchBox::__anon2b898efc0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.cpp, строка 243 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateSearchBox::__anon2b898efc0602(const FText& InText)
```

Лямбда AST · строки 243–270

```
242 Захват лямбды — [this]
244 Записывает в SearchText значение InText
246 Если (SearchText.IsEmpty())
248   Если (TableViewer)
250     Вызывает TableViewer->ClearSelection()
252   Если (RowDetailsWidget)
254     Вызывает RowDetailsWidget->ClearRow()
256   Если (ColumnSearchNode)
258     Вызывает ColumnSearchNode->ClearSearch()
262 Если (SearchMode == ESearchMode::RowHandle)
264   Вызывает SetRowQueryStack()
266 Иначе
266   Если (SearchMode == ESearchMode::Column && ColumnSearchNode && !SearchText.IsEmpty())
268     Вызывает ColumnSearchNode->StartSearch(*SearchText.ToString())
```

<a id="sym-237421"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 30 · function

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SLATE_BEGIN_ARGS(SDiscoveryDebuggerTab)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-237422"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 32 · prototype

```
UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237423"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateToolbar()
```

[Разбор связанной реализации](symbols-0238.md#sym-237406)

<a id="sym-237424"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModesMenuWidget()
```

[Разбор связанной реализации](symbols-0238.md#sym-237407)

<a id="sym-237425"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetCurrentSearchModeAsText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 40 · prototype

```
FText UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetCurrentSearchModeAsText() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237410)

<a id="sym-237426"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModeAsText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 41 · prototype

```
FText UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::GetSearchModeAsText(const ESearchMode InSearchMode)
```

[Разбор связанной реализации](symbols-0238.md#sym-237411)

<a id="sym-237427"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SetRowQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 43 · prototype

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::SetRowQueryStack()
```

[Разбор связанной реализации](symbols-0238.md#sym-237414)

<a id="sym-237428"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::InitColumnSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 44 · prototype

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::InitColumnSearch()
```

[Разбор связанной реализации](symbols-0238.md#sym-237412)

<a id="sym-237429"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateTableViewer()
```

[Разбор связанной реализации](symbols-0238.md#sym-237415)

<a id="sym-237430"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 46 · prototype

```
void UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateRowHandleColumn()
```

[Разбор связанной реализации](symbols-0238.md#sym-237417)

<a id="sym-237431"></a>

## UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateSearchBox

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsDiscoveryDebugger.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::SDiscoveryDebuggerTab::CreateSearchBox()
```

[Разбор связанной реализации](symbols-0238.md#sym-237419)

<a id="sym-237432"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 20 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::Construct(const FArguments & InArgs)
```

AST · строки 20–58

```
22 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
23 Записывает в UiProvider значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
24 Вызывает checkf(Storage && UiProvider, TEXT("Cannot create the Table Debugger tab without TEDS Core or TEDS UI"))
26 Вызывает RefreshRootTables()
28 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SNew(SSplitter) .Orientation(Orient_Horizontal) +SSplitter::Slot() .Value(1.0f) [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(1.0f) [ CreateTreeView() ] +SSplitter::Slot() .Value(1.0f) [ CreateInfoView() ] ] +SSplitter::Slot() .Value(2.0f) [ CreateRowView() ] ] ]
```

<a id="sym-237433"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::RefreshRootTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 60 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::RefreshRootTables()
```

AST · строки 60–67

```
62 Вызывает RootTables.Reset()
63 Вызывает Storage->ListTables(ETableType::Declared, [this](TableHandle Table) { RootTables.Emplace(Table); })
```

<a id="sym-237434"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::RefreshRootTables::__anon393b434c0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 64 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::RefreshRootTables::__anon393b434c0102(TableHandle Table)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this]
65 Вызывает RootTables.Emplace(Table)
```

<a id="sym-237435"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 69 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection(TreeViewItem Item,ESelectInfo::Type SelectInfo)
```

AST · строки 69–190

```
72 Объявляет — FRowHandleArray& Rows = QueryStack->GetMutableRows();
73 Вызывает Rows.Reset()
74 Если (Item)
76   Вызывает Storage->ListTableRows(Item, [&Rows](FRowHandleArrayView Chunk) { Rows.Append(Chunk); })
81   Объявляет — RowHandle GeneralPurposeRowHandle = UiProvider->FindPurpose(UiProvider->GetGeneralWidgetPurposeID());
82   Объявляет — RowHandle DefaultPurposeRowHandle = UiProvider->FindPurpose(UiProvider->GetDefaultWidgetPurposeID());
85   Вызывает Storage->AddColumn(GeneralPurposeRowHandle, FTableRowParentColumn{ .Parent = DefaultPurposeRowHandle })
87   Объявляет — const UScriptStruct* TagType = FEditorDataStorageTag::StaticStruct();
88   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> Columns;
89   Вызывает Storage->ListTableColumns(Item, [&Columns, TagType](const UScriptStruct* ColumnType) { Columns.Add(ColumnType); return true; })
94   Вызывает RowView->SetColumns(Columns)
95   Если (RowForeignKeyColumn && !Columns.IsEmpty())
97     Вызывает RowView->AddCustomRowWidget(RowForeignKeyColumn.ToSharedRef())
101   Вызывает Storage->RemoveColumns<FTableRowParentColumn>(GeneralPurposeRowHandle)
103 Вызывает QueryStack->MarkDirty()
106 Объявляет — auto TableTypeToString = [](ETableType Type) { switch (Type) { case ETableType::Invalid: return FString(TEXT("Invalid")); case ETableType::Declared: return FString(TEXT("Declared")); case ETableType::Derivative: return FString(TEXT("Derivative")); case ETableType::Variant: return FString(TEXT("Variant")); default: return FString(TEXT("Unknown")); } };
123 Вызывает InfoLines.Reset()
124 Если (Item)
126   Объявляет — FTableInfoView TableInfo = Storage->GetTableInfo(Item);
127   Если (TableInfo.Type != ETableType::Invalid)
129     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Name"), .Value = TableInfo.Name.ToString() }))
134     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Type"), .Value = TableTypeToString(TableInfo.Type) }))
139     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Derivative count"), .Value = FString::FromInt(TableInfo.Derivatives.Num()) }))
144     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Variant count"), .Value = FString::FromInt(TableInfo.Variants.Num()) }))
150     Объявляет — TStringBuilder<256> TempString;
151     Вызывает Storage->ListTableForeignKeyDomains(Item, false, [&TempString](const FName& DomainName) { TempString.Append(DomainName.ToString()); TempString.Add(TEXT('\n')); })
156     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Foreign key domains (owned)"), .Value = TempString.ToString() }))
162     Вызывает TempString.Reset()
163     Вызывает Storage->ListTableForeignKeyDomains(Item, true, [&TempString](const FName& DomainName) { TempString.Append(DomainName.ToString()); TempString.Add(TEXT('\n')); })
168     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Foreign key domains (all)"), .Value = TempString.ToString() }))
174     Вызывает TempString.Reset()
175     Вызывает Storage->ListTableColumns(Item, [&TempString](const UScriptStruct* Column) { TempString.Append(Column->GetName()); TempString.Add(TEXT('\n')); return true; })
181     Вызывает InfoLines.Add(MakeShared<FTableInfoEntry>(FTableInfoEntry { .Key = TEXT("Columns"), .Value = TempString.ToString() }))
189 Вызывает InfoView->RequestListRefresh()
```

<a id="sym-237436"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 77 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0202(FRowHandleArrayView Chunk)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&Rows]
78 Вызывает Rows.Append(Chunk)
```

<a id="sym-237437"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 90 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0302(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [&Columns, TagType]
91 Вызывает Columns.Add(ColumnType)
92 Возвращает true
```

<a id="sym-237438"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 107 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0402(ETableType Type)
```

Лямбда AST · строки 107–121

```
106 Захват лямбды — []
108 Выбор ветви — switch (Type)
110   Ветка ETableType::Invalid
111     Возвращает FString(TEXT("Invalid"))
112   Ветка ETableType::Declared
113     Возвращает FString(TEXT("Declared"))
114   Ветка ETableType::Derivative
115     Возвращает FString(TEXT("Derivative"))
116   Ветка ETableType::Variant
117     Возвращает FString(TEXT("Variant"))
118   Ветка default
119     Возвращает FString(TEXT("Unknown"))
```

<a id="sym-237439"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 152 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0502(const FName& DomainName)
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [&TempString]
153 Вызывает TempString.Append(DomainName.ToString())
154 Вызывает TempString.Add(TEXT('\n'))
```

<a id="sym-237440"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 164 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0602(const FName& DomainName)
```

Лямбда AST · строки 164–167

```
163 Захват лямбды — [&TempString]
165 Вызывает TempString.Append(DomainName.ToString())
166 Вызывает TempString.Add(TEXT('\n'))
```

<a id="sym-237441"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 176 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection::__anon393b434c0702(const UScriptStruct* Column)
```

Лямбда AST · строки 176–180

```
175 Захват лямбды — [&TempString]
177 Вызывает TempString.Append(Column->GetName())
178 Вызывает TempString.Add(TEXT('\n'))
179 Возвращает true
```

<a id="sym-237442"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateTreeView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 192 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateTreeView()
```

AST · строки 192–200

```
194 Возвращает SNew(STreeView<TreeViewItem>) .TreeItemsSource(&RootTables) .OnGenerateRow(this, &STableDebuggerTab::MakeTableRowWidget) .OnGetChildren(this, &STableDebuggerTab::HandleGetChildrenForTree) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &STableDebuggerTab::OnTableSelection)
```

<a id="sym-237443"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateInfoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 202 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateInfoView()
```

AST · строки 202–215

```
204 Возвращает SAssignNew(InfoView, SListView<InfoItem>) .ListItemsSource(&InfoLines) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(TEXT("Key")) .DefaultLabel(FText::GetEmpty()) +SHeaderRow::Column(TEXT("Value")) .DefaultLabel(FText::GetEmpty()) ) .OnGenerateRow(this, &STableDebuggerTab::MakeInfoRowWidget)
```

<a id="sym-237444"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 217 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowView()
```

AST · строки 217–227

```
219 Вызывает CreateRowForeignKeyColumn()
221 Записывает в QueryStack значение MakeShared<QueryStack::FRowArrayNode>()
223 Вызывает SAssignNew(RowView, STedsTableViewer) .QueryStack(QueryStack) .EmptyRowsMessage(LOCTEXT("NoSelectionMessageForTable", "Select a table to see content."))
226 Возвращает RowView.ToSharedRef()
```

<a id="sym-237445"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowForeignKeyColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 229 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowForeignKeyColumn()
```

AST · строки 229–240

```
231 Объявляет — auto AssignWidgetToColumn = [this](IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { RowForeignKeyColumn = MakeShared<FTedsTableViewerColumn>(TEXT("Row Foreign Key"), WidgetConstructor); return false; };
237 Вызывает UiProvider->CreateWidgetConstructors( UiProvider->FindPurpose(IUiProvider::FPurposeInfo("General", "Cell", "RowForeignKey").GeneratePurposeID()), FMetaDataView(), AssignWidgetToColumn)
```

<a id="sym-237446"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowForeignKeyColumn::__anon393b434c0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 232 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowForeignKeyColumn::__anon393b434c0802(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 232–235

```
231 Захват лямбды — [this]
233 Записывает в RowForeignKeyColumn значение MakeShared<FTedsTableViewerColumn>(TEXT("Row Foreign Key"), WidgetConstructor)
234 Возвращает false
```

<a id="sym-237447"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeTableRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 242 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeTableRowWidget(TreeViewItem Item,const TSharedRef<STableViewBase> & Tree)
```

Возвращает результат SNew с аргументами STableTreeViewRow, *Storage, Item, Tree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает SNew(STableTreeViewRow, *Storage, Item, Tree)
```

<a id="sym-237448"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeInfoRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 247 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeInfoRowWidget(InfoItem Item,const TSharedRef<STableViewBase> & Tree)
```

Возвращает результат SNew с аргументами SInfoRow, Item, Tree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает SNew(SInfoRow, Item, Tree)
```

<a id="sym-237449"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::HandleGetChildrenForTree

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 252 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::HandleGetChildrenForTree(TreeViewItem Item,TArray<TreeViewItem> & Children)
```

AST · строки 252–265

```
254 Объявляет — FTableInfoView TableInfo = Storage->GetTableInfo(Item);
255 Вызывает checkf(TableInfo.Type != ETableType::Invalid, TEXT("Received an invalid table handle while retrieving children."))
257 Перебор — for (TableHandle Derivative : TableInfo.Derivatives)
259   Вызывает Children.Emplace(Derivative)
261 Перебор — for (TableHandle Variant : TableInfo.Variants)
263   Вызывает Children.Emplace(Variant)
```

<a id="sym-237450"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::STableTreeViewRow::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 267 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::STableTreeViewRow::Construct(const FArguments & InArgs,const ICoreProvider & InStorage,const TreeViewItem & InItem,const TSharedRef<STableViewBase> & InOwner)
```

Границы Ctags · строки 267–277

```
270 Объявляет — FTableInfoView TableInfo = InStorage.GetTableInfo(InItem);
271 Вызывает checkf(TableInfo.Type != ETableType::Invalid, TEXT("Received an invalid table handle for construction."))
273 Вызывает Super::Construct(Super::FArguments().Content() [ SNew(STextBlock).Text(FText::FromName(TableInfo.Name)) ], InOwner)
```

<a id="sym-237451"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 279 · function

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::Construct(const FArguments & InArgs,const InfoItem & InItem,const TSharedRef<STableViewBase> & InOwner)
```

Границы Ctags · строки 279–284

```
281 Записывает в Item значение InItem
283 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments(), InOwner)
```

<a id="sym-237452"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.cpp, строка 286 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Границы Ctags · строки 286–300

```
288 Если (ColumnName == TEXT("Key"))
290   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->Key))
293 Иначе
293   Если (ColumnName == TEXT("Value"))
295     Возвращает SNew(STextBlock) .Text(FText::FromString(Item->Value))
299 Возвращает SNullWidget::NullWidget
```

<a id="sym-237453"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 31 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::SLATE_BEGIN_ARGS(STableDebuggerTab)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-237454"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 33 · prototype

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237455"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::STableTreeViewRow::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 44 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::STableTreeViewRow::SLATE_BEGIN_ARGS(STableTreeViewRow)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-237456"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::STableTreeViewRow::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 45 · prototype

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::STableTreeViewRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237457"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 61 · function

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::SLATE_BEGIN_ARGS(SInfoRow)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-237458"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 62 · prototype

```
UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-237459"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::SInfoRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0238.md#sym-237452)

<a id="sym-237460"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::RefreshRootTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 73 · prototype

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::RefreshRootTables()
```

[Разбор связанной реализации](symbols-0238.md#sym-237433)

<a id="sym-237461"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 74 · prototype

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::OnTableSelection(TreeViewItem Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0238.md#sym-237435)

<a id="sym-237462"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateTreeView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 76 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateTreeView()
```

[Разбор связанной реализации](symbols-0238.md#sym-237442)

<a id="sym-237463"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateInfoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 77 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateInfoView()
```

[Разбор связанной реализации](symbols-0238.md#sym-237443)

<a id="sym-237464"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 78 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowView()
```

[Разбор связанной реализации](symbols-0238.md#sym-237444)

<a id="sym-237465"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowForeignKeyColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 79 · prototype

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::CreateRowForeignKeyColumn()
```

[Разбор связанной реализации](symbols-0238.md#sym-237445)

<a id="sym-237466"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeTableRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 80 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeTableRowWidget(TreeViewItem Item,const TSharedRef<STableViewBase> & Tree)
```

[Разбор связанной реализации](symbols-0238.md#sym-237447)

<a id="sym-237467"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeInfoRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 81 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::Debug::STableDebuggerTab::MakeInfoRowWidget(InfoItem Item,const TSharedRef<STableViewBase> & Tree)
```

[Разбор связанной реализации](symbols-0238.md#sym-237448)

<a id="sym-237468"></a>

## UE::Editor::DataStorage::Debug::STableDebuggerTab::HandleGetChildrenForTree

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/STedsTableDebugger.h, строка 82 · prototype

```
void UE::Editor::DataStorage::Debug::STableDebuggerTab::HandleGetChildrenForTree(TreeViewItem Item,TArray<TreeViewItem> & Children)
```

[Разбор связанной реализации](symbols-0238.md#sym-237449)

<a id="sym-237469"></a>

## FScopeRowLabelWidgetConstructor::FScopeRowLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/ScopeRowLabelWidget.cpp, строка 9 · function

```
FScopeRowLabelWidgetConstructor::FScopeRowLabelWidgetConstructor()
```

AST · строки 9–12

```
10 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
11 Пустое тело функции.
```

<a id="sym-237470"></a>

## FScopeRowLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/ScopeRowLabelWidget.cpp, строка 14 · function

```
TSharedPtr<SWidget> FScopeRowLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 14–43

```
21 Объявляет — using namespace UE::Editor::DataStorage;
23 Объявляет — const FString RowHandleString = LexToString(TargetRow);
25 Возвращает SNew(STextBlock) .Text_Lambda([DataStorage, TargetRow, RowHandleString]() { if (DataStorage && DataStorage->IsRowAvailable(TargetRow)) { // NOTE: We _don't_ use the scope APIs here because we are displaying the data about the individual scope row itself
				// We don't want to show the label for a row above if this one doesn't have one or if it is empty. if (const FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow)) { if (!LabelColumn->Label.IsEmpty()) { return FText::FromString(LabelColumn->Label); } } } return FText::FromString(RowHandleString); }) .ToolTipText(FText::FromString(RowHandleString))
```

<a id="sym-237471"></a>

## FScopeRowLabelWidgetConstructor::CreateWidget::__anonad7d67b20102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/ScopeRowLabelWidget.cpp, строка 27 · function

```
FScopeRowLabelWidgetConstructor::CreateWidget::__anonad7d67b20102()
```

Лямбда AST · строки 27–41

```
26 Захват лямбды — [DataStorage, TargetRow, RowHandleString]
28 Если (DataStorage && DataStorage->IsRowAvailable(TargetRow))
32   Если (const FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow))
34     Если (!LabelColumn->Label.IsEmpty())
36       Возвращает FText::FromString(LabelColumn->Label)
40 Возвращает FText::FromString(RowHandleString)
```

<a id="sym-237472"></a>

## FScopeRowLabelWidgetConstructor::FScopeRowLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/ScopeRowLabelWidget.h, строка 20 · prototype

```
FScopeRowLabelWidgetConstructor::FScopeRowLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237469)

<a id="sym-237473"></a>

## FScopeRowLabelWidgetConstructor::~FScopeRowLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/ScopeRowLabelWidget.h, строка 21 · prototype

```
FScopeRowLabelWidgetConstructor::~FScopeRowLabelWidgetConstructor()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237474"></a>

## FScopeRowLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/ScopeRowLabelWidget.h, строка 23 · prototype

```
TSharedPtr<SWidget> FScopeRowLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0238.md#sym-237470)

<a id="sym-237475"></a>

## USlateVisualizationWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.cpp, строка 14 · function

```
void USlateVisualizationWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 14–20

```
16 Объявляет — using namespace UE::Editor::DataStorage::Queries;
18 Вызывает DataStorageUi.RegisterWidgetFactory<FSlateVisualizationWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementSlateWidgetReferenceColumn>())
```

<a id="sym-237476"></a>

## FSlateVisualizationWidgetConstructor::FSlateVisualizationWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.cpp, строка 22 · function

```
FSlateVisualizationWidgetConstructor::FSlateVisualizationWidgetConstructor()
```

AST · строки 22–26

```
23 Инициализирует — : Super(FSlateVisualizationWidgetConstructor::StaticStruct())
24 Пустое тело функции.
```

<a id="sym-237477"></a>

## FSlateVisualizationWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.cpp, строка 28 · function

```
TSharedPtr<SWidget> FSlateVisualizationWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает результат SNew с аргументами SHorizontalBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает SNew(SHorizontalBox)
```

<a id="sym-237478"></a>

## FSlateVisualizationWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.cpp, строка 33 · function

```
bool FSlateVisualizationWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 33–67

```
37 Вызывает checkf(Widget, TEXT("Referenced widget is not valid. A constructed widget may not have been cleaned up. This can " "also happen if this processor is running in the same phase as the processors responsible for cleaning up old " "references."))
41 Объявляет — UE::Editor::DataStorage::RowHandle TargetRow = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row)->Row;
43 Если (const FTypedElementSlateWidgetReferenceColumn* SlateWidgetReferenceColumn = DataStorage->GetColumn<FTypedElementSlateWidgetReferenceColumn>(TargetRow))
45   Если (TSharedPtr<SWidget> ActualWidget = SlateWidgetReferenceColumn->Widget.Pin())
47     Вызывает checkf(Widget->GetType() == SHorizontalBox::StaticWidgetClass().GetWidgetType(), TEXT("Stored widget with FTypedElementLabelWidgetConstructor doesn't match type %s, but was a %s."), *(SHorizontalBox::StaticWidgetClass().GetWidgetType().ToString()), *(Widget->GetTypeAsString()))
52     Объявляет — SHorizontalBox* WidgetInstance = static_cast<SHorizontalBox*>(Widget.Get());
56     Операция — WidgetInstance->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ActualWidget.ToSharedRef() ]
66 Возвращает true
```

<a id="sym-237479"></a>

## USlateVisualizationWidgetFactory::~USlateVisualizationWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.h, строка 21 · prototype

```
USlateVisualizationWidgetFactory::~USlateVisualizationWidgetFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237480"></a>

## USlateVisualizationWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.h, строка 23 · prototype

```
void USlateVisualizationWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237475)

<a id="sym-237481"></a>

## FSlateVisualizationWidgetConstructor::FSlateVisualizationWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.h, строка 33 · prototype

```
FSlateVisualizationWidgetConstructor::FSlateVisualizationWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237476)

<a id="sym-237482"></a>

## FSlateVisualizationWidgetConstructor::~FSlateVisualizationWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.h, строка 34 · prototype

```
FSlateVisualizationWidgetConstructor::~FSlateVisualizationWidgetConstructor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237483"></a>

## FSlateVisualizationWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.h, строка 37 · prototype

```
TSharedPtr<SWidget> FSlateVisualizationWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0238.md#sym-237477)

<a id="sym-237484"></a>

## FSlateVisualizationWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/Private/Widgets/SlateVisualizationWidget.h, строка 38 · prototype

```
bool FSlateVisualizationWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0238.md#sym-237478)

<a id="sym-237485"></a>

## UE::Editor::DataStorage::UnloadedActor::GetEditorParentForActorDesc

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 42 · function

```
bool UE::Editor::DataStorage::UnloadedActor::GetEditorParentForActorDesc(const FWorldPartitionActorDescInstance * ActorDescInstance,UWorld * World,FName & OutParentMappingDomain,FMapKey & OutParentMappingKey)
```

AST · строки 42–128

```
44 Если (!World)
46   Возвращает false
50 Объявляет — const FFolder ActorDescFolder = FActorFolders::GetActorDescInstanceFolder(*World, ActorDescInstance);
51 Если (!ActorDescFolder.IsNone())
53   Записывает в OutParentMappingDomain значение ActorFolders::GetFolderMappingDomain(ActorDescFolder)
54   Записывает в OutParentMappingKey значение ActorFolders::GetFolderIndex(ActorDescFolder)
55   Возвращает true
59 Объявляет — const FGuid& ParentActorGuid = ActorDescInstance->GetSceneOutlinerParent();
60 Если (ParentActorGuid.IsValid())
62   Если (UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance())
64     Если (const FWorldPartitionActorDescInstance* ParentActorDesc = ContainerInstance->GetActorDescInstance(ParentActorGuid))
67       Объявляет — constexpr bool bEvenIfPendingKill = false;
68       Если (AActor* ParentActor = ParentActorDesc->GetActor(bEvenIfPendingKill))
74         Если (IsValid(ParentActor) && !ParentActor->HasAnyFlags(RF_BeginDestroyed))
76           Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
77           Записывает в OutParentMappingKey значение FMapKey(ParentActor)
78           Возвращает true
81       Иначе
83         Записывает в OutParentMappingDomain значение GetActorDescMappingDomain()
84         Записывает в OutParentMappingKey значение GetActorDescMappingKey(ParentActorDesc)
85         Возвращает true
92 Иначе
92   Если (UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance())
94     Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World))
96       Объявляет — UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>();
98       Если (AActor* ParentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr)
104         Если (IsValid(ParentActor) && !ParentActor->HasAnyFlags(RF_BeginDestroyed))
106           Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
107           Записывает в OutParentMappingKey значение FMapKey(ParentActor)
108           Возвращает true
113     Если (UActorDescContainerInstance* ParentContainerInstance = Cast<UActorDescContainerInstance>(ContainerInstance->GetOuter()))
115       Если (const FWorldPartitionActorDescInstance* ParentActorDescInstance = ParentContainerInstance->GetActorDescInstance(ContainerInstance->GetContainerActorGuid()))
117         Записывает в OutParentMappingDomain значение GetActorDescMappingDomain()
118         Записывает в OutParentMappingKey значение GetActorDescMappingKey(ParentActorDescInstance)
119         Возвращает true
125 Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
126 Записывает в OutParentMappingKey значение FMapKey(World)
127 Возвращает true
```

<a id="sym-237486"></a>

## UTedsActorDescFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 131 · function

```
void UTedsActorDescFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 131–153

```
133 Объявляет — using namespace UE::Editor::DataStorage::Queries;
134 Объявляет — using namespace UE::Editor::DataStorage::UnloadedActor;
136 Объявляет — TableHandle ActorDescTable = DataStorage.RegisterTable<FActorDescTag, FTypedElementLabelColumn, FTypedElementClassTypeInfoColumn, FTypedElementWorldColumn, FWorldPartitionHandleColumn, FGuidColumn>( GetActorDescTableName());
140 Вызывает DataStorage.RegisterTableForeignKey(ActorDescTable, FName("Serialization"), [](TConstQueryContext<RowBatchInfo> Context, TResult<FForeignKey>& Result, TConstBatch<FWorldPartitionHandleColumn> HandleColumns) { Context.ForEachRow([&Result](RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn.Handle) { return GetActorDescMappingKey(ActorDescInstance); } return FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid actor desc."))); }, HandleColumns); })
```

<a id="sym-237487"></a>

## UTedsActorDescFactory::RegisterTables::__anon1c524a790102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 142 · function

```
UTedsActorDescFactory::RegisterTables::__anon1c524a790102(TConstQueryContext<RowBatchInfo> Context, TResult<FForeignKey>& Result, TConstBatch<FWorldPartitionHandleColumn> HandleColumns)
```

Лямбда AST · строки 142–152

```
141 Захват лямбды — []
143 Вызывает Context.ForEachRow([&Result](RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn.Handle) { return GetActorDescMappingKey(ActorDescInstance); } return FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid actor desc."))); }, HandleColumns)
```

<a id="sym-237488"></a>

## UTedsActorDescFactory::RegisterTables::__anon1c524a790102::__anon1c524a790202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 144 · function

```
UTedsActorDescFactory::RegisterTables::__anon1c524a790102::__anon1c524a790202(RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn)
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — [&Result]
145 Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn.Handle)
147   Возвращает GetActorDescMappingKey(ActorDescInstance)
150 Возвращает FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid actor desc.")))
```

<a id="sym-237489"></a>

## UTedsActorDescFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 155 · function

```
void UTedsActorDescFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 155–275

```
157 Объявляет — using namespace UE::Editor::DataStorage::Queries;
158 Объявляет — using namespace UE::Editor::DataStorage::UnloadedActor;
160 Если (!CvarRegisterActorDescsInTeds->GetBool())
162   Завершает вызов без значения
167 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync actor desc data from world to TEDS"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle ActorDescRow, const FWorldPartitionHandleColumn& ActorDescColumn, FGuidColumn& GuidColumn, FTypedElementLabelColumn& LabelColumn, FTypedElementClassTypeInfoColumn& TypeInfoColumn, const FTypedElementWorldColumn& WorldColumn) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *ActorDescColumn.Handle) { // Sync label { LabelColumn.Label = ActorDescInstance->GetActorLabelString(); } // Sync type info { TypeInfoColumn.TypeInfo = ActorDescInstance->GetActorNativeClass(); } // Sync GUID { GuidColumn.Guid = ActorDescInstance->GetGuid(); } // Sync parent row { FMapKey IdKey; FName MappingDomain; if (UnloadedActor::GetEditorParentForActorDesc(ActorDescInstance, WorldColumn.World.Get(), MappingDomain, IdKey)) { RowHandle ParentRow = Context.LookupMappedRow(MappingDomain, IdKey); if (Context.IsRowAvailable(ParentRow)) { Context.SetParentRow(ActorDescRow, ParentRow); } else { Context.SetUnresolvedParent(ActorDescRow, IdKey, MappingDomain); } } else { Context.SetParentRow(ActorDescRow, InvalidRowHandle); } } } } ) .AccessesHierarchy("EditorObjectHierarchy") .Where(TColumn<FActorDescTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
226 Вызывает DataStorage.RegisterQuery( Select( TEXT("Hide actor desc on actor loaded"), FObserver::OnAdd<FTypedElementUObjectColumn>().SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (AActor* Actor = Cast<AActor>(ObjectColumn.Object)) { if (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(Actor)) { const FGuid& ActorGuid = Actor->GetActorGuid(); if (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid)) { RowHandle ActorDescRow = Context.LookupMappedRow(GetActorDescMappingDomain(), GetActorDescMappingKey(ActorDescInstance)); Context.AddColumns<FHideRowFromUITag>(ActorDescRow); } } } }) .Where() .All<FTypedElementActorTag>() .Compile())
249 Вызывает DataStorage.RegisterQuery( Select( TEXT("Show actor desc on actor unloaded"), FObserver::OnRemove<FTypedElementUObjectColumn>().SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (AActor* Actor = Cast<AActor>(ObjectColumn.Object.Get(true))) { if (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(Actor)) { const FGuid& ActorGuid = Actor->GetActorGuid(); if (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid)) { RowHandle ActorDescRow = Context.LookupMappedRow(GetActorDescMappingDomain(), GetActorDescMappingKey(ActorDescInstance)); Context.RemoveColumns<FHideRowFromUITag>(ActorDescRow); // Also sync data before showing the actor desc in case it's needed Context.AddColumns<FTypedElementSyncFromWorldTag>(ActorDescRow); } } } }) .Where() .All<FTypedElementActorTag>() .Compile())
```

<a id="sym-237490"></a>

## UTedsActorDescFactory::RegisterQueries::__anon1c524a790302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 174 · function

```
UTedsActorDescFactory::RegisterQueries::__anon1c524a790302(IQueryContext& Context, RowHandle ActorDescRow, const FWorldPartitionHandleColumn& ActorDescColumn, FGuidColumn& GuidColumn, FTypedElementLabelColumn& LabelColumn, FTypedElementClassTypeInfoColumn& TypeInfoColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 174–216

```
172 Захват лямбды — []
175 Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *ActorDescColumn.Handle)
179   Записывает в LabelColumn.Label значение ActorDescInstance->GetActorLabelString()
184   Записывает в TypeInfoColumn.TypeInfo значение ActorDescInstance->GetActorNativeClass()
189   Записывает в GuidColumn.Guid значение ActorDescInstance->GetGuid()
194   Объявляет — FMapKey IdKey;
195   Объявляет — FName MappingDomain;
197   Если (UnloadedActor::GetEditorParentForActorDesc(ActorDescInstance, WorldColumn.World.Get(), MappingDomain, IdKey))
199     Объявляет — RowHandle ParentRow = Context.LookupMappedRow(MappingDomain, IdKey);
201     Если (Context.IsRowAvailable(ParentRow))
203       Вызывает Context.SetParentRow(ActorDescRow, ParentRow)
205     Иначе
207       Вызывает Context.SetUnresolvedParent(ActorDescRow, IdKey, MappingDomain)
210   Иначе
212     Вызывает Context.SetParentRow(ActorDescRow, InvalidRowHandle)
```

<a id="sym-237491"></a>

## UTedsActorDescFactory::RegisterQueries::__anon1c524a790402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 231 · function

```
UTedsActorDescFactory::RegisterQueries::__anon1c524a790402(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 231–244

```
230 Захват лямбды — []
232 Если (AActor* Actor = Cast<AActor>(ObjectColumn.Object))
234   Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(Actor))
236     Объявляет — const FGuid& ActorGuid = Actor->GetActorGuid();
237     Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid))
239       Объявляет — RowHandle ActorDescRow = Context.LookupMappedRow(GetActorDescMappingDomain(), GetActorDescMappingKey(ActorDescInstance));
240       Вызывает Context.AddColumns<FHideRowFromUITag>(ActorDescRow)
```

<a id="sym-237492"></a>

## UTedsActorDescFactory::RegisterQueries::__anon1c524a790502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 254 · function

```
UTedsActorDescFactory::RegisterQueries::__anon1c524a790502(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 254–271

```
253 Захват лямбды — []
255 Если (AActor* Actor = Cast<AActor>(ObjectColumn.Object.Get(true)))
257   Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(Actor))
259     Объявляет — const FGuid& ActorGuid = Actor->GetActorGuid();
260     Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid))
262       Объявляет — RowHandle ActorDescRow = Context.LookupMappedRow(GetActorDescMappingDomain(), GetActorDescMappingKey(ActorDescInstance));
264       Вызывает Context.RemoveColumns<FHideRowFromUITag>(ActorDescRow)
267       Вызывает Context.AddColumns<FTypedElementSyncFromWorldTag>(ActorDescRow)
```

<a id="sym-237493"></a>

## UTedsActorDescFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 277 · function

```
void UTedsActorDescFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 277–285

```
279 Если (UE::Editor::DataStorage::UnloadedActor::CvarRegisterActorDescsInTeds->GetBool())
281   Вызывает UActorDescContainerInstance::OnActorDescInstanceAddedToContainer.AddUObject(this, &UTedsActorDescFactory::RegisterActorDesc)
282   Вызывает UActorDescContainerInstance::OnActorDescInstanceRemovedFromContainer.AddUObject(this, &UTedsActorDescFactory::UnregisterActorDesc)
283   Вызывает FWorldPartitionActorDescInstance::OnActorDescUpdated.AddUObject(this, &UTedsActorDescFactory::OnActorDescUpdated)
```

<a id="sym-237494"></a>

## UTedsActorDescFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 287 · function

```
void UTedsActorDescFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 287–295

```
289 Если (UE::Editor::DataStorage::UnloadedActor::CvarRegisterActorDescsInTeds->GetBool())
291   Вызывает UActorDescContainerInstance::OnActorDescInstanceAddedToContainer.RemoveAll(this)
292   Вызывает UActorDescContainerInstance::OnActorDescInstanceRemovedFromContainer.RemoveAll(this)
293   Вызывает FWorldPartitionActorDescInstance::OnActorDescUpdated.RemoveAll(this)
```

<a id="sym-237495"></a>

## UTedsActorDescFactory::RegisterActorDesc

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 297 · function

```
void UTedsActorDescFactory::RegisterActorDesc(UActorDescContainerInstance * ContainerInstance,FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 297–328

```
299 Объявляет — using namespace UE::Editor::DataStorage;
300 Объявляет — using namespace UE::Editor::DataStorage::UnloadedActor;
302 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
304   Объявляет — TableHandle ActorDescTable = Storage->FindTable(GetActorDescTableName());
306   Если (Storage->IsTableValid(ActorDescTable))
308     Объявляет — FMapKey Key = GetActorDescMappingKey(ActorDescInstance);
309     Объявляет — FName MappingDomain = GetActorDescMappingDomain();
314     Если (!Storage->IsRowAvailable(Storage->LookupMappedRow(MappingDomain, Key)))
316       Объявляет — RowHandle ActorDescRowHandle = Storage->AddRow(ActorDescTable);
317       Вызывает Storage->MapRow(MappingDomain, Key, ActorDescRowHandle)
320       Вызывает Storage->AddColumn(ActorDescRowHandle, FWorldPartitionHandleColumn{.Handle = FWorldPartitionHandle(ActorDescInstance)})
321       Вызывает Storage->AddColumn(ActorDescRowHandle, FTypedElementWorldColumn{.World = ContainerInstance->GetWorld()})
324       Вызывает Storage->AddColumn<FTypedElementSyncFromWorldTag>(ActorDescRowHandle)
```

<a id="sym-237496"></a>

## UTedsActorDescFactory::UnregisterActorDesc

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 330 · function

```
void UTedsActorDescFactory::UnregisterActorDesc(UActorDescContainerInstance * ContainerInstance,FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 330–348

```
332 Объявляет — using namespace UE::Editor::DataStorage;
333 Объявляет — using namespace UE::Editor::DataStorage::UnloadedActor;
335 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
337   Объявляет — RowHandle ActorDescRow = Storage->LookupMappedRow(GetActorDescMappingDomain(), GetActorDescMappingKey(ActorDescInstance));
342   Объявляет — const FWorldPartitionHandleColumn* HandleColumn = Storage->GetColumn<FWorldPartitionHandleColumn>(ActorDescRow);
343   Если (HandleColumn && *HandleColumn->Handle == ActorDescInstance)
345     Вызывает Storage->RemoveRow(ActorDescRow)
```

<a id="sym-237497"></a>

## UTedsActorDescFactory::OnActorDescUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.cpp, строка 350 · function

```
void UTedsActorDescFactory::OnActorDescUpdated(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 350–361

```
352 Объявляет — using namespace UE::Editor::DataStorage;
353 Объявляет — using namespace UE::Editor::DataStorage::UnloadedActor;
356 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
358   Объявляет — RowHandle ActorDescRow = Storage->LookupMappedRow(GetActorDescMappingDomain(), GetActorDescMappingKey(ActorDescInstance));
359   Вызывает Storage->AddColumn<FTypedElementSyncFromWorldTag>(ActorDescRow)
```

<a id="sym-237498"></a>

## UTedsActorDescFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 23 · prototype

```
void UTedsActorDescFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237486)

<a id="sym-237499"></a>

## UTedsActorDescFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 24 · prototype

```
void UTedsActorDescFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237489)

<a id="sym-237500"></a>

## UTedsActorDescFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 25 · prototype

```
void UTedsActorDescFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237493)

<a id="sym-237501"></a>

## UTedsActorDescFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 26 · prototype

```
void UTedsActorDescFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237494)

<a id="sym-237502"></a>

## UTedsActorDescFactory::RegisterActorDesc

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 29 · prototype

```
void UTedsActorDescFactory::RegisterActorDesc(UActorDescContainerInstance * ContainerInstance,FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-0238.md#sym-237495)

<a id="sym-237503"></a>

## UTedsActorDescFactory::UnregisterActorDesc

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 30 · prototype

```
void UTedsActorDescFactory::UnregisterActorDesc(UActorDescContainerInstance * ContainerInstance,FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-0238.md#sym-237496)

<a id="sym-237504"></a>

## UTedsActorDescFactory::OnActorDescUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescFactory.h, строка 31 · prototype

```
void UTedsActorDescFactory::OnActorDescUpdated(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-0238.md#sym-237497)

<a id="sym-237505"></a>

## UE::Editor::DataStorage::UnloadedActor::GetActorDescTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescUtils.cpp, строка 15 · function

```
FName UE::Editor::DataStorage::UnloadedActor::GetActorDescTableName()
```

AST · строки 15–18

```
17 Возвращает Private::TableName
```

<a id="sym-237506"></a>

## UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingDomain

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescUtils.cpp, строка 20 · function

```
FName UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingDomain()
```

AST · строки 20–23

```
22 Возвращает Private::MappingDomain
```

<a id="sym-237507"></a>

## UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsActorDescUtils.cpp, строка 25 · function

```
FMapKey UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingKey(const FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 25–31

```
28 Возвращает FMapKey(FString::Printf(TEXT("%s.%s"), *ActorDescInstance->GetContainerInstance()->GetContainerID().ToString(), // Container ID *ActorDescInstance->GetGuid().ToString()))
```

<a id="sym-237508"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 16 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 16–22

```
18 Вызывает RegisterActorAddWorldPartitionPinnedColumn(DataStorage)
19 Вызывает RegisterActorDescAddWorldPartitionPinnedColumn(DataStorage)
20 Вызывает RegisterWorldToColumnQuery(DataStorage)
21 Вызывает RegisterColumnToWorldQuery(DataStorage)
```

<a id="sym-237509"></a>

## UActorWorldPartitionPinnedDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 24 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 24–28

```
26 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateUObject(this, &UActorWorldPartitionPinnedDataStorageFactory::Tick))
```

<a id="sym-237510"></a>

## UActorWorldPartitionPinnedDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 30 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 30–33

```
32 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickerHandle)
```

<a id="sym-237511"></a>

## UActorWorldPartitionPinnedDataStorageFactory::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 35 · function

```
bool UActorWorldPartitionPinnedDataStorageFactory::Tick(float)
```

AST · строки 35–55

```
37 Перебор — for (const TPair<TWeakObjectPtr<UWorldPartition>, TArray<FGuid>>& PendingPins : PendingPinMap)
39   Если (UWorldPartition* WorldPartition = PendingPins.Key.Get())
41     Вызывает WorldPartition->PinActors(PendingPins.Value)
44 Вызывает PendingPinMap.Empty()
46 Перебор — for (const TPair<TWeakObjectPtr<UWorldPartition>, TArray<FGuid>>& PendingUnpins : PendingUnpinMap)
48   Если (UWorldPartition* WorldPartition = PendingUnpins.Key.Get())
50     Вызывает WorldPartition->UnpinActors(PendingUnpins.Value)
53 Вызывает PendingUnpinMap.Empty()
54 Возвращает true
```

<a id="sym-237512"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterActorAddWorldPartitionPinnedColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 57 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterActorAddWorldPartitionPinnedColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 57–90

```
59 Объявляет — using namespace UE::Editor::DataStorage::Queries;
63 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Pinned Object to New Column"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FGuidColumn& GuidColumn, const FTypedElementWorldColumn& WorldColumn) { if (AActor* Actor = Cast<AActor>(Object.Object)) { if (FLoaderAdapterPinnedActors::SupportsPinning(Actor)) { bool bIsPinned = false; if (const UWorld* World = WorldColumn.World.Get()) { if (const UWorldPartition* WorldPartition = World->GetWorldPartition()) { bIsPinned = WorldPartition->IsActorPinned(GuidColumn.Guid); } } Context.AddColumn(Row, FWorldPartitionPinnedColumn{ .bIsPinned = bIsPinned }); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FWorldPartitionPinnedColumn>() .Compile() )
```

<a id="sym-237513"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterActorAddWorldPartitionPinnedColumn::__anonc369d6670102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 68 · function

```
UActorWorldPartitionPinnedDataStorageFactory::RegisterActorAddWorldPartitionPinnedColumn::__anonc369d6670102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FGuidColumn& GuidColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 68–84

```
67 Захват лямбды — []
69 Если (AActor* Actor = Cast<AActor>(Object.Object))
71   Если (FLoaderAdapterPinnedActors::SupportsPinning(Actor))
73     Объявляет — bool bIsPinned = false;
74     Если (const UWorld* World = WorldColumn.World.Get())
76       Если (const UWorldPartition* WorldPartition = World->GetWorldPartition())
78         Записывает в bIsPinned значение WorldPartition->IsActorPinned(GuidColumn.Guid)
81     Вызывает Context.AddColumn(Row, FWorldPartitionPinnedColumn{ .bIsPinned = bIsPinned })
```

<a id="sym-237514"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterActorDescAddWorldPartitionPinnedColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 92 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterActorDescAddWorldPartitionPinnedColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 92–120

```
94 Объявляет — using namespace UE::Editor::DataStorage::Queries;
96 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Desc World Partition Pinned Object to New Column"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn, const FGuidColumn& GuidColumn, const FTypedElementWorldColumn& WorldColumn) { if (FLoaderAdapterPinnedActors::SupportsPinning(*HandleColumn.Handle)) { bool bIsPinned = false; if (const UWorld* World = WorldColumn.World.Get()) { if (const UWorldPartition* WorldPartition = World->GetWorldPartition()) { bIsPinned = WorldPartition->IsActorPinned(GuidColumn.Guid); } } Context.AddColumn(Row, FWorldPartitionPinnedColumn{ .bIsPinned = bIsPinned }); } }) .Where() .All<FActorDescTag, FTypedElementSyncFromWorldTag>() .None<FWorldPartitionPinnedColumn>() .Compile() )
```

<a id="sym-237515"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterActorDescAddWorldPartitionPinnedColumn::__anonc369d6670202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 101 · function

```
UActorWorldPartitionPinnedDataStorageFactory::RegisterActorDescAddWorldPartitionPinnedColumn::__anonc369d6670202(IQueryContext& Context, RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn, const FGuidColumn& GuidColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 101–114

```
100 Захват лямбды — []
102 Если (FLoaderAdapterPinnedActors::SupportsPinning(*HandleColumn.Handle))
104   Объявляет — bool bIsPinned = false;
105   Если (const UWorld* World = WorldColumn.World.Get())
107     Если (const UWorldPartition* WorldPartition = World->GetWorldPartition())
109       Записывает в bIsPinned значение WorldPartition->IsActorPinned(GuidColumn.Guid)
112   Вызывает Context.AddColumn(Row, FWorldPartitionPinnedColumn{ .bIsPinned = bIsPinned })
```

<a id="sym-237516"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterWorldToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 122 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterWorldToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 122–143

```
124 Объявляет — using namespace UE::Editor::DataStorage::Queries;
126 Вызывает DataStorage.RegisterQuery( Select( TEXT("World Partition Pinned Object to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext&, RowHandle, const FGuidColumn& GuidColumn, FWorldPartitionPinnedColumn& PinnedColumn, const FTypedElementWorldColumn& WorldColumn) { if (UWorld* World = WorldColumn.World.Get()) { if (const UWorldPartition* WorldPartition = World->GetWorldPartition()) { PinnedColumn.bIsPinned = WorldPartition->IsActorPinned(GuidColumn.Guid); } } }) .Where(TColumn<FTypedElementSyncFromWorldTag>() && (TColumn<FTypedElementActorTag>() ||TColumn<FActorDescTag>())) .Compile() )
```

<a id="sym-237517"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterWorldToColumnQuery::__anonc369d6670302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 131 · function

```
UActorWorldPartitionPinnedDataStorageFactory::RegisterWorldToColumnQuery::__anonc369d6670302(IQueryContext&, RowHandle, const FGuidColumn& GuidColumn, FWorldPartitionPinnedColumn& PinnedColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — []
132 Если (UWorld* World = WorldColumn.World.Get())
134   Если (const UWorldPartition* WorldPartition = World->GetWorldPartition())
136     Записывает в PinnedColumn.bIsPinned значение WorldPartition->IsActorPinned(GuidColumn.Guid)
```

<a id="sym-237518"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterColumnToWorldQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 145 · function

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterColumnToWorldQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 145–182

```
147 Объявляет — using namespace UE::Editor::DataStorage::Queries;
153 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Pinned Column to Object"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row, const FGuidColumn& GuidColumn, const FWorldPartitionPinnedColumn& PinnedColumn, const FTypedElementWorldColumn& WorldColumn) { if (UWorld* World = WorldColumn.World.Get()) { if (UWorldPartition* WorldPartition = World->GetWorldPartition()) { if (PinnedColumn.bIsPinned != WorldPartition->IsActorPinned(GuidColumn.Guid)) { if (PinnedColumn.bIsPinned) { TArray<FGuid>& PendingPins = PendingPinMap.FindOrAdd(WorldPartition); PendingPins.Add(GuidColumn.Guid); } else { TArray<FGuid>& PendingUnpins = PendingUnpinMap.FindOrAdd(WorldPartition); PendingUnpins.Add(GuidColumn.Guid); } } } } }) .Where(TColumn<FTypedElementSyncBackToWorldTag>() && (TColumn<FTypedElementActorTag>() ||TColumn<FActorDescTag>())) .Compile() )
```

<a id="sym-237519"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterColumnToWorldQuery::__anonc369d6670402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.cpp, строка 158 · function

```
UActorWorldPartitionPinnedDataStorageFactory::RegisterColumnToWorldQuery::__anonc369d6670402(IQueryContext& Context, RowHandle Row, const FGuidColumn& GuidColumn, const FWorldPartitionPinnedColumn& PinnedColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 158–178

```
157 Захват лямбды — [this]
159 Если (UWorld* World = WorldColumn.World.Get())
161   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
163     Если (PinnedColumn.bIsPinned != WorldPartition->IsActorPinned(GuidColumn.Guid))
165       Если (PinnedColumn.bIsPinned)
167         Объявляет — TArray<FGuid>& PendingPins = PendingPinMap.FindOrAdd(WorldPartition);
168         Вызывает PendingPins.Add(GuidColumn.Guid)
170       Иначе
172         Объявляет — TArray<FGuid>& PendingUnpins = PendingUnpinMap.FindOrAdd(WorldPartition);
173         Вызывает PendingUnpins.Add(GuidColumn.Guid)
```

<a id="sym-237520"></a>

## UActorWorldPartitionPinnedDataStorageFactory::~UActorWorldPartitionPinnedDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 22 · prototype

```
UActorWorldPartitionPinnedDataStorageFactory::~UActorWorldPartitionPinnedDataStorageFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237521"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 24 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237508)

<a id="sym-237522"></a>

## UActorWorldPartitionPinnedDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 25 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237509)

<a id="sym-237523"></a>

## UActorWorldPartitionPinnedDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 26 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237510)

<a id="sym-237524"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterActorAddWorldPartitionPinnedColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 32 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterActorAddWorldPartitionPinnedColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237512)

Комментарий исходника

```
Adds FWorldPartitionPinnedColumn to actor rows that support pinning
and do not already have the column.
```

<a id="sym-237525"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterActorDescAddWorldPartitionPinnedColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 38 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterActorDescAddWorldPartitionPinnedColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237514)

Комментарий исходника

```
Adds FWorldPartitionPinnedColumn to actor desc rows that support pinning
and do not already have the column.
```

<a id="sym-237526"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterWorldToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 43 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterWorldToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237516)

Комментарий исходника

```
Syncs the World Partition pinned state to FWorldPartitionPinnedColumn if they differ.
```

<a id="sym-237527"></a>

## UActorWorldPartitionPinnedDataStorageFactory::RegisterColumnToWorldQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 49 · prototype

```
void UActorWorldPartitionPinnedDataStorageFactory::RegisterColumnToWorldQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237518)

Комментарий исходника

```
Applies the column's bIsPinned value back to the World Partition via PinActors / UnpinActors if the FTypedElementSyncBackToWorldTag
has been set and the bIsPinned differs.
```

<a id="sym-237528"></a>

## UActorWorldPartitionPinnedDataStorageFactory::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorDesc/TedsWorldPartitionPinnedQueries.h, строка 54 · prototype

```
bool UActorWorldPartitionPinnedDataStorageFactory::Tick(float)
```

[Разбор связанной реализации](symbols-0238.md#sym-237511)

Комментарий исходника

```
Custom ticker to process pending pins/unpins since they cannot be done inside a processor
```

<a id="sym-237529"></a>

## UFolderCompatibilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 16 · function

```
void UFolderCompatibilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 16–22

```
19 Вызывает DataStorageUi.RegisterWidgetFactory<FFolderCompatibilityWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), UE::Editor::DataStorage::Queries::TColumn<FFolderCompatibilityColumn>())
```

<a id="sym-237530"></a>

## FFolderCompatibilityWidgetConstructor::FFolderCompatibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 24 · function

```
FFolderCompatibilityWidgetConstructor::FFolderCompatibilityWidgetConstructor()
```

AST · строки 24–28

```
25 Инициализирует — : Super(StaticStruct())
26 Пустое тело функции.
```

<a id="sym-237531"></a>

## FFolderCompatibilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 30 · function

```
TSharedPtr<SWidget> FFolderCompatibilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 30–66

```
34 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
36 Возвращает SNew(STextBlock) .Text(Binder.BindData(&FFolderCompatibilityColumn::Folder, [](const FFolder& Folder) { return FText::FromName(Folder.GetPath()); })) .ToolTipText(Binder.BindTextFormat( LOCTEXT("FFolderCompatibilityColumnTooltip", "Path: {Path}\nRootObject: {RootObject}\nActor Folder: {ActorFolder}\nRoot Object Level: {RootObjectLevel}")) .Arg(TEXT("Path"), &FTypedElementLabelColumn::Label) .Arg(TEXT("RootObject"), &FFolderCompatibilityColumn::Folder, [](const FFolder& Folder) { if (UObject* Object = Folder.GetRootObjectPtr()) { return FText::FromName(Object->GetFName()); } return LOCTEXT("InvalidRootObject", "<Root object not found>"); }) .Arg(TEXT("ActorFolder"), &FTypedElementUObjectColumn::Object, [](const TWeakObjectPtr<UObject>&) { return LOCTEXT("IsActorFolder", "Yes"); }, LOCTEXT("IsNotActorFolder", "No")) .Arg(TEXT("RootObjectLevel"), &FFolderCompatibilityColumn::Folder, [](const FFolder& Folder) { if (ULevel* Level = Folder.GetRootObjectAssociatedLevel()) { return FText::FromName(Level->GetFName()); } return LOCTEXT("InvalidRootObjectLevel", "<Root object's level not found>"); }))
```

<a id="sym-237532"></a>

## FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 38 · function

```
FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30102(const FFolder& Folder)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Возвращает FText::FromName(Folder.GetPath())
```

<a id="sym-237533"></a>

## FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 46 · function

```
FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30202(const FFolder& Folder)
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — []
47 Если (UObject* Object = Folder.GetRootObjectPtr())
49   Возвращает FText::FromName(Object->GetFName())
52 Возвращает LOCTEXT("InvalidRootObject", "<Root object not found>")
```

<a id="sym-237534"></a>

## FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 55 · function

```
FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30302(const TWeakObjectPtr<UObject>&)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — []
56 Возвращает LOCTEXT("IsActorFolder", "Yes")
```

<a id="sym-237535"></a>

## FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.cpp, строка 59 · function

```
FFolderCompatibilityWidgetConstructor::CreateWidget::__anon90621ac30402(const FFolder& Folder)
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — []
60 Если (ULevel* Level = Folder.GetRootObjectAssociatedLevel())
62   Возвращает FText::FromName(Level->GetFName())
64 Возвращает LOCTEXT("InvalidRootObjectLevel", "<Root object's level not found>")
```

<a id="sym-237536"></a>

## UFolderCompatibilityWidgetFactory::~UFolderCompatibilityWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.h, строка 17 · prototype

```
UFolderCompatibilityWidgetFactory::~UFolderCompatibilityWidgetFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237537"></a>

## UFolderCompatibilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.h, строка 19 · prototype

```
void UFolderCompatibilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237529)

<a id="sym-237538"></a>

## FFolderCompatibilityWidgetConstructor::FFolderCompatibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.h, строка 29 · prototype

```
FFolderCompatibilityWidgetConstructor::FFolderCompatibilityWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237530)

<a id="sym-237539"></a>

## FFolderCompatibilityWidgetConstructor::~FFolderCompatibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.h, строка 30 · prototype

```
FFolderCompatibilityWidgetConstructor::~FFolderCompatibilityWidgetConstructor()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237540"></a>

## FFolderCompatibilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/ActorFolders/FolderCompatibilityWidget.h, строка 32 · prototype

```
TSharedPtr<SWidget> FFolderCompatibilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0238.md#sym-237531)

<a id="sym-237541"></a>

## UTedsEditorHierarchyFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Factories/TedsEditorHierarchyFactory.cpp, строка 9 · function

```
void UTedsEditorHierarchyFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 9–20

```
11 Объявляет — using namespace UE::Editor::DataStorage;
13 Объявляет — UE::Editor::DataStorage::FHierarchyRegistrationParams WorldHierarchyParams { .Name = EditorObjectHierarchyName, .bEnableParentChangedColumn = true };
19 Вызывает DataStorage.RegisterHierarchy(WorldHierarchyParams)
```

<a id="sym-237542"></a>

## UTedsLevelFactory::PostRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 27 · function

```
void UTedsLevelFactory::PostRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 27–42

```
29 Объявляет — using namespace UE::Editor::DataStorage;
32 Если (UWorld* World = GWorld.GetReference())
34   Если (ULevel* Level = World->PersistentLevel.Get())
36     Объявляет — ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
37     Вызывает checkf(Compatibility, TEXT("TEDS Factory cannot be init before the data storage compatibility feature is available"))
39     Вызывает Compatibility->AddCompatibleObjectExplicit(Level)
```

<a id="sym-237543"></a>

## UTedsLevelFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 44 · function

```
void UTedsLevelFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 44–54

```
46 Объявляет — using namespace UE::Editor::DataStorage;
48 Объявляет — TableHandle LevelTable = DataStorage.RegisterTable<FLevelTag, FTypedElementLabelColumn, FTypedElementIconOverrideColumn>(Levels::LevelTableName);
50 Объявляет — ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
51 Вызывает checkf(Compatibility, TEXT("TEDS Factory cannot be init before the data storage compatibility feature is available"))
53 Вызывает Compatibility->RegisterTypeTableAssociation(ULevel::StaticClass(), LevelTable)
```

<a id="sym-237544"></a>

## UTedsLevelFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 56 · function

```
void UTedsLevelFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 56–184

```
58 Объявляет — using namespace UE::Editor::DataStorage;
59 Объявляет — using namespace UE::Editor::DataStorage::Queries;
61 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync level label to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](const FTypedElementUObjectColumn& LevelColumn, FTypedElementLabelColumn& Label) { if (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr) { Label.Label = FPackageName::GetShortName(Level->GetOutermost()->GetName()); } } ) .Where() .All<FLevelTag, FTypedElementSyncFromWorldTag>() .Compile())
78 Вызывает DataStorage.RegisterQuery( Select(TEXT("Add Icon override to level"), FObserver::OnAdd<FTypedElementUObjectColumn>(), [](IQueryContext& Context, RowHandle Row, FTypedElementIconOverrideColumn& IconOverrideColumn) { // ULevels show up with the icon for UWorld in the editor (e.g Outliner) FSlateIcon WorldIcon = FSlateIconFinder::FindIconForClass(UWorld::StaticClass()); IconOverrideColumn.IconName = WorldIcon.GetStyleName(); }) .Where() .All<FLevelTag>() .Compile())
91 Вызывает DataStorage.RegisterQuery( Select(TEXT("Hide persistent level from UI"), FObserver::OnAdd<FTypedElementUObjectColumn>() .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& LevelColumn) { if (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr) { if (Level->IsPersistentLevel()) { // The persistent level is hidden from editor UI like the Outliner Context.AddColumns<FHideRowFromUITag>(Row); } } }) .Where() .All<FLevelTag>() .Compile())
110 Вызывает DataStorage.RegisterQuery( Select(TEXT("Hide level instance levels from UI"), FObserver::OnAdd<FTypedElementWorldColumn>() .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& LevelColumn, const FTypedElementWorldColumn& WorldColumn) { if (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr) { if (const UWorld* World = WorldColumn.World.Get()) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>()) { if (LevelInstanceSubsystem->GetOwningLevelInstance(Level) != nullptr) { Context.AddColumns<FHideRowFromUITag>(Row); } } } } }) .Where(TColumn<FLevelTag>()) .Compile())
134 Вызывает DataStorage.RegisterQuery( Select(TEXT("Hide PIE levels from UI"), FObserver::OnAdd<FPieObjectTag>(), [](IQueryContext& Context, RowHandle Row) { // PIE levels are not meant to be shown in the UI Context.AddColumns<FHideRowFromUITag>(Row); }) .Where() .All<FLevelTag>() .Compile())
146 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Level -> World hierarchy"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle TargetRow, const FTypedElementUObjectColumn& LevelColumn) { if (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr) { if (const UWorld* ParentWorld = Level->GetWorld()) { FMapKeyView IdKey = FMapKeyView(ParentWorld); RowHandle NewParentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey); RowHandle CurrentParentRow = Context.GetParentRow(TargetRow); if (CurrentParentRow != NewParentRow) { if (Context.IsRowAvailable(NewParentRow)) { Context.SetParentRow(TargetRow, NewParentRow); } else { Context.SetUnresolvedParent(TargetRow, FMapKey(ParentWorld), ICompatibilityProvider::ObjectMappingDomain); } } } // In case this Level doesn't have a world for some reason, we add a fallback to reset the hierarchy else { Context.SetParentRow(TargetRow, InvalidRowHandle); } } }) .AccessesHierarchy(UTedsEditorHierarchyFactory::EditorObjectHierarchyName) .Where() .All<FTypedElementSyncFromWorldTag, FLevelTag>() .Compile())
```

<a id="sym-237545"></a>

## UTedsLevelFactory::RegisterQueries::__anona6096ab90102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 67 · function

```
UTedsLevelFactory::RegisterQueries::__anona6096ab90102(const FTypedElementUObjectColumn& LevelColumn, FTypedElementLabelColumn& Label)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — []
68 Если (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr)
70   Записывает в Label.Label значение FPackageName::GetShortName(Level->GetOutermost()->GetName())
```

<a id="sym-237546"></a>

## UTedsLevelFactory::RegisterQueries::__anona6096ab90202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 82 · function

```
UTedsLevelFactory::RegisterQueries::__anona6096ab90202(IQueryContext& Context, RowHandle Row, FTypedElementIconOverrideColumn& IconOverrideColumn)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — []
84 Объявляет — FSlateIcon WorldIcon = FSlateIconFinder::FindIconForClass(UWorld::StaticClass());
85 Записывает в IconOverrideColumn.IconName значение WorldIcon.GetStyleName()
```

<a id="sym-237547"></a>

## UTedsLevelFactory::RegisterQueries::__anona6096ab90302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 96 · function

```
UTedsLevelFactory::RegisterQueries::__anona6096ab90302(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& LevelColumn)
```

Лямбда AST · строки 96–105

```
95 Захват лямбды — []
97 Если (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr)
99   Если (Level->IsPersistentLevel())
102     Вызывает Context.AddColumns<FHideRowFromUITag>(Row)
```

<a id="sym-237548"></a>

## UTedsLevelFactory::RegisterQueries::__anona6096ab90402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 115 · function

```
UTedsLevelFactory::RegisterQueries::__anona6096ab90402(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& LevelColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 115–129

```
114 Захват лямбды — []
116 Если (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr)
118   Если (const UWorld* World = WorldColumn.World.Get())
120     Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>())
122       Если (LevelInstanceSubsystem->GetOwningLevelInstance(Level) != nullptr)
124         Вызывает Context.AddColumns<FHideRowFromUITag>(Row)
```

<a id="sym-237549"></a>

## UTedsLevelFactory::RegisterQueries::__anona6096ab90502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 138 · function

```
UTedsLevelFactory::RegisterQueries::__anona6096ab90502(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — []
140 Вызывает Context.AddColumns<FHideRowFromUITag>(Row)
```

<a id="sym-237550"></a>

## UTedsLevelFactory::RegisterQueries::__anona6096ab90602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.cpp, строка 152 · function

```
UTedsLevelFactory::RegisterQueries::__anona6096ab90602(IQueryContext& Context, RowHandle TargetRow, const FTypedElementUObjectColumn& LevelColumn)
```

Лямбда AST · строки 152–179

```
151 Захват лямбды — []
153 Если (const ULevel* Level = Cast<ULevel>(LevelColumn.Object); Level != nullptr)
155   Если (const UWorld* ParentWorld = Level->GetWorld())
157     Объявляет — FMapKeyView IdKey = FMapKeyView(ParentWorld);
158     Объявляет — RowHandle NewParentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey);
159     Объявляет — RowHandle CurrentParentRow = Context.GetParentRow(TargetRow);
161     Если (CurrentParentRow != NewParentRow)
163       Если (Context.IsRowAvailable(NewParentRow))
165         Вызывает Context.SetParentRow(TargetRow, NewParentRow)
167       Иначе
169         Вызывает Context.SetUnresolvedParent(TargetRow, FMapKey(ParentWorld), ICompatibilityProvider::ObjectMappingDomain)
174   Иначе
176     Вызывает Context.SetParentRow(TargetRow, InvalidRowHandle)
```

<a id="sym-237551"></a>

## UTedsLevelFactory::~UTedsLevelFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.h, строка 15 · prototype

```
UTedsLevelFactory::~UTedsLevelFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237552"></a>

## UTedsLevelFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.h, строка 17 · prototype

```
void UTedsLevelFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237543)

<a id="sym-237553"></a>

## UTedsLevelFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.h, строка 18 · prototype

```
void UTedsLevelFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237544)

<a id="sym-237554"></a>

## UTedsLevelFactory::PostRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/Level/TedsLevelFactory.h, строка 19 · prototype

```
void UTedsLevelFactory::PostRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237542)

<a id="sym-237555"></a>

## FTedsEditorCompatibilityModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/TedsEditorCompatibilityModule.cpp, строка 10 · function

```
void FTedsEditorCompatibilityModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-237556"></a>

## FTedsEditorCompatibilityModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/TedsEditorCompatibilityModule.cpp, строка 14 · function

```
void FTedsEditorCompatibilityModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-237557"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/TedsEditorCompatibilityModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FTedsEditorCompatibilityModule,TedsEditorCompatibility)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-237558"></a>

## UTedsWorldFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 20 · function

```
void UTedsWorldFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 20–30

```
22 Объявляет — using namespace UE::Editor::DataStorage;
24 Объявляет — TableHandle WorldTable = DataStorage.RegisterTable<FWorldTag, FTypedElementLabelColumn>(World::WorldTableName);
26 Записывает в DataStorageCompat значение GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
27 Вызывает checkf(DataStorageCompat, TEXT("TEDS Factory cannot be init before the data storage compatibility feature is available"))
29 Вызывает DataStorageCompat->RegisterTypeTableAssociation(UWorld::StaticClass(), WorldTable)
```

<a id="sym-237559"></a>

## UTedsWorldFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 32 · function

```
void UTedsWorldFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 32–36

```
34 Вызывает FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UTedsWorldFactory::PostWorldInitialized)
35 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.AddUObject(this, &UTedsWorldFactory::OnPreWorldFinishDestroy)
```

<a id="sym-237560"></a>

## UTedsWorldFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 38 · function

```
void UTedsWorldFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 38–42

```
40 Вызывает FWorldDelegates::OnPostWorldInitialization.RemoveAll(this)
41 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.RemoveAll(this)
```

<a id="sym-237561"></a>

## UTedsWorldFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 44 · function

```
void UTedsWorldFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 44–67

```
46 Объявляет — using namespace UE::Editor::DataStorage;
47 Объявляет — using namespace UE::Editor::DataStorage::Queries;
49 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync world label to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](const FTypedElementUObjectColumn& WorldColumn, FTypedElementLabelColumn& Label) { if (const UWorld* World = Cast<UWorld>(WorldColumn.Object); World != nullptr) { // Show the type of world in the name (e.g "MyWorld (Editor)") FString WorldTypeString = LexToString(World->WorldType); Label.Label = FString::Printf(TEXT("%s (%s)"), *World->GetName(), *WorldTypeString); } } ) .Where() .All<FWorldTag, FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-237562"></a>

## UTedsWorldFactory::RegisterQueries::__anonabf9dd190102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 55 · function

```
UTedsWorldFactory::RegisterQueries::__anonabf9dd190102(const FTypedElementUObjectColumn& WorldColumn, FTypedElementLabelColumn& Label)
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — []
56 Если (const UWorld* World = Cast<UWorld>(WorldColumn.Object); World != nullptr)
59   Объявляет — FString WorldTypeString = LexToString(World->WorldType);
60   Записывает в Label.Label значение FString::Printf(TEXT("%s (%s)"), *World->GetName(), *WorldTypeString)
```

<a id="sym-237563"></a>

## UTedsWorldFactory::PostWorldInitialized

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 69 · function

```
void UTedsWorldFactory::PostWorldInitialized(UWorld * InWorld,const UWorld::InitializationValues IVS) const
```

AST · строки 69–75

```
71 Если (DataStorageCompat)
73   Вызывает DataStorageCompat->AddCompatibleObject(InWorld)
```

<a id="sym-237564"></a>

## UTedsWorldFactory::OnPreWorldFinishDestroy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.cpp, строка 77 · function

```
void UTedsWorldFactory::OnPreWorldFinishDestroy(UWorld * World) const
```

AST · строки 77–83

```
79 Если (DataStorageCompat)
81   Вызывает DataStorageCompat->RemoveCompatibleObject(World)
```

<a id="sym-237565"></a>

## UTedsWorldFactory::~UTedsWorldFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 17 · prototype

```
UTedsWorldFactory::~UTedsWorldFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237566"></a>

## UTedsWorldFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 19 · prototype

```
void UTedsWorldFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237558)

<a id="sym-237567"></a>

## UTedsWorldFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 20 · prototype

```
void UTedsWorldFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237559)

<a id="sym-237568"></a>

## UTedsWorldFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 21 · prototype

```
void UTedsWorldFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237560)

<a id="sym-237569"></a>

## UTedsWorldFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 22 · prototype

```
void UTedsWorldFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237561)

<a id="sym-237570"></a>

## UTedsWorldFactory::PostWorldInitialized

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 26 · prototype

```
void UTedsWorldFactory::PostWorldInitialized(UWorld * InWorld,const UWorld::InitializationValues IVS) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237563)

<a id="sym-237571"></a>

## UTedsWorldFactory::OnPreWorldFinishDestroy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Private/World/TedsWorldFactory.h, строка 27 · prototype

```
void UTedsWorldFactory::OnPreWorldFinishDestroy(UWorld * World) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237564)

<a id="sym-237572"></a>

## UE::Editor::DataStorage::UnloadedActor::GetActorDescTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Public/ActorDesc/TedsActorDescUtils.h, строка 13 · prototype

```
UE_API FName UE::Editor::DataStorage::UnloadedActor::GetActorDescTableName()
```

[Разбор связанной реализации](symbols-0238.md#sym-237505)

<a id="sym-237573"></a>

## UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingDomain

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Public/ActorDesc/TedsActorDescUtils.h, строка 15 · prototype

```
UE_API FName UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingDomain()
```

[Разбор связанной реализации](symbols-0238.md#sym-237506)

<a id="sym-237574"></a>

## UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Public/ActorDesc/TedsActorDescUtils.h, строка 17 · prototype

```
UE_API FMapKey UE::Editor::DataStorage::UnloadedActor::GetActorDescMappingKey(const FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-0238.md#sym-237507)

<a id="sym-237575"></a>

## UTedsEditorHierarchyFactory::~UTedsEditorHierarchyFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Public/Factories/TedsEditorHierarchyFactory.h, строка 18 · prototype

```
UTedsEditorHierarchyFactory::~UTedsEditorHierarchyFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237576"></a>

## UTedsEditorHierarchyFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/Public/Factories/TedsEditorHierarchyFactory.h, строка 23 · prototype

```
void UTedsEditorHierarchyFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237541)

<a id="sym-237577"></a>

## UE::Editor::DataStorage::Picker::SObjectReferenceContextView::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Context/TedsPickerContextUtil.cpp, строка 30 · function

```
void UE::Editor::DataStorage::Picker::SObjectReferenceContextView::Construct(const FArguments & InArgs)
```

AST · строки 30–110

```
32 Объявляет — using namespace UE::Editor::DataStorage::Queries;
34 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(UE::Editor::DataStorage::StorageFeatureName);
36 Если (!ensureMsgf(Storage, TEXT("Cannot create a TEDS ObjectReferenceContext widget before TEDS is initialized")))
38   Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("ObjectReferenceErrorCheck", "No valid editor data storage available.")) ]
43   Завершает вызов без значения
46 Объявляет — TSharedPtr<QueryStack::IRowNode> FinalNode = nullptr;
47 Если (!InArgs._QueryStack.IsValid())
49   Объявляет — TSharedRef<QueryStack::FQueryNode> ReferenceQueryNode = MakeShared<QueryStack::FQueryNode>(*Storage, InArgs._Query);
52   Если (ReferenceQueryNode->GetQuery() != InvalidQueryHandle)
54     Записывает в FinalNode значение MakeShared<QueryStack::FRowQueryResultsNode>(*Storage, ReferenceQueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
58   Иначе
60     Записывает в FinalNode значение MakeShared<QueryStack::FRowArrayNode>(FRowHandleArray())
63 Иначе
65   Записывает в FinalNode значение InArgs._QueryStack
69 Объявляет — TSharedPtr<QueryStack::IRowNode> SearchNode;
70 Объявляет — TSharedPtr<SBox> SearchBoxContainer = SNew(SBox);
71 Если (InArgs._SearchingEnabled)
73   Вызывает SearchBoxContainer->SetContent(SNew(STedsSearchBox) .InSearchableRowNode(FinalNode) .OutSearchNode(&SearchNode))
78 Если (SearchNode)
80   Записывает в FinalNode значение SearchNode
84 Объявляет — IUiProvider::FPurposeID PurposeId = IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", NAME_None).GeneratePurposeID();
86 Объявляет — TSharedPtr<FHierarchyViewerData> HierarchyData = MakeShared<FHierarchyViewerData>(*Storage, InArgs._HierarchyHandle);
88 Объявляет — TSharedPtr<SHierarchyViewer> ReferenceView = SNew(SHierarchyViewer, HierarchyData) .AllNodeProvider(FinalNode) .Columns(InArgs._Columns) .CellWidgetPurpose(PurposeId) .OnSelectionChanged(InArgs._OnSelectionChanged);
94 Вызывает ReferenceView->ExpandAll()
96 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f) [ SearchBoxContainer.ToSharedRef() ] + SVerticalBox::Slot() [ ReferenceView.ToSharedRef() ] ]
```

<a id="sym-237578"></a>

## UE::Editor::DataStorage::Picker::STypeListContextView::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Context/TedsPickerContextUtil.cpp, строка 112 · function

```
void UE::Editor::DataStorage::Picker::STypeListContextView::Construct(const FArguments & InArgs)
```

AST · строки 112–223

```
114 Объявляет — using namespace UE::Editor::DataStorage::Queries;
116 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(UE::Editor::DataStorage::StorageFeatureName);
118 Если (!ensureMsgf(Storage, TEXT("Cannot create a TEDS TypeListContext widget before TEDS is initialized")))
120   Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("TypeListErrorText", "No valid editor data storage available.")) ]
125   Завершает вызов без значения
129 Объявляет — TSharedPtr<QueryStack::IRowNode> FinalNode = nullptr;
131 Объявляет — bool bHasValidQuery = false;
132 Если (!InArgs._QueryStack.IsValid())
134   Объявляет — TSharedRef<QueryStack::FQueryNode> TypeQueryNode = MakeShared<QueryStack::FQueryNode>(*Storage, InArgs._Query);
137   Записывает в bHasValidQuery значение TypeQueryNode->GetQuery() != InvalidQueryHandle
138   Если (bHasValidQuery)
140     Записывает в FinalNode значение MakeShared<QueryStack::FRowQueryResultsNode>(*Storage, TypeQueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
144   Иначе
146     Записывает в FinalNode значение MakeShared<QueryStack::FRowArrayNode>(FRowHandleArray())
149 Иначе
151   Записывает в FinalNode значение InArgs._QueryStack
152   Записывает в bHasValidQuery значение true
155 Если (InArgs._BaseType)
157   Объявляет — RowHandle BaseClassRowHandle = Storage->LookupMappedRow(TypeInfo::TypeMappingDomain, FMapKey(InArgs._BaseType));
159   Если (BaseClassRowHandle != InvalidRowHandle)
161     Объявляет — FRowHandleArray BaseClassHandleArray;
162     Вызывает BaseClassHandleArray.Add(BaseClassRowHandle)
164     Объявляет — TSharedPtr<QueryStack::IRowNode> BaseClassRowNode = MakeShared<QueryStack::FRowArrayNode>(BaseClassHandleArray);
168     Объявляет — FHierarchyHandle ClassHierarchyHandle = Storage->FindHierarchyByName(TEXT("ClassHierarchy"));
169     Объявляет — TSharedRef<QueryStack::FHierarchyRowNode> HierarchyNode = MakeShared<QueryStack::FHierarchyRowNode>(*Storage, ClassHierarchyHandle, BaseClassRowNode, QueryStack::FHierarchyRowNode::ESyncFlags::IncrementWhenDifferent);
173     Вызывает QueryStack::FExplicitUpdateExecutor("STypeListContextView Query Stack one-shot", HierarchyNode).Update()
176     Если (bHasValidQuery)
178       Объявляет — TSharedPtr<QueryStack::IRowNode> MergeNodes[] = { FinalNode, HierarchyNode.ToSharedPtr() };
179       Записывает в FinalNode значение MakeShared<QueryStack::FRowMergeNode>(MergeNodes, QueryStack::FRowMergeNode::EMergeApproach::Repeating)
182     Иначе
185       Записывает в FinalNode значение HierarchyNode
190 Объявляет — TSharedPtr<QueryStack::IRowNode> SearchNode;
191 Объявляет — TSharedPtr<SBox> SearchBoxContainer = SNew(SBox);
192 Если (InArgs._SearchingEnabled)
194   Вызывает SearchBoxContainer->SetContent(SNew(STedsSearchBox) .InSearchableRowNode(FinalNode) .OutSearchNode(&SearchNode))
199 Если (SearchNode)
201   Записывает в FinalNode значение SearchNode
204 Объявляет — TSharedPtr<STedsTableViewer> TypeListView = SNew(STedsTableViewer) .QueryStack(FinalNode) .Columns({ FTypedElementClassTypeInfoColumn::StaticStruct() }) .OnSelectionChanged(InArgs._OnSelectionChanged);
209 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f) [ SearchBoxContainer.ToSharedRef() ] + SVerticalBox::Slot() [ TypeListView.ToSharedRef() ] ]
```

<a id="sym-237579"></a>

## FTedsEverythingPickerModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/TedsEverythingPickerModule.cpp, строка 10 · function

```
void FTedsEverythingPickerModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-237580"></a>

## FTedsEverythingPickerModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/TedsEverythingPickerModule.cpp, строка 14 · function

```
void FTedsEverythingPickerModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-237581"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/TedsEverythingPickerModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FTedsEverythingPickerModule,TedsEverythingPicker)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-237582"></a>

## UE::Editor::DataStorage::Picker::SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 13 · function

```
UE::Editor::DataStorage::Picker::SLATE_IMPLEMENT_WIDGET(SEverythingPicker)
```

Границы Ctags · строки 13–22

```
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, WidthOverride, EInvalidateWidgetReason::Layout)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HeightOverride, EInvalidateWidgetReason::Layout)
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredWidth, EInvalidateWidgetReason::Layout)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredHeight, EInvalidateWidgetReason::Layout)
20 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxDesiredWidth, EInvalidateWidgetReason::Layout)
21 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxDesiredHeight, EInvalidateWidgetReason::Layout)
```

<a id="sym-237583"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SEverythingPicker

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 24 · function

```
UE::Editor::DataStorage::Picker::SEverythingPicker::SEverythingPicker()
```

AST · строки 24–32

```
25 Инициализирует — : WidthOverride(*this, 350.0f) , HeightOverride(*this, 300.0f) , MinDesiredWidth(*this) , MinDesiredHeight(*this) , MaxDesiredWidth(*this) , MaxDesiredHeight(*this)
31 Пустое тело функции.
```

<a id="sym-237584"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::~SEverythingPicker

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 34 · prototype

```
UE::Editor::DataStorage::Picker::SEverythingPicker::~SEverythingPicker()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237585"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 41 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::Construct(const FArguments & InArgs)
```

AST · строки 41–106

```
43 Вызывает SetWidthOverride(InArgs._WidthOverride)
44 Вызывает SetHeightOverride(InArgs._HeightOverride)
46 Вызывает SetMinDesiredWidth(InArgs._MinDesiredWidth)
47 Вызывает SetMinDesiredHeight(InArgs._MinDesiredHeight)
48 Вызывает SetMaxDesiredWidth(InArgs._MaxDesiredWidth)
49 Вызывает SetMaxDesiredHeight(InArgs._MaxDesiredHeight)
51 Записывает в ContextTabs значение SNew(SHorizontalBox)
52 Записывает в ContextTabViews значение SNew(SWidgetSwitcher)
54 Перебор — for (const FPickerContext::FSlotArguments& ContextArgs : InArgs._Contexts)
56   Вызывает AddContext(ContextArgs)
61 Объявляет — const bool bShowTabs = ContextTabViews->GetNumWidgets() > 1 || InArgs._ShowTabLabelWhenSingle;
63 Записывает в ContainerBox значение SNew(SBox) .WidthOverride(WidthOverride.Get()) .HeightOverride(HeightOverride.Get()) .MinDesiredWidth(MinDesiredWidth.Get()) .MinDesiredHeight(MinDesiredHeight.Get()) .MaxDesiredWidth(MaxDesiredWidth.Get()) .MaxDesiredHeight(MaxDesiredHeight.Get()) [ // When showing tabs, we use a vertical box with the tab display at the top and contents below bShowTabs ? TSharedRef<SWidget>( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8, 2) [ ContextTabs.ToSharedRef() ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) .FillHeight(1.0) .Padding(3) [ ContextTabViews.ToSharedRef() ]) // When not showing tabs, we just have the section contents : TSharedRef<SWidget>(ContextTabViews.ToSharedRef()) ]
91 Если (bShowTabs)
94   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
95   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PickerView", "View"))
96   Вызывает MenuBuilder.AddWidget(ContainerBox.ToSharedRef(), FText::GetEmpty(), true)
97   Вызывает MenuBuilder.EndSection()
99   Операция — ChildSlot[ MenuBuilder.MakeWidget() ]
101 Иначе
104   Операция — ChildSlot[ ContainerBox.ToSharedRef() ]
```

<a id="sym-237586"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::AddContext

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 108 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::AddContext(const FPickerContext::FSlotArguments & SlotArgs)
```

AST · строки 108–147

```
110 Объявляет — int32 NextContextId = ContextTabViews->GetNumWidgets();
112 Операция — ContextTabs->AddSlot() .AutoWidth() .Padding(4) [ SNew(SCheckBox) .Style(&FAppStyle::GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked(this, &SEverythingPicker::IsContextTabSelected, NextContextId) .OnCheckStateChanged(this, &SEverythingPicker::OnActiveContextChanged, NextContextId) [ SNew(STextBlock) .Text(SlotArgs._Label) ] ]
126 Объявляет — TSharedPtr<SWidget> ContextWidget = SlotArgs.GetAttachedWidget();
127 Если (ContextWidget)
129   Операция — ContextTabViews->AddSlot() [ ContextWidget.ToSharedRef() ]
134 Иначе
136   Операция — ContextTabViews->AddSlot() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EmptyContextViewText", "Empty View")) ] ]
```

<a id="sym-237587"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::IsContextTabSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 149 · function

```
ECheckBoxState UE::Editor::DataStorage::Picker::SEverythingPicker::IsContextTabSelected(int32 ContextId) const
```

AST · строки 149–152

```
151 Возвращает (ContextId == ActiveContextId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-237588"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::OnActiveContextChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 154 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::OnActiveContextChanged(ECheckBoxState State,int32 ContextId)
```

AST · строки 154–168

```
156 Если (State != ECheckBoxState::Checked)
158   Завершает вызов без значения
161 Если (ContextId < 0 || ContextId >= ContextTabViews->GetNumWidgets())
163   Завершает вызов без значения
166 Записывает в ActiveContextId значение ContextId
167 Вызывает ContextTabViews->SetActiveWidgetIndex(ActiveContextId)
```

<a id="sym-237589"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetWidthOverride

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 170 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetWidthOverride(TAttribute<FOptionalSize> InWidthOverride)
```

AST · строки 170–178

```
172 Вызывает WidthOverride.Assign(*this, InWidthOverride)
174 Если (ContainerBox)
176   Вызывает ContainerBox->SetWidthOverride(WidthOverride.Get())
```

<a id="sym-237590"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetHeightOverride

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 180 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetHeightOverride(TAttribute<FOptionalSize> InHeightOverride)
```

AST · строки 180–188

```
182 Вызывает HeightOverride.Assign(*this, InHeightOverride)
184 Если (ContainerBox)
186   Вызывает ContainerBox->SetHeightOverride(HeightOverride.Get())
```

<a id="sym-237591"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredWidth

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 190 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredWidth(TAttribute<FOptionalSize> InMinDesiredWidth)
```

AST · строки 190–198

```
192 Вызывает MinDesiredWidth.Assign(*this, InMinDesiredWidth)
194 Если (ContainerBox)
196   Вызывает ContainerBox->SetMinDesiredWidth(MinDesiredWidth.Get())
```

<a id="sym-237592"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 200 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredHeight(TAttribute<FOptionalSize> InMinDesiredHeight)
```

AST · строки 200–208

```
202 Вызывает MinDesiredHeight.Assign(*this, InMinDesiredHeight)
204 Если (ContainerBox)
206   Вызывает ContainerBox->SetMinDesiredHeight(MinDesiredHeight.Get())
```

<a id="sym-237593"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredWidth

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 210 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredWidth(TAttribute<FOptionalSize> InMaxDesiredWidth)
```

AST · строки 210–218

```
212 Вызывает MaxDesiredWidth.Assign(*this, InMaxDesiredWidth)
214 Если (ContainerBox)
216   Вызывает ContainerBox->SetMaxDesiredWidth(MaxDesiredWidth.Get())
```

<a id="sym-237594"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Private/Widgets/SEverythingPicker.cpp, строка 220 · function

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredHeight(TAttribute<FOptionalSize> InMaxDesiredHeight)
```

AST · строки 220–228

```
222 Вызывает MaxDesiredHeight.Assign(*this, InMaxDesiredHeight)
224 Если (ContainerBox)
226   Вызывает ContainerBox->SetMaxDesiredHeight(MaxDesiredHeight.Get())
```

<a id="sym-237595"></a>

## UE::Editor::DataStorage::Picker::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Context/TedsPickerContextUtil.h, строка 23 · prototype

```
UE::Editor::DataStorage::Picker::DECLARE_DELEGATE_TwoParams(FOnSelectionChanged,RowHandle,ESelectInfo::Type)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,RowHandle,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-237596"></a>

## UE::Editor::DataStorage::Picker::SObjectReferenceContextView::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Context/TedsPickerContextUtil.h, строка 28 · function

```
UE::Editor::DataStorage::Picker::SObjectReferenceContextView::SLATE_BEGIN_ARGS(SObjectReferenceContextView)
```

AST · строки 28–31

```
29 Инициализирует — : _SearchingEnabled(false) , _Columns({ FTypedElementLabelColumn::StaticStruct(), FTypedElementClassTypeInfoColumn::StaticStruct() })
31 Пустое тело функции.
```

<a id="sym-237597"></a>

## UE::Editor::DataStorage::Picker::SObjectReferenceContextView::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Context/TedsPickerContextUtil.h, строка 32 · prototype

```
UE::Editor::DataStorage::Picker::SObjectReferenceContextView::SLATE_ARGUMENT(FQueryDescription,Query)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-237598"></a>

## UE::Editor::DataStorage::Picker::STypeListContextView::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Context/TedsPickerContextUtil.h, строка 46 · function

```
UE::Editor::DataStorage::Picker::STypeListContextView::SLATE_BEGIN_ARGS(STypeListContextView)
```

AST · строки 46–48

```
47 Инициализирует — : _SearchingEnabled(false)
48 Пустое тело функции.
```

<a id="sym-237599"></a>

## UE::Editor::DataStorage::Picker::STypeListContextView::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Context/TedsPickerContextUtil.h, строка 49 · prototype

```
UE::Editor::DataStorage::Picker::STypeListContextView::SLATE_ARGUMENT(FQueryDescription,Query)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-237600"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 22 · function

```
UE::Editor::DataStorage::Picker::SEverythingPicker::SLATE_BEGIN_ARGS(SEverythingPicker)
```

AST · строки 22–30

```
23 Инициализирует — : _WidthOverride(FOptionalSize()) , _HeightOverride(FOptionalSize()) , _MinDesiredWidth(FOptionalSize()) , _MinDesiredHeight(FOptionalSize()) , _MaxDesiredWidth(FOptionalSize()) , _MaxDesiredHeight(FOptionalSize()) , _ShowTabLabelWhenSingle(true)
30 Пустое тело функции.
```

<a id="sym-237601"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SLATE_SLOT_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 31 · prototype

```
UE::Editor::DataStorage::Picker::SEverythingPicker::SLATE_SLOT_ARGUMENT(FPickerContext,Contexts)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-237602"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::~SEverythingPicker

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 52 · prototype

```
UE::Editor::DataStorage::Picker::SEverythingPicker::~SEverythingPicker()
```

[Разбор связанной реализации](symbols-0238.md#sym-237584)

<a id="sym-237603"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 54 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0238.md#sym-237585)

<a id="sym-237604"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::AddContext

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 56 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::AddContext(const FPickerContext::FSlotArguments & SlotArgs)
```

[Разбор связанной реализации](symbols-0238.md#sym-237586)

<a id="sym-237605"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::Context

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 58 · function

```
FPickerContext::FSlotArguments UE::Editor::DataStorage::Picker::SEverythingPicker::Context()
```

AST · строки 58–61

```
60 Возвращает FPickerContext::FSlotArguments(MakeUnique<FPickerContext>())
```

<a id="sym-237606"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::Context

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 63 · function

```
FPickerContext::FSlotArguments UE::Editor::DataStorage::Picker::SEverythingPicker::Context(FPickerContext::FSlotArguments && InContext)
```

Возвращает результат MoveTemp с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MoveTemp(InContext)
```

<a id="sym-237607"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetWidthOverride

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 69 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetWidthOverride(TAttribute<FOptionalSize> InWidthOverride)
```

[Разбор связанной реализации](symbols-0238.md#sym-237589)

Комментарий исходника

```
See WidthOverride attribute
```

<a id="sym-237608"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetHeightOverride

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 72 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetHeightOverride(TAttribute<FOptionalSize> InHeightOverride)
```

[Разбор связанной реализации](symbols-0238.md#sym-237590)

Комментарий исходника

```
See HeightOverride attribute
```

<a id="sym-237609"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredWidth

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 75 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredWidth(TAttribute<FOptionalSize> InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-0238.md#sym-237591)

Комментарий исходника

```
See MinDesiredWidth attribute
```

<a id="sym-237610"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 78 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMinDesiredHeight(TAttribute<FOptionalSize> InMinDesiredHeight)
```

[Разбор связанной реализации](symbols-0238.md#sym-237592)

Комментарий исходника

```
See MinDesiredHeight attribute
```

<a id="sym-237611"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredWidth

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 81 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredWidth(TAttribute<FOptionalSize> InMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-0238.md#sym-237593)

Комментарий исходника

```
See MaxDesiredWidth attribute
```

<a id="sym-237612"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 84 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::SetMaxDesiredHeight(TAttribute<FOptionalSize> InMaxDesiredHeight)
```

[Разбор связанной реализации](symbols-0238.md#sym-237594)

Комментарий исходника

```
See MaxDesiredHeight attribute
```

<a id="sym-237613"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::IsContextTabSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 88 · prototype

```
ECheckBoxState UE::Editor::DataStorage::Picker::SEverythingPicker::IsContextTabSelected(int32 ContextId) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237587)

<a id="sym-237614"></a>

## UE::Editor::DataStorage::Picker::SEverythingPicker::OnActiveContextChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/Public/Widgets/SEverythingPicker.h, строка 89 · prototype

```
void UE::Editor::DataStorage::Picker::SEverythingPicker::OnActiveContextChanged(ECheckBoxState State,int32 ContextId)
```

[Разбор связанной реализации](symbols-0238.md#sym-237588)

<a id="sym-237615"></a>

## UDeletionOperationSystem::UDeletionOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/Deletion/DeletionOperationSystem.cpp, строка 9 · function

```
UDeletionOperationSystem::UDeletionOperationSystem()
```

AST · строки 9–13

```
10 Инициализирует — : InputTableForce(UE::Editor::DataStorage::InvalidTableHandle) , InputTableForceDescr(UE::Editor::DataStorage::InvalidTableHandle)
12 Пустое тело функции.
```

<a id="sym-237616"></a>

## UDeletionOperationSystem::~UDeletionOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/Deletion/DeletionOperationSystem.cpp, строка 15 · function

```
UDeletionOperationSystem::~UDeletionOperationSystem()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-237617"></a>

## UDeletionOperationSystem::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/Deletion/DeletionOperationSystem.cpp, строка 19 · function

```
void UDeletionOperationSystem::RegisterTables(UE::Editor::DataStorage::ICoreProvider & Storage)
```

AST · строки 19–28

```
21 Объявляет — using namespace UE::Editor::DataStorage::Operations;
22 Записывает в OperationTable значение Storage.RegisterTable<FApplyColumn, FDeletionTag>("DeletionOperationTable")
24 Записывает в InputTable значение Storage.RegisterTable<FSourceColumn, FDeletionTag>("DeletionOperationInputTable")
25 Записывает в InputTableDescr значение Storage.RegisterTable<FSourceColumn, FDeletionTag, FDescriptionColumn>("DeletionOperationInputTable_Descr")
26 Записывает в InputTableForce значение Storage.RegisterTable<FSourceColumn, FDeletionTag, FDeletionForceTag>("DeletionOperationInputTable_Force")
27 Записывает в InputTableForceDescr значение Storage.RegisterTable<FSourceColumn, FDeletionTag, FDeletionForceTag, FDescriptionColumn>("DeletionOperationInputTable_ForceDescr")
```

<a id="sym-237618"></a>

## UDeletionOperationSystem::CreateInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/Deletion/DeletionOperationSystem.cpp, строка 30 · function

```
bool UDeletionOperationSystem::CreateInputRows(UE::Editor::DataStorage::FRowHandleArray & OutInputRows,UE::Editor::DataStorage::FRowHandleArrayView SourceRows,bool bForce,bool bAddDescription) const
```

AST · строки 30–64

```
33 Объявляет — using namespace UE::Editor::DataStorage;
34 Объявляет — using namespace UE::Editor::DataStorage::Operations;
36 Вызывает OutInputRows.Reset()
37 Если (SourceRows.IsEmpty())
39   Возвращает true
42 Объявляет — TableHandle Table;
43 Если (bForce)
45   Записывает в Table значение bAddDescription ? InputTableForceDescr : InputTableForce
47 Иначе
49   Записывает в Table значение bAddDescription ? InputTableDescr : InputTable
52 Если (Table == InvalidTableHandle)
54   Возвращает false
57 Вызывает OutInputRows.Reserve(SourceRows.Num())
58 Объявляет — const RowHandle* SourceRowIt = SourceRows.begin();
59 Возвращает StoragePtr->BatchAddRow(Table, SourceRows.Num(), [this, &SourceRowIt, &OutInputRows](RowHandle Row) { StoragePtr->AddColumn(Row, FSourceColumn{ .Value = *SourceRowIt++ }); OutInputRows.Add(Row); })
```

<a id="sym-237619"></a>

## UDeletionOperationSystem::CreateInputRows::__anon952c69820102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/Deletion/DeletionOperationSystem.cpp, строка 60 · function

```
UDeletionOperationSystem::CreateInputRows::__anon952c69820102(RowHandle Row)
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [this, &SourceRowIt, &OutInputRows]
61 Вызывает StoragePtr->AddColumn(Row, FSourceColumn{ .Value = *SourceRowIt++ })
62 Вызывает OutInputRows.Add(Row)
```

<a id="sym-237620"></a>

## UDeletionOperationSystem::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/Deletion/DeletionOperationSystem.cpp, строка 66 · function

```
void UDeletionOperationSystem::GetQueryDescription(UE::Editor::DataStorage::FQueryDescription & OutDescription) const
```

AST · строки 66–72

```
68 Объявляет — using namespace UE::Editor::DataStorage::Queries;
69 Объявляет — using namespace UE::Editor::DataStorage::Operations;
71 Записывает в OutDescription значение Select().Where().All<FApplyColumn, FDeletionTag>().Compile()
```

<a id="sym-237621"></a>

## UDropOperationSystem::UDropOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/DropOperationSystem.cpp, строка 10 · function

```
UDropOperationSystem::UDropOperationSystem()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-237622"></a>

## UDropOperationSystem::~UDropOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/DropOperationSystem.cpp, строка 14 · function

```
UDropOperationSystem::~UDropOperationSystem()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-237623"></a>

## UDropOperationSystem::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/DropOperationSystem.cpp, строка 18 · function

```
void UDropOperationSystem::RegisterTables(UE::Editor::DataStorage::ICoreProvider & Storage)
```

AST · строки 18–25

```
20 Объявляет — using namespace UE::Editor::DataStorage::Operations;
22 Записывает в OperationTable значение Storage.RegisterTable<FApplyColumn, FDropTag>("DropOperationTable")
23 Записывает в InputTable значение Storage.RegisterTable<FDropTargetColumn, FSourceColumn>("DropOperationInputTable")
24 Записывает в InputTableDescr значение Storage.RegisterTable<FDropTargetColumn, FSourceColumn, FDescriptionColumn>("DropOperationInputTableDescr")
```

<a id="sym-237624"></a>

## UDropOperationSystem::CreateInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/DropOperationSystem.cpp, строка 27 · function

```
bool UDropOperationSystem::CreateInputRows(UE::Editor::DataStorage::FRowHandleArray & OutRows,UE::Editor::DataStorage::FRowHandleArrayView SourceRows,UE::Editor::DataStorage::RowHandle TargetRow,bool bAddDescription) const
```

AST · строки 27–53

```
30 Объявляет — using namespace UE::Editor::DataStorage;
31 Объявляет — using namespace UE::Editor::DataStorage::Operations;
33 Вызывает OutRows.Reset()
34 Если (SourceRows.IsEmpty())
36   Возвращает true
39 Объявляет — TableHandle Table = bAddDescription ? InputTableDescr : InputTable;
40 Если (Table == InvalidTableHandle)
42   Возвращает false
45 Вызывает OutRows.Reserve(SourceRows.Num())
46 Объявляет — const RowHandle* SourceRowIt = SourceRows.begin();
47 Возвращает StoragePtr->BatchAddRow(Table, SourceRows.Num(), [this, &OutRows, &SourceRowIt, TargetRow](RowHandle Row) { StoragePtr->AddColumn(Row, FSourceColumn{ .Value = *SourceRowIt++ }); StoragePtr->AddColumn(Row, FDropTargetColumn{ .Value = TargetRow }); OutRows.Add(Row); })
```

<a id="sym-237625"></a>

## UDropOperationSystem::CreateInputRows::__anonc809b1150102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/DropOperationSystem.cpp, строка 48 · function

```
UDropOperationSystem::CreateInputRows::__anonc809b1150102(RowHandle Row)
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [this, &OutRows, &SourceRowIt, TargetRow]
49 Вызывает StoragePtr->AddColumn(Row, FSourceColumn{ .Value = *SourceRowIt++ })
50 Вызывает StoragePtr->AddColumn(Row, FDropTargetColumn{ .Value = TargetRow })
51 Вызывает OutRows.Add(Row)
```

<a id="sym-237626"></a>

## UDropOperationSystem::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/DropOperationSystem.cpp, строка 55 · function

```
void UDropOperationSystem::GetQueryDescription(UE::Editor::DataStorage::FQueryDescription & OutDescription) const
```

AST · строки 55–61

```
57 Объявляет — using namespace UE::Editor::DataStorage::Queries;
58 Объявляет — using namespace UE::Editor::DataStorage::Operations;
60 Записывает в OutDescription значение Select().Where().All<FApplyColumn, FDropTag>().Compile()
```

<a id="sym-237627"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::Init

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/TedsDragDropOp.cpp, строка 7 · function

```
void UE::Editor::DataStorage::Widgets::FTedsDragDropOp::Init(FRowHandleArray InDraggedRows)
```

AST · строки 7–10

```
9 Записывает в DraggedRows значение MoveTemp(InDraggedRows)
```

<a id="sym-237628"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::New

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/TedsDragDropOp.cpp, строка 12 · function

```
TSharedRef<FTedsDragDropOp> UE::Editor::DataStorage::Widgets::FTedsDragDropOp::New(FRowHandleArray InDraggedRows)
```

AST · строки 12–18

```
14 Объявляет — TSharedRef<FTedsDragDropOp> Operation = MakeShareable(new FTedsDragDropOp);
15 Вызывает Operation->Init(MoveTemp(InDraggedRows))
16 Вызывает Operation->Construct()
17 Возвращает Operation
```

<a id="sym-237629"></a>

## UE::Editor::DataStorage::DragAndDrop::GetRowsFromData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/TedsDragDropOpUtility.cpp, строка 17 · function

```
bool UE::Editor::DataStorage::DragAndDrop::GetRowsFromData(FRowHandleArray & OutRows,const FDragDropOperation & InData)
```

AST · строки 17–84

```
19 Если (InData.IsOfType<Widgets::FTedsDragDropOp>())
21   Записывает в OutRows значение static_cast<const Widgets::FTedsDragDropOp&>(InData).GetRowArray()
22   Возвращает true
24 Иначе
24   Если (InData.IsOfType<FAssetDragDropOp>())
26     Если (const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
28       Объявляет — bool bResult = true;
29       Перебор — for (const FAssetData& Element : static_cast<const FAssetDragDropOp&>(InData).GetAssets())
31         Если (!Element.IsValid())
33           Записывает в bResult значение false
34           Переходит к следующей итерации — continue;
37         Объявляет — RowHandle Row = Storage->LookupMappedRow(/*UE::Editor::AssetData::MappingDomain*/"Asset", FMapKey(Element.GetSoftObjectPath()));
38         Если (Row == InvalidRowHandle)
40           Записывает в bResult значение false
41           Переходит к следующей итерации — continue;
44         Вызывает OutRows.Add(Row)
47       Объявляет — bool bHasFactory = static_cast<const FAssetDragDropOp&>(InData).GetAssetFactory() != nullptr;
48       Если (bHasFactory)
51         Возвращает false
54       Возвращает bResult
57   Иначе
57     Если (InData.IsOfType<FClassDragDropOp>())
59       Если (const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
61         Объявляет — bool bResult = true;
62         Перебор — for (const TWeakObjectPtr<UClass>& ClassPtr : static_cast<const FClassDragDropOp&>(InData).ClassesToDrop)
64           Объявляет — const UClass* Class = ClassPtr.Get();
65           Если (!Class)
67             Записывает в bResult значение false
68             Переходит к следующей итерации — continue;
71           Объявляет — RowHandle Row = Storage->LookupMappedRow(/*UE::Editor::AssetData::MappingDomain*/"Asset", FMapKey(Class->GetPathName()));
72           Если (Row == InvalidRowHandle)
74             Записывает в bResult значение false
75             Переходит к следующей итерации — continue;
78           Вызывает OutRows.Add(Row)
80         Возвращает bResult
83 Возвращает false
```

<a id="sym-237630"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPreviewWidgetDropHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-237631"></a>

## UE::Editor::PreviewWidgetDropHandler_Private::UpdateOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 29 · function

```
void UE::Editor::PreviewWidgetDropHandler_Private::UpdateOutliner()
```

AST · строки 29–43

```
32 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
33 Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetLevelEditorInstance().Pin())
35   Перебор — for (const TWeakPtr<ISceneOutliner>& SceneOutlinerPtr : LevelEditor->GetAllSceneOutliners())
37     Если (TSharedPtr<ISceneOutliner> SceneOutliner = SceneOutlinerPtr.Pin())
39       Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-237632"></a>

## UE::Editor::FPreviewWidgetDropHandler::FPreviewWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 47 · function

```
UE::Editor::FPreviewWidgetDropHandler::FPreviewWidgetDropHandler(TWeakObjectPtr<UTypedElementSelectionSet> SelectionSet)
```

AST · строки 47–50

```
48 Инициализирует — : FWidgetDropHandler(MoveTemp(SelectionSet))
49 Пустое тело функции.
```

<a id="sym-237633"></a>

## UE::Editor::FPreviewWidgetDropHandler::~FPreviewWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 52 · function

```
UE::Editor::FPreviewWidgetDropHandler::~FPreviewWidgetDropHandler()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-237634"></a>

## UE::Editor::FPreviewWidgetDropHandler::ResetOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 56 · function

```
FWidgetDropHandler::FDropResult UE::Editor::FPreviewWidgetDropHandler::ResetOperations(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 56–73

```
58 Объявляет — using namespace UE::Editor::DataStorage;
60 Если (HasPreviews())
62   Вызывает RemovePreviews(Storage, DropSystem)
65 Объявляет — FDropResult Result = FWidgetDropHandler::ResetOperations(Storage, DropSystem);
67 Если (bIsValidDrop)
69   Вызывает CreatePreviews(Storage, DropSystem)
72 Возвращает Result
```

<a id="sym-237635"></a>

## UE::Editor::FPreviewWidgetDropHandler::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 75 · function

```
TOptional<FWidgetDropHandler::FDropResult> UE::Editor::FPreviewWidgetDropHandler::Update(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 75–97

```
78 Объявляет — using namespace UE::Editor::DataStorage;
80 Объявляет — EUpdateParameters Result = UpdateParameters(Storage, Geometry, InputEvent);
81 Если (Result == EUpdateParameters::NoChanges)
83   Возвращает {}
86 Если (Result == EUpdateParameters::ResetOperations)
88   Вызывает SetRowsFromParameters(Storage, InputRows.GetRows())
89   Возвращает ResetOperations(Storage, DropSystem)
92 Если (HasPreviews())
94   Вызывает UpdatePreviews(Storage, DropSystem)
96 Возвращает {}
```

<a id="sym-237636"></a>

## UE::Editor::FPreviewWidgetDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 99 · function

```
void UE::Editor::FPreviewWidgetDropHandler::Stop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 99–107

```
101 Если (HasPreviews())
103   Вызывает RemovePreviews(Storage, DropSystem)
106 Вызывает FWidgetDropHandler::Stop(Storage, DropSystem)
```

<a id="sym-237637"></a>

## UE::Editor::FPreviewWidgetDropHandler::Drop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 109 · function

```
void UE::Editor::FPreviewWidgetDropHandler::Drop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 109–118

```
112 Если (HasPreviews())
114   Вызывает RemovePreviews(Storage, DropSystem)
117 Вызывает FWidgetDropHandler::Drop(Storage, DropSystem, Geometry, InputEvent)
```

<a id="sym-237638"></a>

## UE::Editor::GetCreatedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 120 · function

```
void UE::Editor::GetCreatedRows(DataStorage::FRowHandleArray & OutRows,DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView ResultRows)
```

AST · строки 120–134

```
122 Объявляет — using namespace UE::Editor::DataStorage;
123 Объявляет — using namespace UE::Editor::DataStorage::Operations;
125 Вызывает OutRows.Reset()
126 Вызывает OutRows.Reserve(ResultRows.Num())
127 Перебор — for (RowHandle InputRow : ResultRows)
129   Если (const FResultColumn* Column = Storage.GetColumn<FResultColumn>(InputRow))
131     Вызывает OutRows.Append(Column->Value.Created.GetRows())
```

<a id="sym-237639"></a>

## UE::Editor::FPreviewWidgetDropHandler::CreatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 136 · function

```
void UE::Editor::FPreviewWidgetDropHandler::CreatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 136–183

```
138 Объявляет — using namespace UE::Editor::DataStorage;
139 Объявляет — using namespace UE::Editor::DataStorage::Operations;
140 Если (!ensure(bIsValidDrop && PreviewInputRows.IsEmpty()))
142   Завершает вызов без значения
145 Если (!Storage.FindFactory<UDeletionOperationSystem>())
147   Завершает вызов без значения
151 Перебор — for (RowHandle InputRow : InputRows.GetRows())
153   Вызывает Storage.AddColumn<FDropPreviewTag>(InputRow)
157 Вызывает ExecutePreviewDrop(Storage, DropSystem, InputRows.GetRows())
160 Объявляет — FRowHandleArray Created;
161 Вызывает GetCreatedRows(Created, Storage, InputRows.GetRows())
164 Перебор — for (RowHandle InputRow : InputRows.GetRows())
166   Вызывает Storage.RemoveColumn<FResultColumn>(InputRow)
167   Вызывает Storage.RemoveColumn<FDropPreviewTag>(InputRow)
169   Если (PreviewWidgetDropHandler_Private::bUseTypedElementHandlesForDeletion)
171     Если (const FDropTypedElementResultColumn* Column = Storage.GetColumn<FDropTypedElementResultColumn>(InputRow))
173       Вызывает PreviewElements.Append(Column->Elements)
176   Вызывает Storage.RemoveColumn<FDropTypedElementResultColumn>(InputRow)
180 Вызывает DropSystem.CreateInputRows(PreviewInputRows, Created.GetRows(), InvalidRowHandle, false)
182 Вызывает PreviewWidgetDropHandler_Private::UpdateOutliner()
```

<a id="sym-237640"></a>

## UE::Editor::FPreviewWidgetDropHandler::UpdatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 185 · function

```
void UE::Editor::FPreviewWidgetDropHandler::UpdatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 185–196

```
187 Объявляет — using namespace UE::Editor::DataStorage;
188 Объявляет — using namespace UE::Editor::DataStorage::Operations;
189 Если (!ensure(!PreviewInputRows.IsEmpty()))
191   Завершает вызов без значения
194 Вызывает SetRowsFromParameters(Storage, PreviewInputRows.GetRows())
195 Операция — (void)DropSystem.Apply(PreviewInputRows.GetRows())
```

<a id="sym-237641"></a>

## UE::Editor::FPreviewWidgetDropHandler::RemovePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 198 · function

```
void UE::Editor::FPreviewWidgetDropHandler::RemovePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 198–256

```
200 Объявляет — using namespace UE::Editor::DataStorage;
201 Объявляет — using namespace UE::Editor::DataStorage::Operations;
202 Если (!ensure(!PreviewInputRows.IsEmpty()))
204   Завершает вызов без значения
207 Объявляет — bool bAllDeleted = true;
211 Если (PreviewWidgetDropHandler_Private::bUseTypedElementHandlesForDeletion)
213   Объявляет — TNotNull<UTypedElementRegistry*> Registry = UTypedElementRegistry::GetInstance();
215   Объявляет — FTypedElementDeletionOptions Options;
216   Вызывает Options.SetVerifyDeletionCanHappen(false)
217   Вызывает Options.SetWarnAboutReferences(false)
218   Вызывает Options.SetWarnAboutSoftReferences(false)
219   Перебор — for (const FTypedElementHandle& ElementHandle : PreviewElements)
221     Объявляет — TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(ElementHandle);
222     Обновляет bAllDeleted операцией &= с WorldElement && WorldElement.DeleteElement(WorldElement.GetOwnerWorld(), SelectionSet.Get(), Options)
225 Иначе
227   Объявляет — UDeletionOperationSystem* DeletionSystem = Storage.FindFactory<UDeletionOperationSystem>();
228   Если (!ensureMsgf(DeletionSystem, TEXT("Deletion system not found. Unable to delete previews!")))
230     Завершает вызов без значения
234   Перебор — for (RowHandle PreviewInputRow : PreviewInputRows.GetRows())
236     Вызывает Storage.AddColumn<FDeletionForceTag>(PreviewInputRow)
240   Операция — (void)DeletionSystem->Apply(PreviewInputRows.GetRows())
242   Записывает в bAllDeleted значение Algo::AllOf(PreviewInputRows.GetRows(), [&Storage](RowHandle Row) { return Storage.HasColumns<FResultColumn>(Row); })
245 Если (!bAllDeleted)
247   Вызывает UE_LOGF(LogPreviewWidgetDropHandler, Error, "Deletion of previews failed!")
251 Вызывает DropSystem.RemoveInputRows(PreviewInputRows.GetRows())
252 Вызывает PreviewInputRows.Empty()
253 Вызывает PreviewElements.Empty()
255 Вызывает PreviewWidgetDropHandler_Private::UpdateOutliner()
```

<a id="sym-237642"></a>

## UE::Editor::FPreviewWidgetDropHandler::RemovePreviews::__anon4f2941c90102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 242 · function

```
UE::Editor::FPreviewWidgetDropHandler::RemovePreviews::__anon4f2941c90102(RowHandle Row)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [&Storage]
242 Возвращает Storage.HasColumns<FResultColumn>(Row)
```

<a id="sym-237643"></a>

## UE::Editor::FPreviewWidgetDropHandler::GetPreviewRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 258 · function

```
void UE::Editor::FPreviewWidgetDropHandler::GetPreviewRows(DataStorage::FRowHandleArray & OutRows,DataStorage::ICoreProvider & Storage) const
```

AST · строки 258–272

```
260 Объявляет — using namespace UE::Editor::DataStorage;
261 Объявляет — using namespace UE::Editor::DataStorage::Operations;
263 Вызывает OutRows.Reset()
264 Вызывает OutRows.Reserve(PreviewInputRows.Num())
265 Перебор — for (RowHandle PreviewInputRow : PreviewInputRows.GetRows())
267   Если (const FSourceColumn* Column = Storage.GetColumn<FSourceColumn>(PreviewInputRow))
269     Вызывает OutRows.Add(Column->Value)
```

<a id="sym-237644"></a>

## UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 274 · function

```
int32 UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDrop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::FRowHandleArrayView Input)
```

AST · строки 274–288

```
277 Объявляет — using namespace UE::Editor::DataStorage;
279 Объявляет — int32 Result = 0;
280 Перебор — for (RowHandle InputRow : Input)
285   Обновляет Result операцией += с ExecutePreviewDropSingle(Storage, DropSystem, InputRow)
287 Возвращает Result
```

<a id="sym-237645"></a>

## UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDropSingle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/PreviewWidgetDropHandler.cpp, строка 290 · function

```
bool UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDropSingle(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::RowHandle InputRow)
```

AST · строки 290–295

```
293 Объявляет — using namespace UE::Editor::DataStorage;
294 Возвращает DropSystem.Apply(FRowHandleArrayView(&InputRow, 1, FRowHandleArray::EFlags::IsUnique | FRowHandleArray::EFlags::IsSorted)) != 0
```

<a id="sym-237646"></a>

## UE::Editor::ViewportDropHandler_Private::GetViewportCursorPosition

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 30 · function

```
FIntPoint UE::Editor::ViewportDropHandler_Private::GetViewportCursorPosition(FEditorViewportClient & ViewportClient,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 30–38

```
32 Объявляет — FIntPoint Pos = (Geometry.AbsoluteToLocal(InputEvent.GetScreenSpacePosition()) * Geometry.Scale).IntPoint();
34 Объявляет — FIntPoint ViewportOrigin, ViewportSize;
35 Вызывает ViewportClient.GetViewportDimensions(ViewportOrigin, ViewportSize)
36 Обновляет Pos операцией -= с ViewportOrigin
37 Возвращает Pos
```

<a id="sym-237647"></a>

## UE::Editor::ViewportDropHandler_Private::AddIgnoredObjects

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 41 · function

```
void UE::Editor::ViewportDropHandler_Private::AddIgnoredObjects(FCollisionQueryParams & OutParams,DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView IgnoreRows)
```

AST · строки 41–68

```
43 Объявляет — using namespace UE::Editor::DataStorage;
45 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
46 Перебор — for (RowHandle Row : IgnoreRows)
48   Если (Registry)
50     Если (Compatibility::FTypedElementColumn* Column = Storage.GetColumn<Compatibility::FTypedElementColumn>(Row))
52       Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Column->Handle))
54         Вызывает WorldElement.AddIgnoredElementToCollisionQueryParams(OutParams, true)
55         Переходит к следующей итерации — continue;
60   Если (FTypedElementUObjectColumn* Column = Storage.GetColumn<FTypedElementUObjectColumn>(Row))
62     Если (UObject* Object = Column->Object.Get())
64       Вызывает OutParams.AddIgnoredSourceObject(Object)
```

<a id="sym-237648"></a>

## UE::Editor::ViewportDropHandler_Private::TraceDropTransform

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 71 · function

```
FTransform UE::Editor::ViewportDropHandler_Private::TraceDropTransform(FEditorViewportClient & Client,const FIntPoint & CursorPos,DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView IgnoreRows)
```

AST · строки 71–99

```
73 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Client.Viewport, Client.GetScene(), Client.EngineShowFlags));
75 Объявляет — FSceneView* View = Client.CalcSceneView(&ViewFamily);
76 Объявляет — FViewportCursorLocation Cursor(View, &Client, CursorPos.X, CursorPos.Y);
78 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(DragDropTrace), true);
79 Вызывает AddIgnoredObjects(Params, Storage, IgnoreRows)
81 Объявляет — const Positioning::FObjectPositioningTraceResult TraceResult = Positioning::TraceWorldForPositionWithDefault(Cursor, *View, &Params);
84 Объявляет — FVector Location = TraceResult.Location;
85 Вызывает FSnappingUtils::SnapPointToGrid(Location, FVector::ZeroVector)
87 Объявляет — FVector VertexNormal;
88 Если (!FSnappingUtils::SnapLocationToNearestVertex(Location, FVector2D(CursorPos), &Client, VertexNormal, false, {}))
90   Записывает в VertexNormal значение TraceResult.SurfaceNormal
93 Объявляет — FQuat Rotation = FQuat::Identity;
94 Если (GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled)
96   Записывает в Rotation значение FindActorAlignmentRotation(FQuat::Identity, FVector::UpVector, VertexNormal)
98 Возвращает FTransform(Rotation, Location)
```

<a id="sym-237649"></a>

## UE::Editor::ViewportDropHandler_Private::GetSelectionSetFromViewportClient

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 101 · function

```
UTypedElementSelectionSet * UE::Editor::ViewportDropHandler_Private::GetSelectionSetFromViewportClient(const TSharedPtr<FEditorViewportClient> & ViewportClient)
```

AST · строки 101–111

```
103 Если (ViewportClient)
105   Если (const FEditorModeTools* ModeTools = ViewportClient->GetModeTools())
107     Возвращает ModeTools->GetEditorSelectionSet()
110 Возвращает nullptr
```

<a id="sym-237650"></a>

## UE::Editor::FViewportDropHandler::FViewportDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 114 · function

```
UE::Editor::FViewportDropHandler::FViewportDropHandler(TSharedPtr<FEditorViewportClient> InViewportClient,FTargetRowGetter InGetDefaultTargetRow)
```

AST · строки 114–122

```
115 Инициализирует — : FPreviewWidgetDropHandler(ViewportDropHandler_Private::GetSelectionSetFromViewportClient(InViewportClient)) , ViewportClient(MoveTemp(InViewportClient)) , GetDefaultTargetRow(MoveTemp(InGetDefaultTargetRow)) , LastCursorPos() , LastTargetRow(DataStorage::InvalidRowHandle) , LastTransform(FTransform::Identity)
121 Пустое тело функции.
```

<a id="sym-237651"></a>

## UE::Editor::FViewportDropHandler::~FViewportDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 124 · function

```
UE::Editor::FViewportDropHandler::~FViewportDropHandler()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-237652"></a>

## UE::Editor::FViewportDropHandler::UpdateParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 128 · function

```
FWidgetDropHandler::EUpdateParameters UE::Editor::FViewportDropHandler::UpdateParameters(DataStorage::ICoreProvider & Storage,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 128–151

```
131 Объявляет — using namespace UE::Editor::DataStorage;
133 Объявляет — FIntPoint CursorPos = ViewportClient ? ViewportDropHandler_Private::GetViewportCursorPosition(*ViewportClient, Geometry, InputEvent) : FIntPoint();
134 Если (LastCursorPos != CursorPos && ensure(ViewportClient))
136   Объявляет — FRowHandleArray IgnoreRows;
137   Вызывает GetPreviewRows(IgnoreRows, Storage)
138   Объявляет — FTransform Transform = ViewportDropHandler_Private::TraceDropTransform(*ViewportClient, CursorPos, Storage, IgnoreRows.GetRows());
142   Объявляет — RowHandle TargetRow = (GetDefaultTargetRow && ViewportClient) ? GetDefaultTargetRow(*ViewportClient) : InvalidRowHandle;
144   Объявляет — EUpdateParameters Result = LastTargetRow != TargetRow ? EUpdateParameters::ResetOperations : EUpdateParameters::MinorChanges;
145   Записывает в LastCursorPos значение CursorPos
146   Записывает в LastTargetRow значение TargetRow
147   Записывает в LastTransform значение Transform
148   Возвращает Result
150 Возвращает EUpdateParameters::NoChanges
```

<a id="sym-237653"></a>

## UE::Editor::FViewportDropHandler::SetRowsFromParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 153 · function

```
void UE::Editor::FViewportDropHandler::SetRowsFromParameters(DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView Rows) const
```

AST · строки 153–163

```
155 Объявляет — using namespace UE::Editor::DataStorage;
156 Объявляет — using namespace UE::Editor::DataStorage::Operations;
158 Перебор — for (RowHandle InputRow : Rows)
160   Вызывает Storage.AddColumn(InputRow, FDropTargetColumn{ .Value = LastTargetRow })
161   Вызывает Storage.AddColumn(InputRow, FDropTransformColumn{ .Value = LastTransform })
```

<a id="sym-237654"></a>

## UE::Editor::FViewportDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 165 · function

```
void UE::Editor::FViewportDropHandler::Stop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 165–171

```
167 Вызывает FPreviewWidgetDropHandler::Stop(Storage, DropSystem)
168 Записывает в LastCursorPos значение FIntPoint()
169 Записывает в LastTargetRow значение DataStorage::InvalidRowHandle
170 Записывает в LastTransform значение FTransform::Identity
```

<a id="sym-237655"></a>

## UE::Editor::FViewportDropHandler::CreatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 173 · function

```
void UE::Editor::FViewportDropHandler::CreatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 173–177

```
175 Вызывает FPreviewWidgetDropHandler::CreatePreviews(Storage, DropSystem)
176 Вызывает InvalidateViewport()
```

<a id="sym-237656"></a>

## UE::Editor::FViewportDropHandler::UpdatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 179 · function

```
void UE::Editor::FViewportDropHandler::UpdatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 179–183

```
181 Вызывает FPreviewWidgetDropHandler::UpdatePreviews(Storage, DropSystem)
182 Вызывает InvalidateViewport()
```

<a id="sym-237657"></a>

## UE::Editor::FViewportDropHandler::RemovePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 185 · function

```
void UE::Editor::FViewportDropHandler::RemovePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 185–189

```
187 Вызывает FPreviewWidgetDropHandler::RemovePreviews(Storage, DropSystem)
188 Вызывает InvalidateViewport()
```

<a id="sym-237658"></a>

## UE::Editor::FViewportDropHandler::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 191 · function

```
FReply UE::Editor::FViewportDropHandler::OnDrop(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 191–202

```
193 Объявляет — FReply Reply = FPreviewWidgetDropHandler::OnDrop(Geometry, InputEvent);
194 Если (Reply.IsEventHandled() && ViewportClient)
196   Если (TSharedPtr<SEditorViewport> EditorViewport = ViewportClient->GetEditorViewportWidget())
198     Вызывает FSlateApplication::Get().SetKeyboardFocus(EditorViewport)
201 Возвращает Reply
```

<a id="sym-237659"></a>

## UE::Editor::FViewportDropHandler::InvalidateViewport

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/ViewportDropHandler.cpp, строка 204 · function

```
void UE::Editor::FViewportDropHandler::InvalidateViewport()
```

AST · строки 204–210

```
206 Если (ViewportClient && ViewportClient->Viewport)
208   Вызывает ViewportClient->Viewport->InvalidateDisplay()
```

<a id="sym-237660"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWidgetDropHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-237661"></a>

## UE::Editor::FWidgetDropHandler::ShowErrorNotifications

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 26 · function

```
void UE::Editor::FWidgetDropHandler::ShowErrorNotifications(const DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView InputRows)
```

AST · строки 26–54

```
28 Объявляет — using namespace UE::Editor::DataStorage;
30 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("ErrorTitle", "Drop Operation Error"));
31 Записывает в NotificationInfo.FadeInDuration значение 2.0f
32 Записывает в NotificationInfo.FadeOutDuration значение 2.0f
33 Записывает в NotificationInfo.ExpireDuration значение 5.0f
34 Записывает в NotificationInfo.bUseSuccessFailIcons значение false
35 Записывает в NotificationInfo.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
37 Перебор — for (RowHandle InputRow : InputRows)
39   Если (!Storage.HasColumns<Operations::FResultColumn>(InputRow))
41     Если (const FText* Reason = Operations::Utilities::GetDescriptionPtr(Storage, InputRow); Reason && !Reason->IsEmpty())
43       Вызывает UE_LOGF(LogWidgetDropHandler, Warning, "Drop operation failed: %ls", *Reason->ToString())
45       Записывает в NotificationInfo.SubText значение *Reason
46       Если (TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo))
48         Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
49         Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-237662"></a>

## UE::Editor::FWidgetDropHandler::FWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 56 · function

```
UE::Editor::FWidgetDropHandler::FWidgetDropHandler(TWeakObjectPtr<UTypedElementSelectionSet> SelectionSet)
```

AST · строки 56–61

```
57 Инициализирует — : SelectionSet(MoveTemp(SelectionSet)) , CurrentOperation(nullptr) , bIsValidDrop(false)
60 Пустое тело функции.
```

<a id="sym-237663"></a>

## UE::Editor::FWidgetDropHandler::~FWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 63 · function

```
UE::Editor::FWidgetDropHandler::~FWidgetDropHandler()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-237664"></a>

## UE::Editor::FWidgetDropHandler::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 67 · function

```
bool UE::Editor::FWidgetDropHandler::OnDragEnter(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 67–86

```
69 Объявляет — using namespace UE::Editor::DataStorage;
71 Если (TSharedPtr<FDragDropOperation> Operation = InputEvent.GetOperation())
73   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
75     Если (UDropOperationSystem* DropSystem = Storage->FindFactory<UDropOperationSystem>())
77       Если (TOptional<FDropResult> Result = Start(*Storage, *DropSystem, Geometry, InputEvent, *Operation))
79         Вызывает UpdateOperationDecorator(*Operation, Result)
80         Возвращает true
85 Возвращает false
```

<a id="sym-237665"></a>

## UE::Editor::FWidgetDropHandler::OnDragOver

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 88 · function

```
FReply UE::Editor::FWidgetDropHandler::OnDragOver(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 88–109

```
90 Объявляет — using namespace UE::Editor::DataStorage;
92 Объявляет — TSharedPtr<FDragDropOperation> Operation = InputEvent.GetOperation();
93 Если (Operation && CurrentOperation == Operation.Get())
95   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
97     Если (UDropOperationSystem* DropSystem = Storage->FindFactory<UDropOperationSystem>())
99       Если (TOptional<FDropResult> Result = Update(*Storage, *DropSystem, Geometry, InputEvent))
102         Вызывает UpdateOperationDecorator(*Operation, Result)
106   Возвращает FReply::Handled()
108 Возвращает FReply::Unhandled()
```

<a id="sym-237666"></a>

## UE::Editor::FWidgetDropHandler::OnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 111 · function

```
bool UE::Editor::FWidgetDropHandler::OnDragLeave(const FDragDropEvent & InputEvent)
```

AST · строки 111–129

```
113 Объявляет — using namespace UE::Editor::DataStorage;
115 Объявляет — TSharedPtr<FDragDropOperation> Operation = InputEvent.GetOperation();
116 Если (Operation && CurrentOperation == Operation.Get())
118   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
120     Если (UDropOperationSystem* DropSystem = Storage->FindFactory<UDropOperationSystem>())
122       Вызывает Stop(*Storage, *DropSystem)
123       Вызывает UpdateOperationDecorator(*Operation, {})
126   Возвращает true
128 Возвращает false
```

<a id="sym-237667"></a>

## UE::Editor::FWidgetDropHandler::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 131 · function

```
FReply UE::Editor::FWidgetDropHandler::OnDrop(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 131–150

```
133 Объявляет — using namespace UE::Editor::DataStorage;
135 Объявляет — TSharedPtr<FDragDropOperation> Operation = InputEvent.GetOperation();
136 Если (Operation && CurrentOperation == Operation.Get())
138   Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
139   Если (Storage && bIsValidDrop)
141     Если (UDropOperationSystem* DropSystem = Storage->FindFactory<UDropOperationSystem>())
143       Вызывает Drop(*Storage, *DropSystem, Geometry, InputEvent)
144       Вызывает UpdateOperationDecorator(*Operation, {})
147   Возвращает FReply::Handled()
149 Возвращает FReply::Unhandled()
```

<a id="sym-237668"></a>

## UE::Editor::FWidgetDropHandler::GetCurrentOperation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 152 · function

```
FDragDropOperation * UE::Editor::FWidgetDropHandler::GetCurrentOperation() const
```

AST · строки 152–155

```
154 Возвращает CurrentOperation
```

<a id="sym-237669"></a>

## UE::Editor::FWidgetDropHandler::PrepareInput

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 157 · function

```
bool UE::Editor::FWidgetDropHandler::PrepareInput(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FDragDropOperation & Operation)
```

AST · строки 157–168

```
159 Объявляет — using namespace UE::Editor::DataStorage;
161 Объявляет — FRowHandleArray SourceRows;
162 Если (!DragAndDrop::GetRowsFromData(SourceRows, Operation))
164   Возвращает false
167 Возвращает PrepareInput(Storage, DropSystem, SourceRows.GetRows())
```

<a id="sym-237670"></a>

## UE::Editor::FWidgetDropHandler::PrepareInput

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 170 · function

```
bool UE::Editor::FWidgetDropHandler::PrepareInput(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::FRowHandleArrayView SourceRows)
```

AST · строки 170–177

```
173 Объявляет — using namespace UE::Editor::DataStorage;
174 Вызывает checkf(InputRows.IsEmpty(), TEXT("Expected previous operation to be cleared."))
176 Возвращает DropSystem.CreateInputRows(InputRows, SourceRows, InvalidRowHandle, true) && !InputRows.IsEmpty()
```

<a id="sym-237671"></a>

## UE::Editor::FWidgetDropHandler::ResetOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 179 · function

```
FWidgetDropHandler::FDropResult UE::Editor::FWidgetDropHandler::ResetOperations(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 179–209

```
181 Объявляет — using namespace UE::Editor::DataStorage;
182 Объявляет — using namespace UE::Editor::DataStorage::Operations;
185 Записывает в bIsValidDrop значение DropSystem.Test(InputRows.GetRows()) == InputRows.Num()
187 Объявляет — FText ToolTip;
188 Перебор — for (RowHandle InputRow : InputRows.GetRows())
191   Если (bIsValidDrop != Storage.HasColumns<FTestResultTag>(InputRow))
193     Переходит к следующей итерации — continue;
196   Записывает в ToolTip значение Utilities::GetDescription(Storage, InputRow)
197   Если (!ToolTip.IsEmpty())
199     Выходит из ближайшего цикла или switch — break;
203 Если (!bIsValidDrop && ToolTip.IsEmpty())
205   Записывает в ToolTip значение LOCTEXT("Drop_Unsupported", "Drop operation is unsupported.")
208 Возвращает { bIsValidDrop, MoveTemp(ToolTip) }
```

<a id="sym-237672"></a>

## UE::Editor::FWidgetDropHandler::UpdateParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 211 · function

```
FWidgetDropHandler::EUpdateParameters UE::Editor::FWidgetDropHandler::UpdateParameters(DataStorage::ICoreProvider & Storage,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 211–215

```
214 Возвращает EUpdateParameters::NoChanges
```

<a id="sym-237673"></a>

## UE::Editor::FWidgetDropHandler::SetRowsFromParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 217 · function

```
void UE::Editor::FWidgetDropHandler::SetRowsFromParameters(DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView Rows) const
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-237674"></a>

## UE::Editor::FWidgetDropHandler::Start

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 221 · function

```
TOptional<FWidgetDropHandler::FDropResult> UE::Editor::FWidgetDropHandler::Start(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent,FDragDropOperation & Operation)
```

AST · строки 221–255

```
224 Объявляет — using namespace UE::Editor::DataStorage;
226 Если (CurrentOperation)
228   Вызывает Stop(Storage, DropSystem)
231 Записывает в CurrentOperation значение &Operation
233 Если (!PrepareInput(Storage, DropSystem, Operation))
235   Вызывает Stop(Storage, DropSystem)
236   Возвращает { }
238 Операция — (void)UpdateParameters(Storage, Geometry, InputEvent)
239 Вызывает SetRowsFromParameters(Storage, InputRows.GetRows())
242 Объявляет — TArray<RowHandle> Operations;
243 Перебор — for (RowHandle InputRow : InputRows.GetRows())
245   Вызывает Operations.Reset()
246   Вызывает DropSystem.GetOperations(Operations, InputRow)
247   Если (Operations.IsEmpty())
249     Вызывает Stop(Storage, DropSystem)
250     Возвращает {}
254 Возвращает ResetOperations(Storage, DropSystem)
```

<a id="sym-237675"></a>

## UE::Editor::FWidgetDropHandler::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 257 · function

```
TOptional<FWidgetDropHandler::FDropResult> UE::Editor::FWidgetDropHandler::Update(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 257–270

```
260 Объявляет — using namespace UE::Editor::DataStorage;
261 Вызывает check(CurrentOperation != nullptr)
263 Объявляет — EUpdateParameters Result = UpdateParameters(Storage, Geometry, InputEvent);
264 Если (Result == EUpdateParameters::ResetOperations)
266   Вызывает SetRowsFromParameters(Storage, InputRows.GetRows())
267   Возвращает ResetOperations(Storage, DropSystem)
269 Возвращает {}
```

<a id="sym-237676"></a>

## UE::Editor::FWidgetDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 272 · function

```
void UE::Editor::FWidgetDropHandler::Stop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 272–282

```
274 Объявляет — using namespace UE::Editor::DataStorage;
275 Вызывает check(CurrentOperation != nullptr)
277 Вызывает DropSystem.RemoveInputRows(InputRows.GetRows())
279 Вызывает InputRows.Empty()
280 Записывает в CurrentOperation значение nullptr
281 Записывает в bIsValidDrop значение false
```

<a id="sym-237677"></a>

## UE::Editor::FWidgetDropHandler::Drop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 284 · function

```
void UE::Editor::FWidgetDropHandler::Drop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 284–300

```
287 Объявляет — using namespace UE::Editor::DataStorage;
288 Объявляет — using namespace UE::Editor::DataStorage::Operations;
289 Вызывает check(bIsValidDrop)
292 Операция — (void)UpdateParameters(Storage, Geometry, InputEvent)
293 Вызывает SetRowsFromParameters(Storage, InputRows.GetRows())
296 Вызывает ExecuteDrop(Storage, DropSystem, InputRows.GetRows())
299 Вызывает Stop(Storage, DropSystem)
```

<a id="sym-237678"></a>

## UE::Editor::FWidgetDropHandler::UpdateOperationDecorator

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 302 · function

```
void UE::Editor::FWidgetDropHandler::UpdateOperationDecorator(FDragDropOperation & Operation,TOptional<FDropResult> Result) const
```

AST · строки 302–327

```
304 Вызывает Operation.SetDecoratorVisibility(true)
305 Если (Operation.IsOfType<FDecoratedDragDropOp>())
307   Объявляет — static constexpr TCHAR BrushName_Ok[] = TEXT("Graph.ConnectorFeedback.OK");
308   Объявляет — static constexpr TCHAR BrushName_Error[] = TEXT("Graph.ConnectorFeedback.Error");
309   Объявляет — FDecoratedDragDropOp& DecoratedOp = static_cast<FDecoratedDragDropOp&>(Operation);
310   Если (Result)
312     Вызывает DecoratedOp.SetToolTip(Result->Tooltip, FAppStyle::GetBrush(Result->bCanDrop ? BrushName_Ok : BrushName_Error))
314   Иначе
316     Вызывает DecoratedOp.ResetToDefaultToolTip()
319 Иначе
319   Если (Result)
321     Вызывает Operation.SetCursorOverride(Result->bCanDrop ? EMouseCursor::Default : EMouseCursor::SlashedCircle)
323   Иначе
325     Вызывает Operation.SetCursorOverride({})
```

<a id="sym-237679"></a>

## UE::Editor::FWidgetDropHandler::ExecuteDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 329 · function

```
int32 UE::Editor::FWidgetDropHandler::ExecuteDrop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::FRowHandleArrayView Input)
```

AST · строки 329–388

```
331 Объявляет — using namespace UE::Editor::DataStorage;
337 Объявляет — TSet<TObjectPtr<AActor>> PlacedActors;
338 Объявляет — FDelegateHandle DelegateHandle;
339 Если (SelectionSet.IsValid())
341   Записывает в DelegateHandle значение GEditor->OnLevelActorAdded().AddLambda([&PlacedActors](AActor* Actor) { PlacedActors.Add(Actor); })
347 Объявляет — int32 Result = 0;
348 Объявляет — FScopedTransaction Transaction(LOCTEXT("Drop_Transaction", "Drop object"));
349 Перебор — for (RowHandle InputRow : Input)
354   Обновляет Result операцией += с ExecuteDropSingle(Storage, DropSystem, InputRow)
358 Если (UTypedElementSelectionSet* SelectionSetPtr = SelectionSet.Get())
360   Вызывает GEditor->OnLevelActorAdded().Remove(DelegateHandle)
362   Объявляет — TArray<FTypedElementHandle> RootElements;
363   Перебор — for (const TObjectPtr<AActor>& ActorPtr : PlacedActors)
365     Если (AActor* Actor = ActorPtr.Get(); IsValid(Actor))
367       Объявляет — AActor* Parent = Actor->GetParentActor();
368       Если (!IsValid(Parent) || !PlacedActors.Contains(Parent))
370         Объявляет — constexpr bool bAllowCreate = true;
371         Если (FTypedElementHandle Element = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor, bAllowCreate))
373           Вызывает RootElements.Add(Element)
379   Вызывает SelectionSetPtr->SetSelection(RootElements, FTypedElementSelectionOptions())
382 Если (Result != Input.Num())
384   Вызывает ShowErrorNotifications(Storage, Input)
387 Возвращает Result
```

<a id="sym-237680"></a>

## UE::Editor::FWidgetDropHandler::ExecuteDrop::__anon517c41a70102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 342 · function

```
UE::Editor::FWidgetDropHandler::ExecuteDrop::__anon517c41a70102(AActor* Actor)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [&PlacedActors]
343 Вызывает PlacedActors.Add(Actor)
```

<a id="sym-237681"></a>

## UE::Editor::FWidgetDropHandler::ExecuteDropSingle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/DragAndDrop/Widgets/WidgetDropHandler.cpp, строка 390 · function

```
bool UE::Editor::FWidgetDropHandler::ExecuteDropSingle(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::RowHandle InputRow)
```

AST · строки 390–394

```
392 Объявляет — using namespace UE::Editor::DataStorage;
393 Возвращает DropSystem.Apply(FRowHandleArrayView(&InputRow, 1, FRowHandleArray::EFlags::IsUnique | FRowHandleArray::EFlags::IsSorted)) != 0
```

<a id="sym-237682"></a>

## UOperationSystem::FDefaultLess::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 13 · function

```
bool UOperationSystem::FDefaultLess::operator ()(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle A,UE::Editor::DataStorage::RowHandle B) const
```

Границы Ctags · строки 13–41

```
16 Объявляет — using namespace UE::Editor::DataStorage;
19 Объявляет — const Operations::FPriorityColumn* ColumnA = Storage.GetColumn<Operations::FPriorityColumn>(A);
20 Объявляет — const Operations::FPriorityColumn* ColumnB = Storage.GetColumn<Operations::FPriorityColumn>(B);
21 Объявляет — int64 PriorityA = ColumnA ? ColumnA->Value : 0;
22 Объявляет — int64 PriorityB = ColumnB ? ColumnB->Value : 0;
23 Если (PriorityA != PriorityB)
25   Возвращает PriorityA > PriorityB
30 Объявляет — const Operations::FNameColumn* ColumnA = Storage.GetColumn<Operations::FNameColumn>(A);
31 Объявляет — const Operations::FNameColumn* ColumnB = Storage.GetColumn<Operations::FNameColumn>(B);
32 Объявляет — FName NameA = ColumnA ? ColumnA->Value : FName();
33 Объявляет — FName NameB = ColumnB ? ColumnB->Value : FName();
34 Если (int32 Result = NameA.Compare(NameB); Result != 0)
36   Возвращает Result < 0
40 Возвращает A < B
```

<a id="sym-237683"></a>

## UOperationSystem::UOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 43 · function

```
UOperationSystem::UOperationSystem()
```

AST · строки 43–49

```
44 Инициализирует — : StoragePtr(nullptr) , OperationTable(UE::Editor::DataStorage::InvalidTableHandle) , InputTable(UE::Editor::DataStorage::InvalidTableHandle) , InputTableDescr(UE::Editor::DataStorage::InvalidTableHandle)
48 Пустое тело функции.
```

<a id="sym-237684"></a>

## UOperationSystem::~UOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 51 · function

```
UOperationSystem::~UOperationSystem()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-237685"></a>

## UOperationSystem::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 55 · function

```
void UOperationSystem::PreRegister(UE::Editor::DataStorage::ICoreProvider & Storage)
```

AST · строки 55–58

```
57 Записывает в StoragePtr значение &Storage
```

<a id="sym-237686"></a>

## UOperationSystem::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 60 · function

```
void UOperationSystem::RegisterTables(UE::Editor::DataStorage::ICoreProvider & Storage)
```

AST · строки 60–67

```
62 Объявляет — using namespace UE::Editor::DataStorage::Operations;
64 Записывает в OperationTable значение Storage.RegisterTable<FApplyColumn>("OperationTable")
65 Записывает в InputTable значение Storage.RegisterTable<FSourceColumn>("OperationInputTable")
66 Записывает в InputTableDescr значение Storage.RegisterTable<FSourceColumn, FDescriptionColumn>("OperationInputTableDescr")
```

<a id="sym-237687"></a>

## UOperationSystem::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 69 · function

```
void UOperationSystem::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & Storage)
```

AST · строки 69–81

```
71 Объявляет — using namespace UE::Editor::DataStorage;
72 Объявляет — using namespace UE::Editor::DataStorage::Queries;
73 Объявляет — using namespace UE::Editor::DataStorage::QueryStack;
75 Объявляет — FQueryDescription QueryDescription;
76 Вызывает GetQueryDescription(QueryDescription)
78 Записывает в QueryNode значение MakeShared<FQueryNode>(Storage, MoveTemp(QueryDescription))
79 Записывает в ResultsNode значение MakeShared<FRowQueryResultsNode>(Storage, QueryNode, FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
80 Записывает в Executor значение MakeShared<FExplicitUpdateExecutor>("Operations", ResultsNode)
```

<a id="sym-237688"></a>

## UOperationSystem::AddOperation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 83 · function

```
UE::Editor::DataStorage::RowHandle UOperationSystem::AddOperation(FName Name,TNotNull<UE::Editor::DataStorage::Operations::FApplyCallback> Operation,UE::Editor::DataStorage::Operations::FTestCallback Test,UE::Editor::DataStorage::Operations::FProbeCallback Probe,int64 Priority)
```

AST · строки 83–118

```
88 Объявляет — using namespace UE::Editor::DataStorage;
89 Объявляет — using namespace UE::Editor::DataStorage::Operations;
91 Если (OperationTable == InvalidTableHandle)
93   Возвращает InvalidRowHandle
96 Объявляет — RowHandle Row = StoragePtr->AddRow(OperationTable);
97 Если (Row != InvalidRowHandle)
99   Вызывает StoragePtr->AddColumn(Row, FApplyColumn{ .Callback = MoveTemp(Operation) })
100   Если (Name != NAME_None)
102     Вызывает StoragePtr->AddColumn(Row, FNameColumn{ .Value = MoveTemp(Name) })
104   Если (Test)
106     Вызывает StoragePtr->AddColumn(Row, FTestColumn{ .Callback = MoveTemp(Test) })
108   Если (Probe)
110     Вызывает StoragePtr->AddColumn(Row, FProbeColumn{ .Callback = MoveTemp(Probe) })
112   Если (Priority != DefaultPriority)
114     Вызывает StoragePtr->AddColumn(Row, FPriorityColumn{ .Value = Priority })
117 Возвращает Row
```

<a id="sym-237689"></a>

## UOperationSystem::GetOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 120 · function

```
void UOperationSystem::GetOperations(TArray<UE::Editor::DataStorage::RowHandle> & OutRows,UE::Editor::DataStorage::RowHandle InputRow,const FFilter & Filter,const FLess & Less) const
```

AST · строки 120–163

```
123 Объявляет — using namespace UE::Editor::DataStorage;
125 Вызывает OutRows.Empty()
126 Если (!Executor)
128   Завершает вызов без значения
131 Вызывает Executor->Update()
132 Объявляет — FRowHandleArrayView AllRows = ResultsNode->GetRows();
133 Если (AllRows.IsEmpty())
135   Завершает вызов без значения
138 Перебор — for (RowHandle Row : AllRows)
140   Если (Row == InvalidRowHandle)
142     Переходит к следующей итерации — continue;
145   Если (Filter && !Filter(*StoragePtr, Row))
147     Переходит к следующей итерации — continue;
150   Объявляет — const Operations::FProbeColumn* ProbeColumn = StoragePtr->GetColumn<Operations::FProbeColumn>(Row);
151   Если (ProbeColumn && ProbeColumn->Callback && !ProbeColumn->Callback(*StoragePtr, InputRow))
153     Переходит к следующей итерации — continue;
156   Вызывает OutRows.Add(Row)
159 Если (Less)
161   Вызывает Algo::Sort(OutRows, [this, &Less](RowHandle A, RowHandle B) { return Less(*StoragePtr, A, B); })
```

<a id="sym-237690"></a>

## UOperationSystem::GetOperations::__anon2c584f5b0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 161 · function

```
UOperationSystem::GetOperations::__anon2c584f5b0102(RowHandle A, RowHandle B)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this, &Less]
161 Возвращает Less(*StoragePtr, A, B)
```

<a id="sym-237691"></a>

## UOperationSystem::Test

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 165 · function

```
int32 UOperationSystem::Test(UE::Editor::DataStorage::FRowHandleArrayView InputRows,const FFilter & Filter,const FLess & Less) const
```

AST · строки 165–205

```
167 Объявляет — using namespace UE::Editor::DataStorage;
168 Объявляет — using namespace UE::Editor::DataStorage::Operations;
172 Объявляет — int32 SuccessNum = 0;
174 Объявляет — TArray<RowHandle> OperationRows;
175 Перебор — for (RowHandle InputRow : InputRows)
177   Объявляет — bool bResult = false;
178   Вызывает OperationRows.Reset()
179   Вызывает StoragePtr->RemoveColumn<FTestResultTag>(InputRow)
181   Вызывает GetOperations(OperationRows, InputRow, Filter, Less)
182   Перебор — for (RowHandle OperationRow : OperationRows)
185     Объявляет — const FTestColumn* TestColumn = StoragePtr->GetColumn<FTestColumn>(OperationRow);
186     Записывает в bResult значение !TestColumn || !TestColumn->Callback || TestColumn->Callback(*StoragePtr, InputRow)
187     Если (bResult)
189       Выходит из ближайшего цикла или switch — break;
193   Если (bResult)
195     Вызывает StoragePtr->AddColumn<FTestResultTag>(InputRow)
196     Операция — ++SuccessNum
198   Иначе
200     Вызывает StoragePtr->RemoveColumn<FTestResultTag>(InputRow)
204 Возвращает SuccessNum
```

<a id="sym-237692"></a>

## UOperationSystem::Apply

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 207 · function

```
int32 UOperationSystem::Apply(UE::Editor::DataStorage::FRowHandleArrayView InputRows,const FFilter & Filter,const FLess & Less) const
```

AST · строки 207–247

```
209 Объявляет — using namespace UE::Editor::DataStorage;
210 Объявляет — using namespace UE::Editor::DataStorage::Operations;
214 Объявляет — int32 SuccessNum = 0;
216 Объявляет — TArray<RowHandle> OperationRows;
217 Перебор — for (RowHandle InputRow : InputRows)
219   Объявляет — TOptional<FResult> Result;
220   Вызывает OperationRows.Reset()
222   Вызывает GetOperations(OperationRows, InputRow, Filter, Less)
223   Перебор — for (RowHandle OperationRow : OperationRows)
225     Если (const FApplyColumn* ApplyColumn = StoragePtr->GetColumn<FApplyColumn>(OperationRow))
227       Записывает в Result значение ApplyColumn->Callback(*StoragePtr, InputRow)
228       Если (Result)
230         Выходит из ближайшего цикла или switch — break;
235   Если (Result)
237     Вызывает StoragePtr->AddColumn(InputRow, FResultColumn{ .Value = MoveTemp(*Result) })
238     Операция — ++SuccessNum
240   Иначе
242     Вызывает StoragePtr->RemoveColumn<FResultColumn>(InputRow)
246 Возвращает SuccessNum
```

<a id="sym-237693"></a>

## UOperationSystem::CreateInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 249 · function

```
bool UOperationSystem::CreateInputRows(UE::Editor::DataStorage::FRowHandleArray & OutInputRows,UE::Editor::DataStorage::FRowHandleArrayView SourceRows,bool bAddDescription) const
```

AST · строки 249–274

```
252 Объявляет — using namespace UE::Editor::DataStorage;
253 Объявляет — using namespace UE::Editor::DataStorage::Operations;
255 Вызывает OutInputRows.Reset()
256 Если (SourceRows.IsEmpty())
258   Возвращает true
261 Объявляет — TableHandle Table = bAddDescription ? InputTableDescr : InputTable;
262 Если (Table == InvalidTableHandle)
264   Возвращает false
267 Вызывает OutInputRows.Reserve(SourceRows.Num())
268 Объявляет — const RowHandle* SourceRowIt = SourceRows.begin();
269 Возвращает StoragePtr->BatchAddRow(Table, SourceRows.Num(), [this, &SourceRowIt, &OutInputRows](RowHandle Row) { StoragePtr->AddColumn(Row, FSourceColumn{ .Value = *SourceRowIt++ }); OutInputRows.Add(Row); })
```

<a id="sym-237694"></a>

## UOperationSystem::CreateInputRows::__anon2c584f5b0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 270 · function

```
UOperationSystem::CreateInputRows::__anon2c584f5b0202(RowHandle Row)
```

Лямбда AST · строки 270–273

```
269 Захват лямбды — [this, &SourceRowIt, &OutInputRows]
271 Вызывает StoragePtr->AddColumn(Row, FSourceColumn{ .Value = *SourceRowIt++ })
272 Вызывает OutInputRows.Add(Row)
```

<a id="sym-237695"></a>

## UOperationSystem::RemoveInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 276 · function

```
void UOperationSystem::RemoveInputRows(UE::Editor::DataStorage::FRowHandleArrayView RowsToRemove) const
```

Передаёт управление StoragePtr->BatchRemoveRows с аргументами RowsToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает StoragePtr->BatchRemoveRows(RowsToRemove)
```

<a id="sym-237696"></a>

## UOperationSystem::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationSystem.cpp, строка 281 · function

```
void UOperationSystem::GetQueryDescription(UE::Editor::DataStorage::FQueryDescription & OutDescription) const
```

AST · строки 281–287

```
283 Объявляет — using namespace UE::Editor::DataStorage::Queries;
284 Объявляет — using namespace UE::Editor::DataStorage::Operations;
286 Записывает в OutDescription значение Select().Where().All<FApplyColumn>().Compile()
```

<a id="sym-237697"></a>

## UE::Editor::DataStorage::Operations::FTedsOperationsModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationsModule.cpp, строка 10 · function

```
void UE::Editor::DataStorage::Operations::FTedsOperationsModule::StartupModule()
```

Передаёт управление IModuleInterface::StartupModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает IModuleInterface::StartupModule()
```

<a id="sym-237698"></a>

## UE::Editor::DataStorage::Operations::FTedsOperationsModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationsModule.cpp, строка 15 · function

```
void UE::Editor::DataStorage::Operations::FTedsOperationsModule::ShutdownModule()
```

Передаёт управление IModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-237699"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationsModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(UE::Editor::DataStorage::Operations::FTedsOperationsModule,TedsOperations)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-237700"></a>

## UE::Editor::DataStorage::Operations::FTedsOperationsModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationsModule.h, строка 13 · prototype

```
void UE::Editor::DataStorage::Operations::FTedsOperationsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0238.md#sym-237697)

<a id="sym-237701"></a>

## UE::Editor::DataStorage::Operations::FTedsOperationsModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Private/TedsOperationsModule.h, строка 14 · prototype

```
void UE::Editor::DataStorage::Operations::FTedsOperationsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0238.md#sym-237698)

<a id="sym-237702"></a>

## UDeletionOperationSystem::UDeletionOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/Deletion/DeletionOperationSystem.h, строка 32 · prototype

```
UE_API UDeletionOperationSystem::UDeletionOperationSystem()
```

[Разбор связанной реализации](symbols-0238.md#sym-237615)

<a id="sym-237703"></a>

## UDeletionOperationSystem::~UDeletionOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/Deletion/DeletionOperationSystem.h, строка 33 · prototype

```
UE_API UDeletionOperationSystem::~UDeletionOperationSystem()
```

[Разбор связанной реализации](symbols-0238.md#sym-237616)

<a id="sym-237704"></a>

## UDeletionOperationSystem::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/Deletion/DeletionOperationSystem.h, строка 35 · prototype

```
UE_API void UDeletionOperationSystem::RegisterTables(UE::Editor::DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237617)

<a id="sym-237705"></a>

## UDeletionOperationSystem::CreateInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/Deletion/DeletionOperationSystem.h, строка 47 · prototype

```
UE_API bool UDeletionOperationSystem::CreateInputRows(UE::Editor::DataStorage::FRowHandleArray & OutInputRows,UE::Editor::DataStorage::FRowHandleArrayView SourceRows,bool bForce,bool bAddDescription) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237618)

Комментарий исходника

```
Utility method to create a batch of rows that can be used as input for deletion operations.
The method will create as many rows as source rows were passed in and automatically assign the FSourceColumn and FDeletionTag.
The source rows will be the ones the operation should consider for deletion.
@OutInputRows The array to fill with the input rows that were created.
@SourceRows The array holding the source rows that should be deleted. Automatically assigned to the FSourceColumn.
@bForce Whether the FForceDeletionTag should be added to the input rows. Informs the operation to execute deletion regardless of restrictions.
@bAddDescription Whether the FDescriptionColumn should be added to the input rows. Holds an FText which the operation may write to.
@returns True if the requested number of rows were successfully created, otherwise false.
```

<a id="sym-237706"></a>

## UDeletionOperationSystem::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/Deletion/DeletionOperationSystem.h, строка 51 · prototype

```
UE_API void UDeletionOperationSystem::GetQueryDescription(UE::Editor::DataStorage::FQueryDescription & OutDescription) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237620)

<a id="sym-237707"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDropTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationInput.h, строка 74 · function

```
RowHandle UE::Editor::DataStorage::Operations::Utilities::GetDropTargetRow(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 74–78

```
76 Объявляет — const FDropTargetColumn* Column = Storage.GetColumn<FDropTargetColumn>(InputRow);
77 Возвращает Column ? Column->Value : InvalidRowHandle
```

<a id="sym-237708"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDropName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationInput.h, строка 80 · function

```
FName UE::Editor::DataStorage::Operations::Utilities::GetDropName(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 80–84

```
82 Объявляет — const FDropNameColumn* Column = Storage.GetColumn<FDropNameColumn>(InputRow);
83 Возвращает Column ? Column->Value : NAME_None
```

<a id="sym-237709"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDropTransform

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationInput.h, строка 86 · function

```
FTransform UE::Editor::DataStorage::Operations::Utilities::GetDropTransform(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 86–90

```
88 Объявляет — const FDropTransformColumn* Column = Storage.GetColumn<FDropTransformColumn>(InputRow);
89 Возвращает Column ? Column->Value : FTransform::Identity
```

<a id="sym-237710"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDropFolderPath

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationInput.h, строка 92 · function

```
FName UE::Editor::DataStorage::Operations::Utilities::GetDropFolderPath(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 92–96

```
94 Объявляет — const FDropFolderColumn* Column = Storage.GetColumn<FDropFolderColumn>(InputRow);
95 Возвращает Column ? Column->Path : NAME_None
```

<a id="sym-237711"></a>

## UE::Editor::DataStorage::Operations::Utilities::HasDropPreviewTag

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationInput.h, строка 98 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::HasDropPreviewTag(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 98–101

```
100 Возвращает Storage.HasColumns<FDropPreviewTag>(InputRow)
```

<a id="sym-237712"></a>

## UDropOperationSystem::UDropOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationSystem.h, строка 32 · prototype

```
UE_API UDropOperationSystem::UDropOperationSystem()
```

[Разбор связанной реализации](symbols-0238.md#sym-237621)

<a id="sym-237713"></a>

## UDropOperationSystem::~UDropOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationSystem.h, строка 33 · prototype

```
UE_API UDropOperationSystem::~UDropOperationSystem()
```

[Разбор связанной реализации](symbols-0238.md#sym-237622)

<a id="sym-237714"></a>

## UDropOperationSystem::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationSystem.h, строка 35 · prototype

```
UE_API void UDropOperationSystem::RegisterTables(UE::Editor::DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237623)

<a id="sym-237715"></a>

## UDropOperationSystem::CreateInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationSystem.h, строка 46 · prototype

```
UE_API bool UDropOperationSystem::CreateInputRows(UE::Editor::DataStorage::FRowHandleArray & OutInputRows,UE::Editor::DataStorage::FRowHandleArrayView SourceRows,UE::Editor::DataStorage::RowHandle TargetRow,bool bAddDescription) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237624)

Комментарий исходника

```
Utility method to create a batch of rows that can be used as input for drop operations.
The method will create as many rows as source rows were passed in and automatically assign the FSourceColumn and FDropTag.
The source rows will be the ones the drop operation should consider.
@OutInputRows The array to fill with the input rows that were created.
@SourceRows The array holding the source rows that should be considered by the drop operation. Automatically assigned to the FSourceColumn.
@bAddDescription Whether the FDescriptionColumn should be added to the input rows. Holds an FText which the operation may write to.
@returns True if the requested number of rows were successfully created, otherwise false.
```

<a id="sym-237716"></a>

## UDropOperationSystem::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/DropOperationSystem.h, строка 50 · prototype

```
UE_API void UDropOperationSystem::GetQueryDescription(UE::Editor::DataStorage::FQueryDescription & OutDescription) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237626)

<a id="sym-237717"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/TedsDragDropOp.h, строка 17 · prototype

```
UE::Editor::DataStorage::Widgets::FTedsDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTedsDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-237718"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/TedsDragDropOp.h, строка 21 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Widgets::FTedsDragDropOp::GetRows() const
```

Возвращает результат DraggedRows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает DraggedRows.GetRows()
```

<a id="sym-237719"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::GetRowArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/TedsDragDropOp.h, строка 22 · function

```
FRowHandleArray & UE::Editor::DataStorage::Widgets::FTedsDragDropOp::GetRowArray()
```

Границы Ctags · строки 22–22

```
22 Возвращает DraggedRows
```

<a id="sym-237720"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::GetRowArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/TedsDragDropOp.h, строка 23 · function

```
const FRowHandleArray & UE::Editor::DataStorage::Widgets::FTedsDragDropOp::GetRowArray() const
```

Границы Ctags · строки 23–23

```
23 Возвращает DraggedRows
```

<a id="sym-237721"></a>

## UE::Editor::DataStorage::Widgets::FTedsDragDropOp::Init

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/TedsDragDropOp.h, строка 26 · prototype

```
void UE::Editor::DataStorage::Widgets::FTedsDragDropOp::Init(FRowHandleArray InDraggedRows)
```

[Разбор связанной реализации](symbols-0238.md#sym-237627)

<a id="sym-237722"></a>

## UE::Editor::DataStorage::DragAndDrop::GetRowsFromData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/TedsDragDropOpUtility.h, строка 19 · prototype

```
UE_API bool UE::Editor::DataStorage::DragAndDrop::GetRowsFromData(FRowHandleArray & OutRows,const FDragDropOperation & InData)
```

[Разбор связанной реализации](symbols-0238.md#sym-237629)

Комментарий исходника

```
Tries to convert the dropped data into rows. Returns true if all data was successfully converted.
```

<a id="sym-237723"></a>

## UE::Editor::FPreviewWidgetDropHandler::FPreviewWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 20 · prototype

```
UE_API UE::Editor::FPreviewWidgetDropHandler::FPreviewWidgetDropHandler(TWeakObjectPtr<UTypedElementSelectionSet> SelectionSet)
```

[Разбор связанной реализации](symbols-0238.md#sym-237632)

<a id="sym-237724"></a>

## UE::Editor::FPreviewWidgetDropHandler::~FPreviewWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 21 · prototype

```
UE_API UE::Editor::FPreviewWidgetDropHandler::~FPreviewWidgetDropHandler()
```

[Разбор связанной реализации](symbols-0238.md#sym-237633)

<a id="sym-237725"></a>

## UE::Editor::FPreviewWidgetDropHandler::HasPreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 23 · function

```
bool UE::Editor::FPreviewWidgetDropHandler::HasPreviews() const
```

AST · строки 23–23

```
23 Возвращает !PreviewInputRows.IsEmpty()
```

<a id="sym-237726"></a>

## UE::Editor::FPreviewWidgetDropHandler::ResetOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 26 · prototype

```
UE_API FDropResult UE::Editor::FPreviewWidgetDropHandler::ResetOperations(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237634)

<a id="sym-237727"></a>

## UE::Editor::FPreviewWidgetDropHandler::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 27 · prototype

```
UE_API TOptional<FDropResult> UE::Editor::FPreviewWidgetDropHandler::Update(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-237728"></a>

## UE::Editor::FPreviewWidgetDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 29 · prototype

```
UE_API void UE::Editor::FPreviewWidgetDropHandler::Stop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237636)

<a id="sym-237729"></a>

## UE::Editor::FPreviewWidgetDropHandler::Drop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 30 · prototype

```
UE_API void UE::Editor::FPreviewWidgetDropHandler::Drop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237637)

<a id="sym-237730"></a>

## UE::Editor::FPreviewWidgetDropHandler::CreatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 33 · prototype

```
UE_API void UE::Editor::FPreviewWidgetDropHandler::CreatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237639)

<a id="sym-237731"></a>

## UE::Editor::FPreviewWidgetDropHandler::UpdatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 34 · prototype

```
UE_API void UE::Editor::FPreviewWidgetDropHandler::UpdatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237640)

<a id="sym-237732"></a>

## UE::Editor::FPreviewWidgetDropHandler::RemovePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 35 · prototype

```
UE_API void UE::Editor::FPreviewWidgetDropHandler::RemovePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237641)

<a id="sym-237733"></a>

## UE::Editor::FPreviewWidgetDropHandler::GetPreviewRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 37 · prototype

```
UE_API void UE::Editor::FPreviewWidgetDropHandler::GetPreviewRows(DataStorage::FRowHandleArray & OutRows,DataStorage::ICoreProvider & Storage) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237643)

<a id="sym-237734"></a>

## UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 39 · prototype

```
UE_API int32 UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDrop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::FRowHandleArrayView InputRows)
```

[Разбор связанной реализации](symbols-0238.md#sym-237644)

<a id="sym-237735"></a>

## UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDropSingle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/PreviewWidgetDropHandler.h, строка 40 · prototype

```
UE_API bool UE::Editor::FPreviewWidgetDropHandler::ExecutePreviewDropSingle(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::RowHandle InputRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237645)

<a id="sym-237736"></a>

## UE::Editor::FViewportDropHandler::FViewportDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 24 · prototype

```
UE_API UE::Editor::FViewportDropHandler::FViewportDropHandler(TSharedPtr<FEditorViewportClient> InViewportClient,FTargetRowGetter InGetDefaultTargetRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237650)

Комментарий исходника

```
Construct a viewport drop handler.
@param InViewportClient The client of the viewport the handler is representing.
@param InGetDefaultTargetRow A function to return a "default" target during drag&drop that is used when not tracing.
```

<a id="sym-237737"></a>

## UE::Editor::FViewportDropHandler::~FViewportDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 25 · prototype

```
UE_API UE::Editor::FViewportDropHandler::~FViewportDropHandler()
```

[Разбор связанной реализации](symbols-0238.md#sym-237651)

<a id="sym-237738"></a>

## UE::Editor::FViewportDropHandler::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 27 · prototype

```
UE_API FReply UE::Editor::FViewportDropHandler::OnDrop(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237658)

<a id="sym-237739"></a>

## UE::Editor::FViewportDropHandler::UpdateParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 30 · prototype

```
UE_API EUpdateParameters UE::Editor::FViewportDropHandler::UpdateParameters(DataStorage::ICoreProvider & Storage,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237652)

<a id="sym-237740"></a>

## UE::Editor::FViewportDropHandler::SetRowsFromParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 31 · prototype

```
UE_API void UE::Editor::FViewportDropHandler::SetRowsFromParameters(DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView Rows) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237653)

<a id="sym-237741"></a>

## UE::Editor::FViewportDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 32 · prototype

```
UE_API void UE::Editor::FViewportDropHandler::Stop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237654)

<a id="sym-237742"></a>

## UE::Editor::FViewportDropHandler::CreatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 34 · prototype

```
UE_API void UE::Editor::FViewportDropHandler::CreatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237655)

<a id="sym-237743"></a>

## UE::Editor::FViewportDropHandler::UpdatePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 35 · prototype

```
UE_API void UE::Editor::FViewportDropHandler::UpdatePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237656)

<a id="sym-237744"></a>

## UE::Editor::FViewportDropHandler::RemovePreviews

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 36 · prototype

```
UE_API void UE::Editor::FViewportDropHandler::RemovePreviews(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237657)

<a id="sym-237745"></a>

## UE::Editor::FViewportDropHandler::InvalidateViewport

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/ViewportDropHandler.h, строка 38 · prototype

```
UE_API void UE::Editor::FViewportDropHandler::InvalidateViewport()
```

[Разбор связанной реализации](symbols-0238.md#sym-237659)

<a id="sym-237746"></a>

## UE::Editor::FWidgetDropHandler::ShowErrorNotifications

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 46 · prototype

```
UE_API void UE::Editor::FWidgetDropHandler::ShowErrorNotifications(const DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView InputRows)
```

[Разбор связанной реализации](symbols-0238.md#sym-237661)

<a id="sym-237747"></a>

## UE::Editor::FWidgetDropHandler::FWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 48 · prototype

```
UE_API UE::Editor::FWidgetDropHandler::FWidgetDropHandler(TWeakObjectPtr<UTypedElementSelectionSet> SelectionSet)
```

[Разбор связанной реализации](symbols-0238.md#sym-237662)

<a id="sym-237748"></a>

## UE::Editor::FWidgetDropHandler::~FWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 49 · prototype

```
UE_API UE::Editor::FWidgetDropHandler::~FWidgetDropHandler()
```

[Разбор связанной реализации](symbols-0238.md#sym-237663)

<a id="sym-237749"></a>

## UE::Editor::FWidgetDropHandler::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 51 · prototype

```
UE_API bool UE::Editor::FWidgetDropHandler::OnDragEnter(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237664)

<a id="sym-237750"></a>

## UE::Editor::FWidgetDropHandler::OnDragOver

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 52 · prototype

```
UE_API FReply UE::Editor::FWidgetDropHandler::OnDragOver(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237665)

<a id="sym-237751"></a>

## UE::Editor::FWidgetDropHandler::OnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 53 · prototype

```
UE_API bool UE::Editor::FWidgetDropHandler::OnDragLeave(const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237666)

<a id="sym-237752"></a>

## UE::Editor::FWidgetDropHandler::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 54 · prototype

```
UE_API FReply UE::Editor::FWidgetDropHandler::OnDrop(const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237667)

<a id="sym-237753"></a>

## UE::Editor::FWidgetDropHandler::GetCurrentOperation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 55 · prototype

```
UE_API FDragDropOperation * UE::Editor::FWidgetDropHandler::GetCurrentOperation() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237668)

<a id="sym-237754"></a>

## UE::Editor::FWidgetDropHandler::PrepareInput

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 59 · prototype

```
UE_API bool UE::Editor::FWidgetDropHandler::PrepareInput(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FDragDropOperation & Operation)
```

[Разбор связанной реализации](symbols-0238.md#sym-237669)

Комментарий исходника

```
Creates input rows for the given drag&drop input event.
```

<a id="sym-237755"></a>

## UE::Editor::FWidgetDropHandler::PrepareInput

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 61 · prototype

```
UE_API bool UE::Editor::FWidgetDropHandler::PrepareInput(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::FRowHandleArrayView SourceRows)
```

[Разбор связанной реализации](symbols-0238.md#sym-237670)

Комментарий исходника

```
Creates input rows for the given drag&drop input event.
```

<a id="sym-237756"></a>

## UE::Editor::FWidgetDropHandler::ResetOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 63 · prototype

```
UE_API FDropResult UE::Editor::FWidgetDropHandler::ResetOperations(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237671)

Комментарий исходника

```
Finds suitable operations for the given input rows and sets 'bIsValidDrop'.
```

<a id="sym-237757"></a>

## UE::Editor::FWidgetDropHandler::UpdateParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 66 · prototype

```
UE_API EUpdateParameters UE::Editor::FWidgetDropHandler::UpdateParameters(DataStorage::ICoreProvider & Storage,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237672)

Комментарий исходника

```
Method to update cached parameters for the given input data.
```

<a id="sym-237758"></a>

## UE::Editor::FWidgetDropHandler::SetRowsFromParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 68 · prototype

```
UE_API void UE::Editor::FWidgetDropHandler::SetRowsFromParameters(DataStorage::ICoreProvider & Storage,DataStorage::FRowHandleArrayView Rows) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237673)

Комментарий исходника

```
Method to assign cached parameters to the given rows.
```

<a id="sym-237759"></a>

## UE::Editor::FWidgetDropHandler::Start

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 71 · prototype

```
UE_API TOptional<FDropResult> UE::Editor::FWidgetDropHandler::Start(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent,FDragDropOperation & Operation)
```

Комментарий исходника

```
Starts a drag-operation internally. Returns an unset value if the operation is ignored, a result with True if the drop operation would be valid or False if invalid.
```

<a id="sym-237760"></a>

## UE::Editor::FWidgetDropHandler::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 74 · prototype

```
UE_API TOptional<FDropResult> UE::Editor::FWidgetDropHandler::Update(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

Комментарий исходника

```
Updates the current drag-operation internally. Returns an updated result or unset optional if nothing has changed.
```

<a id="sym-237761"></a>

## UE::Editor::FWidgetDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 77 · prototype

```
UE_API void UE::Editor::FWidgetDropHandler::Stop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0238.md#sym-237676)

Комментарий исходника

```
Stops the current drag-operation.
```

<a id="sym-237762"></a>

## UE::Editor::FWidgetDropHandler::Drop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 79 · prototype

```
UE_API void UE::Editor::FWidgetDropHandler::Drop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237677)

Комментарий исходника

```
Stops and executes the drop for the current drag-operation.
```

<a id="sym-237763"></a>

## UE::Editor::FWidgetDropHandler::UpdateOperationDecorator

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 82 · prototype

```
UE_API void UE::Editor::FWidgetDropHandler::UpdateOperationDecorator(FDragDropOperation & Operation,TOptional<FDropResult> Result) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237678)

<a id="sym-237764"></a>

## UE::Editor::FWidgetDropHandler::ExecuteDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 84 · prototype

```
UE_API int32 UE::Editor::FWidgetDropHandler::ExecuteDrop(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::FRowHandleArrayView InputRows)
```

[Разбор связанной реализации](symbols-0238.md#sym-237679)

<a id="sym-237765"></a>

## UE::Editor::FWidgetDropHandler::ExecuteDropSingle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/DragAndDrop/Widgets/WidgetDropHandler.h, строка 85 · prototype

```
UE_API bool UE::Editor::FWidgetDropHandler::ExecuteDropSingle(DataStorage::ICoreProvider & Storage,UDropOperationSystem & DropSystem,DataStorage::RowHandle InputRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237681)

<a id="sym-237766"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetSourceRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationInput.h, строка 55 · function

```
RowHandle UE::Editor::DataStorage::Operations::Utilities::GetSourceRow(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 55–59

```
57 Объявляет — const FSourceColumn* Column = Storage.GetColumn<FSourceColumn>(InputRow);
58 Возвращает Column ? Column->Value : InvalidRowHandle
```

<a id="sym-237767"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDescriptionPtr

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationInput.h, строка 62 · function

```
FText * UE::Editor::DataStorage::Operations::Utilities::GetDescriptionPtr(ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 62–66

```
64 Объявляет — FDescriptionColumn* Column = Storage.GetColumn<FDescriptionColumn>(InputRow);
65 Возвращает Column ? &Column->Value : nullptr
```

<a id="sym-237768"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDescriptionPtr

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationInput.h, строка 69 · function

```
const FText * UE::Editor::DataStorage::Operations::Utilities::GetDescriptionPtr(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 69–73

```
71 Объявляет — const FDescriptionColumn* Column = Storage.GetColumn<FDescriptionColumn>(InputRow);
72 Возвращает Column ? &Column->Value : nullptr
```

<a id="sym-237769"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationInput.h, строка 76 · function

```
FText UE::Editor::DataStorage::Operations::Utilities::GetDescription(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 76–80

```
78 Объявляет — const FText* Description = GetDescriptionPtr(Storage, InputRow);
79 Возвращает Description ? *Description : FText()
```

<a id="sym-237770"></a>

## UOperationSystem::FDefaultLess::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 45 · prototype

```
UE_API bool UOperationSystem::FDefaultLess::operator ()(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle A,UE::Editor::DataStorage::RowHandle B) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237682)

<a id="sym-237771"></a>

## UOperationSystem::UOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 49 · prototype

```
UE_API UOperationSystem::UOperationSystem()
```

[Разбор связанной реализации](symbols-0238.md#sym-237683)

<a id="sym-237772"></a>

## UOperationSystem::~UOperationSystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 50 · prototype

```
UE_API UOperationSystem::~UOperationSystem()
```

[Разбор связанной реализации](symbols-0238.md#sym-237684)

<a id="sym-237773"></a>

## UOperationSystem::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 52 · prototype

```
UE_API void UOperationSystem::PreRegister(UE::Editor::DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237685)

<a id="sym-237774"></a>

## UOperationSystem::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 53 · prototype

```
UE_API void UOperationSystem::RegisterTables(UE::Editor::DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237686)

<a id="sym-237775"></a>

## UOperationSystem::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 54 · prototype

```
UE_API void UOperationSystem::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237687)

<a id="sym-237776"></a>

## UOperationSystem::AddOperation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 57 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UOperationSystem::AddOperation(FName Name,TNotNull<UE::Editor::DataStorage::Operations::FApplyCallback> Operation,UE::Editor::DataStorage::Operations::FTestCallback Test,UE::Editor::DataStorage::Operations::FProbeCallback Probe,int64 Priority=DefaultPriority)
```

[Разбор связанной реализации](symbols-0238.md#sym-237688)

Комментарий исходника

```
Utility method to create a row with columns for the given input operation.
```

<a id="sym-237777"></a>

## UOperationSystem::GetOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 67 · prototype

```
UE_API void UOperationSystem::GetOperations(TArray<UE::Editor::DataStorage::RowHandle> & OutRows,UE::Editor::DataStorage::RowHandle InputRow,const FFilter & Filter={},const FLess & Less=FDefaultLess ()) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237689)

Комментарий исходника

```
Retrieves all operation rows that accept (probe call) the given input row.
@param OutRows The array to fill with the operation rows.
@param InputRow The row that contains input data that will be passed to the operations.
@param Filter [optional] Predicate that can be used to customarily filter the operation rows. False = Skip, True = Keep.
@param Less [optional] Sorter that can be used to customarily sort the operation rows.
```

<a id="sym-237778"></a>

## UOperationSystem::Test

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 76 · prototype

```
UE_API int32 UOperationSystem::Test(UE::Editor::DataStorage::FRowHandleArrayView InputRows,const FFilter & Filter={},const FLess & Less=FDefaultLess ()) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237691)

Комментарий исходника

```
Invokes the Test callback for each input row for all operations that accept (probe call) it and writes the result of the first success to the input row.
@param InputRows The rows that contain input data that will be passed to the operations.
@param Filter [optional] Predicate that can be used to customarily filter the operation rows. False = Skip, True = Keep.
@param Less [optional] Sorter that can be used to customarily sort the operation rows.
@returns The number of successfully tested input rows.
```

<a id="sym-237779"></a>

## UOperationSystem::Apply

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 84 · prototype

```
UE_API int32 UOperationSystem::Apply(UE::Editor::DataStorage::FRowHandleArrayView InputRows,const FFilter & Filter={},const FLess & Less=FDefaultLess ()) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237692)

Комментарий исходника

```
Invokes the Apply callback for each input row for all operations that accept (probe call) it and writes the result of the first success to the input row.
@param InputRows The rows that contain input data that will be passed to the operations.
@param Filter [optional] Predicate that can be used to customarily filter the operation rows. False = Skip, True = Keep.
@param Less [optional] Sorter that can be used to customarily sort the operation rows.
@returns The number of successfully applied input rows.
```

<a id="sym-237780"></a>

## UOperationSystem::CreateInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 95 · prototype

```
UE_API bool UOperationSystem::CreateInputRows(UE::Editor::DataStorage::FRowHandleArray & OutRows,UE::Editor::DataStorage::FRowHandleArrayView SourceRows,bool bAddDescription=false) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237693)

Комментарий исходника

```
Utility method to create a batch of rows that can be used as input for operations.
The method will create as many rows as source rows were passed in and automatically assign the FSourceColumn.
The source rows will be the ones the operation should consider.
@OutInputRows The array to fill with the input rows that were created.
@SourceRows The array holding the source rows that should be considered by the operation. Automatically assigned to the FSourceColumn.
@bAddDescription Whether the FDescriptionColumn should be added to the input rows. Holds an FText which the operation may write to.
@returns True if the requested number of rows were successfully created, otherwise false.
```

<a id="sym-237781"></a>

## UOperationSystem::RemoveInputRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 99 · prototype

```
UE_API void UOperationSystem::RemoveInputRows(UE::Editor::DataStorage::FRowHandleArrayView RowsToRemove) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237695)

Комментарий исходника

```
Utility method to remove a batch of rows.
```

<a id="sym-237782"></a>

## UOperationSystem::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/Public/TedsOperationSystem.h, строка 102 · prototype

```
UE_API void UOperationSystem::GetQueryDescription(UE::Editor::DataStorage::FQueryDescription & OutDescription) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237696)

<a id="sym-237783"></a>

## FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 14 · function

```
FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 14–18

```
15 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
17 Вызывает CreateWidgetConstructor()
```

<a id="sym-237784"></a>

## FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 20 · function

```
FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn(ISceneOutliner & SceneOutliner,const FGetRowHandle & InGetRowHandle)
```

AST · строки 20–25

```
21 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())) , GetRowHandle(InGetRowHandle)
24 Вызывает CreateWidgetConstructor()
```

<a id="sym-237785"></a>

## FSceneOutlinerRowHandleColumn::CreateWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 27 · function

```
void FSceneOutlinerRowHandleColumn::CreateWidgetConstructor()
```

AST с фрагментами · строки 27–42

```
29 Объявляет — using namespace UE::Editor::DataStorage;
30 Объявляет — auto AssignWidgetToColumn = [this](IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { TableViewerColumn = MakeShared<FTedsTableViewerColumn>(TEXT("Row Handle"), WidgetConstructor); return false; };
36 Объявляет — IUiProvider* StorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
37 Вызывает checkf(StorageUi, TEXT("FSceneOutlinerRowHandleColumn created before data storage interfaces were initialized.")) StorageUi->CreateWidgetConstructors( StorageUi->FindPurpose(IUiProvider::FPurposeInfo("General", "Cell", "RowHandle").GeneratePurposeID()), FMetaDataView(), AssignWidgetToColumn)
```

<a id="sym-237786"></a>

## FSceneOutlinerRowHandleColumn::CreateWidgetConstructor::__anona72e799e0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 31 · function

```
FSceneOutlinerRowHandleColumn::CreateWidgetConstructor::__anona72e799e0102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [this]
32 Записывает в TableViewerColumn значение MakeShared<FTedsTableViewerColumn>(TEXT("Row Handle"), WidgetConstructor)
33 Возвращает false
```

<a id="sym-237787"></a>

## FSceneOutlinerRowHandleColumn::GetID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 45 · function

```
FName FSceneOutlinerRowHandleColumn::GetID()
```

AST · строки 45–49

```
47 Объявляет — static const FName ID("Row Handle");
48 Возвращает ID
```

<a id="sym-237788"></a>

## FSceneOutlinerRowHandleColumn::GetColumnID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 51 · function

```
FName FSceneOutlinerRowHandleColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetID()
```

<a id="sym-237789"></a>

## FSceneOutlinerRowHandleColumn::ConstructHeaderRowColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 56 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerRowHandleColumn::ConstructHeaderRowColumn()
```

AST · строки 56–61

```
58 Возвращает SHeaderRow::Column(GetID()) .FillWidth(2) .HeaderComboVisibility(EHeaderComboVisibility::OnHover)
```

<a id="sym-237790"></a>

## FSceneOutlinerRowHandleColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 63 · function

```
const TSharedRef<SWidget> FSceneOutlinerRowHandleColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 63–103

```
65 Объявляет — using namespace UE::Editor::DataStorage;
66 Если (!TableViewerColumn)
68   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingWidgetConstructor", "Row Handles cannot be displayed if widget constructor for the General.Cell.RowHandle purpose was not found"))
73 Объявляет — auto SceneOutliner = WeakSceneOutliner.Pin();
74 Вызывает check(SceneOutliner.IsValid())
76 Объявляет — RowHandle RowHandle = InvalidRowHandle;
79 Если (GetRowHandle.IsBound())
81   Записывает в RowHandle значение GetRowHandle.Execute(TreeItem.Get())
84 Иначе
84   Если (const UE::Editor::Outliner::FTedsOutlinerTreeItem* OutlinerTreeItem = TreeItem->CastTo<UE::Editor::Outliner::FTedsOutlinerTreeItem>())
86     Записывает в RowHandle значение OutlinerTreeItem->GetRowHandle()
89 Объявляет — ICoreProvider* Storage = TableViewerColumn->GetStorage();
91 Если (ensureMsgf(Storage, TEXT("Cannot create a widget to display row handles before TEDS is initialized")))
93   Если (Storage->IsRowAssigned(RowHandle))
95     Если (TSharedPtr<SWidget> Widget = TableViewerColumn->ConstructRowWidget(RowHandle))
97       Возвращает Widget.ToSharedRef()
102 Возвращает SNullWidget::NullWidget
```

<a id="sym-237791"></a>

## FSceneOutlinerRowHandleColumn::PopulateSearchStrings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 105 · function

```
void FSceneOutlinerRowHandleColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 105–112

```
107 Если (const UE::Editor::Outliner::FTedsOutlinerTreeItem* OutlinerTreeItem = Item.CastTo<UE::Editor::Outliner::FTedsOutlinerTreeItem>())
109   Вызывает OutSearchStrings.Add(LexToString<FString>(OutlinerTreeItem->GetRowHandle()))
```

<a id="sym-237792"></a>

## FSceneOutlinerRowHandleColumn::SortItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 114 · function

```
void FSceneOutlinerRowHandleColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 114–128

```
116 Вызывает FSceneOutlinerSortHelper<UE::Editor::DataStorage::RowHandle>() /** Sort by type first */ .Primary([this](const ISceneOutlinerTreeItem& Item) { if (const UE::Editor::Outliner::FTedsOutlinerTreeItem* OutlinerTreeItem = Item.CastTo<UE::Editor::Outliner::FTedsOutlinerTreeItem>()) { return OutlinerTreeItem->GetRowHandle(); } return UE::Editor::DataStorage::InvalidRowHandle; }, SortMode) .Sort(OutItems)
```

<a id="sym-237793"></a>

## FSceneOutlinerRowHandleColumn::SortItems::__anona72e799e0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerRowHandleColumn.cpp, строка 119 · function

```
FSceneOutlinerRowHandleColumn::SortItems::__anona72e799e0202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [this]
120 Если (const UE::Editor::Outliner::FTedsOutlinerTreeItem* OutlinerTreeItem = Item.CastTo<UE::Editor::Outliner::FTedsOutlinerTreeItem>())
122   Возвращает OutlinerTreeItem->GetRowHandle()
125 Возвращает UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-237794"></a>

## USceneOutlinerTedsBridgeFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerTedsBridge.cpp, строка 34 · function

```
void USceneOutlinerTedsBridgeFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 34–53

```
36 Объявляет — using namespace UE::Editor::DataStorage;
39 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FTypedElementClassTypeInfoColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::ActorInfo())
40 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FVisibleInEditorColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Gutter())
41 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FUObjectIdNameColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::IDName())
42 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FTedsActorMobilityColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Mobility())
43 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FTypedElementLabelColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Label())
44 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FLevelColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Level())
45 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FTedsPrimaryPackageObjectTag::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Unsaved())
46 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FTedsActorSocketColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Socket())
47 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FEditorDataStorageActorLayersColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Layer())
48 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FWorldPartitionPinnedColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::Pinned())
49 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FWorldPartitionDataLayerColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::DataLayer())
50 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FWorldPartitionSubPackageColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::SubPackage())
51 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FWorldPartitionContentBundleColumn::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::ContentBundle())
52 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(FTedsActorUncachedLightsTag::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::UncachedLights())
```

<a id="sym-237795"></a>

## USceneOutlinerTedsBridgeFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerTedsBridge.cpp, строка 55 · function

```
void USceneOutlinerTedsBridgeFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 55–58

```
57 Вызывает DataStorage.RegisterTable<FSceneOutlinerColumn, FTedsOutlinerColumnRefreshEventColumn, FTedsOutlinerSelectionChangeColumn, FTedsOutlinerPendingItemActionsColumn, FTedsOutlinerRowHandleDealiaserColumn>(UE::Editor::Outliner::Helpers::GetTedsOutlinerTableName())
```

<a id="sym-237796"></a>

## USceneOutlinerTedsBridgeFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerTedsBridge.cpp, строка 60 · function

```
void USceneOutlinerTedsBridgeFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 60–86

```
62 Объявляет — UE::Editor::DataStorage::IUiProvider::FPurposeID GeneralRowLabelPurposeID = UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None).GeneratePurposeID();
65 Объявляет — UE::Editor::DataStorage::IUiProvider::FPurposeID GeneralHeaderPurposeID = UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Header", NAME_None).GeneratePurposeID();
68 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("HeaderWidgetPurpose", "Widgets for headers in any Scene Outliner for specific columns or column combinations."), GeneralHeaderPurposeID))
74 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("CellWidgetPurpose", "Widgets for cells in any Scene Outliner for specific columns or column combinations."), DataStorageUi.GetGeneralWidgetPurposeID()))
81 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("ItemCellWidgetPurpose", "Widgets for cells in any Scene Outliner that are specific to the Item label column."), GeneralRowLabelPurposeID))
```

<a id="sym-237797"></a>

## USceneOutlinerTedsBridgeFactory::FindOutlinerColumnFromTedsColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerTedsBridge.cpp, строка 88 · function

```
FName USceneOutlinerTedsBridgeFactory::FindOutlinerColumnFromTedsColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> TEDSColumns) const
```

AST · строки 88–99

```
91 Перебор — for(const TWeakObjectPtr<const UScriptStruct>& Column : TEDSColumns)
93   Если (const FName* FoundDefaultColumn = TEDSToOutlinerDefaultColumnMapping.Find(Column))
95     Возвращает *FoundDefaultColumn
98 Возвращает NAME_None
```

<a id="sym-237798"></a>

## USceneOutlinerTedsBridgeFactory::RemoveTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerTedsBridge.cpp, строка 101 · function

```
void USceneOutlinerTedsBridgeFactory::RemoveTedsColumnMappingToOutlinerColumn(TWeakObjectPtr<const UScriptStruct> TEDSColumnToRemove)
```

Передаёт управление TEDSToOutlinerDefaultColumnMapping.Remove с аргументами TEDSColumnToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает TEDSToOutlinerDefaultColumnMapping.Remove(TEDSColumnToRemove)
```

<a id="sym-237799"></a>

## USceneOutlinerTedsBridgeFactory::AddTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/SceneOutlinerTedsBridge.cpp, строка 106 · function

```
void USceneOutlinerTedsBridgeFactory::AddTedsColumnMappingToOutlinerColumn(TWeakObjectPtr<const UScriptStruct> TEDSColumnToAdd,const FName & OutlinerColumnId)
```

Передаёт управление TEDSToOutlinerDefaultColumnMapping.Add с аргументами TEDSColumnToAdd, OutlinerColumnId. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает TEDSToOutlinerDefaultColumnMapping.Add(TEDSColumnToAdd, OutlinerColumnId)
```

<a id="sym-237800"></a>

## FTedsSceneOutlinerItemLabelColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/TedsSceneOutlinerItemLabelColumn.cpp, строка 8 · function

```
const TSharedRef<SWidget> FTedsSceneOutlinerItemLabelColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 8–13

```
10 Объявляет — ISceneOutliner* Outliner = OwningOutliner.Pin().Get();
11 Вызывает check(Outliner)
12 Возвращает TreeItem->GenerateLabelWidget(*Outliner, Row)
```

<a id="sym-237801"></a>

## FTedsSceneOutlinerItemLabelColumn::PopulateSearchStrings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/TedsSceneOutlinerItemLabelColumn.cpp, строка 15 · function

```
void FTedsSceneOutlinerItemLabelColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 15–19

```
17 Вызывает OutSearchStrings.Add(Item.GetDisplayString())
18 Вызывает SceneOutliner::FSceneOutlinerHelpers::PopulateExtraSearchStrings(Item, OutSearchStrings)
```

<a id="sym-237802"></a>

## FTedsSceneOutlinerItemLabelColumn::FTedsSceneOutlinerItemLabelColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/TedsSceneOutlinerItemLabelColumn.h, строка 18 · function

```
FTedsSceneOutlinerItemLabelColumn::FTedsSceneOutlinerItemLabelColumn(UE::Editor::Outliner::FTedsOutlinerUiColumnInitParams & InitParams)
```

AST · строки 18–18

```
18 Инициализирует — : FTedsOutlinerUiColumn(InitParams)
18 Пустое тело функции.
```

<a id="sym-237803"></a>

## FTedsSceneOutlinerItemLabelColumn::~FTedsSceneOutlinerItemLabelColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/TedsSceneOutlinerItemLabelColumn.h, строка 20 · prototype

```
FTedsSceneOutlinerItemLabelColumn::~FTedsSceneOutlinerItemLabelColumn()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237804"></a>

## FTedsSceneOutlinerItemLabelColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/TedsSceneOutlinerItemLabelColumn.h, строка 22 · prototype

```
const TSharedRef<SWidget> FTedsSceneOutlinerItemLabelColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0238.md#sym-237800)

<a id="sym-237805"></a>

## FTedsSceneOutlinerItemLabelColumn::PopulateSearchStrings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Compatibility/TedsSceneOutlinerItemLabelColumn.h, строка 24 · prototype

```
void FTedsSceneOutlinerItemLabelColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237801)

<a id="sym-237806"></a>

## UE::Editor::DataStorage::Operations::Utilities::ActorUtilities_Private::GetTargetActorOrLevel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ActorUtilities.cpp, строка 20 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::ActorUtilities_Private::GetTargetActorOrLevel(FActorLevelPair & OutResult,TNotNull<UObject * > TargetObject,FText * OutError)
```

AST · строки 20–37

```
22 Записывает в OutResult.Actor значение Cast<AActor>(TargetObject)
23 Если (OutResult.Actor)
25   Записывает в OutResult.Level значение OutResult.Actor->GetLevel()
27 Иначе
29   Записывает в OutResult.Level значение Cast<ULevel>(TargetObject)
32 Если (!OutResult.Level && OutError)
34   Записывает в *OutError значение LOCTEXT("TargetInvalid", "Actor cannot be placed on this target.")
36 Возвращает OutResult.Level != nullptr
```

<a id="sym-237807"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetActorFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ActorUtilities.cpp, строка 40 · function

```
AActor * UE::Editor::DataStorage::Operations::Utilities::GetActorFromRow(const ICoreProvider & Storage,RowHandle Row)
```

AST · строки 40–56

```
42 Если (!Storage.HasColumns<FTypedElementActorTag>(Row))
44   Возвращает nullptr
47 Объявляет — const FTypedElementUObjectColumn* Column = Storage.GetColumn<FTypedElementUObjectColumn>(Row);
48 Если (!Column)
50   Возвращает nullptr
53 Объявляет — constexpr bool bEvenIfPendingKill = true;
54 Объявляет — UObject* Object = Column->Object.Get(bEvenIfPendingKill);
55 Возвращает CastChecked<AActor>(Object, ECastCheckedType::NullAllowed)
```

<a id="sym-237808"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetLevel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ActorUtilities.cpp, строка 58 · function

```
ULevel * UE::Editor::DataStorage::Operations::Utilities::GetTargetLevel(const ICoreProvider & Storage,RowHandle TargetRow)
```

AST · строки 58–96

```
60 Если (TargetRow == InvalidRowHandle)
62   Возвращает nullptr
65 Если (const FTypedElementLevelColumn* LevelColumn = Storage.GetColumn<FTypedElementLevelColumn>(TargetRow))
67   Если (ULevel* Level = LevelColumn->Level.Get())
69     Возвращает Level
73 Если (Storage.HasColumns<FLevelTag>(TargetRow))
75   Если (const FTypedElementUObjectColumn* ObjectColumn = Storage.GetColumn<FTypedElementUObjectColumn>(TargetRow))
77     Если (ULevel* Level = Cast<ULevel>(ObjectColumn->Object))
79       Возвращает Level
84 Если (Storage.HasColumns<FWorldTag>(TargetRow))
86   Если (const FTypedElementWorldColumn* WorldColumn = Storage.GetColumn<FTypedElementWorldColumn>(TargetRow))
88     Если (UWorld* World = WorldColumn->World.Get())
90       Возвращает World->PersistentLevel
95 Возвращает nullptr
```

<a id="sym-237809"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ActorUtilities.cpp, строка 98 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevel(FActorLevelPair & OutResult,const ICoreProvider & Storage,RowHandle InputRow,FText * OutError)
```

AST · строки 98–102

```
100 Объявляет — UObject* TargetObject = GetTargetObject(Storage, InputRow, OutError);
101 Возвращает TargetObject && ActorUtilities_Private::GetTargetActorOrLevel(OutResult, TargetObject, OutError)
```

<a id="sym-237810"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevelWithAssetValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ActorUtilities.cpp, строка 104 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevelWithAssetValidation(FActorLevelPair & OutResult,const ICoreProvider & Storage,RowHandle InputRow,const FAssetData & AssetData,FText * OutError)
```

AST · строки 104–109

```
107 Объявляет — UObject* TargetObject = GetTargetObjectWithAssetValidation(Storage, InputRow, AssetData, OutError);
108 Возвращает TargetObject && ActorUtilities_Private::GetTargetActorOrLevel(OutResult, TargetObject, OutError)
```

<a id="sym-237811"></a>

## UE::Editor::DataStorage::Operations::Utilities::AssetUtilities_Private::IsLevelEditorWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 21 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::AssetUtilities_Private::IsLevelEditorWorld(TNotNull<const UWorld * > World)
```

AST · строки 21–31

```
23 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor"))
25   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor())
27     Возвращает LevelEditor->GetWorld() == World
30 Возвращает false
```

<a id="sym-237812"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetClass

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 34 · function

```
UClass * UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetClass(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 34–39

```
36 Объявляет — RowHandle SourceRow = GetSourceRow(Storage, InputRow);
37 Объявляет — const FAssetClassColumn* Column = Storage.GetColumn<FAssetClassColumn>(SourceRow);
38 Возвращает Column ? LoadObject<UClass>(nullptr, *Column->ClassPath.ToString()) : nullptr
```

<a id="sym-237813"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 41 · function

```
const FAssetData * UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetData(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 41–46

```
43 Объявляет — RowHandle SourceRow = GetSourceRow(Storage, InputRow);
44 Объявляет — const FAssetDataColumn_Experimental* Column = Storage.GetColumn<FAssetDataColumn_Experimental>(SourceRow);
45 Возвращает Column ? &Column->AssetData : nullptr
```

<a id="sym-237814"></a>

## UE::Editor::DataStorage::Operations::Utilities::AssetDataPassesFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 48 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::AssetDataPassesFilter(TNotNull<const UObject * > TargetObject,const FAssetData & AssetData,FText * OutError)
```

AST · строки 48–74

```
50 Если (!GEditor)
52   Возвращает true
55 Если (UWorld* World = TargetObject->GetWorld(); World && AssetUtilities_Private::IsLevelEditorWorld(World))
59   Если (ULevelEditorDragDropHandler* ViewportHandler = GEditor->GetLevelEditorDragDropHandler())
61     Объявляет — bool bResult = ViewportHandler->PreviewDropObjectsAtCoordinates(0, 0, World, nullptr, AssetData);
62     Если (OutError)
64       Записывает в *OutError значение ViewportHandler->GetPreviewDropHintText()
66     Возвращает bResult
70 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
71 Вызывает AssetReferenceFilterContext.AddReferencingAsset(TargetObject)
72 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext);
73 Возвращает !AssetReferenceFilter || AssetReferenceFilter->PassesFilter(AssetData, OutError)
```

<a id="sym-237815"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 76 · function

```
UObject * UE::Editor::DataStorage::Operations::Utilities::GetTargetObject(const ICoreProvider & Storage,RowHandle InputRow,FText * OutError)
```

AST · строки 76–94

```
78 Если (RowHandle TargetRow = GetDropTargetRow(Storage, InputRow); TargetRow != InvalidRowHandle)
80   Если (const FTypedElementUObjectColumn* Column = Storage.GetColumn<FTypedElementUObjectColumn>(TargetRow))
82     Если (UObject* Object = Column->Object.Get(); IsValid(Object))
84       Возвращает Object
89 Если (OutError)
91   Записывает в *OutError значение LOCTEXT("InvalidTarget", "Invalid target object.")
93 Возвращает nullptr
```

<a id="sym-237816"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetObjectWithAssetValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 96 · function

```
UObject * UE::Editor::DataStorage::Operations::Utilities::GetTargetObjectWithAssetValidation(const ICoreProvider & Storage,RowHandle InputRow,const FAssetData & AssetData,FText * OutError)
```

AST · строки 96–100

```
98 Объявляет — UObject* TargetObject = GetTargetObject(Storage, InputRow, OutError);
99 Возвращает (TargetObject && AssetDataPassesFilter(TargetObject, AssetData, OutError)) ? TargetObject : nullptr
```

<a id="sym-237817"></a>

## UE::Editor::DataStorage::Operations::Utilities::PrePlaceActorValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 102 · function

```
bool UE::Editor::DataStorage::Operations::Utilities::PrePlaceActorValidation(TNotNull<const UObject * > TargetObject,const FAssetData & AssetData)
```

AST · строки 102–120

```
104 Если (GEditor)
106   Если (UWorld* World = TargetObject->GetWorld(); World && AssetUtilities_Private::IsLevelEditorWorld(World))
109     Если (ULevelEditorDragDropHandler* ViewportHandler = GEditor->GetLevelEditorDragDropHandler())
111       Если (UObject* DroppedObject = AssetData.GetAsset())
113         Объявляет — TArray<AActor*> TempActors;
114         Возвращает ViewportHandler->PreDropObjectsAtCoordinates(0, 0, World, nullptr, { DroppedObject }, TempActors)
119 Возвращает true
```

<a id="sym-237818"></a>

## UE::Editor::DataStorage::Operations::Utilities::PostPlaceActorValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/AssetUtilities.cpp, строка 122 · function

```
void UE::Editor::DataStorage::Operations::Utilities::PostPlaceActorValidation(TNotNull<const UObject * > TargetObject,const FAssetData & AssetData)
```

AST · строки 122–138

```
124 Если (GEditor)
126   Если (UWorld* World = TargetObject->GetWorld(); World && AssetUtilities_Private::IsLevelEditorWorld(World))
129     Если (ULevelEditorDragDropHandler* ViewportHandler = GEditor->GetLevelEditorDragDropHandler())
131       Если (UObject* DroppedObject = AssetData.GetAsset())
133         Вызывает ViewportHandler->PostDropObjectsAtCoordinates(0, 0, World, nullptr, { DroppedObject })
```

<a id="sym-237819"></a>

## UE::Editor::DataStorage::Operations::ReparentActor_Private::Probe

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentActor.cpp, строка 21 · function

```
bool UE::Editor::DataStorage::Operations::ReparentActor_Private::Probe(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 21–26

```
24 Объявляет — RowHandle SourceRow = Utilities::GetSourceRow(Storage, InputRow);
25 Возвращает Storage.HasColumns<FTypedElementActorTag>(SourceRow)
```

<a id="sym-237820"></a>

## UE::Editor::DataStorage::Operations::ReparentActor_Private::ReparentActorToFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentActor.cpp, строка 28 · function

```
TOptional<FResult> UE::Editor::DataStorage::Operations::ReparentActor_Private::ReparentActorToFolder(RowHandle SourceRow,AActor * SourceActor,const FFolder & TargetFolder,FText * OutDescription,bool bApply)
```

AST · строки 28–102

```
32 Объявляет — const FFolder SourceFolder = SourceActor->GetFolder();
33 Если (SourceFolder.GetRootObject() != TargetFolder.GetRootObject())
35   Если (OutDescription)
37     Записывает в *OutDescription значение LOCTEXT("DifferentRoot", "Cannot move actor to a folder in a different level.")
39   Возвращает {}
43 Если (SourceFolder == TargetFolder)
45   Если (SourceActor->GetSceneOutlinerParent() != nullptr)
47     Если (!bApply)
49       Если (OutDescription)
51         Записывает в *OutDescription значение (TargetFolder.GetPath() == NAME_None) ? FText::Format(LOCTEXT("DescriptionMoveToWorldRoot", "Move '{0}' to world root."), FText::FromString(SourceActor->GetActorLabel())) : FText::Format(LOCTEXT("DescriptionMoveToFolder", "Move '{0}' to '{1}'."), FText::FromString(SourceActor->GetActorLabel()), FText::FromName(TargetFolder.GetLeafName()))
58       Возвращает FResult()
61     Вызывает SourceActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
63     Объявляет — FResult Result;
64     Вызывает Result.Changed.Add(SourceRow)
65     Возвращает Result
68   Если (OutDescription)
70     Записывает в *OutDescription значение (TargetFolder.GetPath() == NAME_None) ? LOCTEXT("AlreadyAtWorldRoot", "Actor is already at world root.") : LOCTEXT("AlreadyInFolder", "Actor is already in this folder.")
74   Возвращает {}
77 Если (!bApply)
79   Если (OutDescription)
81     Записывает в *OutDescription значение (TargetFolder.GetPath() == NAME_None) ? FText::Format(LOCTEXT("DescriptionMoveToWorldRoot", "Move '{0}' to world root."), FText::FromString(SourceActor->GetActorLabel())) : FText::Format(LOCTEXT("DescriptionMoveToFolder", "Move '{0}' to '{1}'."), FText::FromString(SourceActor->GetActorLabel()), FText::FromName(TargetFolder.GetLeafName()))
88   Возвращает FResult()
92 Если (SourceActor->GetSceneOutlinerParent() != nullptr)
94   Вызывает SourceActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
97 Вызывает SourceActor->SetFolderPath(TargetFolder.GetPath())
99 Объявляет — FResult Result;
100 Вызывает Result.Changed.Add(SourceRow)
101 Возвращает Result
```

<a id="sym-237821"></a>

## UE::Editor::DataStorage::Operations::ReparentActor_Private::ReparentActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentActor.cpp, строка 104 · function

```
TOptional<FResult> UE::Editor::DataStorage::Operations::ReparentActor_Private::ReparentActor(ICoreProvider & Storage,RowHandle InputRow,bool bApply)
```

AST · строки 104–215

```
106 Объявляет — FText* OutDescription = Utilities::GetDescriptionPtr(Storage, InputRow);
108 Объявляет — RowHandle SourceRow = Utilities::GetSourceRow(Storage, InputRow);
109 Объявляет — AActor* SourceActor = Utilities::GetActorFromRow(Storage, SourceRow);
110 Если (!SourceActor)
112   Если (OutDescription)
114     Записывает в *OutDescription значение LOCTEXT("SourceInvalid", "Source is not a valid actor.")
116   Возвращает {}
119 Объявляет — const RowHandle TargetRow = Utilities::GetDropTargetRow(Storage, InputRow);
121 Если (ULevel* TargetLevel = Utilities::GetTargetLevel(Storage, TargetRow))
123   Если (TargetLevel != SourceActor->GetLevel())
125     Если (OutDescription)
127       Записывает в *OutDescription значение LOCTEXT("SwitchingLevelsUnsupported", "Switching levels is unsupported.")
129     Возвращает {}
134 Если (const FFolderCompatibilityColumn* FolderColumn = Storage.GetColumn<FFolderCompatibilityColumn>(TargetRow))
136   Возвращает ReparentActorToFolder(SourceRow, SourceActor, FolderColumn->Folder, OutDescription, bApply)
140 Если (Storage.HasColumns<FWorldTag>(TargetRow))
142   Объявляет — const FTypedElementWorldColumn* WorldColumn = Storage.GetColumn<FTypedElementWorldColumn>(TargetRow);
143   Объявляет — UWorld* TargetWorld = WorldColumn ? WorldColumn->World.Get() : nullptr;
144   Если (!TargetWorld)
146     Если (OutDescription)
148       Записывает в *OutDescription значение LOCTEXT("TargetInvalid", "Actor cannot be placed on this target.")
150     Возвращает {}
152   Возвращает ReparentActorToFolder(SourceRow, SourceActor, FFolder::GetWorldRootFolder(TargetWorld), OutDescription, bApply)
155 Объявляет — Utilities::FActorLevelPair Target;
156 Если (!Utilities::GetTargetActorOrLevel(Target, Storage, InputRow, OutDescription))
158   Возвращает {}
162 Объявляет — AActor* CurrentParent = SourceActor->GetAttachParentActor();
163 Объявляет — const bool bWouldReparent = (Target.Actor != nullptr) && (Target.Actor != CurrentParent);
164 Если (bWouldReparent && !GEditor->CanParentActors(Target.Actor, SourceActor, OutDescription))
166   Возвращает {}
171 Если (Target.Actor != nullptr && !bWouldReparent)
173   Если (OutDescription)
175     Записывает в *OutDescription значение FText::Format(LOCTEXT("AlreadyAttached", "Actor is already attached to '{0}'."), FText::FromString(Target.Actor->GetActorLabel()))
178   Возвращает {}
181 Если (!bApply)
183   Если (OutDescription)
185     Записывает в *OutDescription значение bWouldReparent ? FText::Format(LOCTEXT("DescriptionReparent", "Reparent '{0}' to '{1}'."), FText::FromString(SourceActor->GetActorLabel()), FText::FromString(Target.Actor->GetActorLabel())) : FText::Format(LOCTEXT("DescriptionMove", "Move '{0}'."), FText::FromString(SourceActor->GetActorLabel()))
192   Возвращает FResult()
195 Если (bWouldReparent)
197   Если (Target.Actor)
199     Вызывает GEditor->ParentActors(Target.Actor, SourceActor, NAME_None)
201   Иначе
203     Вызывает SourceActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
207 Если (const FDropTransformColumn* Column = Storage.GetColumn<FDropTransformColumn>(InputRow))
209   Вызывает SourceActor->SetActorTransform(Column->Value)
212 Объявляет — FResult Result;
213 Вызывает Result.Changed.Add(SourceRow)
214 Возвращает Result
```

<a id="sym-237822"></a>

## UE::Editor::DataStorage::Operations::ReparentActor_Private::Test

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentActor.cpp, строка 217 · function

```
bool UE::Editor::DataStorage::Operations::ReparentActor_Private::Test(ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 217–220

```
219 Возвращает ReparentActor(Storage, InputRow, false).IsSet()
```

<a id="sym-237823"></a>

## UE::Editor::DataStorage::Operations::ReparentActor_Private::Apply

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentActor.cpp, строка 222 · function

```
TOptional<FResult> UE::Editor::DataStorage::Operations::ReparentActor_Private::Apply(ICoreProvider & Storage,RowHandle InputRow)
```

Возвращает результат ReparentActor с аргументами Storage, InputRow, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает ReparentActor(Storage, InputRow, true)
```

<a id="sym-237824"></a>

## UE::Editor::DataStorage::Operations::RegisterReparentActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentActor.cpp, строка 228 · function

```
void UE::Editor::DataStorage::Operations::RegisterReparentActor(ICoreProvider & Storage)
```

AST · строки 228–239

```
230 Если (UDropOperationSystem* DropOperations = Storage.FindFactory<UDropOperationSystem>())
232   Вызывает DropOperations->AddOperation( FName("ReparentActor"), ReparentActor_Private::Apply, ReparentActor_Private::Test, ReparentActor_Private::Probe )
```

<a id="sym-237825"></a>

## UE::Editor::DataStorage::Operations::ReparentFolder_Private::Probe

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentFolder.cpp, строка 25 · function

```
bool UE::Editor::DataStorage::Operations::ReparentFolder_Private::Probe(const ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 25–30

```
28 Объявляет — RowHandle SourceRow = Utilities::GetSourceRow(Storage, InputRow);
29 Возвращает Storage.HasColumns<FFolderTag>(SourceRow)
```

<a id="sym-237826"></a>

## UE::Editor::DataStorage::Operations::ReparentFolder_Private::ReparentFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentFolder.cpp, строка 32 · function

```
TOptional<FResult> UE::Editor::DataStorage::Operations::ReparentFolder_Private::ReparentFolder(ICoreProvider & Storage,RowHandle InputRow,bool bApply)
```

AST · строки 32–175

```
34 Объявляет — FText* OutDescription = Utilities::GetDescriptionPtr(Storage, InputRow);
36 Объявляет — RowHandle SourceRow = Utilities::GetSourceRow(Storage, InputRow);
37 Объявляет — const FFolderCompatibilityColumn* SourceFolderColumn = Storage.GetColumn<FFolderCompatibilityColumn>(SourceRow);
38 Если (!SourceFolderColumn)
40   Если (OutDescription)
42     Записывает в *OutDescription значение LOCTEXT("SourceInvalid", "Source is not a valid folder.")
44   Возвращает {}
47 Объявляет — FFolder SourceFolder = SourceFolderColumn->Folder;
48 Объявляет — ULevel* SourceLevel = SourceFolder.GetRootObjectAssociatedLevel();
49 Объявляет — UWorld* World = SourceLevel ? SourceLevel->GetWorld() : nullptr;
50 Если (!World)
52   Если (OutDescription)
54     Записывает в *OutDescription значение LOCTEXT("NoWorld", "Could not determine world for folder.")
56   Возвращает {}
59 Объявляет — RowHandle TargetRow = Utilities::GetDropTargetRow(Storage, InputRow);
61 Объявляет — FFolder TargetFolder;
62 Если (const FFolderCompatibilityColumn* TargetFolderColumn = Storage.GetColumn<FFolderCompatibilityColumn>(TargetRow))
64   Записывает в TargetFolder значение TargetFolderColumn->Folder
67 Иначе
67   Если (Storage.HasColumns<FWorldTag>(TargetRow))
69     Если (const FTypedElementWorldColumn* WorldColumn = Storage.GetColumn<FTypedElementWorldColumn>(TargetRow))
71       Если (UWorld* TargetWorld = WorldColumn->World.Get())
73         Записывает в TargetFolder значение FFolder::GetWorldRootFolder(TargetWorld)
78 Если (!TargetFolder.IsValid())
80   Если (OutDescription)
82     Записывает в *OutDescription значение LOCTEXT("TargetUnsupported", "Folders can only be parented to other folders or the world root.")
84   Возвращает {}
87 Объявляет — ULevel* TargetLevel = Utilities::GetTargetLevel(Storage, TargetRow);
88 Если (!TargetLevel)
90   Записывает в TargetLevel значение TargetFolder.GetRootObjectAssociatedLevel()
92 Объявляет — ULevel* ResolvedSourceLevel = nullptr;
93 Если (const FTypedElementLevelColumn* SourceLevelColumn = Storage.GetColumn<FTypedElementLevelColumn>(SourceRow))
95   Записывает в ResolvedSourceLevel значение SourceLevelColumn->Level.Get()
97 Если (!ResolvedSourceLevel)
99   Записывает в ResolvedSourceLevel значение SourceLevel
101 Если (ResolvedSourceLevel && TargetLevel && ResolvedSourceLevel != TargetLevel)
103   Если (OutDescription)
105     Записывает в *OutDescription значение LOCTEXT("DifferentLevel", "Cannot move a folder to a different level.")
107   Возвращает {}
111 Если (SourceFolder.GetRootObject() != TargetFolder.GetRootObject())
113   Если (OutDescription)
115     Записывает в *OutDescription значение LOCTEXT("DifferentRoot", "Cannot move a folder to a different root.")
117   Возвращает {}
121 Если (TargetFolder == SourceFolder)
123   Если (OutDescription)
125     Записывает в *OutDescription значение LOCTEXT("Itself", "Cannot move a folder into itself.")
127   Возвращает {}
129 Если (TargetFolder.IsChildOf(SourceFolder))
131   Если (OutDescription)
133     Записывает в *OutDescription значение LOCTEXT("CyclicDrop", "Cannot move a folder into one of its children.")
135   Возвращает {}
139 Если (SourceFolder.GetParent() == TargetFolder)
141   Если (OutDescription)
143     Записывает в *OutDescription значение LOCTEXT("AlreadyParented", "Folder is already at this location.")
145   Возвращает {}
148 Если (!bApply)
150   Если (OutDescription)
152     Если (TargetFolder.GetPath() == NAME_None)
154       Записывает в *OutDescription значение FText::Format( LOCTEXT("MoveToWorldRoot", "Move '{0}' to world root."), FText::FromName(SourceFolder.GetLeafName()))
158     Иначе
160       Записывает в *OutDescription значение FText::Format( LOCTEXT("Description", "Move '{0}' to '{1}'."), FText::FromName(SourceFolder.GetLeafName()), FText::FromName(TargetFolder.GetLeafName()))
166   Возвращает FResult()
169 Объявляет — const FFolder NewPath = FActorFolders::Get().GetFolderName(*World, TargetFolder, SourceFolder.GetLeafName());
170 Вызывает FActorFolders::Get().RenameFolderInWorld(*World, SourceFolder, NewPath)
172 Объявляет — FResult Result;
173 Вызывает Result.Changed.Add(SourceRow)
174 Возвращает Result
```

<a id="sym-237827"></a>

## UE::Editor::DataStorage::Operations::ReparentFolder_Private::Test

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentFolder.cpp, строка 177 · function

```
bool UE::Editor::DataStorage::Operations::ReparentFolder_Private::Test(ICoreProvider & Storage,RowHandle InputRow)
```

AST · строки 177–180

```
179 Возвращает ReparentFolder(Storage, InputRow, false).IsSet()
```

<a id="sym-237828"></a>

## UE::Editor::DataStorage::Operations::ReparentFolder_Private::Apply

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentFolder.cpp, строка 182 · function

```
TOptional<FResult> UE::Editor::DataStorage::Operations::ReparentFolder_Private::Apply(ICoreProvider & Storage,RowHandle InputRow)
```

Возвращает результат ReparentFolder с аргументами Storage, InputRow, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает ReparentFolder(Storage, InputRow, true)
```

<a id="sym-237829"></a>

## UE::Editor::DataStorage::Operations::RegisterReparentFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Operations/DragAndDrop/ReparentFolder.cpp, строка 189 · function

```
void UE::Editor::DataStorage::Operations::RegisterReparentFolder(ICoreProvider & Storage)
```

AST · строки 189–200

```
191 Если (UDropOperationSystem* DropOperations = Storage.FindFactory<UDropOperationSystem>())
193   Вызывает DropOperations->AddOperation( FName("ReparentFolder"), ReparentFolder_Private::Apply, ReparentFolder_Private::Test, ReparentFolder_Private::Probe )
```

<a id="sym-237830"></a>

## UE::Editor::Outliner::FRowMapNode::FRowMapNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 7 · function

```
UE::Editor::Outliner::FRowMapNode::FRowMapNode(TSharedPtr<IRowNode> InParent)
```

AST · строки 7–12

```
8 Инициализирует — : Parent(MoveTemp(InParent)) , CachedParentRevision(Parent->GetRevision())
11 Вызывает RefreshMap()
```

<a id="sym-237831"></a>

## UE::Editor::Outliner::FRowMapNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 14 · function

```
DataStorage::FRowHandleArrayView UE::Editor::Outliner::FRowMapNode::GetRows() const
```

Возвращает результат Parent->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Parent->GetRows()
```

<a id="sym-237832"></a>

## UE::Editor::Outliner::FRowMapNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 19 · function

```
DataStorage::FRowHandleArray & UE::Editor::Outliner::FRowMapNode::GetMutableRows()
```

Возвращает результат Parent->GetMutableRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–22

```
21 Возвращает Parent->GetMutableRows()
```

<a id="sym-237833"></a>

## UE::Editor::Outliner::FRowMapNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 24 · function

```
DataStorage::QueryStack::INode::RevisionId UE::Editor::Outliner::FRowMapNode::GetRevision() const
```

AST · строки 24–27

```
26 Возвращает Revision
```

<a id="sym-237834"></a>

## UE::Editor::Outliner::FRowMapNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 29 · function

```
void UE::Editor::Outliner::FRowMapNode::Update(FTimespan AllottedTime)
```

AST · строки 29–37

```
31 Если (Parent->GetRevision() != CachedParentRevision)
33   Вызывает RefreshMap()
34   Записывает в CachedParentRevision значение Parent->GetRevision()
35   Операция — Revision++
```

<a id="sym-237835"></a>

## UE::Editor::Outliner::FRowMapNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 39 · function

```
void UE::Editor::Outliner::FRowMapNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Callback(Parent)
```

<a id="sym-237836"></a>

## UE::Editor::Outliner::FRowMapNode::GetRowIndex

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 44 · function

```
int32 UE::Editor::Outliner::FRowMapNode::GetRowIndex(DataStorage::RowHandle Row) const
```

AST · строки 44–52

```
46 Если (const int32* Index = RowMap.Find(Row))
48   Возвращает *Index
51 Возвращает INDEX_NONE
```

<a id="sym-237837"></a>

## UE::Editor::Outliner::FRowMapNode::RefreshMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.cpp, строка 54 · function

```
void UE::Editor::Outliner::FRowMapNode::RefreshMap()
```

AST · строки 54–63

```
56 Вызывает RowMap.Empty()
58 Объявляет — DataStorage::FRowHandleArrayView ParentRows = Parent->GetRows();
59 Цикл — for (int32 Index = 0; Index < ParentRows.Num(); ++Index)
61   Вызывает RowMap.Emplace(ParentRows[Index], Index)
```

<a id="sym-237838"></a>

## UE::Editor::Outliner::FRowMapNode::FRowMapNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 16 · prototype

```
UE::Editor::Outliner::FRowMapNode::FRowMapNode(TSharedPtr<IRowNode> InParent)
```

[Разбор связанной реализации](symbols-0238.md#sym-237830)

<a id="sym-237839"></a>

## UE::Editor::Outliner::FRowMapNode::~FRowMapNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 18 · prototype

```
UE::Editor::Outliner::FRowMapNode::~FRowMapNode()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-237840"></a>

## UE::Editor::Outliner::FRowMapNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 19 · prototype

```
DataStorage::FRowHandleArrayView UE::Editor::Outliner::FRowMapNode::GetRows() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237831)

<a id="sym-237841"></a>

## UE::Editor::Outliner::FRowMapNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 20 · prototype

```
DataStorage::FRowHandleArray & UE::Editor::Outliner::FRowMapNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0238.md#sym-237832)

<a id="sym-237842"></a>

## UE::Editor::Outliner::FRowMapNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 21 · prototype

```
RevisionId UE::Editor::Outliner::FRowMapNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237833)

<a id="sym-237843"></a>

## UE::Editor::Outliner::FRowMapNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 22 · prototype

```
void UE::Editor::Outliner::FRowMapNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0238.md#sym-237835)

<a id="sym-237844"></a>

## UE::Editor::Outliner::FRowMapNode::GetRowIndex

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 25 · prototype

```
int32 UE::Editor::Outliner::FRowMapNode::GetRowIndex(DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237836)

Комментарий исходника

```
Look up the index of the given row in the parent node. INDEX_NONE if not found
```

<a id="sym-237845"></a>

## UE::Editor::Outliner::FRowMapNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 28 · prototype

```
void UE::Editor::Outliner::FRowMapNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0238.md#sym-237834)

<a id="sym-237846"></a>

## UE::Editor::Outliner::FRowMapNode::RefreshMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/RowMapNode.h, строка 29 · prototype

```
void UE::Editor::Outliner::FRowMapNode::RefreshMap()
```

[Разбор связанной реализации](symbols-0238.md#sym-237837)

<a id="sym-237847"></a>

## UE::Editor::DataStorage::BuildNaturalSortKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Sorting/NaturalSortKey.cpp, строка 25 · function

```
FString UE::Editor::DataStorage::BuildNaturalSortKey(FStringView Label)
```

AST · строки 25–105

```
27 Объявляет — using namespace Private;
29 Объявляет — FString Key;
30 Вызывает Key.Reserve(Label.Len() + DigitRunEncodeOverhead)
32 Объявляет — int32 Index = 0;
33 Цикл с условием — while (Index < Label.Len())
35   Объявляет — const TCHAR Char = Label[Index];
37   Если (Char == TEXT('_'))
39     Операция — ++Index
40     Переходит к следующей итерации — continue;
43   Если (FChar::IsDigit(Char))
45     Объявляет — const int32 RunStart = Index;
46     Цикл с условием — while (Index < Label.Len() && FChar::IsDigit(Label[Index]))
48       Операция — ++Index
53     Объявляет — int32 SignificantStart = RunStart;
54     Цикл с условием — while (SignificantStart < Index - 1 && Label[SignificantStart] == TEXT('0'))
56       Операция — ++SignificantStart
59     Объявляет — const int32 SignificantLen = FMath::Min(Index - SignificantStart, DigitLengthMax);
60     Объявляет — const int32 LeadingZeros = FMath::Min(SignificantStart - RunStart, DigitLengthMax);
67     Объявляет — const TCHAR Header[3] = { NaturalSortDigitSentinel, static_cast<TCHAR>((SignificantLen >> 8) & 0xFF), static_cast<TCHAR>(SignificantLen & 0xFF), };
73     Вызывает Key.AppendChars(Header, UE_ARRAY_COUNT(Header))
74     Вызывает Key.AppendChars(Label.GetData() + SignificantStart, Index - SignificantStart)
77     Объявляет — const TCHAR Trailer[2] = { static_cast<TCHAR>((LeadingZeros >> 8) & 0xFF), static_cast<TCHAR>(LeadingZeros & 0xFF), };
82     Вызывает Key.AppendChars(Trailer, UE_ARRAY_COUNT(Trailer))
83     Переходит к следующей итерации — continue;
86   Вызывает Key.AppendChar(FChar::ToLower(Char))
87   Операция — ++Index
100 Объявляет — const TCHAR Separator = static_cast<TCHAR>(0x00);
101 Вызывает Key.AppendChars(&Separator, 1)
102 Вызывает Key.AppendChars(Label.GetData(), Label.Len())
104 Возвращает Key
```

<a id="sym-237848"></a>

## UE::Editor::DataStorage::CompareNaturalSortKeys

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Sorting/NaturalSortKey.cpp, строка 107 · function

```
int32 UE::Editor::DataStorage::CompareNaturalSortKeys(FStringView A,FStringView B)
```

AST · строки 107–118

```
109 Объявляет — const int32 MinLen = FMath::Min(A.Len(), B.Len());
110 Цикл — for (int32 Index = 0; Index < MinLen; ++Index)
112   Если (A[Index] != B[Index])
114     Возвращает static_cast<int32>(A[Index]) - static_cast<int32>(B[Index])
117 Возвращает A.Len() - B.Len()
```

<a id="sym-237849"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumnInitParams::FTedsOutlinerUiColumnInitParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 18 · function

```
UE::Editor::Outliner::FTedsOutlinerUiColumnInitParams::FTedsOutlinerUiColumnInitParams(const DataStorage::FMetaData & InMetaData,DataStorage::ICoreProvider & InStorage,DataStorage::IUiProvider & InStorageUi,DataStorage::ICompatibilityProvider & InStorageCompatibility)
```

AST · строки 18–25

```
20 Инициализирует — : MetaData(InMetaData) , Storage(InStorage) , StorageUi(InStorageUi) , StorageCompatibility(InStorageCompatibility)
24 Пустое тело функции.
```

<a id="sym-237850"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::FTedsOutlinerUiColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 27 · function

```
UE::Editor::Outliner::FTedsOutlinerUiColumn::FTedsOutlinerUiColumn(FTedsOutlinerUiColumnInitParams & InitParams)
```

AST · строки 27–55

```
28 Инициализирует — : Storage(InitParams.Storage) , StorageUi(InitParams.StorageUi) , StorageCompatibility(InitParams.StorageCompatibility) , MetaData(InitParams.MetaData) , NameId(InitParams.NameId) , FallbackColumn(InitParams.FallbackColumn) , OwningOutliner(InitParams.OwningOutliner) , TedsOutlinerImpl(InitParams.TedsOutlinerImpl) , Dealiaser(InitParams.Dealiaser) , bHybridMode(InitParams.bHybridMode)
39 Вызывает MetaData.AddOrSetMutableData(TEXT("Name"), NameId.ToString())
41 Объявляет — using namespace UE::Editor::DataStorage;
43 Записывает в TableViewerColumnImpl значение MakeUnique<FTedsTableViewerColumn>(NameId, InitParams.CellWidgetConstructor, InitParams.ColumnTypes, InitParams.HeaderWidgetConstructor, MetaData)
46 Вызывает TableViewerColumnImpl->SetIsRowVisibleDelegate( FTedsTableViewerColumn::FIsRowVisible::CreateRaw(this, &FTedsOutlinerUiColumn::IsRowVisible) )
51 Если (!bHybridMode)
53   Вызывает TableViewerColumnImpl->SetSortDelegates(InitParams.SortDelegates)
```

<a id="sym-237851"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::GetColumnID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 57 · function

```
FName UE::Editor::Outliner::FTedsOutlinerUiColumn::GetColumnID()
```

AST · строки 57–60

```
59 Возвращает NameId
```

<a id="sym-237852"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 62 · function

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::Tick(double InCurrentTime,float InDeltaTime)
```

AST · строки 62–69

```
64 Вызывает TableViewerColumnImpl->Tick()
65 Если (FallbackColumn)
67   Вызывает FallbackColumn->Tick(InCurrentTime, InDeltaTime)
```

<a id="sym-237853"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::IsRowVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 71 · function

```
bool UE::Editor::Outliner::FTedsOutlinerUiColumn::IsRowVisible(const UE::Editor::DataStorage::RowHandle InRowHandle) const
```

AST · строки 71–85

```
73 Объявляет — TSharedPtr<ISceneOutliner> OutlinerPinned = OwningOutliner.Pin();
75 Если (!OutlinerPinned)
77   Возвращает false
81 Объявляет — FSceneOutlinerTreeItemPtr Item = Helpers::GetTreeItemFromRowHandle(&Storage, OutlinerPinned.ToSharedRef(), InRowHandle);
84 Возвращает OutlinerPinned->GetTree().IsItemVisible(Item)
```

<a id="sym-237854"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructHeaderRowColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 87 · function

```
SHeaderRow::FColumn::FArguments UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructHeaderRowColumn()
```

Возвращает результат TableViewerColumnImpl->ConstructHeaderRowColumn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает TableViewerColumnImpl->ConstructHeaderRowColumn()
```

<a id="sym-237855"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::SortItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 93 · function

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 93–103

```
95 Если (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin(); TedsOutlinerImplPin && !bHybridMode)
97   Вызывает TedsOutlinerImplPin->SortItems(RootItems, SortMode)
99 Иначе
99   Если (FallbackColumn)
101     Вызывает FallbackColumn->SortItems(RootItems, SortMode)
```

<a id="sym-237856"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::SupportsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 105 · function

```
bool UE::Editor::Outliner::FTedsOutlinerUiColumn::SupportsSorting() const
```

AST · строки 105–113

```
107 Если (!bHybridMode && TableViewerColumnImpl->HasSortInfo())
109   Возвращает true
112 Возвращает FallbackColumn ? FallbackColumn->SupportsSorting() : false
```

<a id="sym-237857"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::OnSortRequested

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 115 · function

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::OnSortRequested(const EColumnSortPriority::Type SortPriority,const EColumnSortMode::Type InSortMode)
```

AST · строки 115–121

```
117 Если (!bHybridMode)
119   Вызывает TableViewerColumnImpl->OnSortCallback(SortPriority, TableViewerColumnImpl->GetColumnName(), InSortMode)
```

<a id="sym-237858"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::IsSortReady

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 123 · function

```
bool UE::Editor::Outliner::FTedsOutlinerUiColumn::IsSortReady()
```

AST · строки 123–126

```
125 Возвращает !bHybridMode && TedsOutlinerImpl.IsValid() ? !TedsOutlinerImpl.Pin()->IsSorting() : true
```

<a id="sym-237859"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 128 · function

```
const TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 128–175

```
130 Объявляет — using namespace UE::Editor::DataStorage;
132 Объявляет — RowHandle TargetRowHandle = InvalidRowHandle;
134 Объявляет — TSharedPtr<SWidget> RowWidget;
136 Если (const FTedsOutlinerTreeItem* TedsItem = TreeItem->CastTo<FTedsOutlinerTreeItem>())
138   Записывает в TargetRowHandle значение TedsItem->GetRowHandle()
141 Иначе
141   Если (const FActorTreeItem* ActorItem = TreeItem->CastTo<FActorTreeItem>())
143     Если (AActor* Actor = ActorItem->Actor.Get())
145       Записывает в TargetRowHandle значение StorageCompatibility.FindRowWithCompatibleObject(Actor)
148   Иначе
148     Если (FallbackColumn)
150       Записывает в RowWidget значение FallbackColumn->ConstructRowWidget(TreeItem, Row)
153 Если (Storage.IsRowAssigned(TargetRowHandle))
155   Записывает в RowWidget значение TableViewerColumnImpl->ConstructRowWidget(TargetRowHandle, [this](ICoreProvider& DataStorage, const RowHandle& WidgetRow) { DataStorage.AddColumn(WidgetRow, FSceneOutlinerColumn{ .Outliner = OwningOutliner }); // Parent the cell widget row to the outliner's table viewer row so helpers walking the widget hierarchy can locate FTableViewerTag. if (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin()) { const FHierarchyHandle WidgetHierarchy = DataStorage.FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName()); DataStorage.SetParentRow(WidgetHierarchy, WidgetRow, TedsOutlinerImplPin->GetOutlinerRowHandle()); } })
169 Если (RowWidget)
171   Возвращает RowWidget.ToSharedRef()
174 Возвращает SNullWidget::NullWidget
```

<a id="sym-237860"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructRowWidget::__anona7dbc4d30102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 157 · function

```
UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructRowWidget::__anona7dbc4d30102(ICoreProvider& DataStorage, const RowHandle& WidgetRow)
```

Лямбда AST · строки 157–166

```
156 Захват лямбды — [this]
158 Вызывает DataStorage.AddColumn(WidgetRow, FSceneOutlinerColumn{ .Outliner = OwningOutliner })
161 Если (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
163   Объявляет — const FHierarchyHandle WidgetHierarchy = DataStorage.FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName());
164   Вызывает DataStorage.SetParentRow(WidgetHierarchy, WidgetRow, TedsOutlinerImplPin->GetOutlinerRowHandle())
```

<a id="sym-237861"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::PopulateSearchStrings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.cpp, строка 177 · function

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 177–193

```
179 Объявляет — using namespace UE::Editor::DataStorage;
181 Если (!bHybridMode)
183   Если (const FTedsOutlinerTreeItem* OutlinerTreeItem = Item.CastTo<FTedsOutlinerTreeItem>())
185     Объявляет — const RowHandle RowHandle = OutlinerTreeItem->GetRowHandle();
186     Вызывает TableViewerColumnImpl->OnGetSearchStringCallback(RowHandle, OutSearchStrings)
189 Иначе
189   Если (FallbackColumn)
191     Вызывает FallbackColumn->PopulateSearchStrings(Item, OutSearchStrings)
```

<a id="sym-237862"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumnInitParams::FTedsOutlinerUiColumnInitParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 17 · prototype

```
UE::Editor::Outliner::FTedsOutlinerUiColumnInitParams::FTedsOutlinerUiColumnInitParams(const DataStorage::FMetaData & InMetaData,DataStorage::ICoreProvider & InStorage,DataStorage::IUiProvider & InStorageUi,DataStorage::ICompatibilityProvider & InStorageCompatibility)
```

[Разбор связанной реализации](symbols-0238.md#sym-237849)

<a id="sym-237863"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::FTedsOutlinerUiColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 53 · prototype

```
UE::Editor::Outliner::FTedsOutlinerUiColumn::FTedsOutlinerUiColumn(FTedsOutlinerUiColumnInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0238.md#sym-237850)

<a id="sym-237864"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::GetColumnID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 55 · prototype

```
FName UE::Editor::Outliner::FTedsOutlinerUiColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-0238.md#sym-237851)

<a id="sym-237865"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 57 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::Tick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0238.md#sym-237852)

<a id="sym-237866"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructHeaderRowColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 58 · prototype

```
SHeaderRow::FColumn::FArguments UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0238.md#sym-237854)

<a id="sym-237867"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::SortItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 59 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237855)

<a id="sym-237868"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::SupportsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 60 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerUiColumn::SupportsSorting() const
```

[Разбор связанной реализации](symbols-0238.md#sym-237856)

<a id="sym-237869"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::OnSortRequested

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 61 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::OnSortRequested(const EColumnSortPriority::Type SortPriority,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0238.md#sym-237857)

<a id="sym-237870"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::IsSortReady

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 62 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerUiColumn::IsSortReady()
```

[Разбор связанной реализации](symbols-0238.md#sym-237858)

<a id="sym-237871"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 63 · prototype

```
const TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerUiColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0238.md#sym-237859)

<a id="sym-237872"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::PopulateSearchStrings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 64 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerUiColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237861)

<a id="sym-237873"></a>

## UE::Editor::Outliner::FTedsOutlinerUiColumn::IsRowVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerColumn.h, строка 66 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerUiColumn::IsRowVisible(const DataStorage::RowHandle InRowHandle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-237874"></a>

## UE::Editor::Outliner::Helpers::Private::GetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 47 · function

```
RowHandle UE::Editor::Outliner::Helpers::Private::GetRow(const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 47–57

```
49 Если (Item.IsValid())
51   Если (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
53     Возвращает TedsItem->GetRowHandle()
56 Возвращает InvalidRowHandle
```

<a id="sym-237875"></a>

## UE::Editor::Outliner::Helpers::Private::FTedsSelection::FTedsSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 61 · function

```
UE::Editor::Outliner::Helpers::Private::FTedsSelection::FTedsSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 61–64

```
62 Инициализирует — : Items(InItems)
63 Пустое тело функции.
```

<a id="sym-237876"></a>

## UE::Editor::Outliner::Helpers::Private::FTedsSelection::Num

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 66 · function

```
int32 UE::Editor::Outliner::Helpers::Private::FTedsSelection::Num() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Items.Num()
```

<a id="sym-237877"></a>

## UE::Editor::Outliner::Helpers::Private::FTedsSelection::GetItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 72 · function

```
const TArray<FSceneOutlinerTreeItemPtr> & UE::Editor::Outliner::Helpers::Private::FTedsSelection::GetItems() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Items
```

<a id="sym-237878"></a>

## UE::Editor::Outliner::Helpers::Private::FTedsSelection::Count

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 77 · function

```
int32 UE::Editor::Outliner::Helpers::Private::FTedsSelection::Count(TFunctionRef<bool (RowHandle)> Predicate) const
```

AST · строки 77–88

```
79 Объявляет — int32 NumMatching = 0;
80 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : Items)
82   Если (const RowHandle Row = GetRow(Item); Row != InvalidRowHandle && Predicate(Row))
84     Операция — ++NumMatching
87 Возвращает NumMatching
```

<a id="sym-237879"></a>

## UE::Editor::Outliner::Helpers::Private::FTedsSelection::ForEach

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 90 · function

```
void UE::Editor::Outliner::Helpers::Private::FTedsSelection::ForEach(TFunctionRef<bool (RowHandle)> Predicate,TFunctionRef<void (RowHandle,const FSceneOutlinerTreeItemPtr &)> Func) const
```

AST · строки 90–99

```
92 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : Items)
94   Если (const RowHandle Row = GetRow(Item); Row != InvalidRowHandle && Predicate(Row))
96     Вызывает Func(Row, Item)
```

<a id="sym-237880"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 108 · function

```
void UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection(UToolMenu * InMenu,const FTedsSelection & Selection,ICoreProvider & Storage,TWeakPtr<SSceneOutliner> WeakOutliner,TWeakObjectPtr<UWorld> World)
```

AST · строки 108–242

```
115 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Section");
116 Записывает в Section.Label значение LOCTEXT("HierarchySectionName", "Hierarchy")
118 Объявляет — auto IsFolderRow = [&Storage](RowHandle Row) { return Storage.HasColumns<FFolderCompatibilityColumn>(Row); };
123 Объявляет — const int32 NumFolders = Selection.Count(IsFolderRow);
124 Объявляет — const bool bSingleFolderSelected = (Selection.Num() == 1) && (NumFolders == 1);
125 Объявляет — const bool bAllAreFolders = (Selection.Num() > 0) && (NumFolders == Selection.Num());
127 Если (bSingleFolderSelected)
129   Объявляет — FSceneOutlinerTreeItemPtr SelectedFolder;
130   Вызывает Selection.ForEach(IsFolderRow, [&SelectedFolder](RowHandle, const FSceneOutlinerTreeItemPtr& Item) { SelectedFolder = Item; })
135   Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon");
138   Вызывает Section.AddMenuEntry( "CreateSubFolder", LOCTEXT("CreateSubFolder", "Create Sub Folder"), FText(), NewFolderIcon, FUIAction(FExecuteAction::CreateLambda([SelectedFolder, WeakOutliner, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } if (!World.IsValid()) { return; } if (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::CreateFolder(*Storage, *OutlinerPinned, *World, SelectedFolder); } })))
163   Вызывает Section.AddMenuEntry( "DuplicateFolderHierarchy", LOCTEXT("DuplicateFolderHierarchy", "Duplicate Hierarchy"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SelectedFolder, WeakOutliner, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } if (!World.IsValid()) { return; } if (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "DuplicateFoldersHierarchy", "Duplicate Folders Hierarchy")); GEditor->SelectNone(/*bNoteSelectionChange*/ false, /*bDeselectBSPSurfs*/ true); Helpers::SelectDescendantActors(*OutlinerPinned, { SelectedFolder }, /*bSelectImmediateChildrenOnly*/ false); GUnrealEd->Exec(World.Get(), TEXT("DUPLICATE")); } }), FCanExecuteAction::CreateLambda([SelectedFolder]() { return GEditor != nullptr && GUnrealEd != nullptr && SelectedFolder != nullptr; })))
198 Если (bAllAreFolders)
200   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedFolderItems;
201   Вызывает Selection.ForEach(IsFolderRow, [&SelectedFolderItems](RowHandle, const FSceneOutlinerTreeItemPtr& Item) { SelectedFolderItems.Add(Item); })
206   Вызывает Section.AddSubMenu( "SelectSubMenu", LOCTEXT("SelectSubmenu", "Select"), LOCTEXT("SelectSubmenu_Tooltip", "Select the contents of the current selection"), FNewToolMenuDelegate::CreateLambda([SelectedFolderItems, WeakOutliner](UToolMenu* InSubMenu) { FToolMenuSection& SubSection = InSubMenu->AddSection("Section"); // Select Immediate Children SubSection.AddMenuEntry( "AddChildrenToSelection", LOCTEXT("AddChildrenToSelection", "Immediate Children"), LOCTEXT("AddChildrenToSelection_ToolTip", "Select all immediate children of the selected folders"), FSlateIcon(), FExecuteAction::CreateLambda([SelectedFolderItems, WeakOutliner]() { if (TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::SelectDescendantActors(*OutlinerPinned, SelectedFolderItems, /*bSelectImmediateChildrenOnly*/ true); } })); // Select All Descendants SubSection.AddMenuEntry( "AddDescendantsToSelection", LOCTEXT("AddDescendantsToSelection", "All Descendants"), LOCTEXT("AddDescendantsToSelection_ToolTip", "Select all descendants of the selected folders"), FSlateIcon(), FExecuteAction::CreateLambda([SelectedFolderItems, WeakOutliner]() { if (TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::SelectDescendantActors(*OutlinerPinned, SelectedFolderItems, /*bSelectImmediateChildrenOnly*/ false); } })); }))
```

<a id="sym-237881"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 119 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920102(RowHandle Row)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&Storage]
120 Возвращает Storage.HasColumns<FFolderCompatibilityColumn>(Row)
```

<a id="sym-237882"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 131 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920202(RowHandle, const FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [&SelectedFolder]
132 Записывает в SelectedFolder значение Item
```

<a id="sym-237883"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 144 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920302()
```

Лямбда AST · строки 144–160

```
143 Захват лямбды — [SelectedFolder, WeakOutliner, World]
145 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
146 Если (!Storage)
148   Завершает вызов без значения
151 Если (!World.IsValid())
153   Завершает вызов без значения
156 Если (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin())
158   Вызывает Helpers::CreateFolder(*Storage, *OutlinerPinned, *World, SelectedFolder)
```

<a id="sym-237884"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 170 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920402()
```

Лямбда AST · строки 170–191

```
169 Захват лямбды — [SelectedFolder, WeakOutliner, World]
171 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
172 Если (!Storage)
174   Завершает вызов без значения
177 Если (!World.IsValid())
179   Завершает вызов без значения
182 Если (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin())
184   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "DuplicateFoldersHierarchy", "Duplicate Folders Hierarchy"));
186   Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/ false, /*bDeselectBSPSurfs*/ true)
187   Вызывает Helpers::SelectDescendantActors(*OutlinerPinned, { SelectedFolder }, /*bSelectImmediateChildrenOnly*/ false)
189   Вызывает GUnrealEd->Exec(World.Get(), TEXT("DUPLICATE"))
```

<a id="sym-237885"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 193 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920502()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [SelectedFolder]
194 Возвращает GEditor != nullptr && GUnrealEd != nullptr && SelectedFolder != nullptr
```

<a id="sym-237886"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 202 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920602(RowHandle, const FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [&SelectedFolderItems]
203 Вызывает SelectedFolderItems.Add(Item)
```

<a id="sym-237887"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 211 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920702(UToolMenu* InSubMenu)
```

Лямбда AST · строки 211–240

```
210 Захват лямбды — [SelectedFolderItems, WeakOutliner]
212 Объявляет — FToolMenuSection& SubSection = InSubMenu->AddSection("Section");
214 Вызывает SubSection.AddMenuEntry( "AddChildrenToSelection", LOCTEXT("AddChildrenToSelection", "Immediate Children"), LOCTEXT("AddChildrenToSelection_ToolTip", "Select all immediate children of the selected folders"), FSlateIcon(), FExecuteAction::CreateLambda([SelectedFolderItems, WeakOutliner]() { if (TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::SelectDescendantActors(*OutlinerPinned, SelectedFolderItems, /*bSelectImmediateChildrenOnly*/ true); } }))
228 Вызывает SubSection.AddMenuEntry( "AddDescendantsToSelection", LOCTEXT("AddDescendantsToSelection", "All Descendants"), LOCTEXT("AddDescendantsToSelection_ToolTip", "Select all descendants of the selected folders"), FSlateIcon(), FExecuteAction::CreateLambda([SelectedFolderItems, WeakOutliner]() { if (TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::SelectDescendantActors(*OutlinerPinned, SelectedFolderItems, /*bSelectImmediateChildrenOnly*/ false); } }))
```

<a id="sym-237888"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920702::__anon39c76a920802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 220 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920702::__anon39c76a920802()
```

Лямбда AST · строки 220–225

```
219 Захват лямбды — [SelectedFolderItems, WeakOutliner]
221 Если (TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin())
223   Вызывает Helpers::SelectDescendantActors(*OutlinerPinned, SelectedFolderItems, /*bSelectImmediateChildrenOnly*/ true)
```

<a id="sym-237889"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920702::__anon39c76a920902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 234 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddHierarchySection::__anon39c76a920702::__anon39c76a920902()
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [SelectedFolderItems, WeakOutliner]
235 Если (TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin())
237   Вызывает Helpers::SelectDescendantActors(*OutlinerPinned, SelectedFolderItems, /*bSelectImmediateChildrenOnly*/ false)
```

<a id="sym-237890"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 245 · function

```
void UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection(UToolMenu * InMenu,const FTedsSelection & Selection,ICoreProvider & Storage,TWeakPtr<SSceneOutliner> WeakOutliner,TWeakObjectPtr<UWorld> World)
```

AST · строки 245–508

```
253 Объявляет — FFolder::FRootObject TargetRoot = FFolder::GetInvalidRootObject();
255 Объявляет — TOptional<FFolder::FRootObject> Common;
256 Объявляет — bool bMixed = false;
257 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : Selection.GetItems())
259   Если (!Item.IsValid())
261     Переходит к следующей итерации — continue;
263   Объявляет — const FFolder::FRootObject ItemRoot = Item->GetRootObject();
264   Если (!Common.IsSet())
266     Записывает в Common значение ItemRoot
268   Иначе
268     Если (Common.GetValue() != ItemRoot)
270       Записывает в bMixed значение true
271       Выходит из ближайшего цикла или switch — break;
274 Если (!bMixed && Common.IsSet())
276   Записывает в TargetRoot значение Common.GetValue()
280 Если (!FFolder::IsRootObjectValid(TargetRoot))
282   Завершает вызов без значения
285 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedFolderItems;
286 Вызывает Selection.ForEach( [&Storage](RowHandle Row) { return Storage.HasColumns<FFolderCompatibilityColumn>(Row); }, [&SelectedFolderItems](RowHandle, const FSceneOutlinerTreeItemPtr& Item) { SelectedFolderItems.Add(Item); })
296 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedActorItems;
297 Вызывает Selection.ForEach( [&Storage](RowHandle Row) { return Storage.HasColumns<FTypedElementActorTag>(Row); }, [&SelectedActorItems](RowHandle, const FSceneOutlinerTreeItemPtr& Item) { SelectedActorItems.Add(Item); })
307 Объявляет — FToolMenuSection& MainSection = InMenu->FindOrAddSection( "MainSection", LOCTEXT("OutlinerSectionName", "Outliner"), FToolMenuInsert(NAME_None, EToolMenuInsertType::Last));
311 Вызывает MainSection.AddSubMenu( "MoveActorsTo", LOCTEXT("MoveActorsTo", "Move To"), LOCTEXT("MoveActorsTo_Tooltip", "Move selection to another folder"), FNewToolMenuDelegate::CreateLambda([WeakOutliner, TargetRoot, SelectedFolderItems, SelectedActorItems, World](UToolMenu* InSubMenu) { using namespace UE::Editor::DataStorage::Picker; using namespace UE::Editor::DataStorage::QueryStack; using namespace UE::Editor::DataStorage::Queries; ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } // Collect selected folders so the picker can exclude them and their descendants. // Matches SSceneOutliner::GatherInvalidMoveToDestinations. TArray<FFolder> ExcludedFolders; TArray<FFolder> ExcludedParentFolders; bool bSelectionHasRootItem = false; for (const FSceneOutlinerTreeItemPtr& Item : SelectedFolderItems) { if (const FTedsOutlinerTreeItem* TedsItem = Item.IsValid() ? Item->CastTo<FTedsOutlinerTreeItem>() : nullptr) { const RowHandle Row = TedsItem->GetRowHandle(); if (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row)) { if (!FolderColumn->Folder.IsNone()) { ExcludedFolders.Add(FolderColumn->Folder); if (FFolder ParentFolder = FolderColumn->Folder.GetParent(); !ParentFolder.IsNone()) { ExcludedParentFolders.Add(ParentFolder); } else { bSelectionHasRootItem = true; } } } } } for (const FSceneOutlinerTreeItemPtr& Item : SelectedActorItems) { if (const FTedsOutlinerTreeItem* TedsItem = Item.IsValid() ? Item->CastTo<FTedsOutlinerTreeItem>() : nullptr) { const RowHandle Row = TedsItem->GetRowHandle(); if (Storage->HasColumns<FTypedElementActorTag>(Row)) { if (const FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(Row)) { if (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { if (FFolder ActorFolder = Actor->GetFolder(); !ActorFolder.IsNone()) { ExcludedParentFolders.Add(ActorFolder); } else { bSelectionHasRootItem = true; } } } } } } // Keep "Create New Folder" as a one-click entry above the picker for feature parity const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon"); FToolMenuSection& NewSection = InSubMenu->AddSection("CreateNew"); NewSection.AddMenuEntry( "CreateNew", LOCTEXT("CreateNew", "Create New Folder"), LOCTEXT("CreateNew_ToolTip", "Move to a new folder"), NewFolderIcon, FUIAction(FExecuteAction::CreateLambda([WeakOutliner, SelectedFolderItems, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } if (!World.IsValid()) { return; } if (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::CreateFolderForSelection(*Storage, *OutlinerPinned, *World, SelectedFolderItems); } }))); // Query available Folder options TSharedRef<FQueryNode> QueryNode = MakeShared<FQueryNode>(*Storage, Select() .ReadOnly<FFolderCompatibilityColumn>() .Where() .All<FFolderTag>() .None<FHideRowFromUITag>() .Compile()); TSharedRef<FRowQueryResultsNode> ResultsNode = MakeShared<FRowQueryResultsNode>(*Storage, QueryNode); TSharedPtr<FRowFilterNode> FilterNode = MakeShared<FRowFilterNode>(Storage, ResultsNode.ToSharedPtr(), [TargetRoot, ExcludedFolders, ExcludedParentFolders](TConstQueryContext<SingleRowInfo> , const FFolderCompatibilityColumn& FolderColumn) { if (FolderColumn.Folder.IsNone() || FolderColumn.Folder.GetRootObject() != TargetRoot) { return false; } for (const FFolder& Excluded : ExcludedFolders) { if (FolderColumn.Folder == Excluded || FolderColumn.Folder.IsChildOf(Excluded)) { return false; } } for (const FFolder& Excluded : ExcludedParentFolders) { if (FolderColumn.Folder == Excluded) { return false; } } return true; }); // For parity, display the World object for a root drop but only when no selected item is already at the root level TSharedPtr<IRowNode> MergedNode = FilterNode; if (!bSelectionHasRootItem) { TSharedRef<FQueryNode> WorldQueryNode = MakeShared<FQueryNode>(*Storage, Select() .ReadOnly<FTypedElementUObjectColumn>() .Where() .All<FWorldTag>() .Compile()); TSharedRef<FRowQueryResultsNode> WorldResultsNode = MakeShared<FRowQueryResultsNode>(*Storage, WorldQueryNode); TSharedPtr<FRowFilterNode> WorldFilterNode = MakeShared<FRowFilterNode>(Storage, WorldResultsNode.ToSharedPtr(), [World](TConstQueryContext<SingleRowInfo>, const FTypedElementUObjectColumn& ObjectColumn) { return ObjectColumn.Object.Get() == World.Get(); }); // Merge the World Filter before, so it's pinned on top const TSharedPtr<IRowNode> MergeInputs[] = { WorldFilterNode, FilterNode }; MergedNode = MakeShared<FRowMergeNode>(MergeInputs, FRowMergeNode::EMergeApproach::Append); } const TSharedRef<SWidget> PickerWidget = SNew(SEverythingPicker) .MinDesiredWidth(200.f) .MaxDesiredHeight(400.f) .ShowTabLabelWhenSingle(false) + SEverythingPicker::Context() .Label(LOCTEXT("MoveToFoldersTab", "Folders")) [ SNew(SObjectReferenceContextView) .QueryStack(MergedNode) .HierarchyHandle(Storage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName)) .SearchingEnabled(true) .Columns({ FTypedElementLabelColumn::StaticStruct() }) .OnSelectionChanged(FOnSelectionChanged::CreateLambda( [WeakOutliner](RowHandle Row, ESelectInfo::Type) { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } FFolder NewFolder = FFolder::GetInvalidFolder(); // Allow only Folder and World rows if (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row)) { NewFolder = FolderColumn->Folder; } else if (!Storage->HasColumns<FWorldTag>(Row)) { return; } // We can use the SSceneOutliner::MoveSelectionTo here if (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin()) { Outliner->MoveSelectionTo(NewFolder); } FSlateApplication::Get().DismissAllMenus(); })) ]; FToolMenuSection& PickerSection = InSubMenu->AddSection("MoveToPickerSection", LOCTEXT("ExistingFolders", "Existing:")); PickerSection.AddEntry(FToolMenuEntry::InitWidget("MoveToPicker", PickerWidget, FText::GetEmpty())); }))
```

<a id="sym-237891"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 288 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920a02(RowHandle Row)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [&Storage]
289 Возвращает Storage.HasColumns<FFolderCompatibilityColumn>(Row)
```

<a id="sym-237892"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 292 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920b02(RowHandle, const FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [&SelectedFolderItems]
293 Вызывает SelectedFolderItems.Add(Item)
```

<a id="sym-237893"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 299 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920c02(RowHandle Row)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&Storage]
300 Возвращает Storage.HasColumns<FTypedElementActorTag>(Row)
```

<a id="sym-237894"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 303 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920d02(RowHandle, const FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [&SelectedActorItems]
304 Вызывает SelectedActorItems.Add(Item)
```

<a id="sym-237895"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 316 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 316–507

```
315 Захват лямбды — [WeakOutliner, TargetRoot, SelectedFolderItems, SelectedActorItems, World]
317 Объявляет — using namespace UE::Editor::DataStorage::Picker;
318 Объявляет — using namespace UE::Editor::DataStorage::QueryStack;
319 Объявляет — using namespace UE::Editor::DataStorage::Queries;
321 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
322 Если (!Storage)
324   Завершает вызов без значения
329 Объявляет — TArray<FFolder> ExcludedFolders;
330 Объявляет — TArray<FFolder> ExcludedParentFolders;
331 Объявляет — bool bSelectionHasRootItem = false;
332 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : SelectedFolderItems)
334   Если (const FTedsOutlinerTreeItem* TedsItem = Item.IsValid() ? Item->CastTo<FTedsOutlinerTreeItem>() : nullptr)
336     Объявляет — const RowHandle Row = TedsItem->GetRowHandle();
337     Если (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row))
339       Если (!FolderColumn->Folder.IsNone())
341         Вызывает ExcludedFolders.Add(FolderColumn->Folder)
343         Если (FFolder ParentFolder = FolderColumn->Folder.GetParent(); !ParentFolder.IsNone())
345           Вызывает ExcludedParentFolders.Add(ParentFolder)
347         Иначе
349           Записывает в bSelectionHasRootItem значение true
355 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : SelectedActorItems)
357   Если (const FTedsOutlinerTreeItem* TedsItem = Item.IsValid() ? Item->CastTo<FTedsOutlinerTreeItem>() : nullptr)
359     Объявляет — const RowHandle Row = TedsItem->GetRowHandle();
360     Если (Storage->HasColumns<FTypedElementActorTag>(Row))
362       Если (const FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(Row))
364         Если (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
366           Если (FFolder ActorFolder = Actor->GetFolder(); !ActorFolder.IsNone())
368             Вызывает ExcludedParentFolders.Add(ActorFolder)
370           Иначе
372             Записывает в bSelectionHasRootItem значение true
381 Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon");
382 Объявляет — FToolMenuSection& NewSection = InSubMenu->AddSection("CreateNew");
383 Вызывает NewSection.AddMenuEntry( "CreateNew", LOCTEXT("CreateNew", "Create New Folder"), LOCTEXT("CreateNew_ToolTip", "Move to a new folder"), NewFolderIcon, FUIAction(FExecuteAction::CreateLambda([WeakOutliner, SelectedFolderItems, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } if (!World.IsValid()) { return; } if (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::CreateFolderForSelection(*Storage, *OutlinerPinned, *World, SelectedFolderItems); } })))
408 Объявляет — TSharedRef<FQueryNode> QueryNode = MakeShared<FQueryNode>(*Storage, Select() .ReadOnly<FFolderCompatibilityColumn>() .Where() .All<FFolderTag>() .None<FHideRowFromUITag>() .Compile());
415 Объявляет — TSharedRef<FRowQueryResultsNode> ResultsNode = MakeShared<FRowQueryResultsNode>(*Storage, QueryNode);
416 Объявляет — TSharedPtr<FRowFilterNode> FilterNode = MakeShared<FRowFilterNode>(Storage, ResultsNode.ToSharedPtr(), [TargetRoot, ExcludedFolders, ExcludedParentFolders](TConstQueryContext<SingleRowInfo> , const FFolderCompatibilityColumn& FolderColumn) { if (FolderColumn.Folder.IsNone() || FolderColumn.Folder.GetRootObject() != TargetRoot) { return false; } for (const FFolder& Excluded : ExcludedFolders) { if (FolderColumn.Folder == Excluded || FolderColumn.Folder.IsChildOf(Excluded)) { return false; } } for (const FFolder& Excluded : ExcludedParentFolders) { if (FolderColumn.Folder == Excluded) { return false; } } return true; });
441 Объявляет — TSharedPtr<IRowNode> MergedNode = FilterNode;
442 Если (!bSelectionHasRootItem)
444   Объявляет — TSharedRef<FQueryNode> WorldQueryNode = MakeShared<FQueryNode>(*Storage, Select() .ReadOnly<FTypedElementUObjectColumn>() .Where() .All<FWorldTag>() .Compile());
450   Объявляет — TSharedRef<FRowQueryResultsNode> WorldResultsNode = MakeShared<FRowQueryResultsNode>(*Storage, WorldQueryNode);
451   Объявляет — TSharedPtr<FRowFilterNode> WorldFilterNode = MakeShared<FRowFilterNode>(Storage, WorldResultsNode.ToSharedPtr(), [World](TConstQueryContext<SingleRowInfo>, const FTypedElementUObjectColumn& ObjectColumn) { return ObjectColumn.Object.Get() == World.Get(); });
458   Объявляет — const TSharedPtr<IRowNode> MergeInputs[] = { WorldFilterNode, FilterNode };
459   Записывает в MergedNode значение MakeShared<FRowMergeNode>(MergeInputs, FRowMergeNode::EMergeApproach::Append)
462 Объявляет — const TSharedRef<SWidget> PickerWidget = SNew(SEverythingPicker) .MinDesiredWidth(200.f) .MaxDesiredHeight(400.f) .ShowTabLabelWhenSingle(false) + SEverythingPicker::Context() .Label(LOCTEXT("MoveToFoldersTab", "Folders")) [ SNew(SObjectReferenceContextView) .QueryStack(MergedNode) .HierarchyHandle(Storage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName)) .SearchingEnabled(true) .Columns({ FTypedElementLabelColumn::StaticStruct() }) .OnSelectionChanged(FOnSelectionChanged::CreateLambda( [WeakOutliner](RowHandle Row, ESelectInfo::Type) { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } FFolder NewFolder = FFolder::GetInvalidFolder(); // Allow only Folder and World rows if (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row)) { NewFolder = FolderColumn->Folder; } else if (!Storage->HasColumns<FWorldTag>(Row)) { return; } // We can use the SSceneOutliner::MoveSelectionTo here if (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin()) { Outliner->MoveSelectionTo(NewFolder); } FSlateApplication::Get().DismissAllMenus(); })) ];
505 Объявляет — FToolMenuSection& PickerSection = InSubMenu->AddSection("MoveToPickerSection", LOCTEXT("ExistingFolders", "Existing:"));
506 Вызывает PickerSection.AddEntry(FToolMenuEntry::InitWidget("MoveToPicker", PickerWidget, FText::GetEmpty()))
```

<a id="sym-237896"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a920f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 389 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a920f02()
```

Лямбда AST · строки 389–405

```
388 Захват лямбды — [WeakOutliner, SelectedFolderItems, World]
390 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
391 Если (!Storage)
393   Завершает вызов без значения
396 Если (!World.IsValid())
398   Завершает вызов без значения
401 Если (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin())
403   Вызывает Helpers::CreateFolderForSelection(*Storage, *OutlinerPinned, *World, SelectedFolderItems)
```

<a id="sym-237897"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a921002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 418 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a921002(TConstQueryContext<SingleRowInfo> , const FFolderCompatibilityColumn& FolderColumn)
```

Лямбда AST · строки 418–438

```
417 Захват лямбды — [TargetRoot, ExcludedFolders, ExcludedParentFolders]
419 Если (FolderColumn.Folder.IsNone() || FolderColumn.Folder.GetRootObject() != TargetRoot)
421   Возвращает false
423 Перебор — for (const FFolder& Excluded : ExcludedFolders)
425   Если (FolderColumn.Folder == Excluded || FolderColumn.Folder.IsChildOf(Excluded))
427     Возвращает false
430 Перебор — for (const FFolder& Excluded : ExcludedParentFolders)
432   Если (FolderColumn.Folder == Excluded)
434     Возвращает false
437 Возвращает true
```

<a id="sym-237898"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a921102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 453 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a921102(TConstQueryContext<SingleRowInfo>, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [World]
454 Возвращает ObjectColumn.Object.Get() == World.Get()
```

<a id="sym-237899"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a921202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 477 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddMoveToSection::__anon39c76a920e02::__anon39c76a921202(RowHandle Row, ESelectInfo::Type)
```

Лямбда AST · строки 477–502

```
476 Захват лямбды — [WeakOutliner]
478 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
479 Если (!Storage)
481   Завершает вызов без значения
484 Объявляет — FFolder NewFolder = FFolder::GetInvalidFolder();
487 Если (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row))
489   Записывает в NewFolder значение FolderColumn->Folder
491 Иначе
491   Если (!Storage->HasColumns<FWorldTag>(Row))
493     Завершает вызов без значения
497 Если (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin())
499   Вызывает Outliner->MoveSelectionTo(NewFolder)
501 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-237900"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 510 · function

```
void UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection(UToolMenu * InMenu,const FTedsSelection & Selection,ICoreProvider & Storage,TWeakPtr<SSceneOutliner> WeakOutliner,TWeakObjectPtr<UWorld> World)
```

AST · строки 510–622

```
517 Объявляет — FToolMenuSection& EditorContextSection = InMenu->FindOrAddSection( "ActorEditorContextSection", LOCTEXT("ActorEditorContextSectionName", "Actor Editor Context"), FToolMenuInsert(NAME_None, EToolMenuInsertType::Last));
522 Объявляет — auto IsFolderRow = [&Storage](RowHandle Row) { return Storage.HasColumns<FFolderCompatibilityColumn>(Row); };
527 Объявляет — const bool bSingleFolderSelected = (Selection.Num() == 1) && (Selection.Count(IsFolderRow) == 1);
528 Если (bSingleFolderSelected)
530   Объявляет — RowHandle SingleFolderRow = InvalidRowHandle;
531   Вызывает Selection.ForEach(IsFolderRow, [&SingleFolderRow](RowHandle Row, const FSceneOutlinerTreeItemPtr&) { SingleFolderRow = Row; })
536   Вызывает EditorContextSection.AddMenuEntry( "MakeCurrentFolder", LOCTEXT("MakeCurrentFolder", "Make Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SingleFolderRow, World]() { if (!World.IsValid()) { return; } ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(SingleFolderRow); if (!FolderColumn) { return; } const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*World, FolderColumn->Folder); }), FCanExecuteAction::CreateLambda([SingleFolderRow, World]() { if (!World.IsValid()) { return false; } ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return false; } const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(SingleFolderRow); if (!FolderColumn) { return false; } return FActorFolders::Get().GetActorEditorContextFolder(*World) != FolderColumn->Folder; })))
585 Вызывает EditorContextSection.AddMenuEntry( "ClearCurrentFolder", LOCTEXT("ClearCurrentFolder", "Clear Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakOutliner, World]() { if (!World.IsValid()) { return; } ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } if (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*World, FFolder::GetWorldRootFolder(World.Get())); } }), FCanExecuteAction::CreateLambda([World]() { if (!World.IsValid()) { return false; } ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return false; } return !FActorFolders::Get().GetActorEditorContextFolder(*World).IsNone(); })))
```

<a id="sym-237901"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 523 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921302(RowHandle Row)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — [&Storage]
524 Возвращает Storage.HasColumns<FFolderCompatibilityColumn>(Row)
```

<a id="sym-237902"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 532 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921402(RowHandle Row, const FSceneOutlinerTreeItemPtr&)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [&SingleFolderRow]
533 Записывает в SingleFolderRow значение Row
```

<a id="sym-237903"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 543 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921502()
```

Лямбда AST · строки 543–562

```
542 Захват лямбды — [SingleFolderRow, World]
544 Если (!World.IsValid())
546   Завершает вызов без значения
549 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
550 Если (!Storage)
552   Завершает вызов без значения
554 Объявляет — const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(SingleFolderRow);
555 Если (!FolderColumn)
557   Завершает вызов без значения
560 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder"));
561 Вызывает FActorFolders::Get().SetActorEditorContextFolder(*World, FolderColumn->Folder)
```

<a id="sym-237904"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 564 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921602()
```

Лямбда AST · строки 564–582

```
563 Захват лямбды — [SingleFolderRow, World]
565 Если (!World.IsValid())
567   Возвращает false
570 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
571 Если (!Storage)
573   Возвращает false
575 Объявляет — const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(SingleFolderRow);
576 Если (!FolderColumn)
578   Возвращает false
581 Возвращает FActorFolders::Get().GetActorEditorContextFolder(*World) != FolderColumn->Folder
```

<a id="sym-237905"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 592 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921702()
```

Лямбда AST · строки 592–607

```
591 Захват лямбды — [WeakOutliner, World]
593 Если (!World.IsValid())
595   Завершает вызов без значения
597 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
598 Если (!Storage)
600   Завершает вызов без значения
602 Если (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin())
604   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder"));
605   Вызывает FActorFolders::Get().SetActorEditorContextFolder(*World, FFolder::GetWorldRootFolder(World.Get()))
```

<a id="sym-237906"></a>

## UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 609 · function

```
UE::Editor::Outliner::Helpers::Private::Folder::AddActorEditorContextSection::__anon39c76a921802()
```

Лямбда AST · строки 609–621

```
608 Захват лямбды — [World]
610 Если (!World.IsValid())
612   Возвращает false
614 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
615 Если (!Storage)
617   Возвращает false
620 Возвращает !FActorFolders::Get().GetActorEditorContextFolder(*World).IsNone()
```

<a id="sym-237907"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::ResolveActorDescInstance

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 627 · function

```
const FWorldPartitionActorDescInstance * UE::Editor::Outliner::Helpers::Private::ActorDesc::ResolveActorDescInstance(RowHandle Row)
```

AST · строки 627–641

```
629 Объявляет — using namespace UE::Editor::DataStorage;
631 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
632 Если (!Storage)
634   Возвращает nullptr
636 Если (const FWorldPartitionHandleColumn* HandleColumn = Storage->GetColumn<FWorldPartitionHandleColumn>(Row))
638   Возвращает *HandleColumn->Handle
640 Возвращает nullptr
```

<a id="sym-237908"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::FocusActorBoundsForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 643 · function

```
void UE::Editor::Outliner::Helpers::Private::ActorDesc::FocusActorBoundsForRow(RowHandle Row)
```

AST · строки 643–653

```
645 Если (const FWorldPartitionActorDescInstance* DescInstance = ResolveActorDescInstance(Row))
647   Объявляет — const FBox EditorBounds = DescInstance->GetEditorBounds();
648   Если (EditorBounds.IsValid && GEditor)
650     Вызывает GEditor->MoveViewportCamerasToBox(EditorBounds, /*bActiveViewportOnly=*/ true, 0.5f)
```

<a id="sym-237909"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::CopyActorFilePathToClipboardForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 655 · function

```
void UE::Editor::Outliner::Helpers::Private::ActorDesc::CopyActorFilePathToClipboardForRow(RowHandle Row)
```

AST · строки 655–670

```
657 Если (const FWorldPartitionActorDescInstance* DescInstance = ResolveActorDescInstance(Row))
659   Объявляет — FString PackageFilename;
660   Если (FPackageName::TryConvertLongPackageNameToFilename( DescInstance->GetActorPackage().ToString(), PackageFilename, FPackageName::GetAssetPackageExtension()))
665     Объявляет — FString Result = FPaths::ConvertRelativePathToFull(PackageFilename);
666     Вызывает FPaths::MakePlatformFilename(Result)
667     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Result)
```

<a id="sym-237910"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::ResolveRowPinInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 682 · function

```
bool UE::Editor::Outliner::Helpers::Private::ActorDesc::ResolveRowPinInfo(ICoreProvider & Storage,RowHandle Row,FRowPinInfo & Out)
```

AST · строки 682–706

```
684 Объявляет — const FWorldPartitionPinnedColumn* PinnedColumn = Storage.GetColumn<FWorldPartitionPinnedColumn>(Row);
685 Если (!PinnedColumn)
687   Возвращает false
690 Объявляет — const FGuidColumn* GuidColumn = Storage.GetColumn<FGuidColumn>(Row);
691 Объявляет — const FTypedElementWorldColumn* WorldColumn = Storage.GetColumn<FTypedElementWorldColumn>(Row);
692 Если (!GuidColumn || !WorldColumn)
694   Возвращает false
696 Объявляет — UWorldPartition* WorldPartition = WorldColumn->World.IsValid() ? WorldColumn->World->GetWorldPartition() : nullptr;
697 Если (!WorldPartition)
699   Возвращает false
702 Записывает в Out.WorldPartition значение WorldPartition
703 Записывает в Out.Guid значение GuidColumn->Guid
704 Записывает в Out.bIsPinned значение PinnedColumn->bIsPinned
705 Возвращает true
```

<a id="sym-237911"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::IsPartitionedFolderRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 709 · function

```
bool UE::Editor::Outliner::Helpers::Private::ActorDesc::IsPartitionedFolderRow(ICoreProvider & Storage,RowHandle Row,UWorld * World)
```

AST · строки 709–721

```
711 Если (!World || World->IsGameWorld() || !World->IsPartitionedWorld())
713   Возвращает false
715 Объявляет — const FFolderCompatibilityColumn* FolderColumn = Storage.GetColumn<FFolderCompatibilityColumn>(Row);
716 Если (!FolderColumn)
718   Возвращает false
720 Возвращает FFolder::IsRootObjectPersistentLevel(FolderColumn->Folder.GetRootObject())
```

<a id="sym-237912"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::GatherForceLoadGuids

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 724 · function

```
void UE::Editor::Outliner::Helpers::Private::ActorDesc::GatherForceLoadGuids(RowHandle RootRow,ICoreProvider & Storage,FHierarchyHandle Hierarchy,TMap<UWorldPartition *,TSet<FGuid>> & OutSeen)
```

AST · строки 724–747

```
730 Если (RootRow == InvalidRowHandle || !Storage.IsValidHierarchyHandle(Hierarchy))
732   Завершает вызов без значения
735 Вызывает Storage.WalkDepthFirst(Hierarchy, RootRow, [&Storage, &OutSeen] (const ICoreProvider&, RowHandle, RowHandle TargetRow) { FRowPinInfo Info; if (!ResolveRowPinInfo(Storage, TargetRow, Info)) { return; } OutSeen.FindOrAdd(Info.WorldPartition).Add(Info.Guid); }, ICoreProvider::ETraversalOrder::PreOrder)
```

<a id="sym-237913"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::GatherForceLoadGuids::__anon39c76a921902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 738 · function

```
UE::Editor::Outliner::Helpers::Private::ActorDesc::GatherForceLoadGuids::__anon39c76a921902(const ICoreProvider&, RowHandle, RowHandle TargetRow)
```

Лямбда AST · строки 738–745

```
736 Захват лямбды — [&Storage, &OutSeen]
739 Объявляет — FRowPinInfo Info;
740 Если (!ResolveRowPinInfo(Storage, TargetRow, Info))
742   Завершает вызов без значения
744 Вызывает OutSeen.FindOrAdd(Info.WorldPartition).Add(Info.Guid)
```

<a id="sym-237914"></a>

## UE::Editor::Outliner::Helpers::Private::ActorDesc::ClassifyForceLoadSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 758 · function

```
FForceLoadSelectionInfo UE::Editor::Outliner::Helpers::Private::ActorDesc::ClassifyForceLoadSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,ICoreProvider & Storage,UWorld * World)
```

AST · строки 758–822

```
763 Объявляет — FForceLoadSelectionInfo Info;
764 Записывает в Info.NumSelectedItems значение InItems.Num()
767 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : InItems)
769   Если (!Item.IsValid())
771     Переходит к следующей итерации — continue;
773   Объявляет — const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>();
774   Если (!TedsItem)
776     Переходит к следующей итерации — continue;
778   Объявляет — const RowHandle Row = TedsItem->GetRowHandle();
780   Объявляет — FRowPinInfo PinInfo;
781   Если (ResolveRowPinInfo(Storage, Row, PinInfo))
783     Записывает в Info.bAnyPinnable значение true
784     Если (PinInfo.bIsPinned)
786       Операция — ++Info.NumPinnedTopLevel
789   Иначе
789     Если (Storage.HasColumns<FFolderCompatibilityColumn>(Row))
791       Операция — ++Info.NumSelectedFolders
792       Если (IsPartitionedFolderRow(Storage, Row, World))
794         Записывает в Info.bAnyPinnable значение true
800 Объявляет — TMap<UWorldPartition*, TSet<FGuid>> Seen;
801 Объявляет — const FHierarchyHandle Hierarchy = Storage.FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
802 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : InItems)
804   Если (!Item.IsValid())
806     Переходит к следующей итерации — continue;
808   Объявляет — const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>();
809   Если (!TedsItem)
811     Переходит к следующей итерации — continue;
813   Вызывает GatherForceLoadGuids(TedsItem->GetRowHandle(), Storage, Hierarchy, Seen)
816 Перебор — for (TPair<UWorldPartition*, TSet<FGuid>>& Pair : Seen)
818   Вызывает Info.GuidsByPartition.Add(Pair.Key, Pair.Value.Array())
821 Возвращает Info
```

<a id="sym-237915"></a>

## UE::Editor::Outliner::Helpers::FillFolderContextMenuSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 826 · function

```
void UE::Editor::Outliner::Helpers::FillFolderContextMenuSection(UToolMenu * InMenu,const Private::FTedsSelection & Selection,ICoreProvider & Storage,TWeakPtr<SSceneOutliner> WeakOutliner,TWeakObjectPtr<UWorld> World)
```

AST · строки 826–866

```
833 Если (Selection.Num() == 0)
835   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Section");
836   Записывает в Section.Label значение LOCTEXT("HierarchySectionName", "Hierarchy")
838   Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon");
839   Вызывает Section.AddMenuEntry( "CreateFolder", LOCTEXT("CreateFolder", "Create Folder"), LOCTEXT("CreateFolderTooltip", "Create Folder"), NewFolderIcon, FUIAction(FExecuteAction::CreateLambda([WeakOutliner, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } if (!World.IsValid()) { return; } if (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin()) { Helpers::CreateFolder(*Storage, *OutlinerPinned, *World); } })))
860   Завершает вызов без значения
863 Вызывает Private::Folder::AddHierarchySection(InMenu, Selection, Storage, WeakOutliner, World)
864 Вызывает Private::Folder::AddMoveToSection(InMenu, Selection, Storage, WeakOutliner, World)
865 Вызывает Private::Folder::AddActorEditorContextSection(InMenu, Selection, Storage, WeakOutliner, World)
```

<a id="sym-237916"></a>

## UE::Editor::Outliner::Helpers::FillFolderContextMenuSection::__anon39c76a921a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 845 · function

```
UE::Editor::Outliner::Helpers::FillFolderContextMenuSection::__anon39c76a921a02()
```

Лямбда AST · строки 845–859

```
844 Захват лямбды — [WeakOutliner, World]
846 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
847 Если (!Storage)
849   Завершает вызов без значения
851 Если (!World.IsValid())
853   Завершает вызов без значения
855 Если (const TSharedPtr<SSceneOutliner> OutlinerPinned = WeakOutliner.Pin())
857   Вызывает Helpers::CreateFolder(*Storage, *OutlinerPinned, *World)
```

<a id="sym-237917"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 868 · function

```
void UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection(UToolMenu * InMenu,const Private::FTedsSelection & Selection,ICoreProvider & Storage,TWeakPtr<SSceneOutliner> WeakOutliner,TWeakObjectPtr<UWorld> World)
```

AST · строки 868–1071

```
875 Если (Selection.Num() == 0)
877   Завершает вызов без значения
880 Объявляет — const int32 NumActorDescs = Selection.Count([&Storage](RowHandle Row) { return Storage.HasColumns<FActorDescTag>(Row); });
886 Если (Selection.Num() == 1 && NumActorDescs == 1)
888   Объявляет — FSceneOutlinerTreeItemPtr SelectedItem = Selection.GetItems()[0];
890   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Section");
891   Вызывает Section.AddMenuEntry( "FocusActorBounds", LOCTEXT("FocusActorBounds", "Focus Actor Bounds"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SelectedItem]() { Private::ActorDesc::FocusActorBoundsForRow(Private::GetRow(SelectedItem)); })))
901   Вызывает Section.AddMenuEntry( "CopyActorFilePath", LOCTEXT("CopyActorFilePath", "Copy Actor File Path"), LOCTEXT("CopyActorFilePathTooltip", "Copy the file path where this actor is saved"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateLambda([SelectedItem]() { Private::ActorDesc::CopyActorFilePathToClipboardForRow(Private::GetRow(SelectedItem)); })))
913 Если (World.IsValid() && World->IsPartitionedWorld())
916   Объявляет — const TArray<FSceneOutlinerTreeItemPtr> SelectedItems = Selection.GetItems();
918   Объявляет — FToolMenuSection& MainSection = InMenu->FindOrAddSection( "MainSection", LOCTEXT("OutlinerSectionName", "Outliner"), FToolMenuInsert(NAME_None, EToolMenuInsertType::Last));
923   Вызывает MainSection.AddMenuEntry( "ForceLoadItems", LOCTEXT("ForceLoad", "Force Load"), LOCTEXT("ForceLoadTooltip", "Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SelectedItems, WeakOutliner, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection(SelectedItems, *Storage, World.Get()); if (!GEditor) { for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition) { if (Pair.Key && Pair.Value.Num() > 0) { Pair.Key->PinActors(Pair.Value); } } return; } // Clear current selection, pin, then re-select every freshly // pinned actor as a single batched selection change so the user lands on the loaded set. USelection* SelectedActors = GEditor->GetSelectedActors(); SelectedActors->BeginBatchSelectOperation(); GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true); for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition) { if (Pair.Key && Pair.Value.Num() > 0) { Pair.Key->PinActors(Pair.Value); } } AActor* LastPinnedActor = nullptr; // Resolve every pinned guid via FWorldPartitionHandle; works for actors that // were already loaded as well as ones PinActors just brought in. for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition) { if (!Pair.Key) { continue; } for (const FGuid& Guid : Pair.Value) { FWorldPartitionHandle Handle(Pair.Key, Guid); if (!Handle.IsValid()) { continue; } if (AActor* Actor = Handle->GetActor()) { GEditor->SelectActor(Actor, /*bInSelected=*/true, /*bNotify=*/false); LastPinnedActor = Actor; } } } SelectedActors->EndBatchSelectOperation(/*bNotify=*/true); // Scroll into view the last Actor pinned if (LastPinnedActor) { if (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin()) { ICompatibilityProvider* CompatibilityProvider = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName); if (!CompatibilityProvider) { return; } const RowHandle LastPinnedRow = CompatibilityProvider->FindRowWithCompatibleObject(LastPinnedActor); const RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, FMapKey(Outliner->GetOutlinerIdentifier())); if (const FTedsOutlinerPendingItemActionsColumn* Column = Storage->GetColumn<FTedsOutlinerPendingItemActionsColumn>(OutlinerRow)) { if (Column->OnRegisterPendingItemActions && LastPinnedRow != InvalidRowHandle) { Column->OnRegisterPendingItemActions->Broadcast(LastPinnedRow, SceneOutliner::ENewItemAction::ScrollIntoView); } } } } }), FCanExecuteAction::CreateLambda([SelectedItems, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return false; } const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection( SelectedItems, *Storage, World.Get()); if (!Info.bAnyPinnable) { return false; } // Enable when not every selected item is already pinned, or any folder is selected. return Info.NumPinnedTopLevel != Info.NumSelectedItems || Info.NumSelectedFolders > 0; })))
1031   Вызывает MainSection.AddMenuEntry( "ReleaseForceLoadItems", LOCTEXT("ReleaseForceLoad", "Release Force Load"), LOCTEXT("ReleaseForceLoadTooltip", "Allow the World Partition system to load and unload the selected items automatically"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SelectedItems, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return; } const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection( SelectedItems, *Storage, World.Get()); for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition) { if (Pair.Key && Pair.Value.Num() > 0) { Pair.Key->UnpinActors(Pair.Value); } } }), FCanExecuteAction::CreateLambda([SelectedItems, World]() { ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (!Storage) { return false; } const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection( SelectedItems, *Storage, World.Get()); if (!Info.bAnyPinnable) { return false; } // Enable when at least one selected item is pinned, or any folder is selected. return Info.NumPinnedTopLevel > 0 || Info.NumSelectedFolders > 0; })))
```

<a id="sym-237918"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 881 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921b02(RowHandle Row)
```

Лямбда AST · строки 881–883

```
880 Захват лямбды — [&Storage]
882 Возвращает Storage.HasColumns<FActorDescTag>(Row)
```

<a id="sym-237919"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 897 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921c02()
```

Лямбда AST · строки 897–899

```
896 Захват лямбды — [SelectedItem]
898 Вызывает Private::ActorDesc::FocusActorBoundsForRow(Private::GetRow(SelectedItem))
```

<a id="sym-237920"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 907 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921d02()
```

Лямбда AST · строки 907–909

```
906 Захват лямбды — [SelectedItem]
908 Вызывает Private::ActorDesc::CopyActorFilePathToClipboardForRow(Private::GetRow(SelectedItem))
```

<a id="sym-237921"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 930 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921e02()
```

Лямбда AST · строки 930–1013

```
929 Захват лямбды — [SelectedItems, WeakOutliner, World]
931 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
932 Если (!Storage)
934   Завершает вызов без значения
936 Объявляет — const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection(SelectedItems, *Storage, World.Get());
937 Если (!GEditor)
939   Перебор — for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition)
941     Если (Pair.Key && Pair.Value.Num() > 0)
943       Вызывает Pair.Key->PinActors(Pair.Value)
946   Завершает вызов без значения
951 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
952 Вызывает SelectedActors->BeginBatchSelectOperation()
953 Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true)
955 Перебор — for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition)
957   Если (Pair.Key && Pair.Value.Num() > 0)
959     Вызывает Pair.Key->PinActors(Pair.Value)
963 Объявляет — AActor* LastPinnedActor = nullptr;
967 Перебор — for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition)
969   Если (!Pair.Key)
971     Переходит к следующей итерации — continue;
973   Перебор — for (const FGuid& Guid : Pair.Value)
975     Объявляет — FWorldPartitionHandle Handle(Pair.Key, Guid);
976     Если (!Handle.IsValid())
978       Переходит к следующей итерации — continue;
980     Если (AActor* Actor = Handle->GetActor())
982       Вызывает GEditor->SelectActor(Actor, /*bInSelected=*/true, /*bNotify=*/false)
983       Записывает в LastPinnedActor значение Actor
988 Вызывает SelectedActors->EndBatchSelectOperation(/*bNotify=*/true)
991 Если (LastPinnedActor)
993   Если (TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin())
995     Объявляет — ICompatibilityProvider* CompatibilityProvider = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
996     Если (!CompatibilityProvider)
998       Завершает вызов без значения
1001     Объявляет — const RowHandle LastPinnedRow = CompatibilityProvider->FindRowWithCompatibleObject(LastPinnedActor);
1002     Объявляет — const RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, FMapKey(Outliner->GetOutlinerIdentifier()));
1004     Если (const FTedsOutlinerPendingItemActionsColumn* Column = Storage->GetColumn<FTedsOutlinerPendingItemActionsColumn>(OutlinerRow))
1006       Если (Column->OnRegisterPendingItemActions && LastPinnedRow != InvalidRowHandle)
1008         Вызывает Column->OnRegisterPendingItemActions->Broadcast(LastPinnedRow, SceneOutliner::ENewItemAction::ScrollIntoView)
```

<a id="sym-237922"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 1015 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a921f02()
```

Лямбда AST · строки 1015–1029

```
1014 Захват лямбды — [SelectedItems, World]
1016 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1017 Если (!Storage)
1019   Возвращает false
1021 Объявляет — const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection( SelectedItems, *Storage, World.Get());
1023 Если (!Info.bAnyPinnable)
1025   Возвращает false
1028 Возвращает Info.NumPinnedTopLevel != Info.NumSelectedItems || Info.NumSelectedFolders > 0
```

<a id="sym-237923"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a922002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 1038 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a922002()
```

Лямбда AST · строки 1038–1053

```
1037 Захват лямбды — [SelectedItems, World]
1039 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1040 Если (!Storage)
1042   Завершает вызов без значения
1044 Объявляет — const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection( SelectedItems, *Storage, World.Get());
1046 Перебор — for (const TPair<UWorldPartition*, TArray<FGuid>>& Pair : Info.GuidsByPartition)
1048   Если (Pair.Key && Pair.Value.Num() > 0)
1050     Вызывает Pair.Key->UnpinActors(Pair.Value)
```

<a id="sym-237924"></a>

## UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a922102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 1055 · function

```
UE::Editor::Outliner::Helpers::FillActorDescContextMenuSection::__anon39c76a922102()
```

Лямбда AST · строки 1055–1069

```
1054 Захват лямбды — [SelectedItems, World]
1056 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1057 Если (!Storage)
1059   Возвращает false
1061 Объявляет — const Private::ActorDesc::FForceLoadSelectionInfo Info = Private::ActorDesc::ClassifyForceLoadSelection( SelectedItems, *Storage, World.Get());
1063 Если (!Info.bAnyPinnable)
1065   Возвращает false
1068 Возвращает Info.NumPinnedTopLevel > 0 || Info.NumSelectedFolders > 0
```

<a id="sym-237925"></a>

## UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.cpp, строка 1075 · function

```
void UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu(UToolMenu * InMenu,TWeakObjectPtr<UWorld> World)
```

AST · строки 1075–1096

```
1077 Объявляет — const UTedsOutlinerMenuContext* TedsContext = InMenu->FindContext<UTedsOutlinerMenuContext>();
1078 Если (!TedsContext || !TedsContext->OwningSceneOutliner)
1080   Завершает вызов без значения
1083 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1084 Если (!Storage)
1086   Завершает вызов без значения
1089 Объявляет — SSceneOutliner& Outliner = *TedsContext->OwningSceneOutliner;
1090 Объявляет — const TArray<FSceneOutlinerTreeItemPtr> Items = Outliner.GetTree().GetSelectedItems();
1091 Объявляет — const Private::FTedsSelection Selection(Items);
1092 Объявляет — const TWeakPtr<SSceneOutliner> WeakOutliner = StaticCastSharedRef<SSceneOutliner>(Outliner.AsShared());
1094 Вызывает FillFolderContextMenuSection(InMenu, Selection, *Storage, WeakOutliner, World)
1095 Вызывает FillActorDescContextMenuSection(InMenu, Selection, *Storage, WeakOutliner, World)
```

<a id="sym-237926"></a>

## UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerContextMenuHelpers.h, строка 13 · prototype

```
void UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu(UToolMenu * InMenu,TWeakObjectPtr<UWorld> World)
```

[Разбор связанной реализации](symbols-0238.md#sym-237925)

Комментарий исходника

```
Snapshot the current outliner selection and dispatch to all registered section builders.
Call this from ModifyContextMenu / AddDynamicSection in GetSceneOutlinerInitializationOptions.
```

<a id="sym-237927"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 17 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const QueryHandle & InFilterQuery,const bool bInteractiveFilter,const bool bActiveByDefault)
```

AST · строки 17–21

```
19 Инициализирует — : FTedsFilterBase(InFilterName, InFilterDisplayName, InFilterToolTip, InFilterIconName, InCategory, InFilterQuery, bActiveByDefault) , bInteractiveFilter(bInteractiveFilter)
21 Пустое тело функции.
```

<a id="sym-237928"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 23 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const QueryHandle & InFilterQuery,const bool bInteractiveFilter,const bool bActiveByDefault)
```

AST · строки 23–27

```
25 Инициализирует — : FTedsOutlinerFilter(InFilterName, InFilterDisplayName, FText::FromString(InFilterName.ToString()), FName(), nullptr, InFilterQuery, bInteractiveFilter, bActiveByDefault)
27 Пустое тело функции.
```

<a id="sym-237929"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 29 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const TConstQueryFunction<bool> & InFilterQuery,const bool bInteractiveFilter,const bool bActiveByDefault)
```

AST · строки 29–34

```
32 Инициализирует — : FTedsFilterBase(InFilterName, InFilterDisplayName, InFilterToolTip, InFilterIconName, InCategory, InFilterQuery, bActiveByDefault) , bInteractiveFilter(bInteractiveFilter)
34 Пустое тело функции.
```

<a id="sym-237930"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 36 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const TConstQueryFunction<bool> & InFilterQuery,const bool bInteractiveFilter,const bool bActiveByDefault)
```

AST · строки 36–40

```
38 Инициализирует — : FTedsOutlinerFilter(InFilterName, InFilterDisplayName, FText::FromString(InFilterName.ToString()), FName(), nullptr, InFilterQuery, bInteractiveFilter, bActiveByDefault)
40 Пустое тело функции.
```

<a id="sym-237931"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 42 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const UClass * InClass,const TSharedPtr<FFilterCategory> & InCategory,const bool bInteractiveFilter,const bool bActiveByDefault)
```

AST · строки 42–45

```
43 Инициализирует — : FTedsFilterBase(InClass, InCategory, bActiveByDefault) , bInteractiveFilter(bInteractiveFilter)
45 Пустое тело функции.
```

<a id="sym-237932"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::SetSceneOutlinerImpl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 47 · function

```
void UE::Editor::Outliner::FTedsOutlinerFilter::SetSceneOutlinerImpl(const TSharedPtr<FTedsOutlinerImpl> & InTedsOutlinerImpl)
```

AST · строки 47–54

```
49 Записывает в TedsOutlinerImpl значение InTedsOutlinerImpl
50 Если (IsActiveByDefault())
52   Вызывает ActiveStateChanged(true)
```

<a id="sym-237933"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::ActiveStateChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 56 · function

```
void UE::Editor::Outliner::FTedsOutlinerFilter::ActiveStateChanged(bool bActive)
```

AST · строки 56–95

```
58 Объявляет — using namespace UE::Editor::DataStorage::Queries;
60 Объявляет — const TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin();
61 Если (ensureMsgf(TedsOutlinerImplPin, TEXT("No TedsOutliner Context was set for the %s filter."), *FilterDisplayName.ToString()))
63   Если (bActive)
65     Если (bIsClassFilter)
68       Вызывает TedsOutlinerImplPin->AddClassQueryFunction(FilterName, FilterQuery.Get<TConstQueryFunction<bool>>())
70     Иначе
70       Если (FilterQuery.IsType<QueryHandle>())
72         Вызывает TedsOutlinerImplPin->AddExternalQuery(FilterName, FilterQuery.Get<QueryHandle>())
74       Иначе
76         Вызывает TedsOutlinerImplPin->AddExternalQueryFunction(FilterName, FilterQuery.Get<TConstQueryFunction<bool>>())
79   Иначе
81     Если (bIsClassFilter)
83       Вызывает TedsOutlinerImplPin->RemoveClassQueryFunction(FilterName)
85     Иначе
85       Если (FilterQuery.IsType<QueryHandle>())
87         Вызывает TedsOutlinerImplPin->RemoveExternalQuery(FilterName)
89       Иначе
91         Вызывает TedsOutlinerImplPin->RemoveExternalQueryFunction(FilterName)
```

<a id="sym-237934"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::PassesFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFilter.cpp, строка 97 · function

```
bool UE::Editor::Outliner::FTedsOutlinerFilter::PassesFilter(SceneOutliner::FilterBarType InItem) const
```

AST · строки 97–111

```
99 Если (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
103   Если (TedsOutlinerImplPin->IsItemCompatible().IsBound())
105     Возвращает TedsOutlinerImplPin->IsItemCompatible().Execute(InItem)
110 Возвращает false
```

<a id="sym-237935"></a>

## UE::Editor::Outliner::Helpers::Private::GetActorFromTreeItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 28 · function

```
AActor * UE::Editor::Outliner::Helpers::Private::GetActorFromTreeItem(const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 28–50

```
30 Если (!Item.IsValid())
32   Возвращает nullptr
34 Если (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
36   Объявляет — using namespace UE::Editor::DataStorage;
37   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
39     Если (const RowHandle Row = TedsItem->GetRowHandle(); Storage->HasColumns<FTypedElementActorTag>(Row))
42       Если (const FTypedElementUObjectColumn* Obj = Storage->GetColumn<FTypedElementUObjectColumn>(Row))
44         Возвращает Cast<AActor>(Obj->Object.Get())
49 Возвращает nullptr
```

<a id="sym-237936"></a>

## UE::Editor::Outliner::Helpers::Private::CollectDescendantActors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 52 · function

```
void UE::Editor::Outliner::Helpers::Private::CollectDescendantActors(SSceneOutliner & Outliner,const FSceneOutlinerTreeItemPtr & Root,bool bCollectImmediateChildrenOnly,TArray<AActor * > & OutActors)
```

AST · строки 52–123

```
54 Объявляет — using namespace UE::Editor::DataStorage;
56 Если (!Root.IsValid())
58   Завершает вызов без значения
60 Объявляет — const FTedsOutlinerTreeItem* TedsRoot = Root->CastTo<FTedsOutlinerTreeItem>();
61 Если (!TedsRoot)
63   Завершает вызов без значения
65 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
66 Если (!Storage)
68   Завершает вызов без значения
71 Объявляет — const FHierarchyHandle Hierarchy = Storage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
72 Если (!Storage->IsValidHierarchyHandle(Hierarchy))
74   Завершает вызов без значения
77 Объявляет — const TSharedRef<ISceneOutliner> OutlinerRef = StaticCastSharedRef<ISceneOutliner>(Outliner.AsShared());
78 Вызывает Outliner.SetItemExpansion(Root, true)
80 Объявляет — auto Visit = [OutlinerRef, &OutActors, bExpand = !bCollectImmediateChildrenOnly](const ICoreProvider& Storage, RowHandle Row) { if (Storage.HasColumns<FTypedElementActorTag>(Row)) { if (const FTypedElementUObjectColumn* ObjectColumn = Storage.GetColumn<FTypedElementUObjectColumn>(Row)) { if (AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { OutActors.Add(Actor); } } } // Only expand non-immediate actors because the root was already expanded for them. if (bExpand) { if (FSceneOutlinerTreeItemPtr Item = Helpers::GetTreeItemFromRowHandle(&Storage, OutlinerRef, Row)) { OutlinerRef->SetItemExpansion(Item, true); } } };
102 Объявляет — const RowHandle RootRow = TedsRoot->GetRowHandle();
103 Если (bCollectImmediateChildrenOnly)
105   Вызывает Storage->IterateChildren(Hierarchy, RootRow, [&Visit](const ICoreProvider& Storage, RowHandle Child) -> bool { Visit(Storage, Child); return true; })
112 Иначе
114   Вызывает Storage->WalkDepthFirst(Hierarchy, RootRow, [RootRow, &Visit](const ICoreProvider& Storage, RowHandle, RowHandle Target) { if (Target != RootRow) { Visit(Storage, Target); } })
```

<a id="sym-237937"></a>

## UE::Editor::Outliner::Helpers::Private::CollectDescendantActors::__anon49487b540102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 81 · function

```
UE::Editor::Outliner::Helpers::Private::CollectDescendantActors::__anon49487b540102(const ICoreProvider& Storage, RowHandle Row)
```

Лямбда AST · строки 81–100

```
80 Захват лямбды — [OutlinerRef, &OutActors, bExpand = !bCollectImmediateChildrenOnly]
82 Если (Storage.HasColumns<FTypedElementActorTag>(Row))
84   Если (const FTypedElementUObjectColumn* ObjectColumn = Storage.GetColumn<FTypedElementUObjectColumn>(Row))
86     Если (AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
88       Вызывает OutActors.Add(Actor)
93 Если (bExpand)
95   Если (FSceneOutlinerTreeItemPtr Item = Helpers::GetTreeItemFromRowHandle(&Storage, OutlinerRef, Row))
97     Вызывает OutlinerRef->SetItemExpansion(Item, true)
```

<a id="sym-237938"></a>

## UE::Editor::Outliner::Helpers::Private::CollectDescendantActors::__anon49487b540202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 107 · function

```
bool UE::Editor::Outliner::Helpers::Private::CollectDescendantActors::__anon49487b540202(const ICoreProvider& Storage, RowHandle Child)
```

Лямбда AST · строки 107–110

```
106 Захват лямбды — [&Visit]
108 Вызывает Visit(Storage, Child)
109 Возвращает true
```

<a id="sym-237939"></a>

## UE::Editor::Outliner::Helpers::Private::CollectDescendantActors::__anon49487b540302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 116 · function

```
UE::Editor::Outliner::Helpers::Private::CollectDescendantActors::__anon49487b540302(const ICoreProvider& Storage, RowHandle, RowHandle Target)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [RootRow, &Visit]
117 Если (Target != RootRow)
119   Вызывает Visit(Storage, Target)
```

<a id="sym-237940"></a>

## UE::Editor::Outliner::Helpers::Private::RegisterNewFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 125 · function

```
void UE::Editor::Outliner::Helpers::Private::RegisterNewFolder(ICoreProvider & Storage,const SSceneOutliner & Outliner,RowHandle NewFolderRow)
```

AST · строки 125–141

```
127 Если (!Storage.IsRowAvailable(NewFolderRow))
129   Завершает вызов без значения
132 Объявляет — const RowHandle OutlinerRow = Storage.LookupMappedRow(MappingDomain,FMapKey(Outliner.GetOutlinerIdentifier()));
134 Если (const FTedsOutlinerPendingItemActionsColumn* Column = Storage.GetColumn<FTedsOutlinerPendingItemActionsColumn>(OutlinerRow))
136   Если (Column->OnRegisterPendingItemActions)
138     Вызывает Column->OnRegisterPendingItemActions->Broadcast(NewFolderRow, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
```

<a id="sym-237941"></a>

## UE::Editor::Outliner::Helpers::GetFolders

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 145 · function

```
TArray<FFolder> UE::Editor::Outliner::Helpers::GetFolders(ICoreProvider & Storage,const TArray<FSceneOutlinerTreeItemPtr> & Items)
```

AST · строки 145–166

```
147 Объявляет — TArray<FFolder> Folders;
148 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : Items)
150   Если (Item.IsValid())
152     Если (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
154       Объявляет — const RowHandle Row = TedsItem->GetRowHandle();
155       Если (const FFolderCompatibilityColumn* FolderColumn = Storage.GetColumn<FFolderCompatibilityColumn>(Row))
157         Если (!FolderColumn->Folder.IsNone())
159           Вызывает Folders.Emplace(FolderColumn->Folder)
165 Возвращает Folders
```

<a id="sym-237942"></a>

## UE::Editor::Outliner::Helpers::SelectDescendantActors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 168 · function

```
void UE::Editor::Outliner::Helpers::SelectDescendantActors(SSceneOutliner & Outliner,const TArray<FSceneOutlinerTreeItemPtr> & Roots,bool bSelectImmediateChildrenOnly)
```

AST · строки 168–194

```
170 Если (!GEditor)
172   Завершает вызов без значения
175 Объявляет — TArray<AActor*> ActorsToSelect;
176 Перебор — for (const FSceneOutlinerTreeItemPtr& Root : Roots)
178   Вызывает Private::CollectDescendantActors(Outliner, Root, bSelectImmediateChildrenOnly, ActorsToSelect)
180 Если (ActorsToSelect.IsEmpty())
182   Завершает вызов без значения
185 Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/ false, /*bDeselectBSPSurfs*/ true)
186 Объявляет — USelection* Selection = GEditor->GetSelectedActors();
187 Вызывает Selection->BeginBatchSelectOperation()
188 Перебор — for (AActor* Actor : ActorsToSelect)
190   Вызывает GEditor->SelectActor(Actor, /*bInSelected*/ true, /*bNotify*/ false)
192 Вызывает Selection->EndBatchSelectOperation(/*bNotify*/ false)
193 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-237943"></a>

## UE::Editor::Outliner::Helpers::CreateFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 196 · function

```
FFolder UE::Editor::Outliner::Helpers::CreateFolder(ICoreProvider & Storage,const SSceneOutliner & Outliner,UWorld & World,const FSceneOutlinerTreeItemPtr & ParentFolder)
```

AST · строки 196–220

```
198 Объявляет — FFolder Folder = FFolder::GetInvalidFolder();
200 Если (ParentFolder.IsValid())
202   Если (const FTedsOutlinerTreeItem* TedsItem = ParentFolder->CastTo<FTedsOutlinerTreeItem>())
204     Объявляет — const RowHandle Row = TedsItem->GetRowHandle();
205     Если (const FFolderCompatibilityColumn* FolderColumn = Storage.GetColumn<FFolderCompatibilityColumn>(Row))
207       Записывает в Folder значение FolderColumn->Folder
212 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
214 Объявляет — FFolder NewFolder = FActorFolders::Get().GetDefaultFolderName(World, Folder);
215 Вызывает FActorFolders::Get().CreateFolder(World, NewFolder)
217 Вызывает Private::RegisterNewFolder(Storage, Outliner, ActorFolders::LookupMappedRow(&Storage, NewFolder))
219 Возвращает NewFolder
```

<a id="sym-237944"></a>

## UE::Editor::Outliner::Helpers::CreateFolderForSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerFolderHelpers.cpp, строка 222 · function

```
FFolder UE::Editor::Outliner::Helpers::CreateFolderForSelection(ICoreProvider & Storage,const SSceneOutliner & Outliner,UWorld & World,const TArray<FSceneOutlinerTreeItemPtr> & SelectedFolderItems)
```

AST · строки 222–234

```
224 Объявляет — TArray<FFolder> SelectedFolders = GetFolders(Storage, SelectedFolderItems);
226 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
228 Объявляет — const FFolder NewFolder = FActorFolders::Get().GetDefaultFolderForSelection(World, &SelectedFolders);
229 Вызывает FActorFolders::Get().CreateFolderContainingSelection(World, NewFolder)
231 Вызывает Private::RegisterNewFolder(Storage, Outliner, ActorFolders::LookupMappedRow(&Storage, NewFolder))
233 Возвращает NewFolder
```

<a id="sym-237945"></a>

## UE::Editor::Outliner::Helpers::GetTreeItemFromRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 36 · function

```
FSceneOutlinerTreeItemPtr UE::Editor::Outliner::Helpers::GetTreeItemFromRowHandle(const DataStorage::ICoreProvider * Storage,TSharedRef<ISceneOutliner> InOutliner,DataStorage::RowHandle InRowHandle)
```

AST · строки 36–61

```
39 Объявляет — FSceneOutlinerTreeItemPtr Item = InOutliner->GetTreeItem(InRowHandle);
41 Если (Item)
43   Возвращает Item
47 Объявляет — DataStorage::RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, DataStorage::FMapKey(InOutliner->GetOutlinerIdentifier()));
49 Если (Storage->IsRowAvailable(OutlinerRow))
51   Если (const FTedsOutlinerDealiaserColumn* DealiaserColumn = Storage->GetColumn<FTedsOutlinerDealiaserColumn>(OutlinerRow))
53     Если (DealiaserColumn->Dealiaser.IsBound())
55       Возвращает InOutliner->GetTreeItem(DealiaserColumn->Dealiaser.Execute(InRowHandle))
59 Возвращает nullptr
```

<a id="sym-237946"></a>

## UE::Editor::Outliner::Helpers::RegisterOutlinerDealiaser

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 63 · function

```
bool UE::Editor::Outliner::Helpers::RegisterOutlinerDealiaser(DataStorage::ICoreProvider * Storage,TSharedRef<ISceneOutliner> InOutliner,const FTreeItemIDDealiaser & InDealiaser)
```

AST · строки 63–74

```
65 Объявляет — DataStorage::RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, DataStorage::FMapKey(InOutliner->GetOutlinerIdentifier()));
67 Если (Storage->IsRowAvailable(OutlinerRow))
69   Вызывает Storage->AddColumn(OutlinerRow, FTedsOutlinerDealiaserColumn{.Dealiaser = InDealiaser})
70   Возвращает true
73 Возвращает false
```

<a id="sym-237947"></a>

## UE::Editor::Outliner::Helpers::GetTedsOutlinerTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 76 · function

```
FName UE::Editor::Outliner::Helpers::GetTedsOutlinerTableName()
```

Возвращает результат TEXT с аргументами "Editor_TedsOutlinerTable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает TEXT("Editor_TedsOutlinerTable")
```

<a id="sym-237948"></a>

## UE::Editor::Outliner::Helpers::RefreshLevelEditorOutliners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 81 · function

```
void UE::Editor::Outliner::Helpers::RefreshLevelEditorOutliners()
```

AST · строки 81–85

```
83 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
84 Вызывает LevelEditorModule.RefreshLevelEditorOutliners()
```

<a id="sym-237949"></a>

## UE::Editor::Outliner::Helpers::OrderColumnGroup

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 87 · function

```
bool UE::Editor::Outliner::Helpers::OrderColumnGroup(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumnGroup,const FTedsOutlinerColumnDescription & InColumnDescription,const uint8 InDefaultStartingPriorityIndex,TMap<TWeakObjectPtr<const UScriptStruct>,uint8> & OutOrderedColumnMap)
```

AST · строки 87–193

```
93 Если (InColumnGroup.IsEmpty())
95   Возвращает false
97 Операция — using FColumnPriorityRelation = FTedsOutlinerColumnParams::FColumnPriorityRelation;
98 Операция — using EColumnPriorityRelation = FColumnPriorityRelation::EColumnPriorityRelation;
102 Объявляет — static constexpr uint32 InlineColumnCount = 8;
103 Объявляет — const int ColumnCount = InColumnGroup.Num();
105 Объявляет — TMap<TWeakObjectPtr<const UScriptStruct>, TArray<TWeakObjectPtr<const UScriptStruct>, TInlineAllocator<InlineColumnCount>>, TInlineSetAllocator<InlineColumnCount>> ColumnOrderGraph;
107 Объявляет — TMap<TWeakObjectPtr<const UScriptStruct>, int, TInlineSetAllocator<InlineColumnCount>> InDegree;
108 Вызывает ColumnOrderGraph.Reserve(ColumnCount)
109 Вызывает InDegree.Reserve(ColumnCount)
112 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InColumnGroup)
114   Вызывает ColumnOrderGraph.Add(Column, {})
115   Вызывает InDegree.Add(Column, 0)
119 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InColumnGroup)
121   Если (Column.IsValid())
123     Если (const FTedsOutlinerColumnParams* Params = InColumnDescription.FindColumnParams(Column))
125       Объявляет — const FColumnPriorityRelation& PriorityRelation = Params->PriorityRelation;
126       Если (PriorityRelation.RelatedColumn.IsValid() && InColumnGroup.Contains(PriorityRelation.RelatedColumn))
128         Если (PriorityRelation.PriorityRelation == EColumnPriorityRelation::Before)
130           Вызывает ColumnOrderGraph[Column].Add(PriorityRelation.RelatedColumn)
131           Операция — InDegree[PriorityRelation.RelatedColumn]++
133         Иначе
133           Если (PriorityRelation.PriorityRelation == EColumnPriorityRelation::After)
135             Вызывает ColumnOrderGraph[PriorityRelation.RelatedColumn].Add(Column)
136             Операция — InDegree[Column]++
143 Объявляет — TQueue<TWeakObjectPtr<const UScriptStruct>> OrderQueue;
144 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> FinalGroupOrder;
145 Вызывает FinalGroupOrder.Reserve(ColumnCount)
147 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InColumnGroup)
149   Если (InDegree[Column] == 0)
151     Вызывает OrderQueue.Enqueue(Column)
155 Цикл с условием — while (!OrderQueue.IsEmpty())
157   Объявляет — TWeakObjectPtr<const UScriptStruct> CurrentColumn;
158   Вызывает OrderQueue.Dequeue(CurrentColumn)
159   Вызывает FinalGroupOrder.Add(CurrentColumn)
161   Перебор — for(const TWeakObjectPtr<const UScriptStruct>& FolRightingColumn : ColumnOrderGraph[CurrentColumn])
163     Операция — InDegree[FolRightingColumn]--
164     Если (InDegree[FolRightingColumn] == 0)
166       Вызывает OrderQueue.Enqueue(FolRightingColumn)
172 Объявляет — int32 PriorityIndexOffset = 0;
173 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : FinalGroupOrder)
175   Если (Column.IsValid())
177     Вызывает OutOrderedColumnMap.Add(Column, static_cast<uint8>(FMath::Clamp(InDefaultStartingPriorityIndex + static_cast<uint8>( FMath::Clamp(PriorityIndexOffset, 0, 255)), 0, 255)))
180     Операция — ++PriorityIndexOffset
186 Если (ensureAlwaysMsgf(FinalGroupOrder.Num() == ColumnCount, TEXT("The TEDS Outliner Column order contains a circular priority relation, " "the order will be incorrect until fixed.")))
190   Возвращает true
192 Возвращает false
```

<a id="sym-237950"></a>

## UE::Editor::Outliner::Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 195 · function

```
bool UE::Editor::Outliner::Helpers::OrderColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns,const FTedsOutlinerColumnDescription & InColumnDescription,TMap<TWeakObjectPtr<const UScriptStruct>,uint8> & OutOrderedColumnMap)
```

AST · строки 195–240

```
198 Операция — using EColumnPriorityGroup = FTedsOutlinerColumnParams::EColumnPriorityGroup;
200 Объявляет — const int ColumnTypeNum = InColumns.Num();
201 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> LeftPriorityColumns, MiddlePriorityColumns, RightPriorityColumns;
202 Вызывает LeftPriorityColumns.Reserve(ColumnTypeNum)
203 Вызывает MiddlePriorityColumns.Reserve(ColumnTypeNum)
204 Вызывает RightPriorityColumns.Reserve(ColumnTypeNum)
207 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : InColumns)
209   Если (const FTedsOutlinerColumnParams* FoundColumnParams = InColumnDescription.FindColumnParams(ColumnType))
211     Выбор ветви — switch (FoundColumnParams->PriorityGroup)
213       Ветка EColumnPriorityGroup::Left
214         Вызывает LeftPriorityColumns.Add(ColumnType)
215         Выходит из ближайшего цикла или switch — break;
216       Ветка EColumnPriorityGroup::Right
217         Вызывает RightPriorityColumns.Add(ColumnType)
218         Выходит из ближайшего цикла или switch — break;
219       Ветка EColumnPriorityGroup::Middle
220       Ветка default
221         Вызывает MiddlePriorityColumns.Add(ColumnType)
224   Иначе
226     Вызывает MiddlePriorityColumns.Add(ColumnType)
230 Объявляет — constexpr uint8 DefaultLeftPriorityIndex = 0;
231 Объявляет — constexpr uint8 DefaultMiddlePriorityIndex = 85;
232 Объявляет — constexpr uint8 DefaultRightPriorityIndex = 170;
234 Объявляет — bool bColumnsOrderedSuccessfully = true;
236 Обновляет bColumnsOrderedSuccessfully операцией &= с OrderColumnGroup(LeftPriorityColumns, InColumnDescription, DefaultLeftPriorityIndex, OutOrderedColumnMap)
237 Обновляет bColumnsOrderedSuccessfully операцией &= с OrderColumnGroup(MiddlePriorityColumns, InColumnDescription, DefaultMiddlePriorityIndex, OutOrderedColumnMap)
238 Обновляет bColumnsOrderedSuccessfully операцией &= с OrderColumnGroup(RightPriorityColumns, InColumnDescription, DefaultRightPriorityIndex, OutOrderedColumnMap)
239 Возвращает bColumnsOrderedSuccessfully
```

<a id="sym-237951"></a>

## UE::Editor::Outliner::Helpers::GetHighlightTextAttribute

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 242 · function

```
TAttribute<FText> UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(ICoreProvider * DataStorage,RowHandle WidgetRow)
```

AST · строки 242–247

```
244 Объявляет — const RowHandle OutlinerRow = TableViewerUtils::GetTableViewerUiRow(DataStorage, WidgetRow);
245 Объявляет — FAttributeBinder Binder(OutlinerRow, DataStorage);
246 Возвращает Binder.BindData(&FHighlightTextColumn::HighlightText)
```

<a id="sym-237952"></a>

## UE::Editor::Outliner::Helpers::FindOutlinerColumnFromTedsColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 249 · function

```
FName UE::Editor::Outliner::Helpers::FindOutlinerColumnFromTedsColumns(const DataStorage::ICoreProvider * Storage,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> TEDSColumns)
```

AST · строки 249–257

```
251 Если (const USceneOutlinerTedsBridgeFactory* Factory = Storage->FindFactory<USceneOutlinerTedsBridgeFactory>())
253   Возвращает Factory->FindOutlinerColumnFromTedsColumns(TEDSColumns)
256 Возвращает NAME_None
```

<a id="sym-237953"></a>

## UE::Editor::Outliner::Helpers::RemoveTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 259 · function

```
void UE::Editor::Outliner::Helpers::RemoveTedsColumnMappingToOutlinerColumn(DataStorage::ICoreProvider * Storage,TWeakObjectPtr<const UScriptStruct> TEDSColumnToRemove)
```

AST · строки 259–265

```
261 Если (USceneOutlinerTedsBridgeFactory* Factory = Storage->FindFactory<USceneOutlinerTedsBridgeFactory>())
263   Вызывает Factory->RemoveTedsColumnMappingToOutlinerColumn(TEDSColumnToRemove)
```

<a id="sym-237954"></a>

## UE::Editor::Outliner::Helpers::AddTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 267 · function

```
void UE::Editor::Outliner::Helpers::AddTedsColumnMappingToOutlinerColumn(DataStorage::ICoreProvider * Storage,TWeakObjectPtr<const UScriptStruct> TEDSColumnToAdd,const FName & OutlinerColumnId)
```

AST · строки 267–273

```
269 Если (USceneOutlinerTedsBridgeFactory* Factory = Storage->FindFactory<USceneOutlinerTedsBridgeFactory>())
271   Вызывает Factory->AddTedsColumnMappingToOutlinerColumn(TEDSColumnToAdd, OutlinerColumnId)
```

<a id="sym-237955"></a>

## UE::Editor::Outliner::Helpers::CheckValidFilterQueryHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 275 · function

```
bool UE::Editor::Outliner::Helpers::CheckValidFilterQueryHandle(const DataStorage::QueryHandle & InQueryHandle)
```

AST · строки 275–287

```
277 Объявляет — using namespace UE::Editor::DataStorage;
279 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
280 Если (ensureMsgf(Storage, TEXT("TEDS must be initialized before TEDS Filters")))
282   Объявляет — const EQueryCallbackType QueryHandleCallbackType = Storage->GetQueryDescription(InQueryHandle).Callback.Type;
283   Возвращает ensureMsgf(QueryHandleCallbackType == EQueryCallbackType::None || QueryHandleCallbackType == EQueryCallbackType::Processor, TEXT("TEDS Filters cannot accept Observer Query Handles."))
286 Возвращает false
```

<a id="sym-237956"></a>

## UE::Editor::Outliner::Helpers::ConvertLegacyFiltersToTedsFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 289 · function

```
void UE::Editor::Outliner::Helpers::ConvertLegacyFiltersToTedsFilters(FSceneOutlinerFilterBarOptions & LegacyFilters,TArray<TSharedPtr<FTedsOutlinerFilter>> & TedsFilters,const TMap<FName,TVariant<QueryHandle,TConstQueryFunction<bool>>> & FilterConversionMap,TMap<FName,TArray<TSharedPtr<FFilterCategory>>> & OutTypeFilterCategoryMap)
```

AST · строки 289–338

```
293 Перебор — for (const TSharedRef<FCustomClassFilterData>& LegacyClassFilter : LegacyFilters.CustomClassFilters)
295   Объявляет — const TArray<TSharedPtr<FFilterCategory>> Categories = LegacyClassFilter->GetCategories();
297   Вызывает TedsFilters.Add(MakeShared<FTedsOutlinerFilter>(LegacyClassFilter->GetClass(), Categories.IsEmpty() ? nullptr : Categories[0]))
299   Если (Categories.Num() > 1)
301     Объявляет — TArray<TSharedPtr<FFilterCategory>>& ExtraCategories = OutTypeFilterCategoryMap.FindOrAdd(LegacyClassFilter->GetClass()->GetFName());
302     Цикл — for (int32 i = 1; i < Categories.Num(); ++i)
304       Вызывает ExtraCategories.AddUnique(Categories[i])
308 Вызывает LegacyFilters.CustomClassFilters.Empty()
310 Перебор — for (const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>>& CustomFilter : LegacyFilters.CustomFilters)
312   Объявляет — const FName FilterName = FName(*CustomFilter->GetName());
313   Если (const TVariant<QueryHandle, TConstQueryFunction<bool>>* FilterFunction = FilterConversionMap.Find(FilterName))
315     Если (FilterFunction->IsType<QueryHandle>())
317       Вызывает TedsFilters.Add(MakeShared<FTedsOutlinerFilter>( FilterName, CustomFilter->GetDisplayName(), CustomFilter->GetToolTipText(), CustomFilter->GetIconName(), CustomFilter->GetCategory(), FilterFunction->Get<QueryHandle>()))
325     Иначе
325       Если (FilterFunction->IsType<TConstQueryFunction<bool>>())
327         Вызывает TedsFilters.Add(MakeShared<FTedsOutlinerFilter>( FilterName, CustomFilter->GetDisplayName(), CustomFilter->GetToolTipText(), CustomFilter->GetIconName(), CustomFilter->GetCategory(), FilterFunction->Get<TConstQueryFunction<bool>>()))
337 Вызывает LegacyFilters.CustomFilters.Empty()
```

<a id="sym-237957"></a>

## UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 340 · function

```
TAttribute<FSlateColor> UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor(TNotNull<DataStorage::ICoreProvider * > DataStorage,DataStorage::RowHandle DataRow,DataStorage::RowHandle WidgetRow)
```

AST · строки 340–415

```
343 Объявляет — TOptional<FLinearColor> ColorOverride;
344 Если (DataStorage->HasColumns<DataStorage::FPieObjectTag, FTypedElementActorTag>(DataRow))
346   Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(DataRow))
348     Если (const UObject* Object = ObjectColumn->Object.Get())
350       Если (!GEditor->ObjectsThatExistInEditorWorld.Get(Object))
352         Записывает в ColorOverride значение FLinearColor(0.9f, 0.8f, 0.4f)
358 Возвращает MakeAttributeLambda([DataStorage, WidgetRow, DataRow, ColorOverride]() -> FSlateColor { if (ColorOverride.IsSet()) { return ColorOverride.GetValue(); } if (FLevelInstanceEditingColumn* LevelInstanceEditingColumn = DataStorage->GetColumn<FLevelInstanceEditingColumn>(DataRow)) { switch (LevelInstanceEditingColumn->EditMode) { case ILevelInstanceEditorModule::ELevelInstanceEditMode::None: break; case ILevelInstanceEditorModule::ELevelInstanceEditMode::Original: return FAppStyle::Get().GetSlateColor("Colors.AccentGreen").GetSpecifiedColor(); case ILevelInstanceEditorModule::ELevelInstanceEditMode::Override: return FAppStyle::Get().GetSlateColor("Colors.AccentBlue").GetSpecifiedColor(); default: break; } } if (DataStorage->HasColumns<FInLevelInstanceTag>(DataRow)) { if (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(DataRow)) { if (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { if (!Actor->SupportsSubRootSelection()) { const RowHandle ParentLevelInstanceRow = LevelInstance::FindContainingLevelInstanceRow(DataStorage, DataRow); if (ParentLevelInstanceRow != InvalidRowHandle && !DataStorage->HasColumns<FLevelInstanceEditingColumn>(ParentLevelInstanceRow)) { return FSlateColor(FSceneOutlinerCommonLabelData::DarkColor); } } } } } if (const FSceneOutlinerColumn* OutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(WidgetRow)) { if (const TSharedPtr<ISceneOutliner> Outliner = OutlinerColumn->Outliner.Pin()) { if (const FSceneOutlinerTreeItemPtr TreeItemPtr = Helpers::GetTreeItemFromRowHandle(DataStorage, Outliner.ToSharedRef(), DataRow)) { if (TOptional<FLinearColor> ForegroundColor = FSceneOutlinerCommonLabelData::GetForegroundColor(Outliner, *TreeItemPtr); ForegroundColor.IsSet()) { return ForegroundColor.GetValue(); } } } } return FSlateColor::UseForeground(); })
```

<a id="sym-237958"></a>

## UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor::__anon1eb726180102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 359 · function

```
FSlateColor UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor::__anon1eb726180102()
```

Лямбда AST · строки 359–413

```
358 Захват лямбды — [DataStorage, WidgetRow, DataRow, ColorOverride]
360 Если (ColorOverride.IsSet())
362   Возвращает ColorOverride.GetValue()
365 Если (FLevelInstanceEditingColumn* LevelInstanceEditingColumn = DataStorage->GetColumn<FLevelInstanceEditingColumn>(DataRow))
367   Выбор ветви — switch (LevelInstanceEditingColumn->EditMode)
369     Ветка ILevelInstanceEditorModule::ELevelInstanceEditMode::None
370       Выходит из ближайшего цикла или switch — break;
371     Ветка ILevelInstanceEditorModule::ELevelInstanceEditMode::Original
372       Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen").GetSpecifiedColor()
373     Ветка ILevelInstanceEditorModule::ELevelInstanceEditMode::Override
374       Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentBlue").GetSpecifiedColor()
375     Ветка default
376       Выходит из ближайшего цикла или switch — break;
380 Если (DataStorage->HasColumns<FInLevelInstanceTag>(DataRow))
382   Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(DataRow))
384     Если (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
386       Если (!Actor->SupportsSubRootSelection())
388         Объявляет — const RowHandle ParentLevelInstanceRow = LevelInstance::FindContainingLevelInstanceRow(DataStorage, DataRow);
389         Если (ParentLevelInstanceRow != InvalidRowHandle && !DataStorage->HasColumns<FLevelInstanceEditingColumn>(ParentLevelInstanceRow))
391           Возвращает FSlateColor(FSceneOutlinerCommonLabelData::DarkColor)
398 Если (const FSceneOutlinerColumn* OutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(WidgetRow))
400   Если (const TSharedPtr<ISceneOutliner> Outliner = OutlinerColumn->Outliner.Pin())
402     Если (const FSceneOutlinerTreeItemPtr TreeItemPtr = Helpers::GetTreeItemFromRowHandle(DataStorage, Outliner.ToSharedRef(), DataRow))
404       Если (TOptional<FLinearColor> ForegroundColor = FSceneOutlinerCommonLabelData::GetForegroundColor(Outliner, *TreeItemPtr); ForegroundColor.IsSet())
406         Возвращает ForegroundColor.GetValue()
412 Возвращает FSlateColor::UseForeground()
```

<a id="sym-237959"></a>

## UE::Editor::Outliner::Helpers::GetRowHandleFromOutlinerItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 417 · function

```
RowHandle UE::Editor::Outliner::Helpers::GetRowHandleFromOutlinerItem(ICoreProvider & DataStorage,const ICompatibilityProvider & Compatibility,const RowHandle OutlinerRow,const ISceneOutlinerTreeItem & Item)
```

AST · строки 417–460

```
419 Если (const FTedsOutlinerTreeItem* TedsItem = Item.CastTo<FTedsOutlinerTreeItem>())
421   Возвращает TedsItem->GetRowHandle()
424 Если (const FFolderTreeItem* FolderItem = Item.CastTo<FFolderTreeItem>())
426   Если (const FFolder& Folder = FolderItem->GetFolder(); !Folder.IsNone())
428     Возвращает ActorFolders::LookupMappedRow(&DataStorage, Folder)
432   Если (const FTypedElementWorldColumn* WorldColumn = DataStorage.GetColumn<FTypedElementWorldColumn>(OutlinerRow))
434     Если (UWorld* World = WorldColumn->World.Get())
436       Возвращает Compatibility.FindRowWithCompatibleObject(World)
441 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
443   Если (AActor* Actor = ActorItem->Actor.Get())
445     Возвращает Compatibility.FindRowWithCompatibleObject(Actor)
447   Возвращает InvalidRowHandle
450 Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
452   Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
454     Возвращает DataStorage.LookupMappedRow(UnloadedActor::GetActorDescMappingDomain(), UnloadedActor::GetActorDescMappingKey(ActorDescInstance))
456   Возвращает InvalidRowHandle
459 Возвращает InvalidRowHandle
```

<a id="sym-237960"></a>

## UE::Editor::Outliner::Helpers::LevelInstance::FindContainingLevelInstanceRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 464 · function

```
RowHandle UE::Editor::Outliner::Helpers::LevelInstance::FindContainingLevelInstanceRow(const ICoreProvider * DataStorage,RowHandle InRow)
```

AST · строки 464–489

```
466 Если (!DataStorage || InRow == InvalidRowHandle)
468   Возвращает InvalidRowHandle
470 Если (!DataStorage->HasColumns<FInLevelInstanceTag>(InRow))
472   Возвращает InvalidRowHandle
474 Объявляет — const FHierarchyHandle Hierarchy = DataStorage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
475 Если (!DataStorage->IsValidHierarchyHandle(Hierarchy))
477   Возвращает InvalidRowHandle
479 Объявляет — RowHandle Current = DataStorage->GetParentRow(Hierarchy, InRow);
480 Цикл с условием — while (Current != InvalidRowHandle)
482   Если (DataStorage->HasColumns<FLevelInstanceTag>(Current))
484     Возвращает Current
486   Записывает в Current значение DataStorage->GetParentRow(Hierarchy, Current)
488 Возвращает InvalidRowHandle
```

<a id="sym-237961"></a>

## UE::Editor::Outliner::Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHelpers.cpp, строка 491 · function

```
bool UE::Editor::Outliner::Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy(const ICoreProvider * DataStorage,RowHandle InRow)
```

AST · строки 491–512

```
493 Если (!DataStorage || InRow == InvalidRowHandle)
495   Возвращает false
497 Объявляет — const FHierarchyHandle Hierarchy = DataStorage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
498 Если (!DataStorage->IsValidHierarchyHandle(Hierarchy))
500   Возвращает false
502 Объявляет — RowHandle Current = DataStorage->GetParentRow(Hierarchy, InRow);
503 Цикл с условием — while (Current != InvalidRowHandle)
505   Если (DataStorage->HasColumns<FLevelInstanceEditingColumn>(Current))
507     Возвращает true
509   Записывает в Current значение DataStorage->GetParentRow(Hierarchy, Current)
511 Возвращает false
```

<a id="sym-237962"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::FTedsOutlinerHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.cpp, строка 19 · function

```
UE::Editor::Outliner::FTedsOutlinerHierarchy::FTedsOutlinerHierarchy(FTedsOutlinerMode * InMode,const TSharedRef<FTedsOutlinerImpl> & InTedsOutlinerImpl)
```

AST · строки 19–30

```
21 Инициализирует — : ISceneOutlinerHierarchy(InMode) , TedsOutlinerImpl(InTedsOutlinerImpl)
24 Записывает в HierarchyChangedHandle значение TedsOutlinerImpl->OnHierarchyChanged().AddLambda([this](FSceneOutlinerHierarchyChangedData EventData) { HierarchyChangedEvent.Broadcast(EventData); })
29 Вызывает TedsOutlinerImpl->RecompileQueries()
```

<a id="sym-237963"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::FTedsOutlinerHierarchy::__anonb69215240102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.cpp, строка 25 · function

```
UE::Editor::Outliner::FTedsOutlinerHierarchy::FTedsOutlinerHierarchy::__anonb69215240102(FSceneOutlinerHierarchyChangedData EventData)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [this]
26 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-237964"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::~FTedsOutlinerHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.cpp, строка 32 · function

```
UE::Editor::Outliner::FTedsOutlinerHierarchy::~FTedsOutlinerHierarchy()
```

AST · строки 32–35

```
34 Вызывает TedsOutlinerImpl->OnHierarchyChanged().Remove(HierarchyChangedHandle)
```

<a id="sym-237965"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.cpp, строка 37 · function

```
void UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

Передаёт управление TedsOutlinerImpl->CreateItemsFromQuery с аргументами OutItems, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает TedsOutlinerImpl->CreateItemsFromQuery(OutItems, Mode)
```

<a id="sym-237966"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateChildren

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.cpp, строка 42 · function

```
void UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

Передаёт управление TedsOutlinerImpl->CreateChildren с аргументами Item, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 42–46

```
45 Вызывает TedsOutlinerImpl->CreateChildren(Item, OutChildren)
```

<a id="sym-237967"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::FindOrCreateParentItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.cpp, строка 48 · function

```
FSceneOutlinerTreeItemPtr UE::Editor::Outliner::FTedsOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 48–78

```
51 Объявляет — using namespace UE::Editor::DataStorage;
52 Объявляет — const FTedsOutlinerTreeItem* TedsTreeItem = Item.CastTo<FTedsOutlinerTreeItem>();
53 Объявляет — const ICoreProvider* Storage = TedsOutlinerImpl->GetStorage();
56 Если (!TedsTreeItem)
58   Возвращает nullptr
61 Объявляет — const RowHandle ParentRowHandle = TedsOutlinerImpl->GetParentRow(TedsTreeItem->GetRowHandle());
63 Если (!Storage->IsRowAvailable(ParentRowHandle))
65   Возвращает nullptr
68 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentRowHandle))
70   Возвращает *ParentItem
72 Иначе
72   Если (bCreate)
74     Возвращает Mode->CreateItemFor<FTedsOutlinerTreeItem>(FTedsOutlinerTreeItem(ParentRowHandle, TedsOutlinerImpl), TedsOutlinerImpl->ShouldForceShowParentRows())
77 Возвращает nullptr
```

<a id="sym-237968"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::FTedsOutlinerHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.h, строка 22 · prototype

```
UE::Editor::Outliner::FTedsOutlinerHierarchy::FTedsOutlinerHierarchy(FTedsOutlinerMode * InMode,const TSharedRef<FTedsOutlinerImpl> & InTedsOutlinerImpl)
```

[Разбор связанной реализации](symbols-0238.md#sym-237962)

<a id="sym-237969"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::~FTedsOutlinerHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.h, строка 23 · prototype

```
UE::Editor::Outliner::FTedsOutlinerHierarchy::~FTedsOutlinerHierarchy()
```

[Разбор связанной реализации](symbols-0238.md#sym-237964)

<a id="sym-237970"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.h, строка 26 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237965)

Комментарий исходника

```
Create a linearization of all applicable items in the hierarchy
```

<a id="sym-237971"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateChildren

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.h, строка 28 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237966)

Комментарий исходника

```
Create a linearization of all direct and indirect children of a given item in the hierarchy
```

<a id="sym-237972"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchy::FindOrCreateParentItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchy.h, строка 30 · prototype

```
FSceneOutlinerTreeItemPtr UE::Editor::Outliner::FTedsOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-0238.md#sym-237967)

Комментарий исходника

```
Find or optionally create a parent item for a given tree item
```

<a id="sym-237973"></a>

## UE::Editor::Outliner::Private::HasItemParentChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 16 · function

```
bool UE::Editor::Outliner::Private::HasItemParentChanged(DataStorage::IQueryContext & Context,DataStorage::RowHandle Row,DataStorage::RowHandle ParentRowHandle,ISceneOutliner & SceneOutliner)
```

AST · строки 16–43

```
18 Объявляет — const FSceneOutlinerTreeItemPtr Item = SceneOutliner.GetTreeItem(Row, true);
21 Если (!Item)
23   Возвращает false
26 Объявляет — const FSceneOutlinerTreeItemPtr ParentItem = Item->GetParent();
29 Если (!ParentItem)
31   Возвращает Context.IsRowAvailable(ParentRowHandle)
34 Объявляет — const FTedsOutlinerTreeItem* TedsParentItem = ParentItem->CastTo<FTedsOutlinerTreeItem>();
36 Если (TedsParentItem)
39   Возвращает TedsParentItem->GetRowHandle() != ParentRowHandle
42 Возвращает false
```

<a id="sym-237974"></a>

## UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::ForEachImmediateParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 48 · function

```
void UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::ForEachImmediateParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,FParentIterationCallback Callback)
```

AST · строки 48–60

```
51 Если (Callback.IsSet())
53   Объявляет — RowHandle ParentRow = GetParent(Storage, InRow);
55   Если (Storage.IsRowAvailable(ParentRow))
57     Вызывает Callback(Storage, ParentRow)
```

<a id="sym-237975"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::FTedsOutlinerMultiHierarchyInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 62 · function

```
UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::FTedsOutlinerMultiHierarchyInterface(TSharedRef<DataStorage::FHierarchyViewerMultiData> InHierarchyData)
```

AST · строки 62–66

```
63 Инициализирует — : HierarchyData(InHierarchyData)
64 Пустое тело функции.
```

<a id="sym-237976"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 68 · function

```
DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::GetParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow) const
```

Возвращает результат HierarchyData->GetParent с аргументами Storage, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–72

```
71 Возвращает HierarchyData->GetParent(Storage, InRow)
```

<a id="sym-237977"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 74 · function

```
void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::WalkDepthFirst(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,DataStorage::ICoreProvider::FHierarchyIterationCallback VisitFn,DataStorage::ICoreProvider::ETraversalOrder TraversalOrder) const
```

Передаёт управление HierarchyData->WalkDepthFirst с аргументами Storage, InRow, VisitFn, TraversalOrder. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает HierarchyData->WalkDepthFirst(Storage, InRow, VisitFn, TraversalOrder)
```

<a id="sym-237978"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 80 · function

```
void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries(DataStorage::ICoreProvider & Storage,const DataStorage::FQueryDescription & OutlinerQueryDescription,TWeakPtr<ISceneOutliner> Outliner,bool bUsingQueryConditionsSyntax)
```

AST · строки 80–115

```
84 Вызывает HierarchyData->ForEachHierarchyData([this, &Storage](const TSharedRef<FHierarchyViewerData>& HierarchyViewerData) { if (const UScriptStruct* ParentChangeTag = Storage.GetParentChangedColumnType(HierarchyViewerData->GetHierarchy())) { FString ProcessorName = TEXT("FTedsOutlinerMultiHierarchyInterface: Update Parent for "); ParentChangeTag->GetFName().AppendString(ProcessorName); FQueryDescription UpdateParentQueryDescription = Select( FName(ProcessorName), FProcessor(EQueryTickPhase::PostPhysics, Storage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, const RowHandle* Rows) { const int32 RowCount = Context.GetRowCount(); TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount); for (RowHandle Row : RowsView) { ParentChangedEvent.Broadcast(Row); } }) .Where() .All(ParentChangeTag) .Compile(); HierarchyChangeQueries.Add(Storage.RegisterQuery(MoveTemp(UpdateParentQueryDescription))); } return true; })
```

<a id="sym-237979"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries::__anon167cc0480102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 85 · function

```
UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries::__anon167cc0480102(const TSharedRef<FHierarchyViewerData>& HierarchyViewerData)
```

Лямбда AST · строки 85–114

```
84 Захват лямбды — [this, &Storage]
86 Если (const UScriptStruct* ParentChangeTag = Storage.GetParentChangedColumnType(HierarchyViewerData->GetHierarchy()))
88   Объявляет — FString ProcessorName = TEXT("FTedsOutlinerMultiHierarchyInterface: Update Parent for ");
89   Вызывает ParentChangeTag->GetFName().AppendString(ProcessorName)
91   Объявляет — FQueryDescription UpdateParentQueryDescription = Select( FName(ProcessorName), FProcessor(EQueryTickPhase::PostPhysics, Storage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, const RowHandle* Rows) { const int32 RowCount = Context.GetRowCount(); TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount); for (RowHandle Row : RowsView) { ParentChangedEvent.Broadcast(Row); } }) .Where() .All(ParentChangeTag) .Compile();
110   Вызывает HierarchyChangeQueries.Add(Storage.RegisterQuery(MoveTemp(UpdateParentQueryDescription)))
113 Возвращает true
```

<a id="sym-237980"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries::__anon167cc0480102::__anon167cc0480202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 97 · function

```
UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries::__anon167cc0480102::__anon167cc0480202(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — [this]
98 Объявляет — const int32 RowCount = Context.GetRowCount();
99 Объявляет — TConstArrayView<RowHandle> RowsView = MakeArrayView(Rows, RowCount);
101 Перебор — for (RowHandle Row : RowsView)
103   Вызывает ParentChangedEvent.Broadcast(Row)
```

<a id="sym-237981"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 117 · function

```
void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::UnregisterQueries(DataStorage::ICoreProvider & Storage)
```

AST · строки 117–124

```
119 Перебор — for (DataStorage::QueryHandle Query : HierarchyChangeQueries)
121   Вызывает Storage.UnregisterQuery(Query)
123 Вызывает HierarchyChangeQueries.Empty()
```

<a id="sym-237982"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::ForEachImmediateParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 126 · function

```
void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::ForEachImmediateParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,FParentIterationCallback Callback)
```

AST · строки 126–143

```
129 Если (Callback.IsSet())
131   Вызывает HierarchyData->ForEachHierarchyData([InRow, Callback, &Storage](const TSharedRef<FHierarchyViewerData>& HierarchyViewerData) -> bool { RowHandle ParentRow = HierarchyViewerData->GetParent(Storage, InRow); if (Storage.IsRowAvailable(ParentRow)) { return Callback(Storage, ParentRow); } return true; })
```

<a id="sym-237983"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::ForEachImmediateParent::__anon167cc0480302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 132 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::ForEachImmediateParent::__anon167cc0480302(const TSharedRef<FHierarchyViewerData>& HierarchyViewerData)
```

Лямбда AST · строки 132–141

```
131 Захват лямбды — [InRow, Callback, &Storage]
133 Объявляет — RowHandle ParentRow = HierarchyViewerData->GetParent(Storage, InRow);
135 Если (Storage.IsRowAvailable(ParentRow))
137   Возвращает Callback(Storage, ParentRow)
140 Возвращает true
```

<a id="sym-237984"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 147 · function

```
FTedsOutlinerHierarchyData UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData()
```

AST · строки 147–169

```
149 Объявляет — const FGetParentRowHandle RowHandleGetter = FGetParentRowHandle::CreateLambda([](const void* InColumnData) { if(const FTableRowParentColumn* ParentColumn = static_cast<const FTableRowParentColumn *>(InColumnData)) { return ParentColumn->Parent; } return DataStorage::InvalidRowHandle; });
159 Объявляет — const FSetParentRowHandle RowHandleSetter = FSetParentRowHandle::CreateLambda([](void* InColumnData, DataStorage::RowHandle InRowHandle) { if(FTableRowParentColumn* ParentColumn = static_cast<FTableRowParentColumn *>(InColumnData)) { ParentColumn->Parent = InRowHandle; } });
168 Возвращает FTedsOutlinerHierarchyData(FTableRowParentColumn::StaticStruct(), RowHandleGetter, RowHandleSetter, FGetChildrenRowsHandles())
```

<a id="sym-237985"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData::__anon167cc0480402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 150 · function

```
UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData::__anon167cc0480402(const void* InColumnData)
```

Лямбда AST · строки 150–157

```
149 Захват лямбды — []
151 Если (const FTableRowParentColumn* ParentColumn = static_cast<const FTableRowParentColumn *>(InColumnData))
153   Возвращает ParentColumn->Parent
156 Возвращает DataStorage::InvalidRowHandle
```

<a id="sym-237986"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData::__anon167cc0480502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 161 · function

```
UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData::__anon167cc0480502(void* InColumnData, DataStorage::RowHandle InRowHandle)
```

Лямбда AST · строки 161–166

```
159 Захват лямбды — []
162 Если (FTableRowParentColumn* ParentColumn = static_cast<FTableRowParentColumn *>(InColumnData))
164   Записывает в ParentColumn->Parent значение InRowHandle
```

<a id="sym-237987"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::FTedsOutlinerLegacyHierarchyInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 173 · function

```
UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::FTedsOutlinerLegacyHierarchyInterface(FTedsOutlinerHierarchyData InHierarchyData)
```

AST · строки 173–176

```
174 Инициализирует — : HierarchyData(InHierarchyData)
175 Пустое тело функции.
```

<a id="sym-237988"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 178 · function

```
DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::GetParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow) const
```

AST · строки 178–191

```
181 Если (HierarchyData.GetParent.IsBound())
183   Если (const void* HierarchyColumnData = Storage.GetColumnData(InRow, HierarchyData.HierarchyColumn))
185     Возвращает HierarchyData.GetParent.Execute(HierarchyColumnData)
189 Возвращает DataStorage::InvalidRowHandle
```

<a id="sym-237989"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 193 · function

```
void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,DataStorage::ICoreProvider::FHierarchyIterationCallback VisitFn,DataStorage::ICoreProvider::ETraversalOrder TraversalOrder) const
```

AST · строки 193–255

```
196 Объявляет — TArray<DataStorage::RowHandle> Children;
198 Если (HierarchyData.GetChildren.IsBound())
200   Если (const void* HierarchyColumnData = Storage.GetColumnData(InRow, HierarchyData.HierarchyColumn))
202     Записывает в Children значение HierarchyData.GetChildren.Execute(const_cast<void*>(HierarchyColumnData))
208 Иначе
208   Если (HierarchyData.GetParent.IsBound())
210     Объявляет — FRowHandleArray MatchedRowsWithParentColumn;
213     Объявляет — DirectQueryCallback ChildRowCollector = CreateDirectQueryCallbackBinding( [&MatchedRowsWithParentColumn] (const IDirectQueryContext& Context, const RowHandle*) { MatchedRowsWithParentColumn.Append(Context.GetRowHandles()); });
220     Вызывает const_cast<ICoreProvider&>(Storage).RunQuery(GetChildrenQuery, ChildRowCollector)
223     Объявляет — TFunction<void(RowHandle)> GetChildrenRecursive = [&Children, &MatchedRowsWithParentColumn, &Storage, &GetChildrenRecursive, InHierarchyData = HierarchyData] (RowHandle ExpectedParentRow) -> void { for(RowHandle PotentialChildRow : MatchedRowsWithParentColumn.GetRows()) { const void* ParentColumnData = Storage.GetColumnData(PotentialChildRow, InHierarchyData.HierarchyColumn); if (ensureMsgf(ParentColumnData, TEXT("We should always have the parent column since we only grabbed rows with those "))) { // Get the parent row handle const RowHandle ParentRowHandle = InHierarchyData.GetParent.Execute(ParentColumnData); // Check if this row is owned by InRow if (ParentRowHandle == ExpectedParentRow) { Children.Add(PotentialChildRow); // Recursively look for children of this row now GetChildrenRecursive(PotentialChildRow); } } } };
248     Вызывает GetChildrenRecursive(InRow)
251 Перебор — for (DataStorage::RowHandle ChildRow : Children)
253   Вызывает VisitFn(Storage, InRow, ChildRow)
```

<a id="sym-237990"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst::__anon167cc0480602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 215 · function

```
UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst::__anon167cc0480602(const IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [&MatchedRowsWithParentColumn]
216 Вызывает MatchedRowsWithParentColumn.Append(Context.GetRowHandles())
```

<a id="sym-237991"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst::__anon167cc0480702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 226 · function

```
void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst::__anon167cc0480702(RowHandle ExpectedParentRow)
```

Лямбда AST · строки 226–246

```
224 Захват лямбды — [&Children, &MatchedRowsWithParentColumn, &Storage, &GetChildrenRecursive, InHierarchyData = HierarchyData]
227 Перебор — for(RowHandle PotentialChildRow : MatchedRowsWithParentColumn.GetRows())
229   Объявляет — const void* ParentColumnData = Storage.GetColumnData(PotentialChildRow, InHierarchyData.HierarchyColumn);
231   Если (ensureMsgf(ParentColumnData, TEXT("We should always have the parent column since we only grabbed rows with those ")))
234     Объявляет — const RowHandle ParentRowHandle = InHierarchyData.GetParent.Execute(ParentColumnData);
237     Если (ParentRowHandle == ExpectedParentRow)
239       Вызывает Children.Add(PotentialChildRow)
242       Вызывает GetChildrenRecursive(PotentialChildRow)
```

<a id="sym-237992"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 257 · function

```
void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::RegisterQueries(DataStorage::ICoreProvider & Storage,const DataStorage::FQueryDescription & OutlinerQueryDescription,TWeakPtr<ISceneOutliner> Outliner,bool bUsingQueryConditionsSyntax)
```

AST · строки 257–335

```
260 Объявляет — using namespace UE::Editor::DataStorage;
261 Объявляет — using namespace UE::Editor::DataStorage::Queries;
264 Объявляет — FQueryDescription UpdateParentQueryDescription = Select( TEXT("FTedsOutlinerLegacyHierarchyInterface: Update item parent"), FProcessor(EQueryTickPhase::PostPhysics, Storage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this, Outliner](IQueryContext& Context, const RowHandle* Rows) { if (TSharedPtr<ISceneOutliner> OutlinerPin = Outliner.Pin()) { if (const char* ParentColumn = reinterpret_cast<const char*>(Context.GetColumn(HierarchyData.HierarchyColumn))) { int32 ColumnSize = HierarchyData.HierarchyColumn->GetCppStructOps() ? HierarchyData.HierarchyColumn->GetCppStructOps()->GetSize() : HierarchyData.HierarchyColumn->GetStructureSize(); uint32 RowCount = Context.GetRowCount(); for(uint32 RowIndex = 0; RowIndex < RowCount; ++RowIndex, ParentColumn += ColumnSize) { RowHandle ParentRowHandle = HierarchyData.GetParent.Execute(ParentColumn); if (Private::HasItemParentChanged(Context, Rows[RowIndex], ParentRowHandle, *OutlinerPin)) { ParentChangedEvent.Broadcast(Rows[RowIndex]); } } } } }) .ReadOnly(HierarchyData.HierarchyColumn, EOptional::Yes) .Compile();
297 Если (bUsingQueryConditionsSyntax)
299   Вызывает UpdateParentQueryDescription.Conditions.Emplace(TColumn<FTypedElementSyncBackToWorldTag>())
301 Иначе
303   Вызывает UpdateParentQueryDescription.ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleAll)
304   Записывает в UpdateParentQueryDescription.ConditionOperators.AddZeroed_GetRef().Type значение FTypedElementSyncBackToWorldTag::StaticStruct()
308 Вызывает MergeQueries(UpdateParentQueryDescription, OutlinerQueryDescription)
310 Записывает в HierarchyChangeQuery значение Storage.RegisterQuery(MoveTemp(UpdateParentQueryDescription))
312 Если (!HierarchyData.GetChildren.IsBound())
315   Объявляет — FQueryDescription ChildHandleQueryDescription;
317   Если (bUsingQueryConditionsSyntax)
319     Записывает в ChildHandleQueryDescription значение Select() .Where(TColumn(HierarchyData.HierarchyColumn)) .Compile()
323   Иначе
325     Записывает в ChildHandleQueryDescription значение Select() .Where() .All(HierarchyData.HierarchyColumn) .Compile()
332   Вызывает MergeQueries(ChildHandleQueryDescription, OutlinerQueryDescription)
333   Записывает в GetChildrenQuery значение Storage.RegisterQuery(MoveTemp(ChildHandleQueryDescription))
```

<a id="sym-237993"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::RegisterQueries::__anon167cc0480802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 270 · function

```
UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::RegisterQueries::__anon167cc0480802(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 270–293

```
269 Захват лямбды — [this, Outliner]
271 Если (TSharedPtr<ISceneOutliner> OutlinerPin = Outliner.Pin())
273   Если (const char* ParentColumn = reinterpret_cast<const char*>(Context.GetColumn(HierarchyData.HierarchyColumn)))
275     Объявляет — int32 ColumnSize = HierarchyData.HierarchyColumn->GetCppStructOps() ? HierarchyData.HierarchyColumn->GetCppStructOps()->GetSize() : HierarchyData.HierarchyColumn->GetStructureSize();
279     Объявляет — uint32 RowCount = Context.GetRowCount();
281     Цикл — for(uint32 RowIndex = 0; RowIndex < RowCount; ++RowIndex, ParentColumn += ColumnSize)
283       Объявляет — RowHandle ParentRowHandle = HierarchyData.GetParent.Execute(ParentColumn);
285       Если (Private::HasItemParentChanged(Context, Rows[RowIndex], ParentRowHandle, *OutlinerPin))
287         Вызывает ParentChangedEvent.Broadcast(Rows[RowIndex])
```

<a id="sym-237994"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerHierarchyInterfaces.cpp, строка 337 · function

```
void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::UnregisterQueries(DataStorage::ICoreProvider & Storage)
```

AST · строки 337–343

```
339 Вызывает Storage.UnregisterQuery(HierarchyChangeQuery)
340 Вызывает Storage.UnregisterQuery(GetChildrenQuery)
341 Записывает в HierarchyChangeQuery значение DataStorage::InvalidQueryHandle
342 Записывает в GetChildrenQuery значение DataStorage::InvalidQueryHandle
```

<a id="sym-237995"></a>

## UE::Editor::Outliner::QueryUtils::CanDisplayRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 66 · function

```
bool UE::Editor::Outliner::QueryUtils::CanDisplayRow(DataStorage::IQueryContext & Context,const FSceneOutlinerColumn & TedsOutlinerColumn,DataStorage::RowHandle Row,SSceneOutliner & SceneOutliner)
```

AST · строки 66–84

```
74 Если (Context.HasColumn<FTypedElementSlateWidgetReferenceColumn>(Row))
77   Если (const TSharedPtr<ISceneOutliner> TableViewer = TedsOutlinerColumn.Outliner.Pin())
79     Возвращает &SceneOutliner != TableViewer.Get()
83 Возвращает true
```

<a id="sym-237996"></a>

## UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetConstructorInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 91 · function

```
IUiProvider::FWidgetConstructorPtr UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetConstructorInternal(const DataStorage::ICoreProvider & Storage,DataStorage::IUiProvider & StorageUi,const DataStorage::IUiProvider::FPurposeID & Purpose,const DataStorage::RowHandle TargetRow)
```

AST · строки 91–114

```
98 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ColumnTypes;
99 Вызывает Storage.ListColumns(TargetRow, [&ColumnTypes](const UScriptStruct& ColumnType) { ColumnTypes.Add(&ColumnType); })
104 Объявляет — IUiProvider::FWidgetConstructorPtr WidgetConstructor;
105 Вызывает StorageUi.CreateWidgetConstructors(StorageUi.FindPurpose(Purpose), DataStorage::IUiProvider::EMatchApproach::LongestMatch, ColumnTypes, {}, [&WidgetConstructor](IUiProvider::FWidgetConstructorPtr InWidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { WidgetConstructor = MoveTemp(InWidgetConstructor); // Either this was the exact match so no need to search further or the longest possible chain didn't match so the next ones will // always be shorter in both cases just return. return false; })
113 Возвращает WidgetConstructor
```

<a id="sym-237997"></a>

## UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetConstructorInternal::__anon41a534d70102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 100 · function

```
UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetConstructorInternal::__anon41a534d70102(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&ColumnTypes]
101 Вызывает ColumnTypes.Add(&ColumnType)
```

<a id="sym-237998"></a>

## UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetConstructorInternal::__anon41a534d70202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 107 · function

```
UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetConstructorInternal::__anon41a534d70202(IUiProvider::FWidgetConstructorPtr InWidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [&WidgetConstructor]
108 Записывает в WidgetConstructor значение MoveTemp(InWidgetConstructor)
111 Возвращает false
```

<a id="sym-237999"></a>

## UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 116 · function

```
TSharedPtr<SWidget> UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetInternal(FTypedElementWidgetConstructor & WidgetConstructor,DataStorage::ICoreProvider & Storage,DataStorage::IUiProvider & StorageUi,const DataStorage::RowHandle TargetRow,const DataStorage::RowHandle OutlinerWidgetRow,ISceneOutlinerTreeItem & TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & RowItem,const bool bInteractable)
```

AST · строки 116–172

```
126 Объявляет — using namespace DataStorage::Queries;
128 Объявляет — static const FQueryDescription MetaDataQueryReadWrite = Select().ReadWrite<FTypedElementLabelColumn>().Where().Compile();
129 Объявляет — static const FQueryDescription MetaDataQueryRead = Select().ReadOnly<FTypedElementLabelColumn>().Where().Compile();
131 Объявляет — RowHandle WidgetRow = Storage.AddRow(Storage.FindTable(TableViewerUtils::GetWidgetTableName()));
133 Вызывает checkf(WidgetRow != InvalidRowHandle, TEXT("Expected valid row handle!"))
135 Объявляет — FHierarchyHandle Hierarchy = Storage.FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName());
136 Вызывает Storage.SetParentRow(Hierarchy, WidgetRow, OutlinerWidgetRow)
138 Если (FTypedElementRowReferenceColumn* RowReference = Storage.GetColumn<FTypedElementRowReferenceColumn>(WidgetRow))
140   Записывает в RowReference->Row значение TargetRow
142 Вызывает Storage.AddColumn(WidgetRow, FSceneOutlinerColumn{ .Outliner = TreeItem.WeakSceneOutliner })
145 Объявляет — FQueryMetaDataView QueryMetaDataView = bInteractable ? FQueryMetaDataView(MetaDataQueryReadWrite) : FQueryMetaDataView(MetaDataQueryRead);
146 Объявляет — TSharedPtr<SWidget> Widget = StorageUi.ConstructWidget(WidgetRow, WidgetConstructor, QueryMetaDataView);
147 Если (Widget)
149   Вызывает Storage.AddColumn<FExternalWidgetSelectionColumn>(WidgetRow, FExternalWidgetSelectionColumn{ .IsSelected = MakeShared<FIsSelected>(FIsSelected::CreateSP(&RowItem, &STableRow<FSceneOutlinerTreeItemPtr>::IsSelected)) })
153   Если (bInteractable)
155     Вызывает TreeItem.RenameRequestEvent.BindLambda([StoragePtr = &Storage, WidgetRow]() { if (const FWidgetEnterEditModeColumn* Column = StoragePtr->GetColumn<FWidgetEnterEditModeColumn>(WidgetRow)) { if (Column->OnEnterEditMode) { Column->OnEnterEditMode->ExecuteIfBound(); } } })
167 Иначе
169   Вызывает Storage.RemoveRow(WidgetRow)
171 Возвращает Widget
```

<a id="sym-238000"></a>

## UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetInternal::__anon41a534d70302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 156 · function

```
UE::Editor::Outliner::LabelWidgetUtils::CreateLabelWidgetInternal::__anon41a534d70302()
```

Лямбда AST · строки 156–164

```
155 Захват лямбды — [StoragePtr = &Storage, WidgetRow]
157 Если (const FWidgetEnterEditModeColumn* Column = StoragePtr->GetColumn<FWidgetEnterEditModeColumn>(WidgetRow))
159   Если (Column->OnEnterEditMode)
161     Вызывает Column->OnEnterEditMode->ExecuteIfBound()
```

