# Записи 238001–239000

[По модулям](README.md) · [Предыдущий том](symbols-0238.md) · [Следующий том](symbols-0240.md)

<a id="sym-238001"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnParams::FColumnPriorityRelation::FColumnPriorityRelation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 175 · function

```
UE::Editor::Outliner::FTedsOutlinerColumnParams::FColumnPriorityRelation::FColumnPriorityRelation(const EColumnPriorityRelation InPriorityRelation,const TWeakObjectPtr<const UScriptStruct> & InRelatedColumn)
```

Границы Ctags · строки 175–178

```
178 Пустое тело функции.
```

<a id="sym-238002"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 180 · function

```
UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams(const ESceneOutlinerColumnVisibility InInitialVisibility,const EColumnPriorityGroup InPriorityGroup,const FColumnPriorityRelation & InPriorityRelation)
```

AST · строки 180–183

```
182 Инициализирует — : InitialVisibility(InInitialVisibility), PriorityGroup(InPriorityGroup), PriorityRelation(InPriorityRelation)
183 Пустое тело функции.
```

<a id="sym-238003"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 185 · function

```
UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams(const EColumnPriorityGroup InPriorityGroup,const FColumnPriorityRelation & InPriorityRelation)
```

AST · строки 185–188

```
187 Инициализирует — : FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Visible, InPriorityGroup, InPriorityRelation)
188 Пустое тело функции.
```

<a id="sym-238004"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 190 · function

```
UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns,const TMap<TWeakObjectPtr<const UScriptStruct>,FTedsOutlinerColumnParams> & InColumnParams,const TArray<TSharedPtr<FColumnMetaData>> & InColumnMetaData,const FMetaData & InGenericMetaData)
```

AST · строки 190–215

```
193 Инициализирует — : Columns(InColumns) , ColumnParams(InColumnParams) , GenericMetaData(InGenericMetaData)
197 Вызывает ColumnMetaData.Reserve(Columns.Num())
201 Если (InColumnMetaData.IsEmpty())
203   Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InColumns)
205     Если (Column.IsValid())
207       Вызывает ColumnMetaData.Add(MakeShared<FColumnMetaData>(Column.Get(), FColumnMetaData::EFlags::None))
211 Иначе
213   Записывает в ColumnMetaData значение InColumnMetaData
```

<a id="sym-238005"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 217 · function

```
UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns,const FMetaData & InGenericMetaData)
```

AST · строки 217–219

```
218 Инициализирует — : FTedsOutlinerColumnDescription(InColumns, {}, {}, InGenericMetaData)
219 Пустое тело функции.
```

<a id="sym-238006"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 221 · function

```
const TArray<TWeakObjectPtr<const UScriptStruct>> & UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumns() const
```

Границы Ctags · строки 221–224

```
223 Возвращает Columns
```

<a id="sym-238007"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetEffectiveColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 226 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetEffectiveColumns() const
```

AST · строки 226–243

```
228 Если (ExcludedColumns.IsEmpty())
230   Возвращает Columns
233 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> Result;
234 Вызывает Result.Reserve(Columns.Num())
235 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : Columns)
237   Если (!ExcludedColumns.Contains(Column))
239     Вызывает Result.Add(Column)
242 Возвращает Result
```

<a id="sym-238008"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 245 · function

```
const FTedsOutlinerColumnParams * UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindColumnParams(const TWeakObjectPtr<const UScriptStruct> & InColumn) const
```

Возвращает результат ColumnParams.Find с аргументами InColumn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает ColumnParams.Find(InColumn)
```

<a id="sym-238009"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindOrAddColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 250 · function

```
FTedsOutlinerColumnParams & UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindOrAddColumnParams(const TWeakObjectPtr<const UScriptStruct> & InColumn)
```

Возвращает результат ColumnParams.FindOrAdd с аргументами InColumn. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–253

```
252 Возвращает ColumnParams.FindOrAdd(InColumn)
```

<a id="sym-238010"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumnMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 255 · function

```
const TArray<TSharedPtr<FColumnMetaData>> & UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumnMetaData() const
```

Границы Ctags · строки 255–258

```
257 Возвращает ColumnMetaData
```

<a id="sym-238011"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetGenericMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 260 · function

```
FMetaData UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetGenericMetaData() const
```

AST · строки 260–263

```
262 Возвращает GenericMetaData
```

<a id="sym-238012"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::ExcludeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 265 · function

```
bool UE::Editor::Outliner::FTedsOutlinerColumnDescription::ExcludeColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InColumns)
```

AST · строки 265–275

```
267 Объявляет — bool bChanged = false;
268 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InColumns)
270   Объявляет — bool bAlreadyExcluded = false;
271   Вызывает ExcludedColumns.Add(Column, &bAlreadyExcluded)
272   Обновляет bChanged операцией |= с !bAlreadyExcluded
274 Возвращает bChanged
```

<a id="sym-238013"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::IncludeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 277 · function

```
bool UE::Editor::Outliner::FTedsOutlinerColumnDescription::IncludeColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InColumns)
```

AST · строки 277–285

```
279 Объявляет — bool bChanged = false;
280 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InColumns)
282   Обновляет bChanged операцией |= с (ExcludedColumns.Remove(Column) > 0)
284 Возвращает bChanged
```

<a id="sym-238014"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetExcludedColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 287 · function

```
const TSet<TWeakObjectPtr<const UScriptStruct>> & UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetExcludedColumns() const
```

Границы Ctags · строки 287–290

```
289 Возвращает ExcludedColumns
```

<a id="sym-238015"></a>

## UE::Editor::Outliner::FTedsOutlinerParams::FTedsOutlinerParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 292 · function

```
UE::Editor::Outliner::FTedsOutlinerParams::FTedsOutlinerParams(SSceneOutliner * InSceneOutliner)
```

AST · строки 292–312

```
293 Инициализирует — : SceneOutliner(InSceneOutliner) , QueryDescription() , bShowRowHandleColumn(true) , bForceShowParents(true) , bUseDefaultObservers(true) , HierarchyData(MakeShared<FTedsOutlinerLegacyHierarchyInterface>(FTedsOutlinerHierarchyData::GetDefaultHierarchyData())) , SelectionSet(nullptr)
301 Записывает в CellWidgetPurpose значение DataStorage::IUiProvider::FPurposeID(DataStorage::IUiProvider::FPurposeInfo( "SceneOutliner", "Cell", NAME_None).GeneratePurposeID())
305 Записывает в HeaderWidgetPurpose значение DataStorage::IUiProvider::FPurposeID(DataStorage::IUiProvider::FPurposeInfo( "SceneOutliner", "Header", NAME_None).GeneratePurposeID())
309 Записывает в LabelWidgetPurpose значение DataStorage::IUiProvider::FPurposeID(DataStorage::IUiProvider::FPurposeInfo( "SceneOutliner", "RowLabel", NAME_None).GeneratePurposeID())
```

<a id="sym-238016"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::FTedsOutlinerImpl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 314 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::FTedsOutlinerImpl(const FTedsOutlinerParams & InParams,ISceneOutlinerMode * InMode,bool bInHybridMode)
```

AST · строки 314–335

```
315 Инициализирует — : CreationParams(InParams) , CellWidgetPurpose(InParams.CellWidgetPurpose) , HeaderWidgetPurpose(InParams.HeaderWidgetPurpose) , LabelWidgetPurpose(InParams.LabelWidgetPurpose) , InitialQueryDescription(InParams.QueryDescription) , HierarchyData(InParams.HierarchyData) , SelectionSet(InParams.SelectionSet) , bForceShowParents(InParams.bForceShowParents) , SceneOutlinerMode(InMode) , SceneOutliner(InParams.SceneOutliner) , bHybridMode(bInHybridMode) , ExpansionStateBridge(InParams.ExpansionStateBridge)
329 Объявляет — using namespace UE::Editor::DataStorage;
330 Записывает в Storage значение GetMutableDataStorageFeature<DataStorage::ICoreProvider>(StorageFeatureName)
331 Записывает в StorageUi значение GetMutableDataStorageFeature<DataStorage::IUiProvider>(UiFeatureName)
332 Записывает в StorageCompatibility значение GetMutableDataStorageFeature<DataStorage::ICompatibilityProvider>(CompatibilityFeatureName)
334 Записывает в bUsingQueryConditionsSyntax значение InitialQueryDescription.Conditions && !InitialQueryDescription.Conditions->IsEmpty()
```

<a id="sym-238017"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateFilterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 337 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::CreateFilterQueries()
```

AST · строки 337–426

```
339 Объявляет — using namespace UE::Editor::DataStorage::Queries;
341 Если (Private::bShowTedsColumnFilters)
344   Объявляет — TSharedRef<FFilterCategory> TedsColumnFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("TedsColumnFilters", "TEDS Columns"), LOCTEXT("TedsColumnFiltersTooltip", "Filter by TEDS columns"));
345   Объявляет — TSharedRef<FFilterCategory> TedsTagFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("TedsTagFilters", "TEDS Tags"), LOCTEXT("TedsTagFiltersTooltip", "Filter by TEDS Tags"));
347   Объявляет — const UStruct* TedsColumn = DataStorage::FColumn::StaticStruct();
348   Объявляет — const UStruct* TedsTag = DataStorage::FTag::StaticStruct();
351   Вызывает ForEachObjectOfClass(UScriptStruct::StaticClass(), [&](UObject* Obj) { if (const UScriptStruct* Struct = Cast<const UScriptStruct>(Obj)) { if (Struct->IsChildOf(TedsColumn) || Struct->IsChildOf(TedsTag)) { // Create a query description to filter for this tag/column QueryHandle FilterQuery; if (bUsingQueryConditionsSyntax) { FilterQuery = Storage->RegisterQuery( Select() .Where(TColumn(Struct)) .Compile()); } else { FilterQuery = Storage->RegisterQuery( Select() .Where() .All(Struct) .Compile()); } // Create the filter TSharedRef<FTedsOutlinerFilter> TedsFilter = MakeShared<FTedsOutlinerFilter>(Struct->GetFName(), Struct->GetDisplayNameText(), Struct->GetDisplayNameText(), FName(), Struct->IsChildOf(TedsColumn) ? TedsColumnFilterCategory : TedsTagFilterCategory, FilterQuery, true); TedsFilter->SetSceneOutlinerImpl(AsShared()); SceneOutliner->AddFilterToFilterBar(TedsFilter); } } })
387 Объявляет — const TSharedRef<FFilterCategory> CustomClassFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("CustomTypeFilters", "Custom Type Filters"), LOCTEXT("CustomTypeFiltersTooltip", "Filter by custom class types"));
388 Объявляет — const TSharedRef<FFilterCategory> CustomFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("TedsFilters", "TEDS Custom Filters"), LOCTEXT("TedsFiltersTooltip", "Filter by custom TEDS queries"));
390 Перебор — for(TSharedPtr<FTedsOutlinerFilter>& Filter : CreationParams.Filters)
392   Если (Filter)
394     Если (!Filter->GetCategory())
396       Если (Filter->IsClassFilter())
398         Вызывает Filter->SetCategory(CustomClassFiltersCategory)
400       Иначе
402         Вызывает Filter->SetCategory(CustomFiltersCategory)
406     Вызывает Filter->SetSceneOutlinerImpl(AsShared())
407     Если (Filter->IsInteractiveFilter())
409       Если (Filter->IsClassFilter())
411         Объявляет — const TArray<TSharedPtr<FFilterCategory>>* ExtraCategories = CreationParams.FilterCategoryMap.Find(Filter->GetIdentifier());
413         Вызывает SceneOutliner->AddTypeFilterToFilterBar(Filter.ToSharedRef(), ExtraCategories ? *ExtraCategories : TArray<TSharedPtr<FFilterCategory>>())
415       Иначе
417         Вызывает SceneOutliner->AddFilterToFilterBar(Filter.ToSharedRef())
420     Иначе
422       Вызывает Filter->ActiveStateChanged(true)
```

<a id="sym-238018"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateFilterQueries::__anon41a534d70402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 352 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::CreateFilterQueries::__anon41a534d70402(UObject* Obj)
```

Лямбда AST · строки 352–384

```
351 Захват лямбды — [&]
353 Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(Obj))
355   Если (Struct->IsChildOf(TedsColumn) || Struct->IsChildOf(TedsTag))
358     Объявляет — QueryHandle FilterQuery;
360     Если (bUsingQueryConditionsSyntax)
362       Записывает в FilterQuery значение Storage->RegisterQuery( Select() .Where(TColumn(Struct)) .Compile())
367     Иначе
369       Записывает в FilterQuery значение Storage->RegisterQuery( Select() .Where() .All(Struct) .Compile())
377     Объявляет — TSharedRef<FTedsOutlinerFilter> TedsFilter = MakeShared<FTedsOutlinerFilter>(Struct->GetFName(), Struct->GetDisplayNameText(), Struct->GetDisplayNameText(), FName(), Struct->IsChildOf(TedsColumn) ? TedsColumnFilterCategory : TedsTagFilterCategory, FilterQuery, true);
380     Вызывает TedsFilter->SetSceneOutlinerImpl(AsShared())
381     Вызывает SceneOutliner->AddFilterToFilterBar(TedsFilter)
```

<a id="sym-238019"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::Init

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 428 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::Init()
```

AST · строки 428–456

```
430 Если (HierarchyData)
432   Вызывает HierarchyData->OnHierarchyChangedEvent().AddSPLambda(this, [this](RowHandle TargetRow) { FSceneOutlinerHierarchyChangedData EventData; EventData.Type = FSceneOutlinerHierarchyChangedData::Moved; EventData.ItemIDs.Add(TargetRow); HierarchyChangedEvent.Broadcast(EventData); })
441 Вызывает RegisterTedsOutliner()
442 Вызывает CreateFilterQueries()
443 Вызывает RecompileQueries()
446 Вызывает Storage->OnUpdateCompleted().AddRaw(this, &FTedsOutlinerImpl::PostDataStorageUpdate)
449 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float) { RegenerateColumns(CreationParams.ColumnDescription); // Since Sort runs before the Teds Columns are added, we want to resort since we override the Item Label column SceneOutliner->RequestSort(); return false; }))
```

<a id="sym-238020"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::Init::__anon41a534d70502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 433 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::Init::__anon41a534d70502(RowHandle TargetRow)
```

Лямбда AST · строки 433–438

```
432 Захват лямбды — [this]
434 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
435 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
436 Вызывает EventData.ItemIDs.Add(TargetRow)
437 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-238021"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::Init::__anon41a534d70602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 450 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::Init::__anon41a534d70602(float)
```

Лямбда AST · строки 450–455

```
449 Захват лямбды — [this]
451 Вызывает RegenerateColumns(CreationParams.ColumnDescription)
453 Вызывает SceneOutliner->RequestSort()
454 Возвращает false
```

<a id="sym-238022"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::FullRefresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 458 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::FullRefresh() const
```

AST · строки 458–463

```
460 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
461 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
462 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-238023"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 465 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsAdded(DataStorage::FRowHandleArrayView InRows)
```

AST · строки 465–487

```
468 Вызывает RefreshQueries()
470 Объявляет — const bool bHasNoActiveFilters = FilterNodes.IsEmpty() && ClassFilterNodes.IsEmpty();
471 Перебор — for (DataStorage::RowHandle RowToAdd : InRows)
474   Если (bHasNoActiveFilters || FinalCombinedRowNode->GetRows().Contains(RowToAdd))
477     Если (Storage->HasColumns<FTypedElementSelectionColumn>(RowToAdd))
479       Записывает в bSelectionDirty значение true
481     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
482     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
483     Вызывает EventData.Items.Add(SceneOutlinerMode->CreateItemFor<FTedsOutlinerTreeItem>(FTedsOutlinerTreeItem(RowToAdd, AsShared())))
484     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-238024"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 489 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsRemoved(DataStorage::FRowHandleArrayView InRows)
```

AST · строки 489–498

```
491 Перебор — for (DataStorage::RowHandle RowToRemove : InRows)
493   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
494   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
495   Вызывает EventData.ItemIDs.Add(RowToRemove)
496   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-238025"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::~FTedsOutlinerImpl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 500 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::~FTedsOutlinerImpl()
```

AST · строки 500–535

```
502 Если (Storage)
504   Если (HierarchyData)
506     Вызывает HierarchyData->UnregisterQueries(*Storage)
510   Объявляет — const FHierarchyHandle WidgetHierarchy = Storage->FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName());
511   Если (Storage->IsValidHierarchyHandle(WidgetHierarchy))
513     Объявляет — FRowHandleArray RowsToRemove;
514     Вызывает Storage->WalkDepthFirst(WidgetHierarchy, OutlinerRowHandle, [&RowsToRemove](const ICoreProvider&, RowHandle, RowHandle Target) { RowsToRemove.Add(Target); return true; })
520     Вызывает Storage->BatchRemoveRows(RowsToRemove.GetRows())
522   Иначе
525     Вызывает Storage->RemoveRow(OutlinerRowHandle)
528   Вызывает Storage->OnUpdateCompleted().RemoveAll(this)
531 Вызывает SceneOutliner->OnTextFilterChanged().Remove(OnTextFilteredChangedHandle)
533 Вызывает UnregisterQueries()
534 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-238026"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::~FTedsOutlinerImpl::__anon41a534d70702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 516 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::~FTedsOutlinerImpl::__anon41a534d70702(const ICoreProvider&, RowHandle, RowHandle Target)
```

Лямбда AST · строки 516–519

```
515 Захват лямбды — [&RowsToRemove]
517 Вызывает RowsToRemove.Add(Target)
518 Возвращает true
```

<a id="sym-238027"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::IsItemCompatible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 537 · function

```
FTedsOutlinerImpl::FIsItemCompatible & UE::Editor::Outliner::FTedsOutlinerImpl::IsItemCompatible()
```

Границы Ctags · строки 537–540

```
539 Возвращает IsItemCompatibleWithTeds
```

<a id="sym-238028"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 542 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::SetSelection(const TArray<DataStorage::RowHandle> & InSelectedRows)
```

AST · строки 542–570

```
544 Если (!SelectionSet)
546   Завершает вызов без значения
550 Вызывает ClearSelection()
553 Объявляет — FTypedElementSelectionOptions SelectionOptions;
554 Вызывает SelectionOptions.SetAllowHidden(true)
555 Перебор — for(DataStorage::RowHandle Row : InSelectedRows)
557   Объявляет — FTypedElementHandle ElementHandle;
559   Если (DataStorage::Compatibility::FTypedElementColumn* Column = Storage->GetColumn<DataStorage::Compatibility::FTypedElementColumn>(Row))
561     Записывает в ElementHandle значение Column->Handle
564   Если (ElementHandle)
567     Вызывает SelectionSet->SelectElement(ElementHandle, SelectionOptions)
```

<a id="sym-238029"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 572 · function

```
TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidget(DataStorage::ICoreProvider & Storage,DataStorage::IUiProvider & StorageUi,const DataStorage::IUiProvider::FPurposeID & Purpose,DataStorage::RowHandle TargetRow,const DataStorage::RowHandle OutlinerWidgetRow,ISceneOutlinerTreeItem & TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & RowItem,bool bInteractable)
```

AST · строки 572–600

```
582 Объявляет — IUiProvider::FWidgetConstructorPtr WidgetConstructor = LabelWidgetUtils::CreateLabelWidgetConstructorInternal(Storage, StorageUi, Purpose, TargetRow);
583 Если (!WidgetConstructor)
585   Возвращает SNullWidget::NullWidget
588 Объявляет — TSharedPtr<SWidget> Widget = LabelWidgetUtils::CreateLabelWidgetInternal(*WidgetConstructor, Storage, StorageUi, TargetRow, OutlinerWidgetRow, TreeItem, RowItem, bInteractable);
589 Если (!Widget)
591   Возвращает SNullWidget::NullWidget
594 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ Widget.ToSharedRef() ]
```

<a id="sym-238030"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidgetForItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 602 · function

```
TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidgetForItem(DataStorage::RowHandle TargetRow,ISceneOutlinerTreeItem & TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & RowItem,bool bIsInteractable) const
```

AST · строки 602–605

```
604 Возвращает CreateLabelWidget(*Storage, *StorageUi, LabelWidgetPurpose, TargetRow, GetOutlinerRowHandle(), TreeItem, RowItem, bIsInteractable)
```

<a id="sym-238031"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 607 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQuery(const FName & QueryName,const QueryHandle & InQueryHandle)
```

AST · строки 607–613

```
609 Если (ensureMsgf(InQueryHandle != InvalidQueryHandle, TEXT("An Invalid Query Handle cannot be used for a TEDS Filter")))
611   Вызывает ExternalQueries.Emplace(QueryName, MakeShared<DataStorage::QueryStack::FQueryHandleNode>(InQueryHandle))
```

<a id="sym-238032"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 615 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQuery(const FName & QueryName)
```

Передаёт управление ExternalQueries.Remove с аргументами QueryName. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает ExternalQueries.Remove(QueryName)
```

<a id="sym-238033"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AppendExternalQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 620 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::AppendExternalQueries(FQueryDescription & OutQuery)
```

AST · строки 620–626

```
622 Перебор — for(const TPair<FName, TSharedPtr<QueryStack::IQueryNode>>& ExternalQuery : ExternalQueries)
624   Вызывает DataStorage::Queries::MergeQueries(OutQuery, Storage->GetQueryDescription(ExternalQuery.Value->GetQuery()))
```

<a id="sym-238034"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 628 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQueryFunction(const FName & QueryName,const DataStorage::Queries::TConstQueryFunction<bool> & InQueryFunction)
```

Передаёт управление ExternalQueryFunctions.Emplace с аргументами QueryName, InQueryFunction. Сам вызов записан как отдельная инструкция.

AST · строки 628–632

```
631 Вызывает ExternalQueryFunctions.Emplace(QueryName, InQueryFunction)
```

<a id="sym-238035"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 634 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQueryFunction(const FName & QueryName)
```

Передаёт управление ExternalQueryFunctions.Remove с аргументами QueryName. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает ExternalQueryFunctions.Remove(QueryName)
```

<a id="sym-238036"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AddClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 639 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::AddClassQueryFunction(const FName & ClassName,const TConstQueryFunction<bool> & InClassQueryFunction)
```

Передаёт управление ClassFilters.Emplace с аргументами ClassName, InClassQueryFunction. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает ClassFilters.Emplace(ClassName, InClassQueryFunction)
```

<a id="sym-238037"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RemoveClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 644 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RemoveClassQueryFunction(const FName & ClassName)
```

Передаёт управление ClassFilters.Remove с аргументами ClassName. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает ClassFilters.Remove(ClassName)
```

<a id="sym-238038"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CanDisplayRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 649 · function

```
bool UE::Editor::Outliner::FTedsOutlinerImpl::CanDisplayRow(DataStorage::RowHandle ItemRowHandle) const
```

AST · строки 649–669

```
657 Если (Storage->HasColumns<FTypedElementSlateWidgetReferenceColumn>(ItemRowHandle))
660   Если (const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(ItemRowHandle))
662     Если (const TSharedPtr<ISceneOutliner> TableViewer = TedsOutlinerColumn->Outliner.Pin())
664       Возвращает SceneOutliner != TableViewer.Get()
668 Возвращает true
```

<a id="sym-238039"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegisterTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 671 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RegisterTedsOutliner()
```

AST · строки 671–718

```
673 Объявляет — DataStorage::TableHandle OutlinerTable = Storage->FindTable(UE::Editor::Outliner::Helpers::GetTedsOutlinerTableName());
675 Если (OutlinerTable != DataStorage::InvalidTableHandle)
677   Записывает в OutlinerRowHandle значение Storage->AddRow(OutlinerTable)
679   Если (FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle))
681     Записывает в TedsOutlinerColumn->Outliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner->AsShared())
684   Вызывает Storage->AddColumn<FTableViewerTag>(OutlinerRowHandle)
685   Вызывает Storage->AddColumn(OutlinerRowHandle, FHighlightTextColumn{})
687   Записывает в OnTextFilteredChangedHandle значение SceneOutliner->OnTextFilterChanged().AddLambda([this]() { if (FHighlightTextColumn* HighlightTextColumn = Storage->GetColumn<FHighlightTextColumn>(OutlinerRowHandle)) { HighlightTextColumn->HighlightText = SceneOutliner->GetFilterHighlightText().Get(); } })
695   Если (FTedsOutlinerColumnRefreshEventColumn* ColumnQueryColumn = Storage->GetColumn<FTedsOutlinerColumnRefreshEventColumn>(OutlinerRowHandle))
697     Записывает в ColumnQueryColumn->OnRefreshColumns значение MakeShared<UE::Editor::Outliner::FOnRefreshColumns>()
698     Вызывает ColumnQueryColumn->OnRefreshColumns->BindSP(this, &FTedsOutlinerImpl::RegenerateColumns)
701   Если (FTedsOutlinerRowHandleDealiaserColumn* RowHandleDealiaserColumn = Storage->GetColumn<FTedsOutlinerRowHandleDealiaserColumn>(OutlinerRowHandle))
703     Записывает в RowHandleDealiaserColumn->GetRowHandle значение FGetRowHandleFromOutlinerItem::CreateSP(this, &FTedsOutlinerImpl::GetRowHandleFromOutlinerItem)
706   Объявляет — FName Identifier = SceneOutliner->GetOutlinerIdentifier();
708   Если (!Identifier.IsNone())
714     Вызывает Storage->RemoveRowMapping(MappingDomain, DataStorage::FMapKey(SceneOutliner->GetOutlinerIdentifier()))
715     Вызывает Storage->MapRow(MappingDomain, DataStorage::FMapKey(SceneOutliner->GetOutlinerIdentifier()), OutlinerRowHandle)
```

<a id="sym-238040"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegisterTedsOutliner::__anon41a534d70802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 688 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RegisterTedsOutliner::__anon41a534d70802()
```

Лямбда AST · строки 688–693

```
687 Захват лямбды — [this]
689 Если (FHighlightTextColumn* HighlightTextColumn = Storage->GetColumn<FHighlightTextColumn>(OutlinerRowHandle))
691   Записывает в HighlightTextColumn->HighlightText значение SceneOutliner->GetFilterHighlightText().Get()
```

<a id="sym-238041"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::ClearColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 720 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::ClearColumns() const
```

AST · строки 720–726

```
722 Перебор — for (FName ColumnName : AddedColumns)
724   Вызывает SceneOutliner->RemoveColumn(ColumnName)
```

<a id="sym-238042"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 728 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns(const Outliner::FTedsOutlinerColumnDescription & ColumnDescription)
```

AST · строки 728–927

```
730 Вызывает ClearColumns()
732 Объявляет — FTreeItemIDDealiaser Dealiaser;
734 Если (FTedsOutlinerDealiaserColumn* DealiaserColumn = Storage->GetColumn<FTedsOutlinerDealiaserColumn>(OutlinerRowHandle))
736   Записывает в Dealiaser значение DealiaserColumn->Dealiaser
739 Операция — using MatchApproach = DataStorage::IUiProvider::EMatchApproach;
741 Объявляет — DataStorage::FColumnsMetaDataView MetaDataView(ColumnDescription.GetColumnMetaData());
743 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ColumnTypes = TableViewerUtils::CreateVerifiedColumnTypeArray(ColumnDescription.GetEffectiveColumns());
746 Вызывает AddedColumns.Reset(ColumnTypes.Num())
749 Объявляет — TMap<TWeakObjectPtr<const UScriptStruct>, uint8> OrderedColumnMap;
750 Вызывает OrderedColumnMap.Reserve(ColumnTypes.Num())
751 Вызывает Helpers::OrderColumns(ColumnTypes, ColumnDescription, OrderedColumnMap)
753 Объявляет — const RowHandle CellPurposeRow = StorageUi->FindPurpose(CellWidgetPurpose);
754 Объявляет — const RowHandle HeaderPurposeRow = StorageUi->FindPurpose(HeaderWidgetPurpose);
757 Если (!bHybridMode)
759   Объявляет — auto LabelColumnConstructor = [this, ColumnDescription, MetaDataView, HeaderPurposeRow, Dealiaser]( IUiProvider::FWidgetConstructorPtr CellConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes) { const FName LabelColumnName = FSceneOutlinerBuiltInColumnTypes::Label(); // Explicitly set the priority Index to greater than high-priority icon columns since the Label Column // is manually added to the ColumnMap right now and cannot use dynamic priority grouping constexpr uint8 LabelColumnPriority = 10; // Grab a reference to the label column and remove it from the actual outliner const TMap<FName, TSharedPtr<ISceneOutlinerColumn>>& Columns = SceneOutliner->GetColumns(); const TSharedPtr<ISceneOutlinerColumn> FallbackColumnPtr = Columns.FindRef(LabelColumnName); SceneOutliner->RemoveColumn(LabelColumnName); const FText DisplayName = CellConstructor.Get()->CreateWidgetDisplayNameText(Storage); AddedColumns.Add(LabelColumnName); SceneOutliner->AddColumn(LabelColumnName, FSceneOutlinerColumnInfo( ESceneOutlinerColumnVisibility::Visible, LabelColumnPriority, FCreateSceneOutlinerColumn::CreateLambda( [this, ColumnDescription, MetaDataView, LabelColumnName, ColumnTypes, CellConstructor, FallbackColumnPtr, HeaderPurposeRow, Dealiaser](ISceneOutliner&) { FTedsOutlinerUiColumnInitParams Params(FMetaData(), *Storage, *StorageUi, *StorageCompatibility); const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle); if (!TedsOutlinerColumn) { return MakeShared<FTedsSceneOutlinerItemLabelColumn>(Params); } IUiProvider::FWidgetConstructorPtr HeaderConstructor = TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, MetaDataView, ColumnTypes, HeaderPurposeRow); FTedsTableViewerColumn::FSortHandler SortDelegates { .OnSortHandler = FTedsTableViewerColumn::FOnSort::CreateSP(this, &FTedsOutlinerImpl::OnSort), .IsSortingHandler = FTedsTableViewerColumn::FIsSorting::CreateSP(this, &FTedsOutlinerImpl::IsSorting) }; FMetaData TedsOutlinerUiColumnMetaData = ColumnDescription.GetGenericMetaData(); TedsOutlinerUiColumnMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), SceneOutliner->GetOutlinerIdentifier().ToString()); Params.MetaData = TedsOutlinerUiColumnMetaData; Params.NameId = LabelColumnName; Params.ColumnTypes = TArray<TWeakObjectPtr<const UScriptStruct>>(ColumnTypes.GetData(), ColumnTypes.Num()); Params.HeaderWidgetConstructor = MoveTemp(HeaderConstructor); Params.CellWidgetConstructor = CellConstructor; Params.FallbackColumn = FallbackColumnPtr; Params.OwningOutliner = TedsOutlinerColumn->Outliner; Params.TedsOutlinerImpl = AsWeak(); Params.SortDelegates = MoveTemp(SortDelegates); Params.Dealiaser = Dealiaser; Params.bHybridMode = false; return MakeShared<FTedsSceneOutlinerItemLabelColumn>(Params); }), false, TOptional<float>(), DisplayName ) ); return true; };
824   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> MatchedLabelColumns = { FTypedElementLabelColumn::StaticStruct(), FTypedElementClassTypeInfoColumn::StaticStruct() };
827   Вызывает StorageUi->CreateWidgetConstructors(CellPurposeRow, MatchApproach::LongestMatch, MatchedLabelColumns, MetaDataView, LabelColumnConstructor)
831 Объявляет — int32 IndexOffset = 0;
832 Объявляет — auto ColumnConstructor = [this, ColumnDescription, MetaDataView, &IndexOffset, &OrderedColumnMap, HeaderPurposeRow, Dealiaser]( IUiProvider::FWidgetConstructorPtr CellConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes) { /* If we have a fallback column for this query, remove it, take over its priority and * replace it with the TEDS column. But also allow the TEDS-Outliner column to fall back to it for * data not in TEDS yet. */ const FName FallbackColumnName = Helpers::FindOutlinerColumnFromTedsColumns(Storage, ColumnTypes); // A priority should always be found, but use the IndexOffset as a default uint8 ColumnPriority = static_cast<uint8>(FMath::Clamp(IndexOffset, 0, 255)); ESceneOutlinerColumnVisibility ColumnVisibility = ESceneOutlinerColumnVisibility::Visible; if (const FSceneOutlinerColumnInfo* FallbackColumnInfo = SceneOutliner->GetSharedData().ColumnMap.Find(FallbackColumnName)) { ColumnVisibility = FallbackColumnInfo->Visibility; ColumnPriority = FallbackColumnInfo->PriorityIndex; } else { for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : ColumnTypes) { if (const FTedsOutlinerColumnParams* FoundColumnParams = ColumnDescription.FindColumnParams(ColumnType)) { ColumnVisibility = FoundColumnParams->InitialVisibility; } if (const uint8* FoundColumnPriority = OrderedColumnMap.Find(ColumnType)) { // We want to use the same column if possible so break as soon as we find the Priority // (meaning Params would have been defined if desired for this column above, if not, none // were given for the matching column we found for the priority) ColumnPriority = *FoundColumnPriority; break; } } } // Grab a reference to the fallback column and remove it from the actual outliner const TMap<FName, TSharedPtr<ISceneOutlinerColumn>>& Columns = SceneOutliner->GetColumns(); const TSharedPtr<ISceneOutlinerColumn> FallbackColumnPtr = Columns.FindRef(FallbackColumnName); SceneOutliner->RemoveColumn(FallbackColumnName); FName NameId = TableViewerUtils::FindLongestMatchingName(ColumnTypes, IndexOffset); const FText DisplayName = CellConstructor.Get()->CreateWidgetDisplayNameText(Storage, GetOutlinerRowHandle()); AddedColumns.Add(NameId); SceneOutliner->AddColumn(NameId, FSceneOutlinerColumnInfo( ColumnVisibility, ColumnPriority, FCreateSceneOutlinerColumn::CreateLambda( [this, ColumnDescription, MetaDataView, NameId, &ColumnTypes, CellConstructor, FallbackColumnPtr, HeaderPurposeRow, Dealiaser](ISceneOutliner&) { FTedsOutlinerUiColumnInitParams Params(FMetaData(), *Storage, *StorageUi, *StorageCompatibility); const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle); if (!TedsOutlinerColumn) { return MakeShared<FTedsOutlinerUiColumn>(Params); } IUiProvider::FWidgetConstructorPtr HeaderConstructor = UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, MetaDataView, ColumnTypes, HeaderPurposeRow); DataStorage::FTedsTableViewerColumn::FSortHandler SortDelegates { .OnSortHandler = DataStorage::FTedsTableViewerColumn::FOnSort::CreateSP(this, &FTedsOutlinerImpl::OnSort), .IsSortingHandler = DataStorage::FTedsTableViewerColumn::FIsSorting::CreateSP(this, &FTedsOutlinerImpl::IsSorting) }; FMetaData TedsOutlinerUiColumnMetaData = ColumnDescription.GetGenericMetaData(); TedsOutlinerUiColumnMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), SceneOutliner->GetOutlinerIdentifier().ToString()); Params.MetaData = TedsOutlinerUiColumnMetaData; Params.NameId = NameId; Params.ColumnTypes = TArray<TWeakObjectPtr<const UScriptStruct>>(ColumnTypes.GetData(), ColumnTypes.Num()); Params.HeaderWidgetConstructor = MoveTemp(HeaderConstructor); Params.CellWidgetConstructor = CellConstructor; Params.FallbackColumn = FallbackColumnPtr; Params.OwningOutliner = TedsOutlinerColumn->Outliner; Params.TedsOutlinerImpl = AsWeak(); Params.SortDelegates = MoveTemp(SortDelegates); Params.Dealiaser = Dealiaser; Params.bHybridMode = bHybridMode; return MakeShared<FTedsOutlinerUiColumn>(Params); }), true, TOptional<float>(), DisplayName ) ); ++IndexOffset; return true; };
925 Вызывает StorageUi->CreateWidgetConstructors(CellPurposeRow, MatchApproach::LongestMatch, ColumnTypes, MetaDataView, ColumnConstructor)
```

<a id="sym-238043"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 761 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70902( IUiProvider::FWidgetConstructorPtr CellConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes)
```

Лямбда AST · строки 761–821

```
759 Захват лямбды — [this, ColumnDescription, MetaDataView, HeaderPurposeRow, Dealiaser]
762 Объявляет — const FName LabelColumnName = FSceneOutlinerBuiltInColumnTypes::Label();
765 Объявляет — constexpr uint8 LabelColumnPriority = 10;
768 Объявляет — const TMap<FName, TSharedPtr<ISceneOutlinerColumn>>& Columns = SceneOutliner->GetColumns();
769 Объявляет — const TSharedPtr<ISceneOutlinerColumn> FallbackColumnPtr = Columns.FindRef(LabelColumnName);
770 Вызывает SceneOutliner->RemoveColumn(LabelColumnName)
772 Объявляет — const FText DisplayName = CellConstructor.Get()->CreateWidgetDisplayNameText(Storage);
773 Вызывает AddedColumns.Add(LabelColumnName)
774 Вызывает SceneOutliner->AddColumn(LabelColumnName, FSceneOutlinerColumnInfo( ESceneOutlinerColumnVisibility::Visible, LabelColumnPriority, FCreateSceneOutlinerColumn::CreateLambda( [this, ColumnDescription, MetaDataView, LabelColumnName, ColumnTypes, CellConstructor, FallbackColumnPtr, HeaderPurposeRow, Dealiaser](ISceneOutliner&) { FTedsOutlinerUiColumnInitParams Params(FMetaData(), *Storage, *StorageUi, *StorageCompatibility); const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle); if (!TedsOutlinerColumn) { return MakeShared<FTedsSceneOutlinerItemLabelColumn>(Params); } IUiProvider::FWidgetConstructorPtr HeaderConstructor = TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, MetaDataView, ColumnTypes, HeaderPurposeRow); FTedsTableViewerColumn::FSortHandler SortDelegates { .OnSortHandler = FTedsTableViewerColumn::FOnSort::CreateSP(this, &FTedsOutlinerImpl::OnSort), .IsSortingHandler = FTedsTableViewerColumn::FIsSorting::CreateSP(this, &FTedsOutlinerImpl::IsSorting) }; FMetaData TedsOutlinerUiColumnMetaData = ColumnDescription.GetGenericMetaData(); TedsOutlinerUiColumnMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), SceneOutliner->GetOutlinerIdentifier().ToString()); Params.MetaData = TedsOutlinerUiColumnMetaData; Params.NameId = LabelColumnName; Params.ColumnTypes = TArray<TWeakObjectPtr<const UScriptStruct>>(ColumnTypes.GetData(), ColumnTypes.Num()); Params.HeaderWidgetConstructor = MoveTemp(HeaderConstructor); Params.CellWidgetConstructor = CellConstructor; Params.FallbackColumn = FallbackColumnPtr; Params.OwningOutliner = TedsOutlinerColumn->Outliner; Params.TedsOutlinerImpl = AsWeak(); Params.SortDelegates = MoveTemp(SortDelegates); Params.Dealiaser = Dealiaser; Params.bHybridMode = false; return MakeShared<FTedsSceneOutlinerItemLabelColumn>(Params); }), false, TOptional<float>(), DisplayName ) )
820 Возвращает true
```

<a id="sym-238044"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70902::__anon41a534d70a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 780 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70902::__anon41a534d70a02(ISceneOutliner&)
```

Лямбда AST · строки 780–814

```
779 Захват лямбды — [this, ColumnDescription, MetaDataView, LabelColumnName, ColumnTypes, CellConstructor, FallbackColumnPtr, HeaderPurposeRow, Dealiaser]
781 Объявляет — FTedsOutlinerUiColumnInitParams Params(FMetaData(), *Storage, *StorageUi, *StorageCompatibility);
782 Объявляет — const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle);
783 Если (!TedsOutlinerColumn)
785   Возвращает MakeShared<FTedsSceneOutlinerItemLabelColumn>(Params)
788 Объявляет — IUiProvider::FWidgetConstructorPtr HeaderConstructor = TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, MetaDataView, ColumnTypes, HeaderPurposeRow);
791 Объявляет — FTedsTableViewerColumn::FSortHandler SortDelegates { .OnSortHandler = FTedsTableViewerColumn::FOnSort::CreateSP(this, &FTedsOutlinerImpl::OnSort), .IsSortingHandler = FTedsTableViewerColumn::FIsSorting::CreateSP(this, &FTedsOutlinerImpl::IsSorting) };
797 Объявляет — FMetaData TedsOutlinerUiColumnMetaData = ColumnDescription.GetGenericMetaData();
798 Вызывает TedsOutlinerUiColumnMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), SceneOutliner->GetOutlinerIdentifier().ToString())
800 Записывает в Params.MetaData значение TedsOutlinerUiColumnMetaData
801 Записывает в Params.NameId значение LabelColumnName
802 Записывает в Params.ColumnTypes значение TArray<TWeakObjectPtr<const UScriptStruct>>(ColumnTypes.GetData(), ColumnTypes.Num())
803 Записывает в Params.HeaderWidgetConstructor значение MoveTemp(HeaderConstructor)
804 Записывает в Params.CellWidgetConstructor значение CellConstructor
805 Записывает в Params.FallbackColumn значение FallbackColumnPtr
806 Записывает в Params.OwningOutliner значение TedsOutlinerColumn->Outliner
807 Записывает в Params.TedsOutlinerImpl значение AsWeak()
808 Записывает в Params.SortDelegates значение MoveTemp(SortDelegates)
809 Записывает в Params.Dealiaser значение Dealiaser
810 Записывает в Params.bHybridMode значение false
812 Возвращает MakeShared<FTedsSceneOutlinerItemLabelColumn>(Params)
```

<a id="sym-238045"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 834 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70b02( IUiProvider::FWidgetConstructorPtr CellConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes)
```

Лямбда AST · строки 834–923

```
832 Захват лямбды — [this, ColumnDescription, MetaDataView, &IndexOffset, &OrderedColumnMap, HeaderPurposeRow, Dealiaser]
839 Объявляет — const FName FallbackColumnName = Helpers::FindOutlinerColumnFromTedsColumns(Storage, ColumnTypes);
841 Объявляет — uint8 ColumnPriority = static_cast<uint8>(FMath::Clamp(IndexOffset, 0, 255));
842 Объявляет — ESceneOutlinerColumnVisibility ColumnVisibility = ESceneOutlinerColumnVisibility::Visible;
843 Если (const FSceneOutlinerColumnInfo* FallbackColumnInfo = SceneOutliner->GetSharedData().ColumnMap.Find(FallbackColumnName))
845   Записывает в ColumnVisibility значение FallbackColumnInfo->Visibility
846   Записывает в ColumnPriority значение FallbackColumnInfo->PriorityIndex
848 Иначе
850   Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : ColumnTypes)
852     Если (const FTedsOutlinerColumnParams* FoundColumnParams = ColumnDescription.FindColumnParams(ColumnType))
854       Записывает в ColumnVisibility значение FoundColumnParams->InitialVisibility
856     Если (const uint8* FoundColumnPriority = OrderedColumnMap.Find(ColumnType))
861       Записывает в ColumnPriority значение *FoundColumnPriority
862       Выходит из ближайшего цикла или switch — break;
868 Объявляет — const TMap<FName, TSharedPtr<ISceneOutlinerColumn>>& Columns = SceneOutliner->GetColumns();
869 Объявляет — const TSharedPtr<ISceneOutlinerColumn> FallbackColumnPtr = Columns.FindRef(FallbackColumnName);
870 Вызывает SceneOutliner->RemoveColumn(FallbackColumnName)
872 Объявляет — FName NameId = TableViewerUtils::FindLongestMatchingName(ColumnTypes, IndexOffset);
873 Объявляет — const FText DisplayName = CellConstructor.Get()->CreateWidgetDisplayNameText(Storage, GetOutlinerRowHandle());
874 Вызывает AddedColumns.Add(NameId)
875 Вызывает SceneOutliner->AddColumn(NameId, FSceneOutlinerColumnInfo( ColumnVisibility, ColumnPriority, FCreateSceneOutlinerColumn::CreateLambda( [this, ColumnDescription, MetaDataView, NameId, &ColumnTypes, CellConstructor, FallbackColumnPtr, HeaderPurposeRow, Dealiaser](ISceneOutliner&) { FTedsOutlinerUiColumnInitParams Params(FMetaData(), *Storage, *StorageUi, *StorageCompatibility); const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle); if (!TedsOutlinerColumn) { return MakeShared<FTedsOutlinerUiColumn>(Params); } IUiProvider::FWidgetConstructorPtr HeaderConstructor = UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, MetaDataView, ColumnTypes, HeaderPurposeRow); DataStorage::FTedsTableViewerColumn::FSortHandler SortDelegates { .OnSortHandler = DataStorage::FTedsTableViewerColumn::FOnSort::CreateSP(this, &FTedsOutlinerImpl::OnSort), .IsSortingHandler = DataStorage::FTedsTableViewerColumn::FIsSorting::CreateSP(this, &FTedsOutlinerImpl::IsSorting) }; FMetaData TedsOutlinerUiColumnMetaData = ColumnDescription.GetGenericMetaData(); TedsOutlinerUiColumnMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), SceneOutliner->GetOutlinerIdentifier().ToString()); Params.MetaData = TedsOutlinerUiColumnMetaData; Params.NameId = NameId; Params.ColumnTypes = TArray<TWeakObjectPtr<const UScriptStruct>>(ColumnTypes.GetData(), ColumnTypes.Num()); Params.HeaderWidgetConstructor = MoveTemp(HeaderConstructor); Params.CellWidgetConstructor = CellConstructor; Params.FallbackColumn = FallbackColumnPtr; Params.OwningOutliner = TedsOutlinerColumn->Outliner; Params.TedsOutlinerImpl = AsWeak(); Params.SortDelegates = MoveTemp(SortDelegates); Params.Dealiaser = Dealiaser; Params.bHybridMode = bHybridMode; return MakeShared<FTedsOutlinerUiColumn>(Params); }), true, TOptional<float>(), DisplayName ) )
921 Операция — ++IndexOffset
922 Возвращает true
```

<a id="sym-238046"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70b02::__anon41a534d70c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 881 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns::__anon41a534d70b02::__anon41a534d70c02(ISceneOutliner&)
```

Лямбда AST · строки 881–915

```
880 Захват лямбды — [this, ColumnDescription, MetaDataView, NameId, &ColumnTypes, CellConstructor, FallbackColumnPtr, HeaderPurposeRow, Dealiaser]
882 Объявляет — FTedsOutlinerUiColumnInitParams Params(FMetaData(), *Storage, *StorageUi, *StorageCompatibility);
883 Объявляет — const FSceneOutlinerColumn* TedsOutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRowHandle);
884 Если (!TedsOutlinerColumn)
886   Возвращает MakeShared<FTedsOutlinerUiColumn>(Params)
889 Объявляет — IUiProvider::FWidgetConstructorPtr HeaderConstructor = UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, MetaDataView, ColumnTypes, HeaderPurposeRow);
892 Объявляет — DataStorage::FTedsTableViewerColumn::FSortHandler SortDelegates { .OnSortHandler = DataStorage::FTedsTableViewerColumn::FOnSort::CreateSP(this, &FTedsOutlinerImpl::OnSort), .IsSortingHandler = DataStorage::FTedsTableViewerColumn::FIsSorting::CreateSP(this, &FTedsOutlinerImpl::IsSorting) };
898 Объявляет — FMetaData TedsOutlinerUiColumnMetaData = ColumnDescription.GetGenericMetaData();
899 Вызывает TedsOutlinerUiColumnMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), SceneOutliner->GetOutlinerIdentifier().ToString())
901 Записывает в Params.MetaData значение TedsOutlinerUiColumnMetaData
902 Записывает в Params.NameId значение NameId
903 Записывает в Params.ColumnTypes значение TArray<TWeakObjectPtr<const UScriptStruct>>(ColumnTypes.GetData(), ColumnTypes.Num())
904 Записывает в Params.HeaderWidgetConstructor значение MoveTemp(HeaderConstructor)
905 Записывает в Params.CellWidgetConstructor значение CellConstructor
906 Записывает в Params.FallbackColumn значение FallbackColumnPtr
907 Записывает в Params.OwningOutliner значение TedsOutlinerColumn->Outliner
908 Записывает в Params.TedsOutlinerImpl значение AsWeak()
909 Записывает в Params.SortDelegates значение MoveTemp(SortDelegates)
910 Записывает в Params.Dealiaser значение Dealiaser
911 Записывает в Params.bHybridMode значение bHybridMode
913 Возвращает MakeShared<FTedsOutlinerUiColumn>(Params)
```

<a id="sym-238047"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetRowHandleFromOutlinerItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 929 · function

```
RowHandle UE::Editor::Outliner::FTedsOutlinerImpl::GetRowHandleFromOutlinerItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 929–936

```
931 Если (Storage && StorageCompatibility)
933   Возвращает Helpers::GetRowHandleFromOutlinerItem(*Storage, *StorageCompatibility, OutlinerRowHandle, Item)
935 Возвращает InvalidRowHandle
```

<a id="sym-238048"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChangedHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 938 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChangedHandler(const UTypedElementSelectionSet * InSelectionSet)
```

Выполняет присваивание bSelectionDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 938–941

```
940 Записывает в bSelectionDirty значение true
```

<a id="sym-238049"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SetPendingSelectionType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 943 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::SetPendingSelectionType(ESelectInfo::Type InSelectionType)
```

Выполняет присваивание PendingSelectionType из InSelectionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 943–946

```
945 Записывает в PendingSelectionType значение InSelectionType
```

<a id="sym-238050"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetOutlinerRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 948 · function

```
DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerImpl::GetOutlinerRowHandle() const
```

AST · строки 948–951

```
950 Возвращает OutlinerRowHandle
```

<a id="sym-238051"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::IncludeExcludeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 953 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::IncludeExcludeColumns(const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> IncludedColumns,const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ExcludedColumns)
```

AST · строки 953–961

```
955 Объявляет — const bool bIncludedColumns = CreationParams.ColumnDescription.IncludeColumns(IncludedColumns);
956 Объявляет — const bool bExcludedColumns = CreationParams.ColumnDescription.ExcludeColumns(ExcludedColumns);
957 Если (bIncludedColumns || bExcludedColumns)
959   Вызывает RegenerateColumns(CreationParams.ColumnDescription)
```

<a id="sym-238052"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetTotalRowCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 963 · function

```
int32 UE::Editor::Outliner::FTedsOutlinerImpl::GetTotalRowCount() const
```

AST · строки 963–970

```
965 Если (FinalCombinedRowNode)
967   Возвращает FinalCombinedRowNode->GetRows().Num() + ForceShownParentRows.Num()
969 Возвращает 0
```

<a id="sym-238053"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetExpansionStateBridge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 972 · function

```
const FTedsOutlinerExpansionStateBridge & UE::Editor::Outliner::FTedsOutlinerImpl::GetExpansionStateBridge() const
```

Границы Ctags · строки 972–975

```
974 Возвращает ExpansionStateBridge
```

<a id="sym-238054"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateItemsFromQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 977 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::CreateItemsFromQuery(TArray<FSceneOutlinerTreeItemPtr> & OutItems,ISceneOutlinerMode * InMode)
```

AST · строки 977–1030

```
979 Объявляет — using namespace UE::Editor::DataStorage::Queries;
986 Вызывает RefreshQueries()
990 Вызывает ForceShownParentRows.Empty()
991 Если (bForceShowParents && HierarchyData)
993   Вызывает InitialQueryResultsSortedNodeExecutor->Update()
994   Объявляет — const DataStorage::FRowHandleArrayView InitialRows = InitialQueryResultsSortedNode->GetRows();
995   Объявляет — const DataStorage::FRowHandleArrayView FinalRows = RowHandleSortNode->GetRows();
997   Перебор — for (RowHandle Row : FinalCombinedRowNode->GetRows())
999     Объявляет — RowHandle Parent = HierarchyData->GetParent(*Storage, Row);
1000     Объявляет — int32 MaxIterations = Private::MaxHierarchyWalkIterations;
1001     Цикл с условием — while (Storage->IsRowAvailable(Parent))
1003       Операция — --MaxIterations
1004       Если (!ensureMsgf(MaxIterations > 0, TEXT("Reached max iterations walking parents for ForceShownParentRows, row %llu"), Row))
1007         Выходит из ближайшего цикла или switch — break;
1009       Если (!FinalRows.Contains(Parent) && InitialRows.Contains(Parent))
1011         Вызывает ForceShownParentRows.Add(Parent)
1013       Записывает в Parent значение HierarchyData->GetParent(*Storage, Parent)
1017   Вызывает ForceShownParentRows.MakeUnique()
1020 Перебор — for (RowHandle Row : FinalCombinedRowNode->GetRows())
1022   Если (FSceneOutlinerTreeItemPtr TreeItem = InMode->CreateItemFor<FTedsOutlinerTreeItem>(FTedsOutlinerTreeItem(Row, AsShared()), false))
1024     Вызывает OutItems.Add(TreeItem)
1029 Записывает в bSelectionDirty значение true
```

<a id="sym-238055"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateChildren

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1032 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 1032–1091

```
1043 Если (!HierarchyData)
1045   Завершает вызов без значения
1048 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1050 Объявляет — const FTedsOutlinerTreeItem* TedsTreeItem = Item->CastTo<FTedsOutlinerTreeItem>();
1053 Если (!TedsTreeItem)
1055   Завершает вызов без значения
1058 Объявляет — RowHandle ItemRowHandle = TedsTreeItem->GetRowHandle();
1060 Если (!Storage->IsRowAssigned(ItemRowHandle))
1062   Завершает вызов без значения
1065 Объявляет — FRowHandleArray ChildItems;
1067 Вызывает HierarchyData->WalkDepthFirst(*Storage, ItemRowHandle, [ItemRowHandle, &ChildItems](const ICoreProvider& Context, RowHandle Owner, RowHandle Target) { if (Target != ItemRowHandle) { ChildItems.Add(Target); } })
1076 Объявляет — FRowHandleArrayView Rows(RowHandleSortNode->GetRows());
1079 Перебор — for (RowHandle ChildItemRowHandle : ChildItems.GetRows())
1081   Если (!Rows.Contains(ChildItemRowHandle))
1083     Переходит к следующей итерации — continue;
1086   Если (FSceneOutlinerTreeItemPtr ChildActorItem = SceneOutlinerMode->CreateItemFor<FTedsOutlinerTreeItem>(FTedsOutlinerTreeItem(ChildItemRowHandle, AsShared())))
1088     Вызывает OutChildren.Add(ChildActorItem)
```

<a id="sym-238056"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateChildren::__anon41a534d70d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1068 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::CreateChildren::__anon41a534d70d02(const ICoreProvider& Context, RowHandle Owner, RowHandle Target)
```

Лямбда AST · строки 1068–1073

```
1067 Захват лямбды — [ItemRowHandle, &ChildItems]
1069 Если (Target != ItemRowHandle)
1071   Вызывает ChildItems.Add(Target)
```

<a id="sym-238057"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetParentRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1093 · function

```
DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerImpl::GetParentRow(DataStorage::RowHandle InRowHandle)
```

AST · строки 1093–1143

```
1096 Если (!HierarchyData)
1098   Возвращает DataStorage::InvalidRowHandle
1101 Объявляет — DataStorage::FRowHandleArrayView Rows;
1103 Если (ShouldForceShowParentRows())
1109   Вызывает InitialQueryResultsSortedNodeExecutor->Update()
1111   Записывает в Rows значение InitialQueryResultsSortedNode->GetRows()
1113 Иначе
1116   Записывает в Rows значение RowHandleSortNode->GetRows()
1119 Объявляет — RowHandle ParentRowHandle = InRowHandle;
1122 Объявляет — int32 MaxIterations = Private::MaxHierarchyWalkIterations;
1123 Тело цикла — do
1125   Операция — --MaxIterations
1126   Если (!ensureMsgf(MaxIterations > 0, TEXT("Reached max iterations when looking for parent of row %llu"), InRowHandle))
1128     Записывает в ParentRowHandle значение InvalidRowHandle
1129     Выходит из ближайшего цикла или switch — break;
1132   Записывает в ParentRowHandle значение HierarchyData->GetParent(*Storage, ParentRowHandle)
1123 Условие продолжения — (Storage->IsRowAvailable(ParentRowHandle) && !Rows.Contains(ParentRowHandle))
1137 Если (!Storage->IsRowAvailable(ParentRowHandle))
1139   Возвращает DataStorage::InvalidRowHandle
1142 Возвращает ParentRowHandle
```

<a id="sym-238058"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::ShouldForceShowParentRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1145 · function

```
bool UE::Editor::Outliner::FTedsOutlinerImpl::ShouldForceShowParentRows() const
```

AST · строки 1145–1148

```
1147 Возвращает bForceShowParents
```

<a id="sym-238059"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RefreshQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1150 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RefreshQueries() const
```

AST · строки 1150–1155

```
1152 Вызывает InitialRowCollectorNode->Refresh()
1153 Вызывает CombinedRowCollectorNode->Refresh()
1154 Вызывает QueryStackExecutor->Update()
```

<a id="sym-238060"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1157 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries()
```

AST · строки 1157–1342

```
1159 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1160 Объявляет — using namespace UE::Editor::DataStorage::QueryStack;
1162 Вызывает UnregisterQueries()
1165 Объявляет — TArray<TSharedPtr<IQueryNode>> QueryNodes;
1167 Объявляет — TSharedPtr<IQueryNode> InitialQueryNode = MakeShared<FQueryNode>(*Storage, InitialQueryDescription);
1169 Вызывает QueryNodes.Add(InitialQueryNode)
1170 Перебор — for (const TPair<FName, TSharedPtr<IQueryNode>>& ExternalQuery : ExternalQueries)
1172   Вызывает QueryNodes.Add(ExternalQuery.Value)
1175 Объявляет — TSharedPtr<IQueryNode> CombinedQueryNode = MakeShared<FQueryMergeNode>(*Storage, QueryNodes);
1178 Объявляет — FRowQueryResultsNode::ESyncActions SyncActions = CreationParams.bUseDefaultObservers ? FRowQueryResultsNode::ESyncActions::None : FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate;
1182 Записывает в InitialRowCollectorNode значение MakeShared<FRowQueryResultsNode>(*Storage, InitialQueryNode, SyncActions)
1185 Объявляет — TSharedRef<FRowCopyNode> InitialCopyNode = MakeShared<FRowCopyNode>(InitialRowCollectorNode);
1186 Записывает в InitialQueryResultsSortedNode значение MakeShared<FRowHandleSortNode>(InitialCopyNode)
1188 Объявляет — static int InstanceCounter = 0;
1191 Записывает в InitialQueryResultsSortedNodeExecutor значение MakeUnique<QueryStack::FExplicitUpdateExecutor>(FName("TedsOutlinerInitialResults", InstanceCounter++), InitialQueryResultsSortedNode)
1196 Записывает в CombinedRowCollectorNode значение MakeShared<FRowQueryResultsNode>(*Storage, CombinedQueryNode, SyncActions)
1198 Вызывает FilterNodes.Empty()
1199 Объявляет — TSharedPtr<IRowNode> PrimaryFilterNode = CombinedRowCollectorNode;
1201 Перебор — for (const TPair<FName, TConstQueryFunction<bool>>& ExternalQueryFunction : ExternalQueryFunctions)
1203   Объявляет — TSharedPtr<FRowFilterNode> FilterNode = MakeShared<FRowFilterNode>(Storage, PrimaryFilterNode, ExternalQueryFunction.Value);
1204   Вызывает FilterNodes.Add(FilterNode)
1205   Записывает в PrimaryFilterNode значение FilterNode
1208 Вызывает ClassFilterNodes.Empty()
1210 Если (!ClassFilters.IsEmpty())
1212   Перебор — for (const TPair<FName, TConstQueryFunction<bool>>& ClassFilter : ClassFilters)
1214     Вызывает ClassFilterNodes.Add(MakeShared<FRowFilterNode>(Storage, InitialRowCollectorNode, ClassFilter.Value))
1217   Объявляет — TArray<TSharedPtr<IRowNode>> ClassBaseFilterNodes(ClassFilterNodes);
1218   Записывает в CombinedClassFilterRowNode значение MakeShared<FRowMergeNode>(ClassBaseFilterNodes, FRowMergeNode::EMergeApproach::Unique)
1220   Записывает в FinalCombinedRowNode значение MakeShared<FRowMergeNode>(MakeConstArrayView({PrimaryFilterNode, CombinedClassFilterRowNode}), FRowMergeNode::EMergeApproach::Repeating)
1222 Иначе
1224   Записывает в FinalCombinedRowNode значение PrimaryFilterNode
1228 Объявляет — TSharedPtr<IRowNode> ActualCollectorNode = FinalCombinedRowNode;
1231 Если (CreationParams.bUseDefaultObservers)
1233   Записывает в RowMonitorNode значение MakeShared<FRowMonitorNode>(*Storage, FinalCombinedRowNode, CombinedQueryNode)
1234   Вызывает RowMonitorNode->OnMonitoredRowsAdded().AddRaw(this, &FTedsOutlinerImpl::OnMonitoredRowsAdded)
1235   Вызывает RowMonitorNode->OnMonitoredRowsRemoved().AddRaw(this, &FTedsOutlinerImpl::OnMonitoredRowsRemoved)
1236   Записывает в ActualCollectorNode значение RowMonitorNode
1240 Объявляет — TSharedRef<FRowCopyNode> CopyNode = MakeShared<FRowCopyNode>(ActualCollectorNode);
1241 Записывает в RowHandleSortNode значение MakeShared<FRowHandleSortNode>(CopyNode)
1245 Записывает в RowPrimarySortingNode значение MakeShared<FRowSortNode>(*Storage, RowHandleSortNode, RowPrimarySortingNode ? RowPrimarySortingNode->GetColumnSorter() : nullptr)
1246 Записывает в RowPrimaryInversionNode значение MakeShared<FRowOrderInversionNode>(RowPrimarySortingNode, RowPrimaryInversionNode ? RowPrimaryInversionNode->IsEnabled() : false)
1249 Записывает в RowSortMapNode значение MakeShared<FRowMapNode>(RowPrimaryInversionNode)
1250 Записывает в QueryStackExecutor значение MakeUnique<QueryStack::FExplicitUpdateExecutor>(FName("TedsOutliner", InstanceCounter++), RowSortMapNode)
1253 Объявляет — FQueryDescription FinalQueryDescription(InitialQueryDescription);
1256 Вызывает AppendExternalQueries(FinalQueryDescription)
1259 Если (HierarchyData)
1261   Вызывает HierarchyData->UnregisterQueries(*Storage)
1262   Вызывает HierarchyData->RegisterQueries(*Storage, FinalQueryDescription, StaticCastSharedRef<ISceneOutliner>(SceneOutliner->AsShared()), bUsingQueryConditionsSyntax)
1265 Если (SelectionSet)
1267   Если (!SelectionSetChangedDelegateHandle.IsValid() && SelectionSet != nullptr)
1269     Записывает в SelectionSetChangedDelegateHandle значение SelectionSet->OnChanged().AddSP(this, &FTedsOutlinerImpl::OnSelectionChangedHandler)
1274 Объявляет — FQueryDescription LabelUpdateQueryDescription = Select( TEXT("Re-Filter Teds Outliner Item on label change"), FProcessor(EQueryTickPhase::PostPhysics, Storage->GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row, const FTypedElementLabelColumn& LabelColumn) { RowsPendingLabelUpdate.Add(Row); } ) .Compile();
1286 Если (bUsingQueryConditionsSyntax)
1288   Вызывает LabelUpdateQueryDescription.Conditions.Emplace(TColumn<FTypedElementSyncBackToWorldTag>() || TColumn<FTypedElementSyncFromWorldTag>())
1290 Иначе
1292   Вызывает LabelUpdateQueryDescription.ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleAny)
1293   Записывает в LabelUpdateQueryDescription.ConditionOperators.AddZeroed_GetRef().Type значение FTypedElementSyncBackToWorldTag::StaticStruct()
1295   Вызывает LabelUpdateQueryDescription.ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleAny)
1296   Записывает в LabelUpdateQueryDescription.ConditionOperators.AddZeroed_GetRef().Type значение FTypedElementSyncFromWorldTag::StaticStruct()
1300 Вызывает MergeQueries(LabelUpdateQueryDescription, FinalQueryDescription)
1302 Записывает в LabelUpdateQuery значение Storage->RegisterQuery(MoveTemp(LabelUpdateQueryDescription))
1304 Если (CreationParams.AddObserverQuery.IsSet())
1307   Объявляет — FQueryDescription AdditionalAddObserverQueryDescription(CreationParams.AddObserverQuery.GetValue());
1309   Записывает в AdditionalAddObserverQueryDescription.Callback.Function значение [this](const FQueryDescription&, const IQueryContext& Context) { FRowHandleArray Rows(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); // Weak ptr in case the Teds Outliner is destroyed before the next tick TWeakPtr<FTedsOutlinerImpl> WeakThis = AsWeak(); // We need to defer the add by one frame so the query stack has a chance to update, otherwise the row won't be in the query stack results // and will get treated as not passing the filters and not get added FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThis, Rows](float) { if (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImpl = WeakThis.Pin()) { TedsOutlinerImpl->OnMonitoredRowsAdded(Rows.GetRows()); } return false; })); }
1328   Записывает в AdditionalAddObserverQuery значение Storage->RegisterQuery(MoveTemp(AdditionalAddObserverQueryDescription))
1331 Если (CreationParams.RemoveObserverQuery.IsSet())
1333   Объявляет — FQueryDescription AdditionalRemoveObserverQueryDescription(CreationParams.RemoveObserverQuery.GetValue());
1335   Записывает в AdditionalRemoveObserverQueryDescription.Callback.Function значение [this](const FQueryDescription&, const IQueryContext& Context) { OnMonitoredRowsRemoved(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); }
1340   Записывает в AdditionalRemoveObserverQuery значение Storage->RegisterQuery(MoveTemp(AdditionalRemoveObserverQueryDescription))
```

<a id="sym-238061"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d70e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1280 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d70e02(IQueryContext& Context, RowHandle Row, const FTypedElementLabelColumn& LabelColumn)
```

Лямбда AST · строки 1280–1282

```
1279 Захват лямбды — [this]
1281 Вызывает RowsPendingLabelUpdate.Add(Row)
```

<a id="sym-238062"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d70f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1310 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d70f02(const FQueryDescription&, const IQueryContext& Context)
```

Лямбда AST · строки 1310–1326

```
1309 Захват лямбды — [this]
1311 Объявляет — FRowHandleArray Rows(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique));
1314 Объявляет — TWeakPtr<FTedsOutlinerImpl> WeakThis = AsWeak();
1318 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThis, Rows](float) { if (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImpl = WeakThis.Pin()) { TedsOutlinerImpl->OnMonitoredRowsAdded(Rows.GetRows()); } return false; }))
```

<a id="sym-238063"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d70f02::__anon41a534d71002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1319 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d70f02::__anon41a534d71002(float)
```

Лямбда AST · строки 1319–1325

```
1318 Захват лямбды — [WeakThis, Rows]
1320 Если (TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImpl = WeakThis.Pin())
1322   Вызывает TedsOutlinerImpl->OnMonitoredRowsAdded(Rows.GetRows())
1324 Возвращает false
```

<a id="sym-238064"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d71102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1336 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries::__anon41a534d71102(const FQueryDescription&, const IQueryContext& Context)
```

Лямбда AST · строки 1336–1338

```
1335 Захват лямбды — [this]
1337 Вызывает OnMonitoredRowsRemoved(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-238065"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1344 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::UnregisterQueries()
```

AST · строки 1344–1371

```
1346 Если (SelectionSetChangedDelegateHandle.IsValid())
1348   Если (SelectionSet != nullptr)
1350     Вызывает SelectionSet->OnChanged().Remove(SelectionSetChangedDelegateHandle)
1352   Вызывает SelectionSetChangedDelegateHandle.Reset()
1354 Если (Storage)
1356   Вызывает Storage->UnregisterQuery(SelectedRowsQuery)
1357   Вызывает Storage->UnregisterQuery(SelectionAddedQuery)
1358   Вызывает Storage->UnregisterQuery(SelectionRemovedQuery)
1359   Вызывает Storage->UnregisterQuery(LabelUpdateQuery)
1360   Вызывает Storage->UnregisterQuery(AdditionalAddObserverQuery)
1361   Вызывает Storage->UnregisterQuery(AdditionalRemoveObserverQuery)
1363   Записывает в SelectedRowsQuery значение DataStorage::InvalidQueryHandle
1364   Записывает в SelectionAddedQuery значение DataStorage::InvalidQueryHandle
1365   Записывает в SelectionRemovedQuery значение DataStorage::InvalidQueryHandle
1366   Записывает в LabelUpdateQuery значение DataStorage::InvalidQueryHandle
1367   Записывает в AdditionalAddObserverQuery значение DataStorage::InvalidQueryHandle
1368   Записывает в AdditionalRemoveObserverQuery значение DataStorage::InvalidQueryHandle
```

<a id="sym-238066"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1373 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::ClearSelection() const
```

AST · строки 1373–1384

```
1375 Если (!SelectionSet)
1377   Завершает вызов без значения
1382 Объявляет — FTypedElementSelectionOptions SelectionOptions;
1383 Вызывает SelectionSet->ClearSelection(SelectionOptions)
```

<a id="sym-238067"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::PostDataStorageUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1386 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::PostDataStorageUpdate()
```

AST · строки 1386–1419

```
1389 Перебор — for (DataStorage::RowHandle Row : RowsPendingLabelUpdate)
1394   Если (RowSortMapNode->GetRowIndex(Row) != INDEX_NONE)
1397     Если (FSceneOutlinerTreeItemPtr ExistingItem = SceneOutliner->GetTreeItem(Row))
1399       Объявляет — bool bCachedFilteredFlag = ExistingItem->Flags.bIsFilteredOut;
1402       Записывает в ExistingItem->Flags.bIsFilteredOut значение !SceneOutliner->PassesAllFilters(ExistingItem)
1404       Если (bCachedFilteredFlag != ExistingItem->Flags.bIsFilteredOut)
1406         Вызывает SceneOutliner->OnItemLabelChanged(ExistingItem, false)
1410     Иначе
1410       Если (FSceneOutlinerTreeItemPtr PotentialItem = SceneOutlinerMode->CreateItemFor<FTedsOutlinerTreeItem>( FTedsOutlinerTreeItem(Row, AsShared()), true))
1413         Вызывает SceneOutliner->OnItemLabelChanged(PotentialItem, false)
1418 Вызывает RowsPendingLabelUpdate.Empty()
```

<a id="sym-238068"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1421 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::Tick()
```

AST · строки 1421–1432

```
1423 Если (bSelectionDirty)
1425   Вызывает OnTedsOutlinerSelectionChanged.Broadcast(PendingSelectionType)
1426   Записывает в PendingSelectionType значение ESelectInfo::Direct
1427   Записывает в bSelectionDirty значение false
1431 Вызывает QueryStackExecutor->Update()
```

<a id="sym-238069"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1434 · function

```
bool UE::Editor::Outliner::FTedsOutlinerImpl::IsSorting() const
```

AST · строки 1434–1437

```
1436 Возвращает RowPrimarySortingNode ? RowPrimarySortingNode->IsSorting() : false
```

<a id="sym-238070"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1439 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::OnSort(FName ColumnName,TSharedPtr<const DataStorage::FColumnSorterInterface> ColumnSorter,EColumnSortMode::Type Direction,EColumnSortPriority::Type Priority)
```

AST · строки 1439–1454

```
1442 Если (RowPrimarySortingNode)
1444   Если (Direction == EColumnSortMode::Type::Ascending)
1446     Вызывает RowPrimarySortingNode->SetColumnSorter(ColumnSorter)
1447     Вызывает RowPrimaryInversionNode->Enable(false)
1449   Иначе
1451     Вызывает RowPrimaryInversionNode->Enable(true)
```

<a id="sym-238071"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SortItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1456 · function

```
void UE::Editor::Outliner::FTedsOutlinerImpl::SortItems(TArray<FSceneOutlinerTreeItemPtr> & Items,EColumnSortMode::Type Direction) const
```

AST · строки 1456–1475

```
1458 Вызывает Items.Sort([this](FSceneOutlinerTreeItemPtr A, FSceneOutlinerTreeItemPtr B) { FTedsOutlinerTreeItem* TedsA = A->CastTo<FTedsOutlinerTreeItem>(); FTedsOutlinerTreeItem* TedsB = B->CastTo<FTedsOutlinerTreeItem>(); if (!TedsA) { return false; } if (!TedsB) { return true; } return RowSortMapNode->GetRowIndex(TedsA->GetRowHandle()) < RowSortMapNode->GetRowIndex(TedsB->GetRowHandle()); })
```

<a id="sym-238072"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SortItems::__anon41a534d71202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1459 · function

```
UE::Editor::Outliner::FTedsOutlinerImpl::SortItems::__anon41a534d71202(FSceneOutlinerTreeItemPtr A, FSceneOutlinerTreeItemPtr B)
```

Лямбда AST · строки 1459–1474

```
1458 Захват лямбды — [this]
1460 Объявляет — FTedsOutlinerTreeItem* TedsA = A->CastTo<FTedsOutlinerTreeItem>();
1461 Объявляет — FTedsOutlinerTreeItem* TedsB = B->CastTo<FTedsOutlinerTreeItem>();
1463 Если (!TedsA)
1465   Возвращает false
1468 Если (!TedsB)
1470   Возвращает true
1473 Возвращает RowSortMapNode->GetRowIndex(TedsA->GetRowHandle()) < RowSortMapNode->GetRowIndex(TedsB->GetRowHandle())
```

<a id="sym-238073"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1477 · function

```
DataStorage::ICoreProvider * UE::Editor::Outliner::FTedsOutlinerImpl::GetStorage() const
```

AST · строки 1477–1480

```
1479 Возвращает Storage
```

<a id="sym-238074"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageUI

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1482 · function

```
DataStorage::IUiProvider * UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageUI() const
```

AST · строки 1482–1485

```
1484 Возвращает StorageUi
```

<a id="sym-238075"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageCompatibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1487 · function

```
DataStorage::ICompatibilityProvider * UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageCompatibility() const
```

AST · строки 1487–1490

```
1489 Возвращает StorageCompatibility
```

<a id="sym-238076"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetSelectionSet

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1492 · function

```
UTypedElementSelectionSet * UE::Editor::Outliner::FTedsOutlinerImpl::GetSelectionSet() const
```

AST · строки 1492–1495

```
1494 Возвращает SelectionSet
```

<a id="sym-238077"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1497 · function

```
FOnTedsOutlinerSelectionChanged & UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChanged()
```

Границы Ctags · строки 1497–1500

```
1499 Возвращает OnTedsOutlinerSelectionChanged
```

<a id="sym-238078"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnHierarchyChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerImpl.cpp, строка 1502 · function

```
ISceneOutlinerHierarchy::FHierarchyChangedEvent & UE::Editor::Outliner::FTedsOutlinerImpl::OnHierarchyChanged()
```

Границы Ctags · строки 1502–1505

```
1504 Возвращает HierarchyChangedEvent
```

<a id="sym-238079"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::FTedsOutlinerTreeItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 30 · function

```
UE::Editor::Outliner::FTedsOutlinerTreeItem::FTedsOutlinerTreeItem(const DataStorage::RowHandle & InRowHandle,const TWeakPtr<const FTedsOutlinerImpl> & InTedsOutlinerImpl)
```

AST · строки 30–46

```
32 Инициализирует — : ISceneOutlinerTreeItem(Type) , RowHandle(InRowHandle) , TedsOutlinerImpl(InTedsOutlinerImpl)
36 Если (const TSharedPtr<const FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
38   Объявляет — const FTedsOutlinerExpansionStateBridge& Bridge = TedsOutlinerImplPin->GetExpansionStateBridge();
40   Если (Bridge.GetExpansionState.IsSet())
42     Записывает в Flags.bIsExpanded значение Bridge.GetExpansionState(RowHandle)
```

<a id="sym-238080"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::IsValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 48 · function

```
bool UE::Editor::Outliner::FTedsOutlinerTreeItem::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-238081"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 53 · function

```
FSceneOutlinerTreeItemID UE::Editor::Outliner::FTedsOutlinerTreeItem::GetID() const
```

Возвращает результат FSceneOutlinerTreeItemID с аргументами RowHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FSceneOutlinerTreeItemID(RowHandle)
```

<a id="sym-238082"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRootObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 58 · function

```
FFolder::FRootObject UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRootObject() const
```

AST · строки 58–73

```
60 Объявляет — using namespace UE::Editor::DataStorage;
61 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
62 Если (!Storage)
64   Возвращает FFolder::GetInvalidRootObject()
67 Если (const FRootObjectColumn* RootObjectColumn = Storage->GetColumn<FRootObjectColumn>(RowHandle))
69   Возвращает RootObjectColumn->RootObject
72 Возвращает FFolder::GetInvalidRootObject()
```

<a id="sym-238083"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetDisplayString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 75 · function

```
FString UE::Editor::Outliner::FTedsOutlinerTreeItem::GetDisplayString() const
```

AST · строки 75–93

```
77 Объявляет — using namespace UE::Editor::DataStorage;
79 Если (const TSharedPtr<const FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
81   Если (const FTypedElementLabelColumn* LabelColumn = TedsOutlinerImplPin->GetStorage()->GetColumn<FTypedElementLabelColumn>(RowHandle))
83     Возвращает LabelColumn->Label
85   Если (const FUObjectIdNameColumn* NameColumn = TedsOutlinerImplPin->GetStorage()->GetColumn<FUObjectIdNameColumn>(RowHandle))
87     Возвращает NameColumn->IdName.ToString()
92 Возвращает TEXT("TEDS Item")
```

<a id="sym-238084"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::CanInteract

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 95 · function

```
bool UE::Editor::Outliner::FTedsOutlinerTreeItem::CanInteract() const
```

AST · строки 95–102

```
97 Если (!Flags.bInteractive)
99   Возвращает false
101 Возвращает WeakSceneOutliner.Pin()->GetMode()->CanInteract(*this)
```

<a id="sym-238085"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateLabelWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 104 · function

```
TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 104–112

```
107 Если (TSharedPtr TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
109   Возвращает TedsOutlinerImplPin->CreateLabelWidgetForItem(RowHandle, *this, InRow, CanInteract())
111 Возвращает SNullWidget::NullWidget
```

<a id="sym-238086"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 114 · function

```
void UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

AST · строки 114–126

```
116 Объявляет — using namespace UE::Editor::DataStorage;
117 Объявляет — ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
119 Если (FTedsOutlinerContextMenuColumn* Column = DataStorageInterface->GetColumn<FTedsOutlinerContextMenuColumn>(RowHandle))
121   Если (Column->OnCreateContextMenu && Column->OnCreateContextMenu->IsBound())
123     Вызывает Column->OnCreateContextMenu->Execute(Menu, Outliner)
```

<a id="sym-238087"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::OnExpansionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 128 · function

```
void UE::Editor::Outliner::FTedsOutlinerTreeItem::OnExpansionChanged()
```

AST · строки 128–139

```
130 Если (TSharedPtr<const FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
132   Объявляет — const FTedsOutlinerExpansionStateBridge& Bridge = TedsOutlinerImplPin->GetExpansionStateBridge();
134   Если (Bridge.SetExpansionState.IsSet())
136     Вызывает Bridge.SetExpansionState(RowHandle, Flags.bIsExpanded)
```

<a id="sym-238088"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerItem.cpp, строка 141 · function

```
DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRowHandle() const
```

AST · строки 141–144

```
143 Возвращает RowHandle
```

<a id="sym-238089"></a>

## UE::Editor::Outliner::Private::GetDropRowsFromPayload

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 40 · function

```
bool UE::Editor::Outliner::Private::GetDropRowsFromPayload(FRowHandleArray & OutRows,const FSceneOutlinerDragDropPayload & Payload)
```

AST · строки 40–52

```
42 Если (Payload.DraggedItems.IsEmpty())
44   Возвращает DragAndDrop::GetRowsFromData(OutRows, Payload.SourceOperation)
47 Вызывает Payload.ForEachItem<FTedsOutlinerTreeItem>([&OutRows](const FTedsOutlinerTreeItem& TedsItem) { OutRows.Add(TedsItem.GetRowHandle()); })
51 Возвращает true
```

<a id="sym-238090"></a>

## UE::Editor::Outliner::Private::GetDropRowsFromPayload::__anon70246eca0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 48 · function

```
UE::Editor::Outliner::Private::GetDropRowsFromPayload::__anon70246eca0102(const FTedsOutlinerTreeItem& TedsItem)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&OutRows]
49 Вызывает OutRows.Add(TedsItem.GetRowHandle())
```

<a id="sym-238091"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 54 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode(const FTedsOutlinerParams & InParams)
```

AST · строки 54–147

```
55 Инициализирует — : ISceneOutlinerMode(InParams.SceneOutliner)
57 Вызывает UTedsOutlinerConfig::Initialize()
58 Вызывает UTedsOutlinerConfig::Get()->LoadEditorConfig()
61 Объявляет — const FTedsOutlinerModeConfig* SavedSettings = GetMutableConfig();
64 Объявляет — FTedsOutlinerModeConfig LocalSettings;
67 Если (SavedSettings)
69   Записывает в LocalSettings значение *SavedSettings
72 Записывает в TedsOutlinerImpl значение MakeShared<FTedsOutlinerImpl>(InParams, this, false /* bHybridMode */)
73 Вызывает TedsOutlinerImpl->Init()
74 Вызывает TedsOutlinerImpl->OnSelectionChanged().AddRaw(this, &FTedsOutlinerMode::OnSelectionChanged)
76 Если (ICoreProvider* Storage = TedsOutlinerImpl->GetStorage())
78   Если (FTedsOutlinerPendingItemActionsColumn* Column = Storage->GetColumn<FTedsOutlinerPendingItemActionsColumn>(TedsOutlinerImpl->GetOutlinerRowHandle()))
80     Если (!Column->OnRegisterPendingItemActions)
82       Записывает в Column->OnRegisterPendingItemActions значение MakeShared<FOnRegisterPendingItemActions>()
84     Вызывает Column->OnRegisterPendingItemActions->AddRaw(this, &FTedsOutlinerMode::RegisterPendingItemActions)
88 Записывает в bAlwaysFrameSelection значение LocalSettings.bAlwaysFrameSelection
89 Записывает в bCollapseOutlinerTreeOnNewSelection значение LocalSettings.bCollapseOutlinerTreeOnNewSelection
91 Записывает в bShowViewButton значение InParams.bShowViewButton
93 Перебор — for (const TSharedPtr<FTedsOutlinerFilter>& ShowFilter : InParams.ShowOptionsFilters)
95   Если (ShowFilter)
97     Вызывает ShowFilter->SetSceneOutlinerImpl(TedsOutlinerImpl)
98     Объявляет — const FName ShowFilterName = FName(*ShowFilter->GetName());
99     Объявляет — bool bSettingActive = ShowFilter->IsActiveByDefault();
100     Если (const bool* bSettingActivePtr = LocalSettings.ShowSettingsActive.Find(ShowFilterName))
102       Если (const bool bSavedSettingActive = *bSettingActivePtr; bSettingActive != bSavedSettingActive)
104         Записывает в bSettingActive значение bSavedSettingActive
105         Вызывает ShowFilter->ActiveStateChanged(bSavedSettingActive)
109     Объявляет — FSceneOutlinerFilterInfo SceneOutlinerFilterInfo(ShowFilter->GetDisplayName(), ShowFilter->GetToolTipText(), bSettingActive, FCreateSceneOutlinerFilter::CreateLambda([]() { return MakeShared<TSceneOutlinerFilter<const ISceneOutlinerTreeItem>>(FSceneOutlinerFilter::EDefaultBehaviour::Pass); }));
116     Вызывает SceneOutlinerFilterInfo.OnToggle().AddLambda([this, ShowFilter, ShowFilterName](bool bIsActive) { ShowFilter->ActiveStateChanged(bIsActive); if (FTedsOutlinerModeConfig* Settings = GetMutableConfig()) { Settings->ShowSettingsActive.FindOrAdd(ShowFilterName) = bIsActive; SaveConfig(); } })
125     Вызывает FilterInfoMap.Add(ShowFilterName, SceneOutlinerFilterInfo)
128 Записывает в OnInitializeViewMenuExtender значение InParams.OnInitializeViewMenuExtender
129 Записывает в OnExtendOptionsMenu значение InParams.OnExtendOptionsMenu
130 Записывает в OnItemDoubleClickDelegate значение InParams.OnItemDoubleClick
131 Записывает в OnCanPopulateDelegate значение InParams.OnCanPopulate
132 Записывает в OnCustomAddToToolbarDelegate значение InParams.OnCustomAddToToolbar
134 Записывает в CanInteractSelectionOptions значение FTypedElementSelectionOptions()
135 Вызывает CanInteractSelectionOptions.SetAllowHidden(true)
136 Вызывает CanInteractSelectionOptions.SetWarnIfLocked(false)
138 Вызывает TedsOutlinerImpl->IsItemCompatible().BindLambda([](const ISceneOutlinerTreeItem& Item) { return Item.IsA<FTedsOutlinerTreeItem>(); })
143 Если (SceneOutliner && InParams.OnRegisterInteractiveFilters.IsBound())
145   Вызывает InParams.OnRegisterInteractiveFilters.Execute(*SceneOutliner)
```

<a id="sym-238092"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode::__anon70246eca0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 112 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode::__anon70246eca0202()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — []
113 Возвращает MakeShared<TSceneOutlinerFilter<const ISceneOutlinerTreeItem>>(FSceneOutlinerFilter::EDefaultBehaviour::Pass)
```

<a id="sym-238093"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode::__anon70246eca0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 117 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode::__anon70246eca0302(bool bIsActive)
```

Лямбда AST · строки 117–124

```
116 Захват лямбды — [this, ShowFilter, ShowFilterName]
118 Вызывает ShowFilter->ActiveStateChanged(bIsActive)
119 Если (FTedsOutlinerModeConfig* Settings = GetMutableConfig())
121   Записывает в Settings->ShowSettingsActive.FindOrAdd(ShowFilterName) значение bIsActive
122   Вызывает SaveConfig()
```

<a id="sym-238094"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode::__anon70246eca0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 139 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode::__anon70246eca0402(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает Item.IsA<FTedsOutlinerTreeItem>()
```

<a id="sym-238095"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::~FTedsOutlinerMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 149 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::~FTedsOutlinerMode()
```

AST · строки 149–167

```
151 Если (TedsOutlinerImpl)
153   Если (DataStorage::ICoreProvider* Storage = TedsOutlinerImpl->GetStorage())
155     Если (FTedsOutlinerPendingItemActionsColumn* Column = Storage->GetColumn<FTedsOutlinerPendingItemActionsColumn>(TedsOutlinerImpl->GetOutlinerRowHandle()))
158       Если (Column->OnRegisterPendingItemActions)
160         Вызывает Column->OnRegisterPendingItemActions->RemoveAll(this)
164   Вызывает TedsOutlinerImpl->OnSelectionChanged().RemoveAll(this)
165   Вызывает TedsOutlinerImpl->UnregisterQueries()
```

<a id="sym-238096"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::Rebuild

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 169 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::Rebuild()
```

AST · строки 169–173

```
171 Записывает в TedsOutlinerItemCount значение 0
172 Записывает в Hierarchy значение CreateHierarchy()
```

<a id="sym-238097"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 175 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 175–202

```
177 Операция — ++TedsOutlinerItemCount
180 Если (SceneOutliner && !PendingItemActionsByRow.IsEmpty() && Item.IsValid())
182   Если (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
184     Объявляет — uint8 Actions = 0;
185     Если (PendingItemActionsByRow.RemoveAndCopyValue(TedsItem->GetRowHandle(), Actions))
187       Если (Actions & SceneOutliner::ENewItemAction::Select)
189         Вызывает SceneOutliner->SetItemSelection(Item, true)
191       Если ((Actions & SceneOutliner::ENewItemAction::Rename) && SceneOutliner->CanExecuteRenameRequest(*Item))
193         Вызывает SceneOutliner->SetPendingRenameItem(Item)
195       Если (Actions & (SceneOutliner::ENewItemAction::ScrollIntoView | SceneOutliner::ENewItemAction::Rename))
197         Вызывает SceneOutliner->ScrollItemIntoView(Item)
```

<a id="sym-238098"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::RegisterPendingItemActions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 204 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::RegisterPendingItemActions(DataStorage::RowHandle Row,uint8 ItemActions)
```

AST · строки 204–211

```
206 Если (ItemActions == 0)
208   Завершает вызов без значения
210 Обновляет PendingItemActionsByRow.FindOrAdd(Row) операцией |= с ItemActions
```

<a id="sym-238099"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 213 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 213–216

```
215 Операция — --TedsOutlinerItemCount
```

<a id="sym-238100"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 218 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnSelectionChanged(ESelectInfo::Type SelectionType)
```

AST · строки 218–304

```
220 Объявляет — TWeakObjectPtr<UTypedElementSelectionSet> WeakSelectionSet = TedsOutlinerImpl->GetSelectionSet();
221 Объявляет — DataStorage::ICoreProvider* Storage = TedsOutlinerImpl->GetStorage();
225 Объявляет — FRowHandleArray PreviouslySelectedItems;
226 Перебор — for (const FSceneOutlinerTreeItemPtr& TreeItem: SceneOutliner->GetSelectedItems())
228   Если (const FTedsOutlinerTreeItem* TedsItem = TreeItem->CastTo<FTedsOutlinerTreeItem>())
230     Объявляет — const RowHandle ItemRow = TedsItem->GetRowHandle();
231     Если (!Storage->HasColumns<DataStorage::Compatibility::FTypedElementColumn>(ItemRow))
233       Вызывает PreviouslySelectedItems.Add(ItemRow)
237 Вызывает PreviouslySelectedItems.Sort()
240 Вызывает SceneOutliner->SetSelection([WeakSelectionSet, Storage, &PreviouslySelectedItems](ISceneOutlinerTreeItem& InItem) -> bool { UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get(); if (!SelectionSet) { return false; } if(const FTedsOutlinerTreeItem* TedsItem = InItem.CastTo<FTedsOutlinerTreeItem>()) { const DataStorage::RowHandle RowHandle = TedsItem->GetRowHandle(); FTypedElementHandle ElementHandle; if (DataStorage::Compatibility::FTypedElementColumn* Column = Storage->GetColumn<DataStorage::Compatibility::FTypedElementColumn>(RowHandle)) { ElementHandle = Column->Handle; } if (ElementHandle) { return SelectionSet->IsElementSelected(ElementHandle, FTypedElementIsSelectedOptions()); } // Most items should have a Typed Element Handle, with a few exceptions (ex: UWorlds, ULevels) return PreviouslySelectedItems.Contains(RowHandle); } return false; })
269 Если (SelectionType == ESelectInfo::Direct && !SceneOutliner->GetSelectedItems().IsEmpty())
271   Если (bCollapseOutlinerTreeOnNewSelection)
273     Вызывает SceneOutliner->CollapseAll()
276   Если (bAlwaysFrameSelection || bCollapseOutlinerTreeOnNewSelection)
279     Если (const UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get())
281       Если (const FTypedElementListConstRef ElementList = SelectionSet->GetElementList(); ElementList->Num() > 0)
283         Объявляет — const FTypedElementHandle BottomHandle = ElementList->GetElementHandleAt(ElementList->Num() - 1);
284         Если (TTypedElement<ITedsTypedElementBridgeInterface> BridgeInterface = UTypedElementRegistry::GetInstance()->GetElement<ITedsTypedElementBridgeInterface>(BottomHandle))
286           Объявляет — RowHandle RowHandle = BridgeInterface.GetRowHandle();
287           Если (FSceneOutlinerTreeItemPtr TreeItem = SceneOutliner->GetTreeItem(RowHandle, true))
289             Вызывает SceneOutliner->ScrollItemIntoView(TreeItem)
297 Если (FTedsOutlinerSelectionChangeColumn* SelectionChangeColumn = Storage->GetColumn<FTedsOutlinerSelectionChangeColumn>(TedsOutlinerImpl->GetOutlinerRowHandle()))
299   Если (SelectionChangeColumn->OnSelectionChanged)
301     Вызывает SelectionChangeColumn->OnSelectionChanged->Broadcast(SelectionType)
```

<a id="sym-238101"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnSelectionChanged::__anon70246eca0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 241 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::OnSelectionChanged::__anon70246eca0502(ISceneOutlinerTreeItem& InItem)
```

Лямбда AST · строки 241–267

```
240 Захват лямбды — [WeakSelectionSet, Storage, &PreviouslySelectedItems]
242 Объявляет — UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get();
243 Если (!SelectionSet)
245   Возвращает false
248 Если (const FTedsOutlinerTreeItem* TedsItem = InItem.CastTo<FTedsOutlinerTreeItem>())
250   Объявляет — const DataStorage::RowHandle RowHandle = TedsItem->GetRowHandle();
252   Объявляет — FTypedElementHandle ElementHandle;
253   Если (DataStorage::Compatibility::FTypedElementColumn* Column = Storage->GetColumn<DataStorage::Compatibility::FTypedElementColumn>(RowHandle))
255     Записывает в ElementHandle значение Column->Handle
258   Если (ElementHandle)
260     Возвращает SelectionSet->IsElementSelected(ElementHandle, FTypedElementIsSelectedOptions())
264   Возвращает PreviouslySelectedItems.Contains(RowHandle)
266 Возвращает false
```

<a id="sym-238102"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::SynchronizeSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 305 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::SynchronizeSelection()
```

Передаёт управление OnSelectionChanged с аргументами ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает OnSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-238103"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 310 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 310–330

```
312 Если (Item->CanInteract())
314   Если (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
316     Если (OnItemDoubleClickDelegate.IsBound() && OnItemDoubleClickDelegate.Execute(TedsOutlinerImpl->GetStorage(), TedsOutlinerImpl->GetOutlinerRowHandle(), TedsItem->GetRowHandle()).IsEventHandled())
319       Завершает вызов без значения
324   Если (UTypedElementSelectionSet* SelectionSet = TedsOutlinerImpl->GetSelectionSet())
326     Объявляет — constexpr bool bActiveViewportOnly = false;
327     Вызывает GEditor->MoveViewportCamerasToElement(SelectionSet, bActiveViewportOnly)
```

<a id="sym-238104"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 332 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 332–352

```
334 Если (SelectionType == ESelectInfo::Direct)
336   Завершает вызов без значения
339 Объявляет — TArray<DataStorage::RowHandle> RowHandles;
342 Вызывает Selection.ForEachItem([&RowHandles](FSceneOutlinerTreeItemPtr& Item) { if(FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>()) { RowHandles.Add(TedsItem->GetRowHandle()); } })
350 Вызывает TedsOutlinerImpl->SetPendingSelectionType(SelectionType)
351 Вызывает TedsOutlinerImpl->SetSelection(RowHandles)
```

<a id="sym-238105"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemSelectionChanged::__anon70246eca0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 343 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::OnItemSelectionChanged::__anon70246eca0602(FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 343–348

```
342 Захват лямбды — [&RowHandles]
344 Если (FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
346   Вызывает RowHandles.Add(TedsItem->GetRowHandle())
```

<a id="sym-238106"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanInteract

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 354 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 354–373

```
356 Объявляет — const TWeakObjectPtr<UTypedElementSelectionSet> WeakSelectionSet = TedsOutlinerImpl->GetSelectionSet();
357 Объявляет — const ICoreProvider* Storage = TedsOutlinerImpl->GetStorage();
359 Если (const UTypedElementSelectionSet* SelectionSet = WeakSelectionSet.Get(); SelectionSet && Storage)
361   Если (const FTedsOutlinerTreeItem* TedsItem = Item.CastTo<FTedsOutlinerTreeItem>())
363     Объявляет — const RowHandle RowHandle = TedsItem->GetRowHandle();
365     Если (const Compatibility::FTypedElementColumn* Column = TedsOutlinerImpl->GetStorage()->GetColumn<Compatibility::FTypedElementColumn>(RowHandle))
367       Возвращает WeakSelectionSet.Get()->CanSelectElement(Column->Handle, CanInteractSelectionOptions)
372 Возвращает true
```

<a id="sym-238107"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateDragDropOperation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 375 · function

```
TSharedPtr<FDragDropOperation> UE::Editor::Outliner::FTedsOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

AST · строки 375–389

```
377 Объявляет — FRowHandleArray DraggedRowHandles;
379 Перебор — for(const FSceneOutlinerTreeItemPtr& Item :InTreeItems)
381   Объявляет — const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>();
382   Если (ensureMsgf(TedsItem, TEXT("We should only have TEDS items in the TEDS Outliner")))
384     Вызывает DraggedRowHandles.Add(TedsItem->GetRowHandle())
388 Возвращает Widgets::FTedsDragDropOp::New(MoveTemp(DraggedRowHandles))
```

<a id="sym-238108"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ParseDragDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 391 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

AST · строки 391–406

```
393 Если (Operation.IsOfType<Widgets::FTedsDragDropOp>())
395   Объявляет — const Widgets::FTedsDragDropOp& TedsOperation = static_cast<const Widgets::FTedsDragDropOp&>(Operation);
397   Перебор — for (RowHandle SourceRow : TedsOperation.GetRows())
399     Если (FSceneOutlinerTreeItemPtr Item = SceneOutliner->GetTreeItem(SourceRow))
401       Вызывает OutPayload.DraggedItems.Add(Item)
405 Возвращает true
```

<a id="sym-238109"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ValidateDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 408 · function

```
FSceneOutlinerDragValidationInfo UE::Editor::Outliner::FTedsOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 408–453

```
410 Если (ICoreProvider* Storage = TedsOutlinerImpl->GetStorage())
412   Если (UDropOperationSystem* DropSystem = Storage->FindFactory<UDropOperationSystem>())
414     Объявляет — FRowHandleArray DraggedRowHandles;
415     Если (Private::GetDropRowsFromPayload(DraggedRowHandles, Payload) && !DraggedRowHandles.IsEmpty())
417       Если (const ICompatibilityProvider* StorageCompatibility = TedsOutlinerImpl->GetStorageCompatibility())
419         Если (RowHandle TargetRow = Helpers::GetRowHandleFromOutlinerItem(*Storage, *StorageCompatibility, TedsOutlinerImpl->GetOutlinerRowHandle(), DropTarget); TargetRow != InvalidRowHandle)
421           Объявляет — FRowHandleArray InputRows;
422           Если (DropSystem->CreateInputRows(InputRows, DraggedRowHandles.GetRows(), TargetRow, true))
424             Объявляет — bool bResult = DropSystem->Test(InputRows.GetRows()) == InputRows.Num();
426             Объявляет — FText Description;
427             Перебор — for (RowHandle InputRow : InputRows.GetRows())
430               Если (bResult != Storage->HasColumns<Operations::FTestResultTag>(InputRow))
432                 Переходит к следующей итерации — continue;
435               Записывает в Description значение Operations::Utilities::GetDescription(*Storage, InputRow)
436               Если (!Description.IsEmpty())
438                 Выходит из ближайшего цикла или switch — break;
442             Вызывает DropSystem->RemoveInputRows(InputRows.GetRows())
444             Возвращает { bResult ? ESceneOutlinerDropCompatibility::CompatibleGeneric : ESceneOutlinerDropCompatibility::IncompatibleGeneric, MoveTemp(Description) }
452 Возвращает { ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("DropUnsupported", "Drop operation is unsupported.") }
```

<a id="sym-238110"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 455 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST с фрагментами · строки 455–491

```
457 Если (ValidationInfo.CompatibilityType != ESceneOutlinerDropCompatibility::CompatibleGeneric)
459   Завершает вызов без значения
462 Если (ICoreProvider* Storage = TedsOutlinerImpl->GetStorage())
464   Если (UDropOperationSystem* DropSystem = Storage->FindFactory<UDropOperationSystem>())
466     Объявляет — FRowHandleArray DraggedRowHandles;
467     Если (Private::GetDropRowsFromPayload(DraggedRowHandles, Payload) && !DraggedRowHandles.IsEmpty())
469       Если (const ICompatibilityProvider* StorageCompatibility = TedsOutlinerImpl->GetStorageCompatibility())
471         Если (RowHandle TargetRow = Helpers::GetRowHandleFromOutlinerItem(*Storage, *StorageCompatibility, TedsOutlinerImpl->GetOutlinerRowHandle(), DropTarget); TargetRow != InvalidRowHandle)
473           Объявляет — FRowHandleArray InputRows;
474           Если (DropSystem->CreateInputRows(InputRows, DraggedRowHandles.GetRows(), TargetRow, true))
476             Операция — ON_SCOPE_EXIT{ DropSystem->RemoveInputRows(InputRows.GetRows()); }
478             Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_Drop", "Drop on Outliner."));
479             Если (DropSystem->Apply(InputRows.GetRows()) != InputRows.Num())
481               Вызывает FWidgetDropHandler::ShowErrorNotifications(*Storage, InputRows.GetRows())
484             Вызывает FWidgetDropHandler::ShowErrorNotifications(*Storage, InputRows.GetRows())
```

<a id="sym-238111"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 493 · function

```
TSharedPtr<SWidget> UE::Editor::Outliner::FTedsOutlinerMode::CreateContextMenu()
```

AST · строки 493–529

```
495 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
497 Если (!ToolMenus->IsMenuRegistered(Private::ContextMenuName))
499   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(Private::ContextMenuName);
500   Вызывает Menu->AddDynamicSection("DynamicHierarchySection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if(UTedsOutlinerMenuContext* TedsOutlinerMenuContext = InMenu->FindContext<UTedsOutlinerMenuContext>()) { if(SSceneOutliner* SceneOutliner = TedsOutlinerMenuContext->OwningSceneOutliner) { TArray<FSceneOutlinerTreeItemPtr> Selection = SceneOutliner->GetTree().GetSelectedItems(); if(Selection.Num() == 1) { Selection[0]->GenerateContextMenu(InMenu, *SceneOutliner); } } } }))
518 Объявляет — UTedsOutlinerMenuContext* TedsOutlinerMenuContext = NewObject<UTedsOutlinerMenuContext>();
519 Записывает в TedsOutlinerMenuContext->OwningSceneOutliner значение SceneOutliner
521 Объявляет — FToolMenuContext MenuContext;
522 Вызывает MenuContext.AddObject(TedsOutlinerMenuContext)
525 Объявляет — FName MutableMenuName = Private::ContextMenuName;
526 Вызывает SceneOutliner->GetSharedData().ModifyContextMenu.ExecuteIfBound(MutableMenuName, MenuContext)
528 Возвращает UToolMenus::Get()->GenerateWidget(MutableMenuName, MenuContext)
```

<a id="sym-238112"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateContextMenu::__anon70246eca0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 501 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::CreateContextMenu::__anon70246eca0702(UToolMenu* InMenu)
```

Лямбда AST · строки 501–515

```
500 Захват лямбды — []
502 Если (UTedsOutlinerMenuContext* TedsOutlinerMenuContext = InMenu->FindContext<UTedsOutlinerMenuContext>())
504   Если (SSceneOutliner* SceneOutliner = TedsOutlinerMenuContext->OwningSceneOutliner)
506     Объявляет — TArray<FSceneOutlinerTreeItemPtr> Selection = SceneOutliner->GetTree().GetSelectedItems();
508     Если (Selection.Num() == 1)
510       Вызывает Selection[0]->GenerateContextMenu(InMenu, *SceneOutliner)
```

<a id="sym-238113"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 531 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::Tick()
```

Передаёт управление TedsOutlinerImpl->Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает TedsOutlinerImpl->Tick()
```

<a id="sym-238114"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanPopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 536 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanPopulate() const
```

AST · строки 536–543

```
538 Если (OnCanPopulateDelegate.IsBound())
540   Возвращает OnCanPopulateDelegate.Execute(TedsOutlinerImpl->GetStorage(), TedsOutlinerImpl->GetOutlinerRowHandle())
542 Возвращает true
```

<a id="sym-238115"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 545 · function

```
TUniquePtr<ISceneOutlinerHierarchy> UE::Editor::Outliner::FTedsOutlinerMode::CreateHierarchy()
```

AST · строки 545–548

```
547 Возвращает MakeUnique<FTedsOutlinerHierarchy>(this, TedsOutlinerImpl.ToSharedRef())
```

<a id="sym-238116"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShowViewButton

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 550 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::ShowViewButton() const
```

AST · строки 550–553

```
552 Возвращает bShowViewButton
```

<a id="sym-238117"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::InitializeViewMenuExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 555 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

AST · строки 555–599

```
557 Вызывает Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("OutlinerSelectionOptions", LOCTEXT("OptionsHeading", "Options")); MenuBuilder.AddMenuEntry( LOCTEXT("AlwaysFrameSelectionLabel", "Always Frame Selection"), LOCTEXT("AlwaysFrameSelectionTooltip", "When enabled, selecting an object in the Viewport also scrolls to that item in the Outliner."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FTedsOutlinerMode::OnToggleAlwaysFrameSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FTedsOutlinerMode::ShouldAlwaysFrameSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuEntry( LOCTEXT("CollapseOutlinerTreeOnNewSelectionLabel", "Collapse Hierarchy on Viewport Selection"), LOCTEXT("CollapseOutlinerTreeOnNewSelectionTooltip", "When enabled, all items except the one that was just selected are collapsed."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FTedsOutlinerMode::OnToggleCollapseOutlinerTreeOnNewSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FTedsOutlinerMode::CollapseOutlinerTreeOnNewSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton ); if (OnExtendOptionsMenu.IsBound()) { OnExtendOptionsMenu.Execute(MenuBuilder); } MenuBuilder.EndSection(); }))
595 Если (OnInitializeViewMenuExtender.IsBound())
597   Вызывает OnInitializeViewMenuExtender.Execute(Extender)
```

<a id="sym-238118"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::InitializeViewMenuExtender::__anon70246eca0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 558 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::InitializeViewMenuExtender::__anon70246eca0802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 558–593

```
557 Захват лямбды — [this]
559 Вызывает MenuBuilder.BeginSection("OutlinerSelectionOptions", LOCTEXT("OptionsHeading", "Options"))
561 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AlwaysFrameSelectionLabel", "Always Frame Selection"), LOCTEXT("AlwaysFrameSelectionTooltip", "When enabled, selecting an object in the Viewport also scrolls to that item in the Outliner."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FTedsOutlinerMode::OnToggleAlwaysFrameSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FTedsOutlinerMode::ShouldAlwaysFrameSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton )
574 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseOutlinerTreeOnNewSelectionLabel", "Collapse Hierarchy on Viewport Selection"), LOCTEXT("CollapseOutlinerTreeOnNewSelectionTooltip", "When enabled, all items except the one that was just selected are collapsed."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FTedsOutlinerMode::OnToggleCollapseOutlinerTreeOnNewSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FTedsOutlinerMode::CollapseOutlinerTreeOnNewSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton )
587 Если (OnExtendOptionsMenu.IsBound())
589   Вызывает OnExtendOptionsMenu.Execute(MenuBuilder)
592 Вызывает MenuBuilder.EndSection()
```

<a id="sym-238119"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShowFilterOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 601 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::ShowFilterOptions() const
```

AST · строки 601–606

```
605 Возвращает bShowViewButton
```

<a id="sym-238120"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::BindCommands

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 608 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

AST · строки 608–614

```
610 Вызывает OutCommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateRaw(this, &FTedsOutlinerMode::OnExecuteRename), FCanExecuteAction::CreateRaw(this, &FTedsOutlinerMode::CanExecuteRename))
```

<a id="sym-238121"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnExecuteRename

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 616 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnExecuteRename()
```

AST · строки 616–629

```
618 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
619 Если (Selection.Num() == 1)
621   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
623   Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
625     Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
626     Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-238122"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CustomAddToToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 631 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::CustomAddToToolbar(TSharedPtr<class SHorizontalBox> Toolbar)
```

AST · строки 631–637

```
633 Если (OnCustomAddToToolbarDelegate.IsBound())
635   Вызывает OnCustomAddToToolbarDelegate.Execute(Toolbar, TedsOutlinerImpl->GetOutlinerRowHandle())
```

<a id="sym-238123"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanExecuteRename

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 639 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanExecuteRename()
```

AST · строки 639–648

```
641 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
642 Если (Selection.Num() == 1)
644   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
645   Возвращает ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()
647 Возвращает false
```

<a id="sym-238124"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanRenameItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 650 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 650–654

```
653 Возвращает Item.IsValid() && Item.IsA<FTedsOutlinerTreeItem>()
```

<a id="sym-238125"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanDelete

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 656 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanDelete() const
```

AST · строки 656–676

```
658 Если (UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance())
660   Если (UTypedElementSelectionSet* SelectionSet = TedsOutlinerImpl->GetSelectionSet())
662     Объявляет — bool bCanDelete = true;
663     Вызывает SelectionSet->ForEachSelectedElementHandle([&Registry, &bCanDelete](const FTypedElementHandle& Handle) { if (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle)) { bCanDelete &= WorldElement.CanDeleteElement(); } return true; })
672     Возвращает bCanDelete
675 Возвращает false
```

<a id="sym-238126"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanDelete::__anon70246eca0902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 664 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::CanDelete::__anon70246eca0902(const FTypedElementHandle& Handle)
```

Лямбда AST · строки 664–670

```
663 Захват лямбды — [&Registry, &bCanDelete]
665 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle))
667   Обновляет bCanDelete операцией &= с WorldElement.CanDeleteElement()
669 Возвращает true
```

<a id="sym-238127"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCut

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 678 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanCut() const
```

AST · строки 678–698

```
680 Если (UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance())
682   Если (UTypedElementSelectionSet* SelectionSet = TedsOutlinerImpl->GetSelectionSet())
684     Объявляет — bool bCanCut = true;
685     Вызывает SelectionSet->ForEachSelectedElementHandle([&Registry, &bCanCut](const FTypedElementHandle& Handle) { if (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle)) { bCanCut &= WorldElement.CanCopyElement(); } return true; })
694     Возвращает bCanCut
697 Возвращает false
```

<a id="sym-238128"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCut::__anon70246eca0a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 686 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::CanCut::__anon70246eca0a02(const FTypedElementHandle& Handle)
```

Лямбда AST · строки 686–692

```
685 Захват лямбды — [&Registry, &bCanCut]
687 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle))
689   Обновляет bCanCut операцией &= с WorldElement.CanCopyElement()
691 Возвращает true
```

<a id="sym-238129"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCopy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 700 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanCopy() const
```

AST · строки 700–720

```
702 Если (UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance())
704   Если (UTypedElementSelectionSet* SelectionSet = TedsOutlinerImpl->GetSelectionSet())
706     Объявляет — bool bCanCopy = true;
707     Вызывает SelectionSet->ForEachSelectedElementHandle([&Registry, &bCanCopy](const FTypedElementHandle& Handle) { if (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle)) { bCanCopy &= WorldElement.CanCopyElement(); } return true; })
716     Возвращает bCanCopy
719 Возвращает false
```

<a id="sym-238130"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCopy::__anon70246eca0b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 708 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::CanCopy::__anon70246eca0b02(const FTypedElementHandle& Handle)
```

Лямбда AST · строки 708–714

```
707 Захват лямбды — [&Registry, &bCanCopy]
709 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle))
711   Обновляет bCanCopy операцией &= с WorldElement.CanCopyElement()
713 Возвращает true
```

<a id="sym-238131"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanPaste

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 722 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanPaste() const
```

AST · строки 722–743

```
724 Если (UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance())
726   Если (UTypedElementSelectionSet* SelectionSet = TedsOutlinerImpl->GetSelectionSet())
728     Объявляет — bool bCanPaste = true;
729     Вызывает SelectionSet->ForEachSelectedElementHandle([&Registry, &bCanPaste](const FTypedElementHandle& Handle) { if (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle)) { // TODO: There isn't a CanPasteElement and we can't get the paste importer from here, so just assuming CanCopy implies CanPaste for now bCanPaste &= WorldElement.CanCopyElement(); } return true; })
739     Возвращает bCanPaste
742 Возвращает false
```

<a id="sym-238132"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanPaste::__anon70246eca0c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 730 · function

```
UE::Editor::Outliner::FTedsOutlinerMode::CanPaste::__anon70246eca0c02(const FTypedElementHandle& Handle)
```

Лямбда AST · строки 730–737

```
729 Захват лямбды — [&Registry, &bCanPaste]
731 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(Handle))
734   Обновляет bCanPaste операцией &= с WorldElement.CanCopyElement()
736 Возвращает true
```

<a id="sym-238133"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetRootObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 745 · function

```
FFolder::FRootObject UE::Editor::Outliner::FTedsOutlinerMode::GetRootObject() const
```

AST · строки 745–761

```
747 Если (TedsOutlinerImpl)
749   Если (ICoreProvider* Storage = TedsOutlinerImpl->GetStorage())
751     Если (const FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(TedsOutlinerImpl->GetOutlinerRowHandle()))
753       Если (UWorld* World = WorldColumn->World.Get())
755         Возвращает FFolder::GetWorldRootFolder(World).GetRootObject()
760 Возвращает ISceneOutlinerMode::GetRootObject()
```

<a id="sym-238134"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCustomizeToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 763 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanCustomizeToolbar() const
```

Возвращает результат OnCustomAddToToolbarDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает OnCustomAddToToolbarDelegate.IsBound()
```

<a id="sym-238135"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetFilteredRowCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 768 · function

```
int32 UE::Editor::Outliner::FTedsOutlinerMode::GetFilteredRowCount() const
```

AST · строки 768–771

```
770 Возвращает TedsOutlinerItemCount
```

<a id="sym-238136"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetMutableConfig

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 773 · function

```
struct:FTedsOutlinerModeConfig * UE::Editor::Outliner::FTedsOutlinerMode::GetMutableConfig()
```

AST · строки 773–783

```
775 Объявляет — FName OutlinerIdentifier = SceneOutliner->GetOutlinerIdentifier();
777 Если (OutlinerIdentifier.IsNone())
779   Возвращает nullptr
782 Возвращает &UTedsOutlinerConfig::Get()->TedsOutliners.FindOrAdd(OutlinerIdentifier)
```

<a id="sym-238137"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetConstConfig

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 786 · function

```
const FTedsOutlinerModeConfig * UE::Editor::Outliner::FTedsOutlinerMode::GetConstConfig() const
```

AST · строки 786–796

```
788 Объявляет — FName OutlinerIdentifier = SceneOutliner->GetOutlinerIdentifier();
790 Если (OutlinerIdentifier.IsNone())
792   Возвращает nullptr
795 Возвращает UTedsOutlinerConfig::Get()->TedsOutliners.Find(OutlinerIdentifier)
```

<a id="sym-238138"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::SaveConfig

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 798 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::SaveConfig()
```

AST · строки 798–801

```
800 Вызывает UTedsOutlinerConfig::Get()->SaveEditorConfig()
```

<a id="sym-238139"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnToggleAlwaysFrameSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 803 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnToggleAlwaysFrameSelection()
```

AST · строки 803–812

```
805 Записывает в bAlwaysFrameSelection значение !bAlwaysFrameSelection
807 Если (FTedsOutlinerModeConfig* Settings = GetMutableConfig())
809   Записывает в Settings->bAlwaysFrameSelection значение bAlwaysFrameSelection
810   Вызывает SaveConfig()
```

<a id="sym-238140"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShouldAlwaysFrameSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 814 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::ShouldAlwaysFrameSelection() const
```

AST · строки 814–817

```
816 Возвращает bAlwaysFrameSelection
```

<a id="sym-238141"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnToggleCollapseOutlinerTreeOnNewSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 819 · function

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnToggleCollapseOutlinerTreeOnNewSelection()
```

AST · строки 819–827

```
821 Если (FTedsOutlinerModeConfig* Settings = GetMutableConfig())
823   Записывает в Settings->bCollapseOutlinerTreeOnNewSelection значение !Settings->bCollapseOutlinerTreeOnNewSelection
824   Записывает в bCollapseOutlinerTreeOnNewSelection значение Settings->bCollapseOutlinerTreeOnNewSelection
825   Вызывает SaveConfig()
```

<a id="sym-238142"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CollapseOutlinerTreeOnNewSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 829 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CollapseOutlinerTreeOnNewSelection() const
```

AST · строки 829–832

```
831 Возвращает bCollapseOutlinerTreeOnNewSelection
```

<a id="sym-238143"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetStatusText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 834 · function

```
FText UE::Editor::Outliner::FTedsOutlinerMode::GetStatusText() const
```

AST · строки 834–875

```
836 Объявляет — static const FText ShowingAllObjectsFmt = LOCTEXT("ShowingAllObjectsFmt", "{Count} {Count}|plural(one=Object,other=Objects)");
837 Объявляет — static const FText ShowingAllObjectsSelectedFmt = LOCTEXT("ShowingAllObjectsSelectedFmt", "{Count} {Count}|plural(one=Object,other=Objects) ({Selected} selected)");
838 Объявляет — static const FText ShowingNoObjectsFmt = LOCTEXT("ShowingNoObjectsFmt", "No matching objects ({0} total)");
839 Объявляет — static const FText ShowingOnlySomeObjectsSelectedFmt = LOCTEXT("ShowingOnlySomeObjectsSelectedFmt", "Showing {Current} of {Total} {Total}|plural(one=Object,other=Objects) ({Selected} selected)");
840 Объявляет — static const FText ShowingOnlySomeObjectsFmt = LOCTEXT("ShowingOnlySomeObjectsFmt", "Showing {Current} of {Total} {Total}|plural(one=Object,other=Objects)");
842 Объявляет — const int32 TotalCount = TedsOutlinerImpl->GetTotalRowCount();
843 Объявляет — const int32 CurrentCount = TedsOutlinerItemCount;
844 Объявляет — const int32 SelectedItemCount = SceneOutliner->GetSelection().Num();
845 Объявляет — const bool bIsTextFilterActive = SceneOutliner->IsTextFilterActive();
847 Если (!bIsTextFilterActive)
849   Если (SelectedItemCount == 0)
851     Возвращает FText::FormatNamed(ShowingAllObjectsFmt, TEXT("Count"), FText::AsNumber(CurrentCount))
854   Возвращает FText::FormatNamed(ShowingAllObjectsSelectedFmt, TEXT("Count"), FText::AsNumber(CurrentCount), TEXT("Selected"), FText::AsNumber(SelectedItemCount))
858 Если (CurrentCount == 0)
860   Возвращает FText::Format(ShowingNoObjectsFmt, FText::AsNumber(TotalCount))
863 Если (SelectedItemCount != 0)
865   Возвращает FText::FormatNamed(ShowingOnlySomeObjectsSelectedFmt, TEXT("Current"), FText::AsNumber(CurrentCount), TEXT("Total"), FText::AsNumber(TotalCount), TEXT("Selected"), FText::AsNumber(SelectedItemCount))
871 Возвращает FText::FormatNamed(ShowingOnlySomeObjectsFmt, TEXT("Current"), FText::AsNumber(CurrentCount), TEXT("Total"), FText::AsNumber(TotalCount))
```

<a id="sym-238144"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetStatusTextColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 877 · function

```
FSlateColor UE::Editor::Outliner::FTedsOutlinerMode::GetStatusTextColor() const
```

AST · строки 877–890

```
879 Объявляет — const bool bIsTextFilterActive = SceneOutliner->IsTextFilterActive();
880 Если (!bIsTextFilterActive)
882   Возвращает FSlateColor::UseForeground()
884 Объявляет — const int32 CurrentCount = TedsOutlinerItemCount;
885 Если (CurrentCount == 0)
887   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
889 Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-238145"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShowStatusBar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerMode.cpp, строка 892 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 892–895

```
894 Возвращает true
```

<a id="sym-238146"></a>

## UTedsOutlinerConfig::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModeSettings.cpp, строка 9 · function

```
void UTedsOutlinerConfig::Initialize()
```

AST · строки 9–16

```
11 Если (!Instance)
13   Записывает в Instance значение NewObject<UTedsOutlinerConfig>()
14   Вызывает Instance->AddToRoot()
```

<a id="sym-238147"></a>

## UTedsOutlinerConfig::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModeSettings.h, строка 45 · prototype

```
void UTedsOutlinerConfig::Initialize()
```

[Разбор связанной реализации](symbols-0239.md#sym-238146)

<a id="sym-238148"></a>

## UTedsOutlinerConfig::Get

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModeSettings.h, строка 46 · function

```
UTedsOutlinerConfig * UTedsOutlinerConfig::Get()
```

AST · строки 46–46

```
46 Возвращает Instance
```

<a id="sym-238149"></a>

## UE::Editor::Outliner::RefreshLevelEditorTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 49 · function

```
void UE::Editor::Outliner::RefreshLevelEditorTedsOutliner(bool bAlwaysInvoke)
```

AST · строки 49–60

```
51 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
52 Объявляет — FTedsOutlinerModule& TedsOutlinerModule = FModuleManager::GetModuleChecked<FTedsOutlinerModule>("TedsOutliner");
53 Объявляет — FName TabId = TedsOutlinerModule.GetTedsOutlinerTabName();
55 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
56 Если (LevelEditorTabManager.IsValid() && (bAlwaysInvoke || LevelEditorTabManager->FindExistingLiveTab(TabId)))
58   Вызывает LevelEditorTabManager->TryInvokeTab(TabId)
```

<a id="sym-238150"></a>

## UE::Editor::Outliner::__anon6b3ec3eb0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 67 · function

```
UE::Editor::Outliner::__anon6b3ec3eb0102(IConsoleVariable*)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Вызывает RefreshLevelEditorTedsOutliner(false)
```

<a id="sym-238151"></a>

## UE::Editor::Outliner::__anon6b3ec3eb0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 76 · function

```
UE::Editor::Outliner::__anon6b3ec3eb0202(IConsoleVariable*)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Вызывает RefreshLevelEditorTedsOutliner(false)
```

<a id="sym-238152"></a>

## UE::Editor::Outliner::__anon6b3ec3eb0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 85 · function

```
UE::Editor::Outliner::__anon6b3ec3eb0302(const TArray<FString>& Args)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Вызывает RefreshLevelEditorTedsOutliner(true)
```

<a id="sym-238153"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::FTedsOutlinerModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 89 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::FTedsOutlinerModule()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-238154"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 93 · function

```
TSharedRef<ISceneOutliner> UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner(const FSceneOutlinerInitializationOptions & InInitOptions,const FTedsOutlinerParams & InInitTedsOptions) const
```

AST · строки 93–126

```
95 Объявляет — using namespace UE::Editor::DataStorage;
96 Вызывает ensureMsgf(AreEditorDataStorageFeaturesEnabled(), TEXT("Unable to initialize the Teds-Outliner before TEDS itself is initialized."))
98 Объявляет — FSceneOutlinerInitializationOptions InitOptions(InInitOptions);
99 Объявляет — FTedsOutlinerParams InitTedsOptions(InInitTedsOptions);
101 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([&InitTedsOptions](SSceneOutliner* Outliner) { InitTedsOptions.SceneOutliner = Outliner; return new FTedsOutlinerMode(InitTedsOptions); })
109 Если (InInitTedsOptions.bShowRowHandleColumn)
113   Объявляет — constexpr int RowHandleColumnPriorityIndex = 9;
115   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerRowHandleColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Invisible, RowHandleColumnPriorityIndex, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FSceneOutlinerRowHandleColumn(InSceneOutliner)); })))
123 Объявляет — TSharedRef<ISceneOutliner> TedsOutlinerShared = SNew(SSceneOutliner, InitOptions);
125 Возвращает TedsOutlinerShared
```

<a id="sym-238155"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner::__anon6b3ec3eb0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 102 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner::__anon6b3ec3eb0402(SSceneOutliner* Outliner)
```

Лямбда AST · строки 102–106

```
101 Захват лямбды — [&InitTedsOptions]
103 Записывает в InitTedsOptions.SceneOutliner значение Outliner
105 Возвращает new FTedsOutlinerMode(InitTedsOptions)
```

<a id="sym-238156"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner::__anon6b3ec3eb0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 118 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner::__anon6b3ec3eb0502(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — []
119 Возвращает MakeShareable(new FSceneOutlinerRowHandleColumn(InSceneOutliner))
```

<a id="sym-238157"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 128 · function

```
void UE::Editor::Outliner::FTedsOutlinerModule::StartupModule()
```

AST · строки 128–163

```
130 Вызывает IModuleInterface::StartupModule()
132 Записывает в TedsOutlinerTabName значение TEXT("LevelEditorTedsOutliner")
133 Вызывает RegisterLevelEditorTedsOutlinerTab()
135 Объявляет — auto OnDataStorage = [this] { Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (Storage) { Operations::RegisterDropOperations(*Storage); } };
144 Если (AreEditorDataStorageFeaturesEnabled())
146   Вызывает OnDataStorage()
148 Иначе
150   Записывает в TedsInitializedHandle значение OnEditorDataStorageFeaturesEnabled().AddLambda(OnDataStorage)
155 Записывает в EditorInitializedHandle значение FEditorDelegates::OnEditorInitialized.AddLambda([this](double) { using namespace UE::Editor::DataStorage; if (AreEditorDataStorageFeaturesEnabled() && Storage) { Operations::RegisterDropOperations(*Storage); } })
```

<a id="sym-238158"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::StartupModule::__anon6b3ec3eb0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 136 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::StartupModule::__anon6b3ec3eb0602
```

Лямбда AST · строки 136–142

```
135 Захват лямбды — [this]
137 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
138 Если (Storage)
140   Вызывает Operations::RegisterDropOperations(*Storage)
```

<a id="sym-238159"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::StartupModule::__anon6b3ec3eb0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 156 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::StartupModule::__anon6b3ec3eb0702(double)
```

Лямбда AST · строки 156–162

```
155 Захват лямбды — [this]
157 Объявляет — using namespace UE::Editor::DataStorage;
158 Если (AreEditorDataStorageFeaturesEnabled() && Storage)
160   Вызывает Operations::RegisterDropOperations(*Storage)
```

<a id="sym-238160"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 165 · function

```
void UE::Editor::Outliner::FTedsOutlinerModule::ShutdownModule()
```

AST · строки 165–171

```
167 Вызывает OnEditorDataStorageFeaturesEnabled().Remove(TedsInitializedHandle)
168 Вызывает FEditorDelegates::OnEditorInitialized.Remove(EditorInitializedHandle)
169 Вызывает UnregisterLevelEditorTedsOutlinerTab()
170 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-238161"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::GetLevelEditorTedsOutlinerColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 173 · function

```
FTedsOutlinerColumnDescription UE::Editor::Outliner::FTedsOutlinerModule::GetLevelEditorTedsOutlinerColumnDescription()
```

AST · строки 173–232

```
175 Объявляет — using namespace UE::Editor::DataStorage::Columns;
176 Операция — using EColumnPriorityGroup = FTedsOutlinerColumnParams::EColumnPriorityGroup;
178 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> OutColumns({ FVisibleInEditorColumn::StaticStruct(), FTedsPrimaryPackageObjectTag::StaticStruct(), FEditorDataStorageWorldPartitionPinnedColumn::StaticStruct(), FTypedElementClassTypeInfoColumn::StaticStruct(), FWorldPartitionDataLayerColumn::StaticStruct(), FWorldPartitionSubPackageColumn::StaticStruct(), FWorldPartitionContentBundleColumn::StaticStruct(), FLevelColumn::StaticStruct(), // PackageShortName FTedsActorMobilityColumn::StaticStruct(), FEditorDataStorageActorLayersColumn::StaticStruct(), FTedsActorSocketColumn::StaticStruct(), FUObjectIdNameColumn::StaticStruct(), FTedsActorUncachedLightsTag::StaticStruct(), FAlertColumn::StaticStruct(), FChildAlertColumn::StaticStruct()});
195 Если (CVarUseFavoritesWidgets->GetBool())
197   Вызывает OutColumns.Add(FFavoriteTag::StaticStruct())
200 Если (CVarUseNewRevisionControlWidgets->GetBool())
202   Вызывает OutColumns.Add(FTypedElementPackageReference::StaticStruct())
203   Если (Storage)
205     Вызывает Helpers::AddTedsColumnMappingToOutlinerColumn(Storage, FTypedElementPackageReference::StaticStruct(), FSceneOutlinerBuiltInColumnTypes::SourceControl())
209 Иначе
209   Если (Storage)
211     Вызывает Helpers::RemoveTedsColumnMappingToOutlinerColumn(Storage, FTypedElementPackageReference::StaticStruct())
214 Объявляет — TMap<TWeakObjectPtr<const UScriptStruct>, FTedsOutlinerColumnParams> OutColumnParams { {FVisibleInEditorColumn::StaticStruct(), FTedsOutlinerColumnParams(EColumnPriorityGroup::Left)}, {FTedsPrimaryPackageObjectTag::StaticStruct(), FTedsOutlinerColumnParams(EColumnPriorityGroup::Left)}, {FWorldPartitionPinnedColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible, EColumnPriorityGroup::Left)}, {FWorldPartitionDataLayerColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FWorldPartitionSubPackageColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FWorldPartitionContentBundleColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FLevelColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FTedsActorMobilityColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FEditorDataStorageActorLayersColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FTedsActorSocketColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FUObjectIdNameColumn::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FTedsActorUncachedLightsTag::StaticStruct(), FTedsOutlinerColumnParams(ESceneOutlinerColumnVisibility::Invisible)}, {FTypedElementPackageReference::StaticStruct(), FTedsOutlinerColumnParams(EColumnPriorityGroup::Right)} };
231 Возвращает FTedsOutlinerColumnDescription(OutColumns, OutColumnParams)
```

<a id="sym-238162"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateLevelEditorTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 234 · function

```
TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerModule::CreateLevelEditorTedsOutliner()
```

AST · строки 234–279

```
236 Если (!DataStorage::AreEditorDataStorageFeaturesEnabled())
238   Возвращает SNew(STextBlock) .Text(LOCTEXT("TEDSPluginNotEnabledText", "You need to enable the Typed Element Data Storage plugin to see the table viewer!"))
242 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
243 Записывает в StorageUi значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
245 Если (Storage && StorageUi)
247   Объявляет — const RowHandle WidgetPurposeRow = StorageUi->FindPurpose( IUiProvider::FPurposeInfo("LevelEditor", "SceneOutliner", "TedsOutliner").GeneratePurposeID());
250   Объявляет — IUiProvider::FWidgetConstructorPtr OutSceneOutlinerConstructorPtr;
252   Объявляет — auto AssignWidgetToColumn = [&OutSceneOutlinerConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutSceneOutlinerConstructorPtr = MoveTemp(WidgetConstructor); return false; };
258   Вызывает StorageUi->CreateWidgetConstructors(WidgetPurposeRow, FMetaDataView(), AssignWidgetToColumn)
259   Если (OutSceneOutlinerConstructorPtr)
261     Объявляет — const FName NamePurposeTableName = TEXT("Editor_WidgetTable");
263     Если (RowHandle RowHandle = Storage->AddRow(Storage->FindTable(NamePurposeTableName)); Storage->IsRowAvailable(RowHandle))
266       Объявляет — DataStorage::FMetaData OutlinerMetaData;
267       Вызывает OutlinerMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), TedsOutlinerTabName.ToString())
269       Если (const TSharedPtr<SWidget> OutlinerWidget = StorageUi->ConstructWidget(RowHandle, *OutSceneOutlinerConstructorPtr, FGenericMetaDataView(OutlinerMetaData)))
272         Возвращает OutlinerWidget.ToSharedRef()
278 Возвращает SNullWidget::NullWidget
```

<a id="sym-238163"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateLevelEditorTedsOutliner::__anon6b3ec3eb0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 253 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::CreateLevelEditorTedsOutliner::__anon6b3ec3eb0802(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 253–256

```
252 Захват лямбды — [&OutSceneOutlinerConstructorPtr]
254 Записывает в OutSceneOutlinerConstructorPtr значение MoveTemp(WidgetConstructor)
255 Возвращает false
```

<a id="sym-238164"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::OpenLevelEditorTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 281 · function

```
TSharedRef<SDockTab> UE::Editor::Outliner::FTedsOutlinerModule::OpenLevelEditorTedsOutliner(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 281–288

```
283 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ CreateLevelEditorTedsOutliner() ]
```

<a id="sym-238165"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::RegisterLevelEditorTedsOutlinerTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 291 · function

```
void UE::Editor::Outliner::FTedsOutlinerModule::RegisterLevelEditorTedsOutlinerTab()
```

AST · строки 291–308

```
293 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
295 Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda([this]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(TedsOutlinerTabName, FOnSpawnTab::CreateRaw(this, &FTedsOutlinerModule::OpenLevelEditorTedsOutliner)) .SetDisplayName(LOCTEXT("TedsOutlinerTabName", "Data-Driven Outliner (Experimental)")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorOutlinerCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner")) .SetAutoGenerateMenuEntry(false); // This can only be summoned from the Cvar now })
```

<a id="sym-238166"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::RegisterLevelEditorTedsOutlinerTab::__anon6b3ec3eb0902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 296 · function

```
UE::Editor::Outliner::FTedsOutlinerModule::RegisterLevelEditorTedsOutlinerTab::__anon6b3ec3eb0902()
```

Лямбда AST · строки 296–307

```
295 Захват лямбды — [this]
297 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
299 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
301 Вызывает LevelEditorTabManager->RegisterTabSpawner(TedsOutlinerTabName, FOnSpawnTab::CreateRaw(this, &FTedsOutlinerModule::OpenLevelEditorTedsOutliner)) .SetDisplayName(LOCTEXT("TedsOutlinerTabName", "Data-Driven Outliner (Experimental)")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorOutlinerCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner")) .SetAutoGenerateMenuEntry(false)
```

<a id="sym-238167"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::UnregisterLevelEditorTedsOutlinerTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 310 · function

```
void UE::Editor::Outliner::FTedsOutlinerModule::UnregisterLevelEditorTedsOutlinerTab()
```

AST · строки 310–315

```
312 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
313 Вызывает LevelEditorModule.OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
314 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
```

<a id="sym-238168"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::GetTedsOutlinerTabName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 317 · function

```
FName UE::Editor::Outliner::FTedsOutlinerModule::GetTedsOutlinerTabName()
```

AST · строки 317–320

```
319 Возвращает TedsOutlinerTabName
```

<a id="sym-238169"></a>

## UE::Editor::Outliner::__anon6b3ec3eb0a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 328 · function

```
UE::Editor::Outliner::__anon6b3ec3eb0a02(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementWorldColumn> WorldColumns)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [this]
329 Вызывает QueryFunction(Context, Result, WorldColumns)
```

<a id="sym-238170"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::FTedsSceneOutlinerWorldFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 322 · function

```
UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::FTedsSceneOutlinerWorldFilter(const FName & InFilterName,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay)
```

AST · строки 322–339

```
323 Инициализирует — : FTedsOutlinerFilter( InFilterName, FText(), Queries::BuildConstQueryFunction<bool>( [this](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementWorldColumn> WorldColumns) { QueryFunction(Context, Result, WorldColumns); }), false) , SpecifiedWorldToDisplay(InSpecifiedWorldToDisplay)
334 Вызывает BuildWorldFilter()
335 Если (GEditor)
337   Вызывает GEditor->OnLevelActorListChanged().AddRaw(this, &FTedsSceneOutlinerWorldFilter::BuildWorldFilter)
```

<a id="sym-238171"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::~FTedsSceneOutlinerWorldFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 341 · function

```
UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::~FTedsSceneOutlinerWorldFilter()
```

AST · строки 341–347

```
343 Если (GEditor)
345   Вызывает GEditor->OnLevelActorListChanged().RemoveAll(this)
```

<a id="sym-238172"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::BuildWorldFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 349 · function

```
void UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::BuildWorldFilter()
```

AST · строки 349–403

```
351 Если (TedsOutlinerImpl.IsValid())
355   Объявляет — TWeakObjectPtr<UWorld> TempWorld;
356   Вызывает SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld(TempWorld, SpecifiedWorldToDisplay, UserChosenWorld)
357   Если (TempWorld.IsValid() && TempWorld != RepresentingWorld)
359     Записывает в RepresentingWorld значение TempWorld
361     Если (const TSharedPtr<FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin())
363       Если (ICoreProvider* Storage = TedsOutlinerImplPin->GetStorage())
365         Вызывает Storage->AddColumn(TedsOutlinerImplPin->GetOutlinerRowHandle(), FTypedElementWorldColumn{ .World = RepresentingWorld })
369       Объявляет — const UWorld* World = RepresentingWorld.Get();
370       Объявляет — const UWorldPartition* WorldPartition = World ? World->GetWorldPartition() : nullptr;
371       Объявляет — const bool bIsPartitioned = WorldPartition != nullptr;
373       Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> WorldPartitionColumns = { FWorldPartitionPinnedColumn::StaticStruct(), FWorldPartitionDataLayerColumn::StaticStruct(), FWorldPartitionSubPackageColumn::StaticStruct() };
379       Если (!bIsPartitioned || WorldPartition->IsContentBundleEnabled())
381         Вызывает WorldPartitionColumns.Emplace(FWorldPartitionContentBundleColumn::StaticStruct())
384       Объявляет — const TArray<TWeakObjectPtr<const UScriptStruct>> LayersColumns = { Layers::FActorLayersColumn::StaticStruct() };
388       Если (bIsPartitioned)
390         Вызывает TedsOutlinerImplPin->IncludeExcludeColumns(/*Included*/ WorldPartitionColumns, /*Excluded*/ LayersColumns)
392       Иначе
394         Вызывает TedsOutlinerImplPin->IncludeExcludeColumns(/*Included*/ LayersColumns, /*Excluded*/ WorldPartitionColumns)
399       Вызывает TedsOutlinerImplPin->FullRefresh()
```

<a id="sym-238173"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::QueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 405 · function

```
void UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::QueryFunction(TConstQueryContext<RowBatchInfo> Context,TResult<bool> & Result,TConstBatch<FTypedElementWorldColumn> WorldColumns)
```

AST · строки 405–424

```
408 Если (!RepresentingWorld.IsValid())
410   Вызывает BuildWorldFilter()
413 Вызывает Context.ForEachRow([this, &Result](RowHandle Row, const FTypedElementWorldColumn& WorldColumn) { if (WorldColumn.World.IsValid() && RepresentingWorld.IsValid()) { Result.Add(Row, WorldColumn.World.Get() == RepresentingWorld.Get()); } else { Result.Add(Row, false); } }, WorldColumns)
```

<a id="sym-238174"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::QueryFunction::__anon6b3ec3eb0b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 414 · function

```
UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::QueryFunction::__anon6b3ec3eb0b02(RowHandle Row, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 414–423

```
413 Захват лямбды — [this, &Result]
415 Если (WorldColumn.World.IsValid() && RepresentingWorld.IsValid())
417   Вызывает Result.Add(Row, WorldColumn.World.Get() == RepresentingWorld.Get())
419 Иначе
421   Вызывает Result.Add(Row, false)
```

<a id="sym-238175"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::SetUserChosenWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 426 · function

```
void UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::SetUserChosenWorld(const TWeakObjectPtr<UWorld> & InWorld)
```

AST · строки 426–430

```
428 Записывает в UserChosenWorld значение InWorld
429 Вызывает BuildWorldFilter()
```

<a id="sym-238176"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetUserChosenWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 432 · function

```
TWeakObjectPtr<UWorld> UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetUserChosenWorld() const
```

AST · строки 432–435

```
434 Возвращает UserChosenWorld
```

<a id="sym-238177"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetRepresentingWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 437 · function

```
TWeakObjectPtr<UWorld> UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetRepresentingWorld() const
```

AST · строки 437–440

```
439 Возвращает RepresentingWorld
```

<a id="sym-238178"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/TedsOutlinerModule.cpp, строка 444 · prototype

```
IMPLEMENT_MODULE(UE::Editor::Outliner::FTedsOutlinerModule,TedsOutliner)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-238179"></a>

## UActorDescWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.cpp, строка 20 · function

```
void UActorDescWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 20–32

```
23 Объявляет — using namespace UE::Editor::DataStorage::Queries;
25 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerActorDescIconWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Icon").GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FActorDescTag>() && TColumn<FEditorDataStorageWorldPartitionHandleColumn>())
29 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerActorDescTextWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text").GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FActorDescTag>() && TColumn<FEditorDataStorageWorldPartitionHandleColumn>())
```

<a id="sym-238180"></a>

## FOutlinerActorDescIconWidgetConstructor::FOutlinerActorDescIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.cpp, строка 34 · function

```
FOutlinerActorDescIconWidgetConstructor::FOutlinerActorDescIconWidgetConstructor()
```

AST · строки 34–37

```
35 Инициализирует — : Super(StaticStruct())
36 Пустое тело функции.
```

<a id="sym-238181"></a>

## FOutlinerActorDescIconWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.cpp, строка 39 · function

```
TSharedPtr<SWidget> FOutlinerActorDescIconWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 39–53

```
43 Объявляет — using namespace UE::Editor::DataStorage;
45 Возвращает SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(TableViewerUtils::GetIconForRow(DataStorage, TargetRow)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-238182"></a>

## FOutlinerActorDescTextWidgetConstructor::FOutlinerActorDescTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.cpp, строка 55 · function

```
FOutlinerActorDescTextWidgetConstructor::FOutlinerActorDescTextWidgetConstructor()
```

AST · строки 55–58

```
56 Инициализирует — : Super(StaticStruct())
57 Пустое тело функции.
```

<a id="sym-238183"></a>

## FOutlinerActorDescTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.cpp, строка 60 · function

```
TSharedPtr<SWidget> FOutlinerActorDescTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 60–77

```
64 Объявляет — using namespace UE::Editor::DataStorage;
66 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
68 Объявляет — const RowHandle OutlinerWidgetRowHandle = TableViewerUtils::GetTableViewerUiRow(DataStorage, WidgetRow);
69 Объявляет — FAttributeBinder OutlinerWidgetRowBinder(OutlinerWidgetRowHandle, DataStorage);
71 Возвращает SNew(STextBlock) .Text(Binder.BindTextFormat(LOCTEXT("ActorDescLabel", "{Name} (Unloaded)")) .Arg(TEXT("Name"), &FTypedElementLabelColumn::Label)) .HighlightText(OutlinerWidgetRowBinder.BindData(&FHighlightTextColumn::HighlightText)) .ColorAndOpacity(FSlateColor::UseSubduedForeground())
```

<a id="sym-238184"></a>

## UActorDescWidgetFactory::~UActorDescWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 23 · prototype

```
UActorDescWidgetFactory::~UActorDescWidgetFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238185"></a>

## UActorDescWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 25 · prototype

```
void UActorDescWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238179)

<a id="sym-238186"></a>

## FOutlinerActorDescIconWidgetConstructor::FOutlinerActorDescIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 36 · prototype

```
FOutlinerActorDescIconWidgetConstructor::FOutlinerActorDescIconWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238180)

<a id="sym-238187"></a>

## FOutlinerActorDescIconWidgetConstructor::~FOutlinerActorDescIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 37 · prototype

```
FOutlinerActorDescIconWidgetConstructor::~FOutlinerActorDescIconWidgetConstructor()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238188"></a>

## FOutlinerActorDescIconWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 39 · prototype

```
TSharedPtr<SWidget> FOutlinerActorDescIconWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238181)

<a id="sym-238189"></a>

## FOutlinerActorDescTextWidgetConstructor::FOutlinerActorDescTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 54 · prototype

```
FOutlinerActorDescTextWidgetConstructor::FOutlinerActorDescTextWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238182)

<a id="sym-238190"></a>

## FOutlinerActorDescTextWidgetConstructor::~FOutlinerActorDescTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 55 · prototype

```
FOutlinerActorDescTextWidgetConstructor::~FOutlinerActorDescTextWidgetConstructor()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238191"></a>

## FOutlinerActorDescTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorDescWidget.h, строка 57 · prototype

```
TSharedPtr<SWidget> FOutlinerActorDescTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238183)

<a id="sym-238192"></a>

## UOutlinerActorLayersWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 15 · function

```
void UOutlinerActorLayersWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 15–23

```
18 Объявляет — using namespace UE::Editor::DataStorage::Queries;
20 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerActorLayersWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<UE::Editor::Layers::FActorLayersColumn>())
```

<a id="sym-238193"></a>

## FOutlinerActorLayersWidgetConstructor::FOutlinerActorLayersWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 25 · function

```
FOutlinerActorLayersWidgetConstructor::FOutlinerActorLayersWidgetConstructor()
```

AST · строки 25–28

```
26 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
27 Пустое тело функции.
```

<a id="sym-238194"></a>

## FOutlinerActorLayersWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 30 · function

```
FText FOutlinerActorLayersWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "OutlinerActorLayersWidgetDisplayName", "Layers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–35

```
34 Возвращает LOCTEXT("OutlinerActorLayersWidgetDisplayName", "Layers")
```

<a id="sym-238195"></a>

## FOutlinerActorLayersWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 37 · function

```
TSharedPtr<SWidget> FOutlinerActorLayersWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 37–83

```
44 Объявляет — using namespace UE::Editor::DataStorage;
45 Объявляет — using namespace UE::Editor::Layers;
47 Если (!DataStorage->IsRowAvailable(TargetRow))
49   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
53 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
55 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) .Text(Binder.BindData<FText, FRowHandleArray>(&FActorLayersColumn::Layers, [DataStorage](const FRowHandleArray& Layers) -> FText { FString Result; for (RowHandle LayerRow : Layers.GetRows()) { if (FLayerNameColumn* LayerNameColumn = DataStorage->GetColumn<FLayerNameColumn>(LayerRow)) { if (Result.Len()) { Result += TEXT(", "); } Result += LayerNameColumn->LayerName.ToString(); } } return FText::FromString(Result); })) ]
```

<a id="sym-238196"></a>

## FOutlinerActorLayersWidgetConstructor::CreateWidget::__anon68ea48280102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 65 · function

```
FText FOutlinerActorLayersWidgetConstructor::CreateWidget::__anon68ea48280102(const FRowHandleArray& Layers)
```

Лямбда AST · строки 65–81

```
64 Захват лямбды — [DataStorage]
66 Объявляет — FString Result;
68 Перебор — for (RowHandle LayerRow : Layers.GetRows())
70   Если (FLayerNameColumn* LayerNameColumn = DataStorage->GetColumn<FLayerNameColumn>(LayerRow))
72     Если (Result.Len())
74       Обновляет Result операцией += с TEXT(", ")
77     Обновляет Result операцией += с LayerNameColumn->LayerName.ToString()
80 Возвращает FText::FromString(Result)
```

<a id="sym-238197"></a>

## FOutlinerActorLayersWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 85 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerActorLayersWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 85–95

```
90 Объявляет — using namespace UE::Editor::DataStorage;
91 Возвращает TArray<TSharedPtr<const FColumnSearcherInterface>>( { MakeShared<FOutlinerActorLayersWidgetSearcher>() })
```

<a id="sym-238198"></a>

## UE::Editor::DataStorage::FOutlinerActorLayersWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerActorLayersWidget.cpp, строка 97 · function

```
void UE::Editor::DataStorage::FOutlinerActorLayersWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const Layers::FActorLayersColumn & Column) const
```

Границы Ctags · строки 97–112

```
100 Перебор — for (const RowHandle LayerRow : Column.Layers.GetRows())
102   Если (const Layers::FLayerNameColumn* LayerNameColumn = Storage.GetColumn<Layers::FLayerNameColumn>(LayerRow))
104     Если (SearchableString.Len())
106       Обновляет SearchableString операцией += с TEXT(", ")
109     Обновляет SearchableString операцией += с LayerNameColumn->LayerName.ToString()
```

<a id="sym-238199"></a>

## UOutlinerCDOTextWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerCDOTextWidget.cpp, строка 18 · function

```
void UOutlinerCDOTextWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 18–26

```
21 Объявляет — using namespace UE::Editor::DataStorage::Queries;
23 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerCDOTextWidgetConstructor>(DataStorageUi.FindPurpose( IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text").GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FTypedElementClassDefaultObjectTag>())
```

<a id="sym-238200"></a>

## FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerCDOTextWidget.cpp, строка 28 · function

```
FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor()
```

AST · строки 28–31

```
29 Инициализирует — : Super(FOutlinerCDOTextWidgetConstructor::StaticStruct())
30 Пустое тело функции.
```

<a id="sym-238201"></a>

## FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerCDOTextWidget.cpp, строка 33 · function

```
FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 33–36

```
34 Инициализирует — : Super(InTypeInfo)
35 Пустое тело функции.
```

<a id="sym-238202"></a>

## FOutlinerCDOTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerCDOTextWidget.cpp, строка 38 · function

```
TSharedPtr<SWidget> FOutlinerCDOTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 38–66

```
43 Объявляет — using namespace UE::Editor::DataStorage;
44 Если (!DataStorage->IsRowAvailable(TargetRow))
46   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
50 Объявляет — using namespace UE::Editor::DataStorage;
51 Объявляет — FAttributeBinder TargetRowBinder(TargetRow, DataStorage);
53 Объявляет — TSharedPtr<STextBlock> TextBlock = SNew(STextBlock) .IsEnabled(false) .Text(TargetRowBinder.BindData((&FTypedElementLabelColumn::Label), [](const FString& InString) { FString Name = InString; Name.RemoveFromStart(TEXT("Default__")); Name.RemoveFromEnd(TEXT("_C")); return FText::FromString(Name); }, FString())) .ToolTipText(TargetRowBinder.BindText(&FTypedElementLabelColumn::Label)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow));
65 Возвращает TextBlock
```

<a id="sym-238203"></a>

## FOutlinerCDOTextWidgetConstructor::CreateWidget::__anon390d739a0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerCDOTextWidget.cpp, строка 56 · function

```
FOutlinerCDOTextWidgetConstructor::CreateWidget::__anon390d739a0102(const FString& InString)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — []
57 Объявляет — FString Name = InString;
58 Вызывает Name.RemoveFromStart(TEXT("Default__"))
59 Вызывает Name.RemoveFromEnd(TEXT("_C"))
60 Возвращает FText::FromString(Name)
```

<a id="sym-238204"></a>

## UOutlinerContentBundleWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerContentBundleWidget.cpp, строка 15 · function

```
void UOutlinerContentBundleWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 15–24

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerContentBundleWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FWorldPartitionContentBundleColumn>())
```

<a id="sym-238205"></a>

## FOutlinerContentBundleWidgetConstructor::FOutlinerContentBundleWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerContentBundleWidget.cpp, строка 26 · function

```
FOutlinerContentBundleWidgetConstructor::FOutlinerContentBundleWidgetConstructor()
```

AST · строки 26–29

```
27 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
28 Пустое тело функции.
```

<a id="sym-238206"></a>

## FOutlinerContentBundleWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerContentBundleWidget.cpp, строка 31 · function

```
FText FOutlinerContentBundleWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "SceneOutlinerContentBundleColumn", "Content Bundle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–35

```
34 Возвращает LOCTEXT("SceneOutlinerContentBundleColumn", "Content Bundle")
```

<a id="sym-238207"></a>

## FOutlinerContentBundleWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerContentBundleWidget.cpp, строка 37 · function

```
TSharedPtr<SWidget> FOutlinerContentBundleWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 37–65

```
44 Объявляет — using namespace UE::Editor::DataStorage;
46 Если (!DataStorage->IsRowAvailable(TargetRow))
48   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
52 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
54 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindText(&FWorldPartitionContentBundleColumn::ContentBundle)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238208"></a>

## UOutlinerDataLayerWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerDataLayerWidget.cpp, строка 16 · function

```
void UOutlinerDataLayerWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 16–24

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerDataLayerWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FWorldPartitionDataLayerColumn>())
```

<a id="sym-238209"></a>

## FOutlinerDataLayerWidgetConstructor::FOutlinerDataLayerWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerDataLayerWidget.cpp, строка 26 · function

```
FOutlinerDataLayerWidgetConstructor::FOutlinerDataLayerWidgetConstructor()
```

AST · строки 26–29

```
27 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
28 Пустое тело функции.
```

<a id="sym-238210"></a>

## FOutlinerDataLayerWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerDataLayerWidget.cpp, строка 31 · function

```
FText FOutlinerDataLayerWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "SceneOutlinerDataLayerColumn", "Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–35

```
34 Возвращает LOCTEXT("SceneOutlinerDataLayerColumn", "Data Layer")
```

<a id="sym-238211"></a>

## FOutlinerDataLayerWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerDataLayerWidget.cpp, строка 37 · function

```
TSharedPtr<SWidget> FOutlinerDataLayerWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 37–65

```
44 Объявляет — using namespace UE::Editor::DataStorage;
46 Если (!DataStorage->IsRowAvailable(TargetRow))
48   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
52 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
54 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindText(&FWorldPartitionDataLayerColumn::DataLayers)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238212"></a>

## UE::Editor::Outliner::FolderLabel::Private::GetTreeItemForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 31 · function

```
TWeakPtr<ISceneOutlinerTreeItem> UE::Editor::Outliner::FolderLabel::Private::GetTreeItemForRow(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow)
```

AST · строки 31–43

```
34 Если (FSceneOutlinerColumn* TedsOutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(WidgetRow))
36   Если (TSharedPtr<ISceneOutliner> Outliner = TedsOutlinerColumn->Outliner.Pin())
38     Возвращает UE::Editor::Outliner::Helpers::GetTreeItemFromRowHandle(DataStorage, Outliner.ToSharedRef(), TargetRow)
42 Возвращает nullptr
```

<a id="sym-238213"></a>

## UE::Editor::Outliner::FolderLabel::Private::GetDisplayText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 45 · function

```
FText UE::Editor::Outliner::FolderLabel::Private::GetDisplayText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow)
```

AST · строки 45–73

```
48 Если (const FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow))
50   Объявляет — FText Label = FText::FromString(LabelColumn->Label);
52   Объявляет — const FFolderCompatibilityColumn* FolderCompatibilityColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(TargetRow);
53   Объявляет — const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(TargetRow);
54   Объявляет — const bool IsInEditingMode = DataStorage->HasColumns<FIsInEditingModeTag>(WidgetRow);
56   Если (FolderCompatibilityColumn && WorldColumn)
58     Если (!IsInEditingMode)
60       Объявляет — FText IsCurrentSuffixText = SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent(FolderCompatibilityColumn->Folder, WorldColumn->World.Get()) ? FText(LOCTEXT("IsCurrentSuffix", " (Current)")) : FText::GetEmpty();
65       Возвращает FText::Format(LOCTEXT("LevelInstanceDisplay", "{0}{1}"), Label, IsCurrentSuffixText)
69   Возвращает Label
72 Возвращает FText()
```

<a id="sym-238214"></a>

## UE::Editor::Outliner::FolderLabel::Private::GetTooltipText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 75 · function

```
FText UE::Editor::Outliner::FolderLabel::Private::GetTooltipText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow)
```

AST · строки 75–90

```
77 Объявляет — const FFolderCompatibilityColumn* FolderCompatibilityColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(TargetRow);
78 Объявляет — const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(TargetRow);
79 Объявляет — const FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow);
81 Если (LabelColumn && WorldColumn && FolderCompatibilityColumn)
83   Объявляет — FText Description = SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent(FolderCompatibilityColumn->Folder, WorldColumn->World.Get()) ? LOCTEXT("ActorFolderIsCurrentDescription", "\nThis is your current folder. New actors you create will appear here.") : FText::GetEmpty();
87   Возвращает FText::Format(LOCTEXT("DataLayerTooltipText", "{0}{1}"), FText::FromString(LabelColumn->Label), Description)
89 Возвращает FText()
```

<a id="sym-238215"></a>

## UE::Editor::Outliner::FolderLabel::Private::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 92 · function

```
FSlateColor UE::Editor::Outliner::FolderLabel::Private::GetForegroundColor(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow)
```

AST · строки 92–121

```
96 Объявляет — TWeakPtr<ISceneOutlinerTreeItem> OutlinerTreeItem = GetTreeItemForRow(DataStorage, TargetRow, WidgetRow);
98 Если (TSharedPtr<ISceneOutlinerTreeItem> Item = OutlinerTreeItem.Pin())
100   Объявляет — FSceneOutlinerCommonLabelData CommonLabelData;
101   Записывает в CommonLabelData.WeakSceneOutliner значение Item->WeakSceneOutliner
103   Если (TOptional<FLinearColor> BaseColor = CommonLabelData.GetForegroundColor(*Item))
105     Возвращает BaseColor.GetValue()
108   Объявляет — const FFolderCompatibilityColumn* FolderCompatibilityColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(TargetRow);
109   Объявляет — const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(TargetRow);
111   Если (FolderCompatibilityColumn && WorldColumn)
113     Если (SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent(FolderCompatibilityColumn->Folder, WorldColumn->World.Get()))
115       Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
120 Возвращает FSlateColor::UseForeground()
```

<a id="sym-238216"></a>

## UOutlinerFolderLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 124 · function

```
void UOutlinerFolderLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 124–137

```
127 Объявляет — using namespace UE::Editor::DataStorage::Queries;
128 Операция — using IUiProvider = UE::Editor::DataStorage::IUiProvider;
130 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerFolderIconWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Icon").GeneratePurposeID()), TColumn<FFolderTag>() && TColumn<FFolderCompatibilityColumn>())
134 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerFolderTextWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text").GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FFolderTag>() && TColumn<FFolderCompatibilityColumn>())
```

<a id="sym-238217"></a>

## FOutlinerFolderIconWidgetConstructor::FOutlinerFolderIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 143 · function

```
FOutlinerFolderIconWidgetConstructor::FOutlinerFolderIconWidgetConstructor()
```

AST · строки 143–146

```
144 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
145 Пустое тело функции.
```

<a id="sym-238218"></a>

## FOutlinerFolderIconWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 148 · function

```
TSharedPtr<SWidget> FOutlinerFolderIconWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 148–182

```
152 Объявляет — using namespace UE::Editor::DataStorage;
154 Если (!DataStorage->IsRowAvailable(TargetRow))
156   Возвращает SNullWidget::NullWidget
159 Возвращает SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image_Lambda([DataStorage, TargetRow, WidgetRow]() { bool bIsExpanded = DataStorage->HasColumns<FExpandedInUITag>(TargetRow); TWeakPtr<ISceneOutlinerTreeItem> OutlinerTreeItem = UE::Editor::Outliner::FolderLabel::Private::GetTreeItemForRow(DataStorage, TargetRow, WidgetRow); // If this item does not have any children, we want to treat it as not expanded and show the closed folder icon if (TSharedPtr<ISceneOutlinerTreeItem> Item = OutlinerTreeItem.Pin()) { bIsExpanded &= !Item->GetChildren().IsEmpty(); } return bIsExpanded ? FAppStyle::GetBrush("SceneOutliner.FolderOpen") : FAppStyle::GetBrush("SceneOutliner.FolderClosed"); }) ]
```

<a id="sym-238219"></a>

## FOutlinerFolderIconWidgetConstructor::CreateWidget::__anon262a9dfb0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 165 · function

```
FOutlinerFolderIconWidgetConstructor::CreateWidget::__anon262a9dfb0102()
```

Лямбда AST · строки 165–180

```
164 Захват лямбды — [DataStorage, TargetRow, WidgetRow]
166 Объявляет — bool bIsExpanded = DataStorage->HasColumns<FExpandedInUITag>(TargetRow);
168 Объявляет — TWeakPtr<ISceneOutlinerTreeItem> OutlinerTreeItem = UE::Editor::Outliner::FolderLabel::Private::GetTreeItemForRow(DataStorage, TargetRow, WidgetRow);
172 Если (TSharedPtr<ISceneOutlinerTreeItem> Item = OutlinerTreeItem.Pin())
174   Обновляет bIsExpanded операцией &= с !Item->GetChildren().IsEmpty()
177 Возвращает bIsExpanded ? FAppStyle::GetBrush("SceneOutliner.FolderOpen") : FAppStyle::GetBrush("SceneOutliner.FolderClosed")
```

<a id="sym-238220"></a>

## FOutlinerFolderTextWidgetConstructor::FOutlinerFolderTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 188 · function

```
FOutlinerFolderTextWidgetConstructor::FOutlinerFolderTextWidgetConstructor()
```

AST · строки 188–191

```
189 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
190 Пустое тело функции.
```

<a id="sym-238221"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 193 · function

```
TSharedPtr<SWidget> FOutlinerFolderTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 193–284

```
197 Объявляет — using namespace UE::Editor::DataStorage;
199 Если (!DataStorage->IsRowAvailable(TargetRow))
201   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
205 Объявляет — bool bEditable = false;
207 Объявляет — FMetaDataEntryView MetaDataEntryView = Arguments.FindForColumn<FTypedElementLabelColumn>(UE::Editor::DataStorage::IsEditableName);
209 Если (MetaDataEntryView.IsSet())
211   Если (const bool* EditableMetaDataPtr = MetaDataEntryView.TryGetExact<bool>())
213     Записывает в bEditable значение *EditableMetaDataPtr
217 Если (bEditable)
219   Объявляет — FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage);
221   Объявляет — TSharedPtr<SInlineEditableTextBlock> TextBlock = SNew(SInlineEditableTextBlock) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) .OnTextCommitted_Lambda( [DataStorage, TargetRow](const FText& NewText, ETextCommit::Type CommitInfo) { // This callback happens on the game thread so it's safe to directly call into the data storage. FString NewLabelText = NewText.ToString(); if (FTypedElementLabelHashColumn* LabelHashColumn = DataStorage->GetColumn<FTypedElementLabelHashColumn>(TargetRow)) { LabelHashColumn->LabelHash = CityHash64(reinterpret_cast<const char*>(*NewLabelText), NewLabelText.Len() * sizeof(**NewLabelText)); } if (FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow)) { LabelColumn->Label = MoveTemp(NewLabelText); } DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(TargetRow); }) .OnVerifyTextChanged_Lambda([DataStorage, TargetRow](const FText& Label, FText& ErrorMessage) { const FFolderCompatibilityColumn* FolderCompatibilityColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(TargetRow); const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(TargetRow); if (FolderCompatibilityColumn && WorldColumn) { return SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName(FolderCompatibilityColumn->Folder, WorldColumn->World.Get(), Label, ErrorMessage); } ErrorMessage = LOCTEXT("MissingColumns", "Could not find folder information to rename."); return false; }) .Text_Static(&UE::Editor::Outliner::FolderLabel::Private::GetDisplayText, DataStorage, TargetRow, WidgetRow) .ToolTipText_Static(&UE::Editor::Outliner::FolderLabel::Private::GetTooltipText, DataStorage, TargetRow) .ColorAndOpacity_Static(&UE::Editor::Outliner::FolderLabel::Private::GetForegroundColor, DataStorage, TargetRow, WidgetRow) .IsSelected(WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected)) .OnEnterEditingMode_Lambda([DataStorage, WidgetRow]() { DataStorage->AddColumn<FIsInEditingModeTag>(WidgetRow); }) .OnExitEditingMode_Lambda([DataStorage, WidgetRow]() { DataStorage->RemoveColumn<FIsInEditingModeTag>(WidgetRow); }) .DoubleSelectDelay(0.f);
267   Вызывает DataStorage->AddColumn<FWidgetEnterEditModeColumn>(WidgetRow, FWidgetEnterEditModeColumn{ .OnEnterEditMode = MakeShared<FSimpleDelegate>(FSimpleDelegate::CreateLambda([TextBlock]() { TextBlock->EnterEditingMode(); })) })
274   Возвращает TextBlock
277 Объявляет — FAttributeBinder TargetRowBinder(TargetRow, DataStorage);
279 Возвращает SNew(STextBlock) .IsEnabled(false) .Text(TargetRowBinder.BindText(&FTypedElementLabelColumn::Label)) .ToolTipText(TargetRowBinder.BindText(&FTypedElementLabelColumn::Label)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow))
```

<a id="sym-238222"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 225 · function

```
FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0202(const FText& NewText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 225–237

```
224 Захват лямбды — [DataStorage, TargetRow]
227 Объявляет — FString NewLabelText = NewText.ToString();
228 Если (FTypedElementLabelHashColumn* LabelHashColumn = DataStorage->GetColumn<FTypedElementLabelHashColumn>(TargetRow))
230   Записывает в LabelHashColumn->LabelHash значение CityHash64(reinterpret_cast<const char*>(*NewLabelText), NewLabelText.Len() * sizeof(**NewLabelText))
232 Если (FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow))
234   Записывает в LabelColumn->Label значение MoveTemp(NewLabelText)
236 Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(TargetRow)
```

<a id="sym-238223"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 239 · function

```
FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0302(const FText& Label, FText& ErrorMessage)
```

Лямбда AST · строки 239–252

```
238 Захват лямбды — [DataStorage, TargetRow]
240 Объявляет — const FFolderCompatibilityColumn* FolderCompatibilityColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(TargetRow);
241 Объявляет — const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(TargetRow);
243 Если (FolderCompatibilityColumn && WorldColumn)
245   Возвращает SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName(FolderCompatibilityColumn->Folder, WorldColumn->World.Get(), Label, ErrorMessage)
249 Записывает в ErrorMessage значение LOCTEXT("MissingColumns", "Could not find folder information to rename.")
251 Возвращает false
```

<a id="sym-238224"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 258 · function

```
FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0402()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [DataStorage, WidgetRow]
259 Вызывает DataStorage->AddColumn<FIsInEditingModeTag>(WidgetRow)
```

<a id="sym-238225"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 262 · function

```
FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0502()
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [DataStorage, WidgetRow]
263 Вызывает DataStorage->RemoveColumn<FIsInEditingModeTag>(WidgetRow)
```

<a id="sym-238226"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.cpp, строка 269 · function

```
FOutlinerFolderTextWidgetConstructor::CreateWidget::__anon262a9dfb0602()
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [TextBlock]
270 Вызывает TextBlock->EnterEditingMode()
```

<a id="sym-238227"></a>

## UOutlinerFolderLabelWidgetFactory::~UOutlinerFolderLabelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 23 · prototype

```
UOutlinerFolderLabelWidgetFactory::~UOutlinerFolderLabelWidgetFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238228"></a>

## UOutlinerFolderLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 25 · prototype

```
void UOutlinerFolderLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238216)

<a id="sym-238229"></a>

## FOutlinerFolderIconWidgetConstructor::FOutlinerFolderIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 36 · prototype

```
FOutlinerFolderIconWidgetConstructor::FOutlinerFolderIconWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238217)

<a id="sym-238230"></a>

## FOutlinerFolderIconWidgetConstructor::~FOutlinerFolderIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 37 · prototype

```
FOutlinerFolderIconWidgetConstructor::~FOutlinerFolderIconWidgetConstructor()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238231"></a>

## FOutlinerFolderIconWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 39 · prototype

```
TSharedPtr<SWidget> FOutlinerFolderIconWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238218)

<a id="sym-238232"></a>

## FOutlinerFolderTextWidgetConstructor::FOutlinerFolderTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 54 · prototype

```
FOutlinerFolderTextWidgetConstructor::FOutlinerFolderTextWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238220)

<a id="sym-238233"></a>

## FOutlinerFolderTextWidgetConstructor::~FOutlinerFolderTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 55 · prototype

```
FOutlinerFolderTextWidgetConstructor::~FOutlinerFolderTextWidgetConstructor()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238234"></a>

## FOutlinerFolderTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerFolderLabelWidget.h, строка 57 · prototype

```
TSharedPtr<SWidget> FOutlinerFolderTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238221)

<a id="sym-238235"></a>

## UOutlinerIconWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 17 · function

```
void UOutlinerIconWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 17–25

```
20 Объявляет — using namespace UE::Editor::DataStorage::Queries;
22 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerIconWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Icon").GeneratePurposeID()), TColumn<FTypedElementClassTypeInfoColumn>() || TColumn<FTypedElementScriptStructTypeInfoColumn>())
```

<a id="sym-238236"></a>

## FOutlinerIconWidgetLogic::GetOverrideBadgeFirstLayer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 27 · function

```
const FSlateBrush * FOutlinerIconWidgetLogic::GetOverrideBadgeFirstLayer(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 27–48

```
30 Выбор ветви — switch (GetOverriddenState(Storage, Row))
32   Ветка EOverriddenState::Added
33     Возвращает FAppStyle::GetBrush("SceneOutliner.OverrideAddedBase")
35   Ветка EOverriddenState::AllOverridden
36     Возвращает FAppStyle::GetBrush("SceneOutliner.OverrideBase")
38   Ветка EOverriddenState::HasOverrides
39   Ветка EOverriddenState::SubObjectsHasOverrides
40     Возвращает FAppStyle::GetBrush("SceneOutliner.OverrideInsideBase")
42   Ветка EOverriddenState::NoOverrides
44     Выходит из ближайшего цикла или switch — break;
47 Возвращает FAppStyle::GetBrush("NoBrush")
```

<a id="sym-238237"></a>

## FOutlinerIconWidgetLogic::GetOverrideBadgeSecondLayer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 50 · function

```
const FSlateBrush * FOutlinerIconWidgetLogic::GetOverrideBadgeSecondLayer(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 50–71

```
53 Выбор ветви — switch (GetOverriddenState(Storage, Row))
55   Ветка EOverriddenState::Added
56     Возвращает FAppStyle::GetBrush("SceneOutliner.OverrideAdded")
58   Ветка EOverriddenState::AllOverridden
59     Возвращает FAppStyle::GetBrush("SceneOutliner.OverrideHere")
61   Ветка EOverriddenState::HasOverrides
62   Ветка EOverriddenState::SubObjectsHasOverrides
63     Возвращает FAppStyle::GetBrush("SceneOutliner.OverrideInside")
65   Ветка EOverriddenState::NoOverrides
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает FAppStyle::GetBrush("NoBrush")
```

<a id="sym-238238"></a>

## FOutlinerIconWidgetLogic::GetOverrideTooltip

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 73 · function

```
FText FOutlinerIconWidgetLogic::GetOverrideTooltip(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 73–94

```
76 Выбор ветви — switch (GetOverriddenState(Storage, Row))
78   Ветка EOverriddenState::Added
79     Возвращает LOCTEXT("OverrideAddedTooltip", "This entity has been added.")
81   Ветка EOverriddenState::AllOverridden
82     Возвращает LOCTEXT("OverrideAllTooltip", "This entity has all its properties overridden.")
84   Ветка EOverriddenState::HasOverrides
85   Ветка EOverriddenState::SubObjectsHasOverrides
86     Возвращает LOCTEXT("OverrideInsideTooltip", "At least one property or child has an override.")
88   Ветка EOverriddenState::NoOverrides
90     Выходит из ближайшего цикла или switch — break;
93 Возвращает FText::GetEmpty()
```

<a id="sym-238239"></a>

## FOutlinerIconWidgetLogic::GetOverriddenState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 96 · function

```
EOverriddenState FOutlinerIconWidgetLogic::GetOverriddenState(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 96–101

```
99 Объявляет — const FObjectOverrideColumn* Column = Storage.GetColumn<FObjectOverrideColumn>(Row);
100 Возвращает Column ? Column->OverriddenState : EOverriddenState::NoOverrides
```

<a id="sym-238240"></a>

## FOutlinerIconWidgetConstructor::FOutlinerIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 103 · function

```
FOutlinerIconWidgetConstructor::FOutlinerIconWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 103–106

```
104 Инициализирует — : Super(InTypeInfo)
105 Пустое тело функции.
```

<a id="sym-238241"></a>

## FOutlinerIconWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 108 · function

```
TSharedPtr<SWidget> FOutlinerIconWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 108–138

```
112 Объявляет — using namespace UE::Editor::DataStorage;
113 Если (!DataStorage->IsRowAvailable(TargetRow))
115   Возвращает SNullWidget::NullWidget
118 Объявляет — const FOutlinerIconWidgetLogic& Logic = GetLogic();
120 Объявляет — TSharedRef<SLayeredImage> LayeredImageWidget = SNew(SLayeredImage) .Image(TableViewerUtils::GetIconForRow(DataStorage, TargetRow)) .ToolTipText_Lambda([&Logic, DataStorage, TargetRow]() { return Logic.GetOverrideTooltip(*DataStorage, TargetRow); }) .ColorAndOpacity(UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor(DataStorage, TargetRow, WidgetRow));
128 Вызывает LayeredImageWidget->AddLayer(TAttribute<const FSlateBrush*>::CreateLambda([&Logic, DataStorage, TargetRow]() { return Logic.GetOverrideBadgeFirstLayer(*DataStorage, TargetRow); }))
132 Вызывает LayeredImageWidget->AddLayer(TAttribute<const FSlateBrush*>::CreateLambda([&Logic, DataStorage, TargetRow]() { return Logic.GetOverrideBadgeSecondLayer(*DataStorage, TargetRow); }))
137 Возвращает LayeredImageWidget
```

<a id="sym-238242"></a>

## FOutlinerIconWidgetConstructor::CreateWidget::__anona9662e680102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 123 · function

```
FOutlinerIconWidgetConstructor::CreateWidget::__anona9662e680102()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&Logic, DataStorage, TargetRow]
124 Возвращает Logic.GetOverrideTooltip(*DataStorage, TargetRow)
```

<a id="sym-238243"></a>

## FOutlinerIconWidgetConstructor::CreateWidget::__anona9662e680202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 129 · function

```
FOutlinerIconWidgetConstructor::CreateWidget::__anona9662e680202()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [&Logic, DataStorage, TargetRow]
130 Возвращает Logic.GetOverrideBadgeFirstLayer(*DataStorage, TargetRow)
```

<a id="sym-238244"></a>

## FOutlinerIconWidgetConstructor::CreateWidget::__anona9662e680302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 133 · function

```
FOutlinerIconWidgetConstructor::CreateWidget::__anona9662e680302()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [&Logic, DataStorage, TargetRow]
134 Возвращает Logic.GetOverrideBadgeSecondLayer(*DataStorage, TargetRow)
```

<a id="sym-238245"></a>

## FOutlinerIconWidgetConstructor::GetLogic

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIconWidget.cpp, строка 140 · function

```
const FOutlinerIconWidgetLogic & FOutlinerIconWidgetConstructor::GetLogic() const
```

Границы Ctags · строки 140–144

```
142 Объявляет — static FOutlinerIconWidgetLogic Logic;
143 Возвращает Logic
```

<a id="sym-238246"></a>

## UOutlinerIdNameWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIdNameWidget.cpp, строка 22 · function

```
void UOutlinerIdNameWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 22–30

```
25 Объявляет — using namespace UE::Editor::DataStorage::Queries;
27 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerIdNameWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FUObjectIdNameColumn>())
```

<a id="sym-238247"></a>

## FOutlinerIdNameWidgetConstructor::FOutlinerIdNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIdNameWidget.cpp, строка 32 · function

```
FOutlinerIdNameWidgetConstructor::FOutlinerIdNameWidgetConstructor()
```

AST · строки 32–35

```
33 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
34 Пустое тело функции.
```

<a id="sym-238248"></a>

## FOutlinerIdNameWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIdNameWidget.cpp, строка 37 · function

```
TSharedPtr<SWidget> FOutlinerIdNameWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 37–67

```
44 Объявляет — using namespace UE::Editor::DataStorage;
45 Если (!DataStorage->IsRowAvailable(TargetRow))
47   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
51 Объявляет — FAttributeBinder TargetRowBinder(TargetRow, DataStorage);
53 Объявляет — TSharedPtr<SWidget> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(TargetRowBinder.BindText(&FUObjectIdNameColumn::IdName)) .ToolTipText(TargetRowBinder.BindText(&FUObjectIdNameColumn::IdName)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ];
66 Возвращает Widget
```

<a id="sym-238249"></a>

## FOutlinerIdNameWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerIdNameWidget.cpp, строка 69 · function

```
FText FOutlinerIdNameWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "SceneOutlinerColumnIdName", "ID Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает LOCTEXT("SceneOutlinerColumnIdName", "ID Name")
```

<a id="sym-238250"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 24 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetSortType() const
```

AST · строки 24–27

```
26 Возвращает ESortType::HybridSort
```

<a id="sym-238251"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 29 · function

```
FText UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "OutlinerLabelWidgetSorter", "Outliner Label Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("OutlinerLabelWidgetSorter", "Outliner Label Sorter")
```

<a id="sym-238252"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 34 · function

```
int32 UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 34–58

```
36 Объявляет — const int32 LeftTypePriority = GetTypeInfoPriorityForRow(Storage, Left);
37 Объявляет — const int32 RightTypePriority = GetTypeInfoPriorityForRow(Storage, Right);
39 Если (LeftTypePriority != RightTypePriority)
41   Возвращает LeftTypePriority - RightTypePriority
44 Объявляет — const FTypedElementLabelColumn* LeftLabelColumn = Storage.GetColumn<FTypedElementLabelColumn>(Left);
45 Объявляет — const FTypedElementLabelColumn* RightLabelColumn = Storage.GetColumn<FTypedElementLabelColumn>(Right);
46 Если (LeftLabelColumn && RightLabelColumn)
52   Возвращает CompareNaturalSortKeys( BuildNaturalSortKey(LeftLabelColumn->Label), BuildNaturalSortKey(RightLabelColumn->Label))
57 Возвращает 0
```

<a id="sym-238253"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 60 · function

```
FPrefixInfo UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 60–68

```
62 Если (const FTypedElementLabelColumn* LabelColumn = Storage.GetColumn<FTypedElementLabelColumn>(Row))
64   Объявляет — const FString SortKey = BuildNaturalSortKey(LabelColumn->Label);
65   Возвращает CreateSortPrefix(ByteIndex, GetTypeInfoPriorityForRow(Storage, Row), TSortStringView(FSortCaseSensitive{}, SortKey))
67 Возвращает CreateSortPrefix(ByteIndex, -1)
```

<a id="sym-238254"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetTypeInfoPriorityForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 70 · function

```
int32 UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetTypeInfoPriorityForRow(const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 70–88

```
72 Если (Storage.HasColumns<FEditorDataStorageWorldTag>(Row))
74   Возвращает 0
77 Если (Storage.HasColumns<FEditorDataStorageLevelTag>(Row))
79   Возвращает 1
82 Если (Storage.HasColumns<FFolderCompatibilityColumn>(Row))
84   Возвращает 2
87 Возвращает 3
```

<a id="sym-238255"></a>

## UOutlinerLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 91 · function

```
void UOutlinerLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 91–111

```
94 Объявляет — using namespace UE::Editor::DataStorage::Queries;
95 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerLabelHeaderConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID()), TColumn<FTypedElementLabelColumn>())
99 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerLabelHeaderConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && (TColumn<FTypedElementClassTypeInfoColumn>() || TColumn<FTypedElementScriptStructTypeInfoColumn>()))
103 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerLabelWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", NAME_None).GeneratePurposeID()), TColumn<FTypedElementLabelColumn>())
107 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerLabelWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FTypedElementLabelColumn>())
```

<a id="sym-238256"></a>

## UOutlinerLabelWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 113 · function

```
void UOutlinerLabelWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 113–124

```
115 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Icon", UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("IconItemCellWidgetPurpose", "The icon widget to use in cells for the Scene Outliner specific to the Item label column.")))
120 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text", UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("TextItemCellWidgetPurpose", "The text widget to use in cells for the Scene Outliner specific to the Item label column.")))
```

<a id="sym-238257"></a>

## GetAllColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 126 · function

```
void GetAllColumns(TArray<TWeakObjectPtr<const UScriptStruct>> & OutColumns,const UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle Row)
```

AST · строки 126–134

```
128 Вызывает OutColumns.Empty()
129 Вызывает DataStorage.ListColumns(Row, [&OutColumns](const UScriptStruct& ColumnType) { OutColumns.Emplace(&ColumnType); return true; })
```

<a id="sym-238258"></a>

## GetAllColumns::__anon2e71f23f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 130 · function

```
GetAllColumns::__anon2e71f23f0102(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [&OutColumns]
131 Вызывает OutColumns.Emplace(&ColumnType)
132 Возвращает true
```

<a id="sym-238259"></a>

## FOutlinerLabelHeaderConstructor::FOutlinerLabelHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 136 · function

```
FOutlinerLabelHeaderConstructor::FOutlinerLabelHeaderConstructor()
```

AST · строки 136–139

```
137 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
138 Пустое тело функции.
```

<a id="sym-238260"></a>

## FOutlinerLabelHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 141 · function

```
TSharedPtr<SWidget> FOutlinerLabelHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 141–153

```
145 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fill, .Width = 5.0f })
151 Возвращает SNew(STextBlock) .Text(LOCTEXT("OutlinerLabelHeaderText", "Item Label"))
```

<a id="sym-238261"></a>

## FOutlinerLabelHeaderConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 155 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerLabelHeaderConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 155–165

```
160 Объявляет — using namespace UE::Editor::DataStorage;
161 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FOutlinerLabelWidgetSorter>() })
```

<a id="sym-238262"></a>

## FOutlinerLabelWidgetConstructor::FOutlinerLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 167 · function

```
FOutlinerLabelWidgetConstructor::FOutlinerLabelWidgetConstructor()
```

AST · строки 167–170

```
168 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
169 Пустое тело функции.
```

<a id="sym-238263"></a>

## FOutlinerLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 172 · function

```
TSharedPtr<SWidget> FOutlinerLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 172–251

```
176 Если (DataStorage->IsRowAvailable(TargetRow))
178   Объявляет — UE::Editor::DataStorage::IUiProvider::FWidgetConstructorPtr OutIconWidgetConstructorPtr;
179   Объявляет — UE::Editor::DataStorage::IUiProvider::FWidgetConstructorPtr OutTextWidgetConstructorPtr;
181   Объявляет — auto AssignIconWidgetToColumn = [&OutIconWidgetConstructorPtr](UE::Editor::DataStorage::IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutIconWidgetConstructorPtr = MoveTemp(WidgetConstructor); return false; };
187   Объявляет — auto AssignTextWidgetToColumn = [&OutTextWidgetConstructorPtr](UE::Editor::DataStorage::IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutTextWidgetConstructorPtr = MoveTemp(WidgetConstructor); return false; };
193   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> Columns;
194   Вызывает GetAllColumns(Columns, *DataStorage, TargetRow)
195   Вызывает DataStorageUi->CreateWidgetConstructors( DataStorageUi->FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Icon").GeneratePurposeID()), UE::Editor::DataStorage::IUiProvider::EMatchApproach::LongestMatch, Columns, Arguments, AssignIconWidgetToColumn)
198   Вызывает GetAllColumns(Columns, *DataStorage, TargetRow)
199   Вызывает DataStorageUi->CreateWidgetConstructors( DataStorageUi->FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text").GeneratePurposeID()), UE::Editor::DataStorage::IUiProvider::EMatchApproach::LongestMatch, Columns, Arguments, AssignTextWidgetToColumn)
203   Объявляет — static const FMargin ColumnItemPadding(8, 0);
204   Объявляет — constexpr float IconNameHorizontalPadding = 8.f;
206   Объявляет — TSharedPtr<SWidget> IconWidget = SNullWidget::NullWidget;
207   Объявляет — TSharedPtr<SWidget> TextWidget = SNullWidget::NullWidget;
209   Если (OutIconWidgetConstructorPtr)
211     Записывает в IconWidget значение DataStorageUi->ConstructWidget(WidgetRow, *OutIconWidgetConstructorPtr, Arguments)
214   Если (OutTextWidgetConstructorPtr)
216     Записывает в TextWidget значение DataStorageUi->ConstructWidget(WidgetRow, *OutTextWidgetConstructorPtr, Arguments)
219   Если (!IconWidget.IsValid())
221     Записывает в IconWidget значение SNullWidget::NullWidget
224   Если (!TextWidget.IsValid())
226     Записывает в TextWidget значение SNullWidget::NullWidget
229   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ IconWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(5.0f, 0.0f)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ TextWidget.ToSharedRef() ]
250 Возвращает SNullWidget::NullWidget
```

<a id="sym-238264"></a>

## FOutlinerLabelWidgetConstructor::CreateWidget::__anon2e71f23f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 182 · function

```
FOutlinerLabelWidgetConstructor::CreateWidget::__anon2e71f23f0202(UE::Editor::DataStorage::IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [&OutIconWidgetConstructorPtr]
183 Записывает в OutIconWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
184 Возвращает false
```

<a id="sym-238265"></a>

## FOutlinerLabelWidgetConstructor::CreateWidget::__anon2e71f23f0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 188 · function

```
FOutlinerLabelWidgetConstructor::CreateWidget::__anon2e71f23f0302(UE::Editor::DataStorage::IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — [&OutTextWidgetConstructorPtr]
189 Записывает в OutTextWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
190 Возвращает false
```

<a id="sym-238266"></a>

## FOutlinerLabelWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.cpp, строка 253 · function

```
FText FOutlinerLabelWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "OutlinerLabelDisplayText", "Item Label". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–257

```
256 Возвращает LOCTEXT("OutlinerLabelDisplayText", "Item Label")
```

<a id="sym-238267"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 18 · prototype

```
ESortType UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238250)

<a id="sym-238268"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 20 · prototype

```
FText UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238251)

<a id="sym-238269"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 22 · prototype

```
int32 UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238252)

<a id="sym-238270"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 24 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238253)

<a id="sym-238271"></a>

## UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetTypeInfoPriorityForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 27 · prototype

```
int32 UE::Editor::DataStorage::FOutlinerLabelWidgetSorter::GetTypeInfoPriorityForRow(const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238254)

<a id="sym-238272"></a>

## UOutlinerLabelWidgetFactory::~UOutlinerLabelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 37 · prototype

```
UOutlinerLabelWidgetFactory::~UOutlinerLabelWidgetFactory()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238273"></a>

## UOutlinerLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 39 · prototype

```
void UOutlinerLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238255)

<a id="sym-238274"></a>

## UOutlinerLabelWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 42 · prototype

```
void UOutlinerLabelWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238256)

<a id="sym-238275"></a>

## FOutlinerLabelHeaderConstructor::FOutlinerLabelHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 52 · prototype

```
FOutlinerLabelHeaderConstructor::FOutlinerLabelHeaderConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238259)

<a id="sym-238276"></a>

## FOutlinerLabelHeaderConstructor::~FOutlinerLabelHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 53 · prototype

```
FOutlinerLabelHeaderConstructor::~FOutlinerLabelHeaderConstructor()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238277"></a>

## FOutlinerLabelHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 55 · prototype

```
TSharedPtr<SWidget> FOutlinerLabelHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238260)

<a id="sym-238278"></a>

## FOutlinerLabelHeaderConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 62 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerLabelHeaderConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238261)

<a id="sym-238279"></a>

## FOutlinerLabelWidgetConstructor::FOutlinerLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 75 · prototype

```
FOutlinerLabelWidgetConstructor::FOutlinerLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238262)

<a id="sym-238280"></a>

## FOutlinerLabelWidgetConstructor::~FOutlinerLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 76 · prototype

```
FOutlinerLabelWidgetConstructor::~FOutlinerLabelWidgetConstructor()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238281"></a>

## FOutlinerLabelWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 78 · prototype

```
FText FOutlinerLabelWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238266)

<a id="sym-238282"></a>

## FOutlinerLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLabelWidget.h, строка 81 · prototype

```
TSharedPtr<SWidget> FOutlinerLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238263)

<a id="sym-238283"></a>

## UE::Editor::DataStorage::GetLevelName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 22 · function

```
FString UE::Editor::DataStorage::GetLevelName(const ICoreProvider & Storage,RowHandle Row)
```

AST · строки 22–32

```
24 Если (const FTypedElementPackageReference* PackageRefColumn = Storage.GetColumn<FTypedElementPackageReference>(Row))
26   Если (const FTypedElementPackagePathColumn* PackagePathColumn = Storage.GetColumn<FTypedElementPackagePathColumn>(PackageRefColumn->Row))
28     Возвращает FPackageName::GetShortName(PackagePathColumn->Path)
31 Возвращает FString()
```

<a id="sym-238284"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 34 · function

```
FText UE::Editor::DataStorage::FLevelWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "LevelWidgetSorter", "Level Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("LevelWidgetSorter", "Level Sorter")
```

<a id="sym-238285"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 39 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FLevelWidgetSorter::GetSortType() const
```

AST · строки 39–42

```
41 Возвращает ESortType::HybridSort
```

<a id="sym-238286"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 44 · function

```
int32 UE::Editor::DataStorage::FLevelWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 44–47

```
46 Возвращает GetLevelName(Storage, Left).Compare(GetLevelName(Storage, Right))
```

<a id="sym-238287"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 49 · function

```
FPrefixInfo UE::Editor::DataStorage::FLevelWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 49–52

```
51 Возвращает CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseSensitive{}, GetLevelName(Storage, Row)))
```

<a id="sym-238288"></a>

## UE::Editor::DataStorage::FLevelWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 54 · function

```
void UE::Editor::DataStorage::FLevelWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 54–57

```
56 Записывает в SearchableString значение GetLevelName(Storage, Row)
```

<a id="sym-238289"></a>

## UE::Editor::DataStorage::GetOutlinerLevelDisplayText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 59 · function

```
FText UE::Editor::DataStorage::GetOutlinerLevelDisplayText(ICoreProvider * DataStorage,RowHandle Row)
```

AST · строки 59–73

```
62 Если (const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(Row))
64   Если (const TWeakObjectPtr<UWorld> World = WorldColumn->World; World.IsValid())
66     Если (World->PersistentLevel && World->PersistentLevel->IsUsingExternalActors())
68       Возвращает LOCTEXT("OutlinerPackageShortNameColumnDisplayName", "Package Short Name")
72 Возвращает LOCTEXT("OutlinerLevelColumnDisplayName", "Level")
```

<a id="sym-238290"></a>

## UOutlinerLevelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 76 · function

```
void UOutlinerLevelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 76–88

```
79 Объявляет — using namespace UE::Editor::DataStorage::Queries;
81 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerLevelWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FLevelColumn>())
85 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerLevelHeaderWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID()), TColumn<FLevelColumn>())
```

<a id="sym-238291"></a>

## FOutlinerLevelHeaderWidgetConstructor::FOutlinerLevelHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 90 · function

```
FOutlinerLevelHeaderWidgetConstructor::FOutlinerLevelHeaderWidgetConstructor()
```

AST · строки 90–93

```
91 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
92 Пустое тело функции.
```

<a id="sym-238292"></a>

## FOutlinerLevelHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 95 · function

```
TSharedPtr<SWidget> FOutlinerLevelHeaderWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 95–114

```
102 Объявляет — using namespace UE::Editor::DataStorage;
104 Объявляет — FName TabIdentifier;
105 Объявляет — const FMetaDataEntryView OutlinerIdMeta = Arguments.FindGeneric("OutlinerIdentifier");
106 Если (const FString* const* IdMetaData = OutlinerIdMeta.TryGetExact<const FString*>())
108   Записывает в TabIdentifier значение FName(**IdMetaData)
110 Объявляет — const RowHandle OutlinerRow = DataStorage->LookupMappedRow(UE::Editor::Outliner::MappingDomain, FMapKey(TabIdentifier));
112 Возвращает SNew(STextBlock) .Text(GetOutlinerLevelDisplayText(DataStorage, OutlinerRow))
```

<a id="sym-238293"></a>

## FOutlinerLevelWidgetConstructor::FOutlinerLevelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 116 · function

```
FOutlinerLevelWidgetConstructor::FOutlinerLevelWidgetConstructor()
```

AST · строки 116–119

```
117 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
118 Пустое тело функции.
```

<a id="sym-238294"></a>

## FOutlinerLevelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 121 · function

```
TSharedPtr<SWidget> FOutlinerLevelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 121–163

```
128 Объявляет — using namespace UE::Editor::DataStorage;
129 Если (!DataStorage->IsRowAvailable(TargetRow))
131   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
135 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
137 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindData(&FTypedElementPackageReference::Row, [TargetRow, DataStorage](RowHandle PackageRow) { if (const FTypedElementPackagePathColumn* PackagePathColumn = DataStorage->GetColumn<FTypedElementPackagePathColumn>(PackageRow)) { return FText::FromString(FPackageName::GetShortName(PackagePathColumn->Path)); } if (const FLevelColumn* LevelColumn = DataStorage->GetColumn<FLevelColumn>(TargetRow)) { if (const TWeakObjectPtr<ULevel> Level = LevelColumn->Level; Level.IsValid()) { return FText::FromString(Level->GetOuter()->GetName()); } } return LOCTEXT("OutlinerLevelUnknown", "<unknown>"); })) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238295"></a>

## FOutlinerLevelWidgetConstructor::CreateWidget::__anon4edf96d70102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 146 · function

```
FOutlinerLevelWidgetConstructor::CreateWidget::__anon4edf96d70102(RowHandle PackageRow)
```

Лямбда AST · строки 146–160

```
145 Захват лямбды — [TargetRow, DataStorage]
147 Если (const FTypedElementPackagePathColumn* PackagePathColumn = DataStorage->GetColumn<FTypedElementPackagePathColumn>(PackageRow))
149   Возвращает FText::FromString(FPackageName::GetShortName(PackagePathColumn->Path))
151 Если (const FLevelColumn* LevelColumn = DataStorage->GetColumn<FLevelColumn>(TargetRow))
153   Если (const TWeakObjectPtr<ULevel> Level = LevelColumn->Level; Level.IsValid())
155     Возвращает FText::FromString(Level->GetOuter()->GetName())
159 Возвращает LOCTEXT("OutlinerLevelUnknown", "<unknown>")
```

<a id="sym-238296"></a>

## FOutlinerLevelWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 165 · function

```
FText FOutlinerLevelWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат GetOutlinerLevelDisplayText с аргументами DataStorage, Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает GetOutlinerLevelDisplayText(DataStorage, Row)
```

<a id="sym-238297"></a>

## FOutlinerLevelWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 170 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerLevelWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 170–180

```
175 Объявляет — using namespace UE::Editor::DataStorage;
176 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FLevelWidgetSorter>() })
```

<a id="sym-238298"></a>

## FOutlinerLevelWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerLevelWidget.cpp, строка 182 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerLevelWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 182–192

```
187 Объявляет — using namespace UE::Editor::DataStorage;
188 Возвращает TArray<TSharedPtr<const FColumnSearcherInterface>>( { MakeShared<FLevelWidgetSearcher>() })
```

<a id="sym-238299"></a>

## GetComponentMobility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 17 · function

```
FText GetComponentMobility(const EComponentMobility::Type InMobility)
```

AST · строки 17–30

```
19 Выбор ветви — switch(InMobility)
21   Ветка EComponentMobility::Movable
22     Возвращает LOCTEXT("OutlinerMobilityTypeMovable", "Movable")
23   Ветка EComponentMobility::Static
24     Возвращает LOCTEXT("OutlinerMobilityTypeStatic", "Static")
25   Ветка EComponentMobility::Stationary
26     Возвращает LOCTEXT("OutlinerMobilityTypeStationary", "Stationary")
27   Ветка default
28     Возвращает LOCTEXT("OutlinerMobilityTypeUnknown", "<unknown>")
```

<a id="sym-238300"></a>

## UE::Editor::DataStorage::FMobilityWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 34 · function

```
void UE::Editor::DataStorage::FMobilityWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FTedsActorMobilityColumn & Column) const
```

AST · строки 34–37

```
36 Записывает в SearchableString значение GetComponentMobility(Column.Mobility).ToString()
```

<a id="sym-238301"></a>

## UOutlinerMobilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 40 · function

```
void UOutlinerMobilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 40–48

```
43 Объявляет — using namespace UE::Editor::DataStorage::Queries;
45 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerMobilityWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FTedsActorMobilityColumn>())
```

<a id="sym-238302"></a>

## FOutlinerMobilityWidgetConstructor::FOutlinerMobilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 50 · function

```
FOutlinerMobilityWidgetConstructor::FOutlinerMobilityWidgetConstructor()
```

AST · строки 50–53

```
51 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
52 Пустое тело функции.
```

<a id="sym-238303"></a>

## FOutlinerMobilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 55 · function

```
TSharedPtr<SWidget> FOutlinerMobilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 55–85

```
62 Объявляет — using namespace UE::Editor::DataStorage;
63 Если (!DataStorage->IsRowAvailable(TargetRow))
65   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
69 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
71 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindData(&FTedsActorMobilityColumn::Mobility, [](EComponentMobility::Type InMobility) { return GetComponentMobility(InMobility); })) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238304"></a>

## FOutlinerMobilityWidgetConstructor::CreateWidget::__anon023720c80102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 80 · function

```
FOutlinerMobilityWidgetConstructor::CreateWidget::__anon023720c80102(EComponentMobility::Type InMobility)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает GetComponentMobility(InMobility)
```

<a id="sym-238305"></a>

## FOutlinerMobilityWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerMobilityWidget.cpp, строка 87 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerMobilityWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 87–97

```
92 Объявляет — using namespace UE::Editor::DataStorage;
93 Возвращает TArray<TSharedPtr<const FColumnSearcherInterface>>( { MakeShared<FMobilityWidgetSearcher>() })
```

<a id="sym-238306"></a>

## FOutlinerPinnedWidgetConstructor::FOutlinerPinnedWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 27 · function

```
FOutlinerPinnedWidgetConstructor::FOutlinerPinnedWidgetConstructor()
```

AST · строки 27–30

```
28 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
29 Пустое тело функции.
```

<a id="sym-238307"></a>

## FOutlinerPinnedWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 32 · function

```
FText FOutlinerPinnedWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "SceneOutlinerPinnedColumn", "Pinned". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–36

```
35 Возвращает LOCTEXT("SceneOutlinerPinnedColumn", "Pinned")
```

<a id="sym-238308"></a>

## UOutlinerPinnedFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 38 · function

```
void UOutlinerPinnedFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 38–48

```
41 Объявляет — using namespace UE::Editor::DataStorage::Queries;
42 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerPinnedWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FWorldPartitionPinnedColumn>())
45 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerPinnedHeaderConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID()), TColumn<FWorldPartitionPinnedColumn>())
```

<a id="sym-238309"></a>

## FOutlinerPinnedWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 50 · function

```
TSharedPtr<SWidget> FOutlinerPinnedWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 50–64

```
55 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STedsPinnedWidget, TargetRow) .ToolTipText(LOCTEXT("SceneOutlinerPinnedToggleTooltip", "Toggles Force Load: Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region.")) ]
```

<a id="sym-238310"></a>

## FOutlinerPinnedHeaderConstructor::FOutlinerPinnedHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 70 · function

```
FOutlinerPinnedHeaderConstructor::FOutlinerPinnedHeaderConstructor()
```

AST · строки 70–73

```
71 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
72 Пустое тело функции.
```

<a id="sym-238311"></a>

## FOutlinerPinnedHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 75 · function

```
TSharedPtr<SWidget> FOutlinerPinnedHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 75–90

```
80 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
86 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Unpinned"))) .ToolTipText(LOCTEXT("SceneOutlinerPinnedHeaderTooltip", "Force Load"))
```

<a id="sym-238312"></a>

## STedsPinnedWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 96 · function

```
void STedsPinnedWidget::Construct(const FArguments &,const RowHandle & InTargetRow)
```

AST · строки 96–121

```
98 Объявляет — using namespace UE::Editor::DataStorage;
100 Записывает в TargetRow значение InTargetRow
102 Объявляет — static const FName NAME_PinnedBrush = TEXT("Icons.Pinned");
103 Объявляет — static const FName NAME_UnpinnedBrush = TEXT("Icons.Unpinned");
105 Объявляет — FAttributeBinder Binder(InTargetRow, GetDataStorage());
107 Записывает в bIsPinnedAttr значение Binder.BindData(&FWorldPartitionPinnedColumn::bIsPinned)
108 Записывает в bIsSelectedAttr значение Binder.BindColumnsPresence<FTypedElementSelectionColumn>([](bool bHasColumn) { return bHasColumn; })
110 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(this, &STedsPinnedWidget::GetForegroundColor) .Image(Binder.BindData(&FWorldPartitionPinnedColumn::bIsPinned, [Pinned = FAppStyle::Get().GetBrush(NAME_PinnedBrush), Unpinned = FAppStyle::Get().GetBrush(NAME_UnpinnedBrush)] (const bool& bIsPinned) -> const FSlateBrush* { return bIsPinned ? Pinned : Unpinned; })) )
```

<a id="sym-238313"></a>

## STedsPinnedWidget::Construct::__anonfcdef5dd0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 108 · function

```
STedsPinnedWidget::Construct::__anonfcdef5dd0102(bool bHasColumn)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает bHasColumn
```

<a id="sym-238314"></a>

## STedsPinnedWidget::Construct::__anonfcdef5dd0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 117 · function

```
const FSlateBrush * STedsPinnedWidget::Construct::__anonfcdef5dd0202(const bool& bIsPinned)
```

Лямбда AST · строки 117–119

```
114 Захват лямбды — [Pinned = FAppStyle::Get().GetBrush(NAME_PinnedBrush), Unpinned = FAppStyle::Get().GetBrush(NAME_UnpinnedBrush)]
118 Возвращает bIsPinned ? Pinned : Unpinned
```

<a id="sym-238315"></a>

## STedsPinnedWidget::HandleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 123 · function

```
FReply STedsPinnedWidget::HandleClick()
```

AST · строки 123–143

```
125 Объявляет — const bool bNewPinnedState = !bIsPinnedAttr.Get();
127 Объявляет — TArray<RowHandle> SelectedRows;
128 Вызывает GetSelectedRows(SelectedRows)
130 Если (SelectedRows.Contains(TargetRow))
132   Перебор — for (const RowHandle Row : SelectedRows)
134     Вызывает SetIsPinned(Row, bNewPinnedState)
137 Иначе
139   Вызывает SetIsPinned(TargetRow, bNewPinnedState)
142 Возвращает FReply::Handled()
```

<a id="sym-238316"></a>

## STedsPinnedWidget::OnMouseButtonDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 145 · function

```
FReply STedsPinnedWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает HandleClick()
```

<a id="sym-238317"></a>

## STedsPinnedWidget::OnMouseButtonDown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 150 · function

```
FReply STedsPinnedWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 150–157

```
152 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
154   Возвращает HandleClick().PreventThrottling()
156 Возвращает FReply::Unhandled()
```

<a id="sym-238318"></a>

## STedsPinnedWidget::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 159 · function

```
FSlateColor STedsPinnedWidget::GetForegroundColor() const
```

AST · строки 159–167

```
161 Если (!bIsPinnedAttr.Get() && !IsHovered() && !bIsSelectedAttr.Get())
163   Возвращает FLinearColor::Transparent
166 Возвращает IsHovered() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-238319"></a>

## STedsPinnedWidget::SetIsPinned

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 169 · function

```
void STedsPinnedWidget::SetIsPinned(RowHandle InRow,bool bPinned)
```

AST · строки 169–177

```
171 Объявляет — using namespace UE::Editor::DataStorage;
173 Если (ICoreProvider* DataStorage = GetDataStorage())
175   Вызывает CommitPinnedState(*DataStorage, InRow, bPinned)
```

<a id="sym-238320"></a>

## STedsPinnedWidget::CommitPinnedState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 179 · function

```
void STedsPinnedWidget::CommitPinnedState(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row,bool bPinned)
```

AST · строки 179–186

```
181 Если (UE::Editor::DataStorage::FWorldPartitionPinnedColumn* PinnedColumn = DataStorage.GetColumn<UE::Editor::DataStorage::FWorldPartitionPinnedColumn>(Row))
183   Записывает в PinnedColumn->bIsPinned значение bPinned
185 Вызывает DataStorage.AddColumn<FTypedElementSyncBackToWorldTag>(Row)
```

<a id="sym-238321"></a>

## STedsPinnedWidget::GetSelectedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 188 · function

```
void STedsPinnedWidget::GetSelectedRows(TArray<RowHandle> & OutSelectedRows) const
```

AST · строки 188–216

```
190 Объявляет — using namespace UE::Editor::DataStorage;
191 Объявляет — using namespace UE::Editor::DataStorage::Queries;
193 Если (ICoreProvider* DataStorage = GetDataStorage())
195   Если (const FTypedElementSelectionColumn* SelectionColumn = DataStorage->GetColumn<FTypedElementSelectionColumn>(TargetRow))
197     Объявляет — FName SelectionSet = SelectionColumn->SelectionSet;
199     Объявляет — static QueryHandle AllSelectedItemsQuery = DataStorage->RegisterQuery( Select() .ReadOnly<FTypedElementSelectionColumn>() .Where() .Compile());
206     Вызывает DataStorage->RunQuery(AllSelectedItemsQuery, CreateDirectQueryCallbackBinding([&OutSelectedRows, SelectionSet](const IDirectQueryContext&, RowHandle Row, const FTypedElementSelectionColumn& InSelectionColumn) { if (InSelectionColumn.SelectionSet == SelectionSet) { OutSelectedRows.Add(Row); } }))
```

<a id="sym-238322"></a>

## STedsPinnedWidget::GetSelectedRows::__anonfcdef5dd0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 208 · function

```
STedsPinnedWidget::GetSelectedRows::__anonfcdef5dd0302(const IDirectQueryContext&, RowHandle Row, const FTypedElementSelectionColumn& InSelectionColumn)
```

Лямбда AST · строки 208–213

```
207 Захват лямбды — [&OutSelectedRows, SelectionSet]
209 Если (InSelectionColumn.SelectionSet == SelectionSet)
211   Вызывает OutSelectedRows.Add(Row)
```

<a id="sym-238323"></a>

## STedsPinnedWidget::GetDataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerPinnedWidget.cpp, строка 218 · function

```
UE::Editor::DataStorage::ICoreProvider * STedsPinnedWidget::GetDataStorage()
```

AST · строки 218–222

```
220 Объявляет — using namespace UE::Editor::DataStorage;
221 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-238324"></a>

## UOutlinerSubPackageWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerSubPackageWidget.cpp, строка 16 · function

```
void UOutlinerSubPackageWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 16–24

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerSubPackageWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FWorldPartitionSubPackageColumn>())
```

<a id="sym-238325"></a>

## FOutlinerSubPackageWidgetConstructor::FOutlinerSubPackageWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerSubPackageWidget.cpp, строка 26 · function

```
FOutlinerSubPackageWidgetConstructor::FOutlinerSubPackageWidgetConstructor()
```

AST · строки 26–29

```
27 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
28 Пустое тело функции.
```

<a id="sym-238326"></a>

## FOutlinerSubPackageWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerSubPackageWidget.cpp, строка 31 · function

```
TSharedPtr<SWidget> FOutlinerSubPackageWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 31–59

```
38 Объявляет — using namespace UE::Editor::DataStorage;
40 Если (!DataStorage->IsRowAvailable(TargetRow))
42   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
46 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
48 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindText(&FWorldPartitionSubPackageColumn::SubPackage)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238327"></a>

## FOutlinerSubPackageWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerSubPackageWidget.cpp, строка 61 · function

```
FText FOutlinerSubPackageWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "OutlinerSubPackageWidgetDisplayName", "Sub Package". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–66

```
65 Возвращает LOCTEXT("OutlinerSubPackageWidgetDisplayName", "Sub Package")
```

<a id="sym-238328"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 32 · function

```
UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::SLATE_BEGIN_ARGS(SOutlinerEditableTextWidget)
```

AST · строки 32–36

```
33 Инициализирует — : _DataStorage(nullptr) , _DataRow(DataStorage::InvalidRowHandle) , _WidgetRow(DataStorage::InvalidRowHandle)
36 Пустое тело функции.
```

<a id="sym-238329"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 38 · function

```
UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::SLATE_ARGUMENT(DataStorage::ICoreProvider *,DataStorage)
```

Границы Ctags · строки 38–72

```
45 Записывает в DataStorage значение InArgs._DataStorage
46 Записывает в DataRow значение InArgs._DataRow
47 Записывает в WidgetRow значение InArgs._WidgetRow
49 Объявляет — using namespace UE::Editor::DataStorage;
51 Объявляет — FAttributeBinder DataRowBinder(DataRow, DataStorage);
52 Объявляет — FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage);
56 Объявляет — const bool bShouldUseMiddleEllipsis = GetDefault<UEditorStyleSettings>()->bEnableMiddleEllipsis;
58 Вызывает SInlineEditableTextBlock::Construct( SInlineEditableTextBlock::FArguments() .OnTextCommitted_Static(&FOutlinerTextWidgetConstructor::OnCommitText, DataStorage, DataRow) .OnVerifyTextChanged_Static(&FOutlinerTextWidgetConstructor::OnVerifyText) .Text(DataRowBinder.BindText(&FTypedElementLabelColumn::Label)) .ToolTipText(DataRowBinder.BindText(&FTypedElementLabelColumn::Label)) .OverflowPolicy(bShouldUseMiddleEllipsis ? ETextOverflowPolicy::MiddleEllipsis : TOptional<ETextOverflowPolicy>()) .IsSelected(WidgetRowBinder.BindEvent(&FExternalWidgetSelectionColumn::IsSelected)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) .ColorAndOpacity(Helpers::GetLabelWidgetForegroundColor(DataStorage, DataRow, WidgetRow)) .DoubleSelectDelay(0.0f) )
71 Вызывает BindTableViewerRenameDelegate()
```

<a id="sym-238330"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::~SOutlinerEditableTextWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 74 · prototype

```
UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::~SOutlinerEditableTextWidget()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238331"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::BindTableViewerRenameDelegate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 78 · function

```
void UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::BindTableViewerRenameDelegate()
```

AST · строки 78–104

```
81 Вызывает DataStorage->AddColumn<FWidgetEnterEditModeColumn>(WidgetRow, FWidgetEnterEditModeColumn{ .OnEnterEditMode = MakeShared<FSimpleDelegate>(FSimpleDelegate::CreateLambda([this]() { EnterEditingMode(); })) })
89 Объявляет — const DataStorage::RowHandle ParentRow = DataStorage::TableViewerUtils::GetTableViewerUiRow(DataStorage, WidgetRow);
91 Если (DataStorage->IsRowAvailable(ParentRow))
94   Если (DataStorage::FTableViewerSelectionChangedColumn* SelectionChangedColumn = DataStorage->GetColumn<DataStorage::FTableViewerSelectionChangedColumn>(ParentRow))
97     Если (!SelectionChangedColumn->OnSelectionChanged)
99       Записывает в SelectionChangedColumn->OnSelectionChanged значение MakeShared<FSimpleMulticastDelegate>()
101     Вызывает SelectionChangedColumn->OnSelectionChanged->AddSP(this, &SOutlinerEditableTextWidget::OnTableViewerSelectionChanged, ParentRow)
```

<a id="sym-238332"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::BindTableViewerRenameDelegate::__anonaca143440102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 83 · function

```
UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::BindTableViewerRenameDelegate::__anonaca143440102()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает EnterEditingMode()
```

<a id="sym-238333"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::OnTableViewerSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 106 · function

```
void UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::OnTableViewerSelectionChanged(DataStorage::RowHandle TableViewerRow)
```

AST · строки 106–138

```
108 Объявляет — DataStorage::FTableViewerRenameSelectionColumn* RenameColumn = DataStorage->GetColumn<DataStorage::FTableViewerRenameSelectionColumn>(TableViewerRow);
109 Объявляет — DataStorage::FTableViewerReferenceColumn* ReferenceColumn = DataStorage->GetColumn<FTedsTableViewerReferenceColumn>(TableViewerRow);
113 Если (RenameColumn && ReferenceColumn)
115   Если (RenameColumn->OnRenameSelection)
117     Вызывает RenameColumn->OnRenameSelection->RemoveAll(this)
120   Если (TSharedPtr<DataStorage::ITableViewer> TableViewer = ReferenceColumn->TableViewerWeak.Pin())
122     Вызывает TableViewer->ForEachSelectedRow([this, RenameColumn](DataStorage::RowHandle SelectedRow) { if (SelectedRow == DataRow) { if (!RenameColumn->OnRenameSelection) { RenameColumn->OnRenameSelection = MakeShared<FSimpleMulticastDelegate>(); } RenameColumn->OnRenameSelection->AddSPLambda(this, [this]() { EnterEditingMode(); }); } })
```

<a id="sym-238334"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::OnTableViewerSelectionChanged::__anonaca143440202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 123 · function

```
UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::OnTableViewerSelectionChanged::__anonaca143440202(DataStorage::RowHandle SelectedRow)
```

Лямбда AST · строки 123–135

```
122 Захват лямбды — [this, RenameColumn]
124 Если (SelectedRow == DataRow)
126   Если (!RenameColumn->OnRenameSelection)
128     Записывает в RenameColumn->OnRenameSelection значение MakeShared<FSimpleMulticastDelegate>()
130   Вызывает RenameColumn->OnRenameSelection->AddSPLambda(this, [this]() { EnterEditingMode(); })
```

<a id="sym-238335"></a>

## UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::OnTableViewerSelectionChanged::__anonaca143440202::__anonaca143440302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 131 · function

```
UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget::OnTableViewerSelectionChanged::__anonaca143440202::__anonaca143440302()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Вызывает EnterEditingMode()
```

<a id="sym-238336"></a>

## TWidgetTypeTraits::SupportsInvalidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 151 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-238337"></a>

## UOutlinerTextWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 154 · function

```
void UOutlinerTextWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 154–162

```
157 Объявляет — using namespace UE::Editor::DataStorage::Queries;
159 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerTextWidgetConstructor>(DataStorageUi.FindPurpose( IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text").GeneratePurposeID()), TColumn<FTypedElementLabelColumn>())
```

<a id="sym-238338"></a>

## FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 164 · function

```
FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor()
```

AST · строки 164–167

```
165 Инициализирует — : Super(FOutlinerTextWidgetConstructor::StaticStruct())
166 Пустое тело функции.
```

<a id="sym-238339"></a>

## FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 169 · function

```
FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 169–172

```
170 Инициализирует — : Super(InTypeInfo)
171 Пустое тело функции.
```

<a id="sym-238340"></a>

## FOutlinerTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 174 · function

```
TSharedPtr<SWidget> FOutlinerTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 174–210

```
179 Объявляет — using namespace UE::Editor::DataStorage;
180 Если (!DataStorage->IsRowAvailable(TargetRow))
182   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
186 Объявляет — TSharedPtr<SWidget> Result = SNullWidget::NullWidget;
188 Объявляет — bool bEditable = false;
190 Объявляет — FMetaDataEntryView MetaDataEntryView = Arguments.FindForColumn<FTypedElementLabelColumn>(IsEditableName);
192 Если (MetaDataEntryView.IsSet())
194   Если (const bool* EditableMetaDataPtr = MetaDataEntryView.TryGetExact<bool>())
196     Записывает в bEditable значение *EditableMetaDataPtr
200 Если (bEditable)
202   Записывает в Result значение CreateEditableWidget(DataStorage, DataStorageUi, TargetRow, WidgetRow, Arguments)
204 Иначе
206   Записывает в Result значение CreateNonEditableWidget(DataStorage, DataStorageUi, TargetRow, WidgetRow, Arguments)
209 Возвращает Result
```

<a id="sym-238341"></a>

## FOutlinerTextWidgetConstructor::OnCommitText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 212 · function

```
void FOutlinerTextWidgetConstructor::OnCommitText(const FText & NewText,ETextCommit::Type,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow)
```

AST · строки 212–230

```
218 Объявляет — FString NewLabelText = NewText.ToString();
221 Если (FTypedElementLabelHashColumn* LabelHashColumn = DataStorage->GetColumn<FTypedElementLabelHashColumn>(TargetRow))
223   Записывает в LabelHashColumn->LabelHash значение CityHash64(reinterpret_cast<const char*>(*NewLabelText), NewLabelText.Len() * sizeof(**NewLabelText))
225 Если (FTypedElementLabelColumn* LabelColumn = DataStorage->GetColumn<FTypedElementLabelColumn>(TargetRow))
227   Записывает в LabelColumn->Label значение MoveTemp(NewLabelText)
229 Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(TargetRow)
```

<a id="sym-238342"></a>

## FOutlinerTextWidgetConstructor::OnVerifyText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 232 · function

```
bool FOutlinerTextWidgetConstructor::OnVerifyText(const FText & Label,FText & ErrorMessage)
```

Возвращает результат FActorEditorUtils::ValidateActorName с аргументами Label, ErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–237

```
236 Возвращает FActorEditorUtils::ValidateActorName(Label, ErrorMessage)
```

<a id="sym-238343"></a>

## FOutlinerTextWidgetConstructor::CreateEditableWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 239 · function

```
TSharedPtr<SWidget> FOutlinerTextWidgetConstructor::CreateEditableWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает результат CreateEditableTextBlock с аргументами DataStorage, TargetRow, WidgetRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–247

```
246 Возвращает CreateEditableTextBlock(DataStorage, TargetRow, WidgetRow)
```

<a id="sym-238344"></a>

## FOutlinerTextWidgetConstructor::CreateNonEditableWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 249 · function

```
TSharedPtr<SWidget> FOutlinerTextWidgetConstructor::CreateNonEditableWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает результат CreateNonEditableTextBlock с аргументами DataStorage, TargetRow, WidgetRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–257

```
256 Возвращает CreateNonEditableTextBlock(DataStorage, TargetRow, WidgetRow)
```

<a id="sym-238345"></a>

## FOutlinerTextWidgetConstructor::CreateEditableTextBlock

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 259 · function

```
TSharedPtr<SInlineEditableTextBlock> FOutlinerTextWidgetConstructor::CreateEditableTextBlock(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow) const
```

AST · строки 259–269

```
265 Возвращает SNew(UE::Editor::Outliner::TextWidget::Private::SOutlinerEditableTextWidget) .DataStorage(DataStorage) .DataRow(TargetRow) .WidgetRow(WidgetRow)
```

<a id="sym-238346"></a>

## FOutlinerTextWidgetConstructor::CreateNonEditableTextBlock

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerTextWidget.cpp, строка 271 · function

```
TSharedPtr<STextBlock> FOutlinerTextWidgetConstructor::CreateNonEditableTextBlock(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow) const
```

AST · строки 271–289

```
276 Объявляет — using namespace UE::Editor::DataStorage;
277 Объявляет — FAttributeBinder TargetRowBinder(TargetRow, DataStorage);
279 Объявляет — const RowHandle OutlinerWidgetRowHandle = TableViewerUtils::GetTableViewerUiRow(DataStorage, WidgetRow);
280 Объявляет — FAttributeBinder OutlinerWidgetRowBinder(OutlinerWidgetRowHandle, DataStorage);
282 Объявляет — TSharedPtr<STextBlock> TextBlock = SNew(STextBlock) .Text(TargetRowBinder.BindText(&FTypedElementLabelColumn::Label)) .ToolTipText(TargetRowBinder.BindText(&FTypedElementLabelColumn::Label)) .HighlightText(OutlinerWidgetRowBinder.BindData(&FHighlightTextColumn::HighlightText)) .ColorAndOpacity(UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor(DataStorage, TargetRow, WidgetRow));
288 Возвращает TextBlock
```

<a id="sym-238347"></a>

## GetNumUncachedLightsFromObjColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 18 · function

```
int32 GetNumUncachedLightsFromObjColumn(const FTypedElementUObjectColumn * ObjectColumn)
```

AST · строки 18–25

```
20 Если (const AActor* ActorInstance = Cast<AActor>(ObjectColumn->Object))
22   Возвращает ActorInstance->GetNumUncachedStaticLightingInteractions()
24 Возвращает 0
```

<a id="sym-238348"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 29 · function

```
void UE::Editor::DataStorage::FUncachedLightsWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 29–42

```
31 Если (Storage.HasColumns<FTedsActorUncachedLightsTag>(Row))
33   Если (const FTypedElementUObjectColumn* ObjectColumn = Storage.GetColumn<FTypedElementUObjectColumn>(Row))
35     Объявляет — const int32 Count = GetNumUncachedLightsFromObjColumn(ObjectColumn);
36     Если (Count > 0)
38       Записывает в SearchableString значение FString::Printf(TEXT("%7d"), Count)
```

<a id="sym-238349"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 44 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetSortType() const
```

AST · строки 44–47

```
46 Возвращает ESortType::FixedSize64
```

<a id="sym-238350"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 49 · function

```
FText UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "OutlinerUncachedLightsWidgetSorter", "Outliner Uncached Lights Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("OutlinerUncachedLightsWidgetSorter", "Outliner Uncached Lights Sorter")
```

<a id="sym-238351"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 54 · function

```
int32 UE::Editor::DataStorage::FUncachedLightsWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 54–57

```
56 Возвращает 0
```

<a id="sym-238352"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 59 · function

```
FPrefixInfo UE::Editor::DataStorage::FUncachedLightsWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 59–74

```
61 Если (Storage.HasColumns<FTedsActorUncachedLightsTag>(Row))
63   Если (const FTypedElementUObjectColumn* ObjectColumn = Storage.GetColumn<FTypedElementUObjectColumn>(Row))
65     Объявляет — const int32 Count = GetNumUncachedLightsFromObjColumn(ObjectColumn);
66     Если (Count > 0)
68       Возвращает CreateSortPrefix(ByteIndex, Count)
73 Возвращает CreateSortPrefix(ByteIndex, -1)
```

<a id="sym-238353"></a>

## UOutlinerUncachedLightsWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 77 · function

```
void UOutlinerUncachedLightsWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 77–85

```
80 Объявляет — using namespace UE::Editor::DataStorage::Queries;
82 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerUncachedLightsWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FTedsActorUncachedLightsTag>())
```

<a id="sym-238354"></a>

## FOutlinerUncachedLightsWidgetConstructor::FOutlinerUncachedLightsWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 87 · function

```
FOutlinerUncachedLightsWidgetConstructor::FOutlinerUncachedLightsWidgetConstructor()
```

AST · строки 87–90

```
88 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
89 Пустое тело функции.
```

<a id="sym-238355"></a>

## FOutlinerUncachedLightsWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 92 · function

```
TSharedPtr<SWidget> FOutlinerUncachedLightsWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 92–122

```
99 Объявляет — using namespace UE::Editor::DataStorage;
101 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
103 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindColumn<FTypedElementUObjectColumn>([](const FTypedElementUObjectColumn& ObjectColumn) { const int32 Count = GetNumUncachedLightsFromObjColumn(&ObjectColumn); if (Count > 0) { return FText::AsNumber(Count); } return FText::GetEmpty(); })) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238356"></a>

## FOutlinerUncachedLightsWidgetConstructor::CreateWidget::__anon16e043850102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 112 · function

```
FOutlinerUncachedLightsWidgetConstructor::CreateWidget::__anon16e043850102(const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — []
113 Объявляет — const int32 Count = GetNumUncachedLightsFromObjColumn(&ObjectColumn);
114 Если (Count > 0)
116   Возвращает FText::AsNumber(Count)
118 Возвращает FText::GetEmpty()
```

<a id="sym-238357"></a>

## FOutlinerUncachedLightsWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 124 · function

```
FText FOutlinerUncachedLightsWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "UncachedLightsDisplayName", "# Uncached Lights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–128

```
127 Возвращает LOCTEXT("UncachedLightsDisplayName", "# Uncached Lights")
```

<a id="sym-238358"></a>

## FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 130 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 130–140

```
135 Объявляет — using namespace UE::Editor::DataStorage;
136 Возвращает TArray<TSharedPtr<const FColumnSearcherInterface>>( { MakeShared<FUncachedLightsWidgetSearcher>() })
```

<a id="sym-238359"></a>

## FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUncachedLightsWidget.cpp, строка 142 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 142–152

```
147 Объявляет — using namespace UE::Editor::DataStorage;
148 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FUncachedLightsWidgetSorter>() })
```

<a id="sym-238360"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 19 · function

```
FText UE::Editor::DataStorage::FUnsavedWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "UnsavedWidgetSorter", "Unsaved Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("UnsavedWidgetSorter", "Unsaved Sorter")
```

<a id="sym-238361"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 24 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FUnsavedWidgetSorter::GetSortType() const
```

AST · строки 24–27

```
26 Возвращает ESortType::FixedSize64
```

<a id="sym-238362"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 29 · function

```
int32 UE::Editor::DataStorage::FUnsavedWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 29–32

```
31 Возвращает 0
```

<a id="sym-238363"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 34 · function

```
FPrefixInfo UE::Editor::DataStorage::FUnsavedWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 34–38

```
37 Возвращает CreateSortPrefix(ByteIndex, Storage.HasColumns<FTedsPackageDirtyTag>(Row))
```

<a id="sym-238364"></a>

## UOutlinerUnsavedWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 41 · function

```
void UOutlinerUnsavedWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 41–52

```
44 Объявляет — using namespace UE::Editor::DataStorage::Queries;
46 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerUnsavedWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", NAME_None).GeneratePurposeID()), TColumn<FTedsPrimaryPackageObjectTag>())
49 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerUnsavedHeaderConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Header", NAME_None).GeneratePurposeID()), TColumn<FTedsPrimaryPackageObjectTag>())
```

<a id="sym-238365"></a>

## FOutlinerUnsavedWidgetConstructor::FOutlinerUnsavedWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 54 · function

```
FOutlinerUnsavedWidgetConstructor::FOutlinerUnsavedWidgetConstructor()
```

AST · строки 54–57

```
55 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
56 Пустое тело функции.
```

<a id="sym-238366"></a>

## FOutlinerUnsavedHeaderConstructor::FOutlinerUnsavedHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 59 · function

```
FOutlinerUnsavedHeaderConstructor::FOutlinerUnsavedHeaderConstructor()
```

AST · строки 59–62

```
60 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
61 Пустое тело функции.
```

<a id="sym-238367"></a>

## FOutlinerUnsavedHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 64 · function

```
TSharedPtr<SWidget> FOutlinerUnsavedHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 64–78

```
68 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
74 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(12.f, 12.f)) .Image(FAppStyle::Get().GetBrush("Icons.DirtyBadge")) .ToolTipText(LOCTEXT("SceneOutlinerUnsavedHeaderTooltip", "Unsaved"))
```

<a id="sym-238368"></a>

## FOutlinerUnsavedWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 80 · function

```
TSharedPtr<SWidget> FOutlinerUnsavedWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 80–116

```
87 Объявляет — using namespace UE::Editor::DataStorage;
88 Если (!DataStorage->IsRowAvailable(TargetRow))
90   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
94 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
96 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Binder.BindColumnsPresence(Queries::TColumn<FTedsPackageDirtyTag>(), [](bool bIsUnsaved) { // Since the widget maps to the FTedsPrimaryPackageObjectTag, it means that the row is mapped to a package. Meaning that // the presence of FTedsPackageDirtyTag just lets us know to use the IsDirty icon vs the IsSavable icon if (bIsUnsaved) { return FAppStyle::GetBrush("Icons.DirtyBadge"); } else { return FAppStyle::GetBrush("Icons.SaveableBadge"); } })) ]
```

<a id="sym-238369"></a>

## FOutlinerUnsavedWidgetConstructor::CreateWidget::__anond2da4a350102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 103 · function

```
FOutlinerUnsavedWidgetConstructor::CreateWidget::__anond2da4a350102(bool bIsUnsaved)
```

Лямбда AST · строки 103–114

```
102 Захват лямбды — []
106 Если (bIsUnsaved)
108   Возвращает FAppStyle::GetBrush("Icons.DirtyBadge")
110 Иначе
112   Возвращает FAppStyle::GetBrush("Icons.SaveableBadge")
```

<a id="sym-238370"></a>

## FOutlinerUnsavedWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 118 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerUnsavedWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 118–128

```
123 Объявляет — using namespace UE::Editor::DataStorage;
124 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FUnsavedWidgetSorter>() })
```

<a id="sym-238371"></a>

## FOutlinerUnsavedWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerUnsavedWidget.cpp, строка 130 · function

```
FText FOutlinerUnsavedWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "OutlinerUnsavedWidgetDisplayName", "Unsaved". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–134

```
133 Возвращает LOCTEXT("OutlinerUnsavedWidgetDisplayName", "Unsaved")
```

<a id="sym-238372"></a>

## FOutlinerVisibilityWidgetConstructor::FOutlinerVisibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 38 · function

```
FOutlinerVisibilityWidgetConstructor::FOutlinerVisibilityWidgetConstructor()
```

AST · строки 38–41

```
39 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
40 Пустое тело функции.
```

<a id="sym-238373"></a>

## UOutlinerVisibilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 43 · function

```
void UOutlinerVisibilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 43–50

```
46 Объявляет — using namespace UE::Editor::DataStorage::Queries;
47 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerVisibilityWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), TColumn<FVisibleInEditorColumn>())
```

<a id="sym-238374"></a>

## FOutlinerVisibilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 52 · function

```
TSharedPtr<SWidget> FOutlinerVisibilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 52–64

```
56 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STedsOutlinerVisibilityWidget, TargetRow, WidgetRow) .ToolTipText(LOCTEXT("SceneOutlinerVisibilityToggleTooltip", "Toggles the visibility of this object in the level editor.")) ]
```

<a id="sym-238375"></a>

## FOutlinerVisibilityHeaderConstructor::FOutlinerVisibilityHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 70 · function

```
FOutlinerVisibilityHeaderConstructor::FOutlinerVisibilityHeaderConstructor()
```

AST · строки 70–73

```
71 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
72 Пустое тело функции.
```

<a id="sym-238376"></a>

## UOutlinerVisibilityHeaderFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 75 · function

```
void UOutlinerVisibilityHeaderFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 75–81

```
78 Объявляет — using namespace UE::Editor::DataStorage::Queries;
79 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerVisibilityHeaderConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID()), TColumn<FVisibleInEditorColumn>())
```

<a id="sym-238377"></a>

## FOutlinerVisibilityHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 83 · function

```
TSharedPtr<SWidget> FOutlinerVisibilityHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 83–97

```
87 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
93 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FAppStyle::Get().GetBrush(TEXT("Level.VisibleHighlightIcon16x"))) .ToolTipText(LOCTEXT("SceneOutlinerVisibilityHeaderTooltip", "Visibility"))
```

<a id="sym-238378"></a>

## FTEDSVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 107 · prototype

```
FTEDSVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTEDSVisibilityDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-238379"></a>

## FTEDSVisibilityDragDropOp::GetDefaultDecorator

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 116 · function

```
TSharedPtr<SWidget> FTEDSVisibilityDragDropOp::GetDefaultDecorator() const
```

AST · строки 116–119

```
118 Возвращает SNullWidget::NullWidget
```

<a id="sym-238380"></a>

## FTEDSVisibilityDragDropOp::New

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 122 · function

```
TSharedRef<FTEDSVisibilityDragDropOp> FTEDSVisibilityDragDropOp::New(const bool _bHidden,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 122–131

```
124 Объявляет — TSharedRef<FTEDSVisibilityDragDropOp> Operation = MakeShareable(new FTEDSVisibilityDragDropOp);
126 Записывает в Operation->bHidden значение _bHidden
127 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
129 Вызывает Operation->Construct()
130 Возвращает Operation
```

<a id="sym-238381"></a>

## STedsOutlinerVisibilityWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 134 · function

```
void STedsOutlinerVisibilityWidget::Construct(const FArguments & InArgs,const RowHandle & InTargetRow,const RowHandle & InWidgetRow)
```

AST · строки 134–165

```
136 Объявляет — using namespace UE::Editor::DataStorage;
138 Записывает в TargetRow значение InTargetRow
139 Записывает в WidgetRow значение InWidgetRow
141 Вызывает SImage::Construct( SImage::FArguments() .IsEnabled(this, &STedsOutlinerVisibilityWidget::IsEnabled) .ColorAndOpacity(this, &STedsOutlinerVisibilityWidget::GetForegroundColor) .Image(this, &STedsOutlinerVisibilityWidget::GetBrush) )
148 Если (const ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
150   Объявляет — const FHierarchyHandle Hierarchy = DataStorage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
151   Записывает в EditorObjectHierarchyParentTag значение DataStorage->GetParentTagType(Hierarchy)
154 Объявляет — static const FName NAME_VisibleHoveredBrush = TEXT("Level.VisibleHighlightIcon16x");
155 Объявляет — static const FName NAME_VisibleNotHoveredBrush = TEXT("Level.VisibleIcon16x");
156 Объявляет — static const FName NAME_NotVisibleHoveredBrush = TEXT("Level.NotVisibleHighlightIcon16x");
157 Объявляет — static const FName NAME_NotVisibleNotHoveredBrush = TEXT("Level.NotVisibleIcon16x");
159 Записывает в VisibleHoveredBrush значение FAppStyle::Get().GetBrush(NAME_VisibleHoveredBrush)
160 Записывает в VisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NAME_VisibleNotHoveredBrush)
162 Записывает в NotVisibleHoveredBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleHoveredBrush)
163 Записывает в NotVisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleNotHoveredBrush)
```

<a id="sym-238382"></a>

## STedsOutlinerVisibilityWidget::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 167 · function

```
bool STedsOutlinerVisibilityWidget::IsEnabled() const
```

AST · строки 167–182

```
169 Объявляет — using namespace UE::Editor::DataStorage;
171 Если (const ICoreProvider* DataStorage = GetDataStorage(); DataStorage && EditorObjectHierarchyParentTag.IsValid())
174   Если (DataStorage->HasColumns<FFolderCompatibilityColumn>(TargetRow) && !DataStorage->HasColumns(TargetRow, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>({EditorObjectHierarchyParentTag})))
177     Возвращает false
181 Возвращает true
```

<a id="sym-238383"></a>

## STedsOutlinerVisibilityWidget::CanCommitVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 184 · function

```
bool STedsOutlinerVisibilityWidget::CanCommitVisibility(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row) const
```

AST · строки 184–196

```
186 Если (EditorObjectHierarchyParentTag.IsValid())
189   Если (DataStorage.HasColumns<FFolderCompatibilityColumn>(Row) && !DataStorage.HasColumns(Row, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>({EditorObjectHierarchyParentTag})))
192     Возвращает false
195 Возвращает true
```

<a id="sym-238384"></a>

## STedsOutlinerVisibilityWidget::OnDragDetected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 198 · function

```
FReply STedsOutlinerVisibilityWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 198–208

```
200 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
202   Возвращает FReply::Handled().BeginDragDrop(FTEDSVisibilityDragDropOp::New(!IsVisible(), UndoTransaction))
204 Иначе
206   Возвращает FReply::Unhandled()
```

<a id="sym-238385"></a>

## STedsOutlinerVisibilityWidget::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 211 · function

```
void STedsOutlinerVisibilityWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 211–218

```
213 Объявляет — auto VisibilityOp = DragDropEvent.GetOperationAs<FTEDSVisibilityDragDropOp>();
214 Если (VisibilityOp.IsValid())
216   Вызывает SetIsVisible(TargetRow, !VisibilityOp->bHidden)
```

<a id="sym-238386"></a>

## STedsOutlinerVisibilityWidget::HandleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 220 · function

```
FReply STedsOutlinerVisibilityWidget::HandleClick()
```

AST · строки 220–278

```
222 Объявляет — using namespace UE::Editor::DataStorage;
224 Если (!IsEnabled())
226   Возвращает FReply::Unhandled()
230 Вызывает UndoTransaction.Reset(new FScopedTransaction(LOCTEXT("SetOutlinerItemVisibility", "Set Item Visibility")))
232 Объявляет — const bool bVisible = !IsVisible();
234 Объявляет — TArray<RowHandle> SelectedRows;
235 Вызывает GetSelectedRows(SelectedRows)
237 Объявляет — FRowHandleArray ChangedRows;
238 Если (SelectedRows.Contains(TargetRow))
240   Перебор — for (RowHandle Row : SelectedRows)
242     Вызывает SetIsVisible(Row, bVisible, &ChangedRows)
245 Иначе
247   Вызывает SetIsVisible(TargetRow, bVisible, &ChangedRows)
251 Если (GUndo && !ChangedRows.IsEmpty())
254   Объявляет — UWorld* WorldToUse = nullptr;
255   Объявляет — ICoreProvider* DataStorage = GetDataStorage();
256   Если (ensure(DataStorage))
258     Перебор — for (RowHandle Row : ChangedRows.GetRows())
260       Если (const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(Row))
262         Если (UWorld* World = WorldColumn->World.Get())
264           Записывает в WorldToUse значение World
265           Выходит из ближайшего цикла или switch — break;
271   Если (ensure(WorldToUse))
273     Вызывает GUndo->StoreUndo(WorldToUse, MakeUnique<FVisibilityColumnChange>(MoveTemp(ChangedRows), bVisible))
277 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-238387"></a>

## STedsOutlinerVisibilityWidget::OnMouseButtonDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 280 · function

```
FReply STedsOutlinerVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает HandleClick()
```

<a id="sym-238388"></a>

## STedsOutlinerVisibilityWidget::OnMouseButtonDown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 286 · function

```
FReply STedsOutlinerVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 286–294

```
288 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
290   Возвращает FReply::Unhandled()
293 Возвращает HandleClick()
```

<a id="sym-238389"></a>

## STedsOutlinerVisibilityWidget::OnMouseButtonUp

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 297 · function

```
FReply STedsOutlinerVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 297–306

```
299 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
301   Вызывает UndoTransaction.Reset()
302   Возвращает FReply::Handled()
305 Возвращает FReply::Unhandled()
```

<a id="sym-238390"></a>

## STedsOutlinerVisibilityWidget::OnMouseCaptureLost

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 309 · function

```
void STedsOutlinerVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает UndoTransaction.Reset()
```

<a id="sym-238391"></a>

## STedsOutlinerVisibilityWidget::GetBrush

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 315 · function

```
const FSlateBrush * STedsOutlinerVisibilityWidget::GetBrush() const
```

AST · строки 315–325

```
317 Если (IsVisible())
319   Возвращает IsHovered() ? VisibleHoveredBrush : VisibleNotHoveredBrush
321 Иначе
323   Возвращает IsHovered() ? NotVisibleHoveredBrush : NotVisibleNotHoveredBrush
```

<a id="sym-238392"></a>

## STedsOutlinerVisibilityWidget::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 327 · function

```
FSlateColor STedsOutlinerVisibilityWidget::GetForegroundColor() const
```

AST · строки 327–344

```
329 Объявляет — const bool bIsSelected = IsSelected();
330 Объявляет — const bool bIsVisible = IsVisible();
331 Объявляет — const bool bIsHovered = IsHovered();
334 Если (bIsVisible && !bIsHovered && !bIsSelected)
336   Возвращает FLinearColor::Transparent
338 Иначе
338   Если (bIsHovered && !bIsSelected)
340     Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
343 Возвращает FSlateColor::UseForeground()
```

<a id="sym-238393"></a>

## STedsOutlinerVisibilityWidget::IsVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 347 · function

```
bool STedsOutlinerVisibilityWidget::IsVisible() const
```

AST · строки 347–359

```
349 Если (UE::Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage())
351   Объявляет — FVisibleInEditorColumn* HiddenInEditorColumn = DataStorage->GetColumn<FVisibleInEditorColumn>(TargetRow);
352   Если (HiddenInEditorColumn)
354     Возвращает HiddenInEditorColumn->bIsVisibleInEditor
358 Возвращает true
```

<a id="sym-238394"></a>

## STedsOutlinerVisibilityWidget::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 361 · function

```
bool STedsOutlinerVisibilityWidget::IsSelected() const
```

AST · строки 361–369

```
363 Если (UE::Editor::DataStorage::ICoreProvider* DataStorage = GetDataStorage())
365   Возвращает DataStorage->HasColumns<FTypedElementSelectionColumn>(TargetRow)
368 Возвращает false
```

<a id="sym-238395"></a>

## STedsOutlinerVisibilityWidget::SetIsVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 371 · function

```
void STedsOutlinerVisibilityWidget::SetIsVisible(RowHandle InRow,const bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsToAppendTo)
```

AST · строки 371–394

```
373 Объявляет — using namespace UE::Editor::DataStorage;
375 Если (ICoreProvider* DataStorage = GetDataStorage())
378   Объявляет — const RowHandle ParentRow = TableViewerUtils::GetTableViewerUiRow(DataStorage, WidgetRow);
380   Если (FHierarchyViewerDataColumn* DataColumn = DataStorage->GetColumn<FHierarchyViewerDataColumn>(ParentRow))
382     Если (TSharedPtr<IHierarchyViewerDataInterface> DataInterface = DataColumn->HierarchyData.Pin())
384       Вызывает SetVisibility_Recursive(*DataStorage, InRow, DataInterface, bVisible, ChangedRowsToAppendTo)
388   Иначе
388     Если (TSharedPtr<ISceneOutlinerTreeItem> RowTreeItem = GetTreeItem(InRow))
390       Вызывает SetVisibility_Recursive(*DataStorage, RowTreeItem, bVisible, ChangedRowsToAppendTo)
```

<a id="sym-238396"></a>

## STedsOutlinerVisibilityWidget::CommitVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 396 · function

```
void STedsOutlinerVisibilityWidget::CommitVisibility(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row,bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsOut)
```

AST · строки 396–415

```
399 Если (!CanCommitVisibility(DataStorage, Row))
401   Завершает вызов без значения
405 Объявляет — FVisibleInEditorColumn* VisibileInEditorColumn = DataStorage.GetColumn<FVisibleInEditorColumn>(Row);
406 Если (VisibileInEditorColumn && VisibileInEditorColumn->bIsVisibleInEditor != bVisible)
408   Записывает в VisibileInEditorColumn->bIsVisibleInEditor значение bVisible
409   Вызывает DataStorage.AddColumn<FVisibilityChangedTag>(Row)
410   Если (ChangedRowsOut)
412     Вызывает ChangedRowsOut->Add(Row)
```

<a id="sym-238397"></a>

## STedsOutlinerVisibilityWidget::SetVisibility_Recursive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 417 · function

```
void STedsOutlinerVisibilityWidget::SetVisibility_Recursive(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row,TSharedPtr<UE::Editor::DataStorage::IHierarchyViewerDataInterface> HierarchyData,bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsOut)
```

AST · строки 417–433

```
421 Объявляет — using namespace UE::Editor::DataStorage;
423 Объявляет — FRowHandleArray Children;
424 Вызывает HierarchyData->WalkDepthFirst(DataStorage, Row, [&Children](const ICoreProvider& Context, RowHandle Owner, RowHandle Target) { Children.Add(Target); })
429 Перебор — for (RowHandle ChildRow : Children.GetRows())
431   Вызывает CommitVisibility(DataStorage, ChildRow, bVisible, ChangedRowsOut)
```

<a id="sym-238398"></a>

## STedsOutlinerVisibilityWidget::SetVisibility_Recursive::__anon3c6795670102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 425 · function

```
STedsOutlinerVisibilityWidget::SetVisibility_Recursive::__anon3c6795670102(const ICoreProvider& Context, RowHandle Owner, RowHandle Target)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [&Children]
426 Вызывает Children.Add(Target)
```

<a id="sym-238399"></a>

## STedsOutlinerVisibilityWidget::SetVisibility_Recursive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 435 · function

```
void STedsOutlinerVisibilityWidget::SetVisibility_Recursive(UE::Editor::DataStorage::ICoreProvider & DataStorage,FSceneOutlinerTreeItemPtr TreeItem,bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsOut)
```

AST · строки 435–462

```
438 Объявляет — using namespace UE::Editor::DataStorage;
439 Объявляет — using namespace UE::Editor::Outliner;
441 Если (ICompatibilityProvider* DataStorageCompat = GetDataStorageCompatibility())
443   Если (FActorTreeItem* ActorTreeItem = TreeItem->CastTo<FActorTreeItem>())
445     Объявляет — RowHandle ActorRow = DataStorageCompat->FindRowWithCompatibleObject(ActorTreeItem->Actor);
446     Вызывает CommitVisibility(DataStorage, ActorRow, bVisible, ChangedRowsOut)
448   Иначе
448     Если (FTedsOutlinerTreeItem* TedsItem = TreeItem->CastTo<FTedsOutlinerTreeItem>())
450       Вызывает CommitVisibility(DataStorage, TedsItem->GetRowHandle(), bVisible, ChangedRowsOut)
454 Перебор — for (auto& ChildTreeItemPtr : TreeItem->GetChildren())
456   Объявляет — auto ChildTreeItem = ChildTreeItemPtr.Pin();
457   Если (ChildTreeItem.IsValid())
459     Вызывает SetVisibility_Recursive(DataStorage, ChildTreeItem, bVisible, ChangedRowsOut)
```

<a id="sym-238400"></a>

## STedsOutlinerVisibilityWidget::GetTreeItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 464 · function

```
FSceneOutlinerTreeItemPtr STedsOutlinerVisibilityWidget::GetTreeItem(RowHandle InRow) const
```

AST · строки 464–486

```
466 Объявляет — using namespace UE::Editor::DataStorage;
467 Объявляет — ICoreProvider* DataStorage = GetDataStorage();
468 Если (!DataStorage)
470   Возвращает nullptr
473 Объявляет — const FSceneOutlinerColumn* TEDSOutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(WidgetRow);
474 Если (!TEDSOutlinerColumn)
476   Возвращает nullptr
479 Объявляет — TSharedPtr<ISceneOutliner> Outliner = TEDSOutlinerColumn->Outliner.IsValid() ? TEDSOutlinerColumn->Outliner.Pin() : nullptr;
480 Если (!Outliner.IsValid())
482   Возвращает nullptr
485 Возвращает UE::Editor::Outliner::Helpers::GetTreeItemFromRowHandle(DataStorage, Outliner.ToSharedRef(), InRow)
```

<a id="sym-238401"></a>

## STedsOutlinerVisibilityWidget::GetDataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 488 · function

```
UE::Editor::DataStorage::ICoreProvider * STedsOutlinerVisibilityWidget::GetDataStorage()
```

AST · строки 488–492

```
490 Объявляет — using namespace UE::Editor::DataStorage;
491 Возвращает GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-238402"></a>

## STedsOutlinerVisibilityWidget::GetDataStorageUI

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 494 · function

```
UE::Editor::DataStorage::ICoreProvider * STedsOutlinerVisibilityWidget::GetDataStorageUI()
```

AST · строки 494–498

```
496 Объявляет — using namespace UE::Editor::DataStorage;
497 Возвращает GetMutableDataStorageFeature<ICoreProvider>(UiFeatureName)
```

<a id="sym-238403"></a>

## STedsOutlinerVisibilityWidget::GetDataStorageCompatibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 500 · function

```
UE::Editor::DataStorage::ICompatibilityProvider * STedsOutlinerVisibilityWidget::GetDataStorageCompatibility()
```

AST · строки 500–504

```
502 Объявляет — using namespace UE::Editor::DataStorage;
503 Возвращает GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-238404"></a>

## STedsOutlinerVisibilityWidget::GetSelectedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 506 · function

```
void STedsOutlinerVisibilityWidget::GetSelectedRows(TArray<RowHandle> & OutSelectedRows) const
```

AST · строки 506–534

```
508 Объявляет — using namespace UE::Editor::DataStorage;
509 Объявляет — using namespace UE::Editor::DataStorage::Queries;
510 Если (ICoreProvider* DataStorage = GetDataStorage())
512   Если (const FTypedElementSelectionColumn* SelectionColumn = DataStorage->GetColumn<FTypedElementSelectionColumn>(TargetRow))
515     Объявляет — FName SelectionSet = SelectionColumn->SelectionSet;
517     Объявляет — static QueryHandle AllSelectedItemsQuery = DataStorage->RegisterQuery( Select() .ReadOnly<FTypedElementSelectionColumn>() .Where() .Compile());
524     Вызывает DataStorage->RunQuery(AllSelectedItemsQuery, CreateDirectQueryCallbackBinding([&OutSelectedRows, SelectionSet](const IDirectQueryContext& Context, RowHandle Row, const FTypedElementSelectionColumn& SelectionColumn) { if (SelectionColumn.SelectionSet == SelectionSet) { OutSelectedRows.Add(Row); } }))
```

<a id="sym-238405"></a>

## STedsOutlinerVisibilityWidget::GetSelectedRows::__anon3c6795670202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerVisibilityWidget.cpp, строка 526 · function

```
STedsOutlinerVisibilityWidget::GetSelectedRows::__anon3c6795670202(const IDirectQueryContext& Context, RowHandle Row, const FTypedElementSelectionColumn& SelectionColumn)
```

Лямбда AST · строки 526–531

```
525 Захват лямбды — [&OutSelectedRows, SelectionSet]
527 Если (SelectionColumn.SelectionSet == SelectionSet)
529   Вызывает OutSelectedRows.Add(Row)
```

<a id="sym-238406"></a>

## UOutlinerWorldLevelLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerWorldLevelLabelWidget.cpp, строка 11 · function

```
void UOutlinerWorldLevelLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 11–24

```
15 Объявляет — using namespace UE::Editor::DataStorage;
16 Объявляет — using namespace UE::Editor::DataStorage::Queries;
18 Объявляет — const RowHandle LabelPurpose = DataStorageUi.FindPurpose( IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", "Text").GeneratePurposeID());
21 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerWorldLevelLabelWidgetConstructor>( LabelPurpose, TColumn<FTypedElementLabelColumn>() && (TColumn<FWorldTag>() || TColumn<FLevelTag>()))
```

<a id="sym-238407"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerWorldLevelLabelWidget.cpp, строка 26 · function

```
FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor()
```

AST · строки 26–29

```
27 Инициализирует — : Super(FOutlinerWorldLevelLabelWidgetConstructor::StaticStruct())
28 Пустое тело функции.
```

<a id="sym-238408"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerWorldLevelLabelWidget.cpp, строка 31 · function

```
FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 31–34

```
32 Инициализирует — : Super(InTypeInfo)
33 Пустое тело функции.
```

<a id="sym-238409"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::CreateEditableWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/OutlinerWorldLevelLabelWidget.cpp, строка 36 · function

```
TSharedPtr<SWidget> FOutlinerWorldLevelLabelWidgetConstructor::CreateEditableWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает результат CreateNonEditableWidget с аргументами DataStorage, DataStorageUi, TargetRow, WidgetRow, Arguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–44

```
43 Возвращает CreateNonEditableWidget(DataStorage, DataStorageUi, TargetRow, WidgetRow, Arguments)
```

<a id="sym-238410"></a>

## UTedsOutlinerWidgetFactory::RegisterExternalFilterProvider

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 72 · function

```
void UTedsOutlinerWidgetFactory::RegisterExternalFilterProvider(FName ProviderName,FExternalFilterProvider Provider)
```

AST · строки 72–75

```
74 Вызывает ExternalFilterProviders.Add(ProviderName, MoveTemp(Provider))
```

<a id="sym-238411"></a>

## UTedsOutlinerWidgetFactory::UnregisterExternalFilterProvider

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 77 · function

```
void UTedsOutlinerWidgetFactory::UnregisterExternalFilterProvider(FName ProviderName)
```

Передаёт управление ExternalFilterProviders.Remove с аргументами ProviderName. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ExternalFilterProviders.Remove(ProviderName)
```

<a id="sym-238412"></a>

## UTedsOutlinerWidgetFactory::CallExternalFilterProviders

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 82 · function

```
void UTedsOutlinerWidgetFactory::CallExternalFilterProviders(TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters,UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

AST · строки 82–88

```
84 Перебор — for (const TPair<FName, FExternalFilterProvider>& Provider : ExternalFilterProviders)
86   Вызывает Provider.Value(Filters, DataStorage)
```

<a id="sym-238413"></a>

## ToggleAndSaveOption

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 90 · function

```
void ToggleAndSaveOption(UE::Editor::DataStorage::ICoreProvider * Storage,const UE::Editor::DataStorage::RowHandle OutlinerRow,const FName OutlinerId,const FName OptionKey)
```

AST · строки 90–104

```
94 Если (FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow))
96   Объявляет — bool& bOptionValue = SettingsCache->CachedSettings.FindOrAdd(OptionKey);
97   Записывает в bOptionValue значение !bOptionValue
98   Если (UTedsOutlinerConfig* Config = UTedsOutlinerConfig::Get())
100     Записывает в Config->TedsOutliners.FindOrAdd(OutlinerId).OptionSettingsActive.FindOrAdd(OptionKey) значение bOptionValue
101     Вызывает Config->SaveEditorConfig()
```

<a id="sym-238414"></a>

## __anone137c4ad0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 113 · function

```
__anone137c4ad0102(IConsoleVariable* )
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Вызывает UE::Editor::Outliner::Helpers::RefreshLevelEditorOutliners()
```

<a id="sym-238415"></a>

## GetBaseOutlinerQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 117 · function

```
UE::Editor::DataStorage::FQueryDescription GetBaseOutlinerQuery()
```

AST · строки 117–127

```
119 Объявляет — using namespace UE::Editor::DataStorage::Queries;
121 Возвращает Select() .Where() .All<FTypedElementLabelColumn, FTypedElementWorldColumn>() .Any<FTypedElementUObjectColumn, FFolderCompatibilityColumn, FActorDescTag>() .Compile()
```

<a id="sym-238416"></a>

## UTedsOutlinerWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 129 · function

```
void UTedsOutlinerWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 129–140

```
131 Объявляет — using namespace UE::Editor::DataStorage;
133 Объявляет — const IUiProvider::FPurposeInfo TEDSOutlinerPurpose = IUiProvider::FPurposeInfo( LevelEditorModuleName, SceneOutlinerModuleName, "TedsOutliner", IUiProvider::EPurposeType::UniqueByName, LOCTEXT("TEDSOutlinerPurpose", "Widget used to generate the TEDS ISceneOutliner widget."), IUiProvider::FPurposeInfo(LevelEditorModuleName, SceneOutlinerModuleName, "ActorOutliner").GeneratePurposeID());
139 Вызывает DataStorageUi.RegisterWidgetPurpose(TEDSOutlinerPurpose)
```

<a id="sym-238417"></a>

## UTedsOutlinerWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 142 · function

```
void UTedsOutlinerWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 142–149

```
145 Объявляет — using namespace UE::Editor::DataStorage::Queries;
147 Вызывает DataStorageUi.RegisterWidgetFactory<FTedsSceneOutlinerWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo(LevelEditorModuleName, SceneOutlinerModuleName, "TedsOutliner").GeneratePurposeID()))
```

<a id="sym-238418"></a>

## FTedsSceneOutlinerWidgetConstructor::FTedsSceneOutlinerWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 151 · function

```
FTedsSceneOutlinerWidgetConstructor::FTedsSceneOutlinerWidgetConstructor()
```

AST · строки 151–154

```
152 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
153 Пустое тело функции.
```

<a id="sym-238419"></a>

## FTedsSceneOutlinerWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 156 · function

```
TSharedPtr<SWidget> FTedsSceneOutlinerWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 156–215

```
160 Объявляет — using namespace UE::Editor::DataStorage;
161 Объявляет — using namespace UE::Editor::Outliner;
164 Записывает в TabIdentifier значение LevelEditorTabIds::LevelEditorSceneOutliner
165 Объявляет — const FMetaDataEntryView OutlinerIdMeta = Arguments.FindGeneric("OutlinerIdentifier");
166 Если (const FString* const* IdMetaData = OutlinerIdMeta.TryGetExact<const FString*>())
168   Записывает в TabIdentifier значение FName(**IdMetaData)
171 Записывает в WorldFilter значение MakeShared<FTedsSceneOutlinerWorldFilter>(TEXT("WorldFilter"))
173 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
174 Вызывает GetSceneOutlinerInitializationOptions(InitOptions)
176 Объявляет — TMap<FName, TSharedPtr<FTedsOutlinerFilter>> ShowOptionsFilters;
177 Вызывает GetShowOptionsFilters(DataStorage, ShowOptionsFilters)
179 Объявляет — FTedsOutlinerParams Params(nullptr);
180 Записывает в Params.QueryDescription значение GetQueryDescription()
181 Записывает в Params.ColumnDescription значение GetColumnDescription()
183 Вызывает Helpers::ConvertLegacyFiltersToTedsFilters(InitOptions.FilterBarOptions, Params.Filters, GetLegacyFilterConversionMap(DataStorage), Params.FilterCategoryMap)
184 Вызывает GetFilters(DataStorage, Params.Filters)
186 Перебор — for (const TPair<FName, TSharedPtr<FTedsOutlinerFilter>>& Filter : ShowOptionsFilters)
188   Вызывает Params.ShowOptionsFilters.Add(Filter.Value)
191 Вызывает GetInitializeViewMenuExtender(Params)
192 Записывает в Params.bShowRowHandleColumn значение ShowRowHandleColumn()
193 Записывает в Params.bForceShowParents значение ForceShowParents()
194 Записывает в Params.bUseDefaultObservers значение UseDefaultObservers()
195 Записывает в Params.bShowViewButton значение ShowViewButton()
196 Записывает в Params.HierarchyData значение GetHierarchyData(DataStorage)
197 Записывает в Params.SelectionSet значение GetSelectionSet()
199 Вызывает GetOnItemDoubleClick(Params)
200 Вызывает GetOnCanPopulate(Params)
201 Вызывает GetInitializeOptionsMenuExtender(Params, DataStorage)
202 Вызывает GetExpansionStateBridge(Params)
203 Вызывает GetAdditionalObserverQueries(Params)
204 Вызывает GetOnCustomAddToToolbar(Params, DataStorage)
206 Вызывает GetOnRegisterInteractiveFilters(Params, DataStorage)
208 Объявляет — const FTedsOutlinerModule& TedsOutlinerModule = FModuleManager::Get().LoadModuleChecked<FTedsOutlinerModule>(TedsOutlinerModuleName);
209 Объявляет — TSharedRef<ISceneOutliner> Outliner = TedsOutlinerModule.CreateTedsOutliner(InitOptions, Params);
210 Вызывает DataStorage->AddColumn(WidgetRow, FSceneOutlinerColumn { .Outliner = Outliner })
212 Вызывает PostOutlinerCreated(DataStorage, DataStorage->LookupMappedRow(MappingDomain, FMapKey(TabIdentifier)))
214 Возвращает Outliner
```

<a id="sym-238420"></a>

## FTedsSceneOutlinerWidgetConstructor::PostOutlinerCreated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 217 · function

```
void FTedsSceneOutlinerWidgetConstructor::PostOutlinerCreated(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle OutlinerRow)
```

AST · строки 217–263

```
219 Объявляет — using namespace UE::Editor::DataStorage;
221 Если (!DataStorage || !DataStorage->IsRowAvailable(OutlinerRow))
223   Завершает вызов без значения
226 Объявляет — FTedsSceneOutlinerSettingsCacheColumn InitSettingsColumn;
227 Вызывает UTedsOutlinerConfig::Initialize()
228 Если (UTedsOutlinerConfig* Config = UTedsOutlinerConfig::Get())
230   Вызывает Config->LoadEditorConfig()
231   Если (const FTedsOutlinerModeConfig* ModeConfig = Config->TedsOutliners.Find(TabIdentifier))
233     Записывает в InitSettingsColumn.CachedSettings значение ModeConfig->OptionSettingsActive
237 Если (InitSettingsColumn.CachedSettings.IsEmpty())
239   Вызывает InitSettingsColumn.CachedSettings.Add(DoubleClickTogglesCurrentFolderOption, false)
240   Вызывает InitSettingsColumn.CachedSettings.Add(UpdateInPIEOption, true)
242 Вызывает DataStorage->AddColumn(OutlinerRow, MoveTemp(InitSettingsColumn))
245 Если (ILevelInstanceEditorModule* LevelInstanceEditorModule = FModuleManager::GetModulePtr<ILevelInstanceEditorModule>("LevelInstanceEditor"))
247   Если (FSceneOutlinerColumn* OutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(OutlinerRow))
249     Если (TSharedPtr<ISceneOutliner> Outliner = OutlinerColumn->Outliner.Pin())
251       Вызывает LevelInstanceEditorModule->OnLevelInstanceEditModeChanged().AddSPLambda(Outliner.Get(), [WeakOutliner = OutlinerColumn->Outliner](ILevelInstanceInterface*, ILevelInstanceEditorModule::ELevelInstanceEditMode) { if (TSharedPtr<ISceneOutliner> PinnedOutliner = WeakOutliner.Pin()) { PinnedOutliner->FullRefresh(); } })
```

<a id="sym-238421"></a>

## FTedsSceneOutlinerWidgetConstructor::PostOutlinerCreated::__anone137c4ad0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 253 · function

```
FTedsSceneOutlinerWidgetConstructor::PostOutlinerCreated::__anone137c4ad0202(ILevelInstanceInterface*, ILevelInstanceEditorModule::ELevelInstanceEditMode)
```

Лямбда AST · строки 253–258

```
252 Захват лямбды — [WeakOutliner = OutlinerColumn->Outliner]
254 Если (TSharedPtr<ISceneOutliner> PinnedOutliner = WeakOutliner.Pin())
256   Вызывает PinnedOutliner->FullRefresh()
```

<a id="sym-238422"></a>

## FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 265 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions(FSceneOutlinerInitializationOptions & InitOptions)
```

AST · строки 265–316

```
267 Вызывает GetLevelEditorSceneOutlinerInitOptions(InitOptions)
269 Записывает в InitOptions.FilterBarOptions.bUseSharedSettings значение true
270 Записывает в InitOptions.FilterBarOptions.bHasFilterBar значение true
271 Записывает в InitOptions.bShowTransient значение true
273 Объявляет — const FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
274 Вызывает SceneOutlinerModule.CreateActorBrowserColumns(InitOptions)
278 Объявляет — TWeakPtr<ILevelEditor> WeakLevelEditor;
279 Если (const FLevelEditorModule* const LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(LevelEditorModuleName))
281   Записывает в WeakLevelEditor значение LevelEditorModule->GetLevelEditorInstance()
283 Вызывает InitOptions.ModifyContextMenu.BindLambda([WeakWorldFilter = WorldFilter.ToWeakPtr(), WeakLevelEditor](FName& OutMenuName, FToolMenuContext& MenuContext) { static const FName ContextMenuName = "LevelEditor.TedsOutliner.ContextMenu"; UToolMenus* ToolMenus = UToolMenus::Get(); const bool bFirstRegistration = ToolMenus && !ToolMenus->IsMenuRegistered(ContextMenuName); FLevelEditorContextMenu::RegisterAsDerivedMenu(ContextMenuName, OutMenuName); OutMenuName = ContextMenuName; if (bFirstRegistration) { if (UToolMenu* DerivedMenu = ToolMenus->FindMenu(ContextMenuName)) { DerivedMenu->AddDynamicSection( "TedsOutlinerSelectionSection", FNewToolMenuDelegate::CreateLambda([WeakWorldFilter](UToolMenu* InMenu) { TWeakObjectPtr<UWorld> World; if (const TSharedPtr<UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter> WorldFilterPinned = WeakWorldFilter.Pin()) { World = WorldFilterPinned->GetRepresentingWorld(); } UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu(InMenu, World); })); } } if (WeakLevelEditor.IsValid()) { FLevelEditorContextMenu::InitMenuContext(MenuContext, WeakLevelEditor, ELevelEditorMenuContext::SceneOutliner); } })
```

<a id="sym-238423"></a>

## FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions::__anone137c4ad0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 284 · function

```
FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions::__anone137c4ad0302(FName& OutMenuName, FToolMenuContext& MenuContext)
```

Лямбда AST · строки 284–315

```
283 Захват лямбды — [WeakWorldFilter = WorldFilter.ToWeakPtr(), WeakLevelEditor]
285 Объявляет — static const FName ContextMenuName = "LevelEditor.TedsOutliner.ContextMenu";
286 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
287 Объявляет — const bool bFirstRegistration = ToolMenus && !ToolMenus->IsMenuRegistered(ContextMenuName);
289 Вызывает FLevelEditorContextMenu::RegisterAsDerivedMenu(ContextMenuName, OutMenuName)
290 Записывает в OutMenuName значение ContextMenuName
292 Если (bFirstRegistration)
294   Если (UToolMenu* DerivedMenu = ToolMenus->FindMenu(ContextMenuName))
296     Вызывает DerivedMenu->AddDynamicSection( "TedsOutlinerSelectionSection", FNewToolMenuDelegate::CreateLambda([WeakWorldFilter](UToolMenu* InMenu) { TWeakObjectPtr<UWorld> World; if (const TSharedPtr<UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter> WorldFilterPinned = WeakWorldFilter.Pin()) { World = WorldFilterPinned->GetRepresentingWorld(); } UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu(InMenu, World); }))
311 Если (WeakLevelEditor.IsValid())
313   Вызывает FLevelEditorContextMenu::InitMenuContext(MenuContext, WeakLevelEditor, ELevelEditorMenuContext::SceneOutliner)
```

<a id="sym-238424"></a>

## FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions::__anone137c4ad0302::__anone137c4ad0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 299 · function

```
FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions::__anone137c4ad0302::__anone137c4ad0402(UToolMenu* InMenu)
```

Лямбда AST · строки 299–307

```
298 Захват лямбды — [WeakWorldFilter]
300 Объявляет — TWeakObjectPtr<UWorld> World;
301 Если (const TSharedPtr<UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter> WorldFilterPinned = WeakWorldFilter.Pin())
303   Записывает в World значение WorldFilterPinned->GetRepresentingWorld()
306 Вызывает UE::Editor::Outliner::Helpers::BuildTedsOutlinerContextMenu(InMenu, World)
```

<a id="sym-238425"></a>

## FTedsSceneOutlinerWidgetConstructor::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 318 · function

```
UE::Editor::DataStorage::FQueryDescription FTedsSceneOutlinerWidgetConstructor::GetQueryDescription() const
```

AST · строки 318–330

```
320 Объявляет — using namespace UE::Editor::DataStorage::Queries;
322 Объявляет — FQueryDescription QueryDescription = GetBaseOutlinerQuery();
326 Вызывает QueryDescription.ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleNone)
327 Записывает в QueryDescription.ConditionOperators.AddZeroed_GetRef().Type значение FHideRowFromUITag::StaticStruct()
329 Возвращает QueryDescription
```

<a id="sym-238426"></a>

## FTedsSceneOutlinerWidgetConstructor::GetColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 332 · function

```
UE::Editor::Outliner::FTedsOutlinerColumnDescription FTedsSceneOutlinerWidgetConstructor::GetColumnDescription() const
```

AST · строки 332–359

```
334 Объявляет — using namespace UE::Editor::Outliner;
336 Объявляет — FTedsOutlinerModule& TedsOutlinerModule = FModuleManager::Get().LoadModuleChecked<FTedsOutlinerModule>(TedsOutlinerModuleName);
337 Объявляет — UE::Editor::Outliner::FTedsOutlinerColumnDescription ColumnDescription = TedsOutlinerModule.GetLevelEditorTedsOutlinerColumnDescription();
338 Если (WorldFilter)
340   Если (const TWeakObjectPtr<UWorld> World = WorldFilter->GetRepresentingWorld(); World.IsValid())
342     Если (const ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); SourceControlModule.IsEnabled())
344       Если (!World->PersistentLevel->IsUsingExternalActors())
346         Объявляет — FTedsOutlinerColumnParams& SourceControlColumn = ColumnDescription.FindOrAddColumnParams(FTypedElementPackageReference::StaticStruct());
347         Записывает в SourceControlColumn.InitialVisibility значение ESceneOutlinerColumnVisibility::Invisible
350     Если (!World->IsPartitionedWorld())
352       Объявляет — FTedsOutlinerColumnParams& UnsavedColumn = ColumnDescription.FindOrAddColumnParams(FTedsPrimaryPackageObjectTag::StaticStruct());
353       Записывает в UnsavedColumn.InitialVisibility значение ESceneOutlinerColumnVisibility::Invisible
358 Возвращает ColumnDescription
```

<a id="sym-238427"></a>

## FTedsSceneOutlinerWidgetConstructor::GetFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 361 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

AST · строки 361–381

```
363 Объявляет — using namespace UE::Editor::Outliner;
365 Если (WorldFilter)
367   Вызывает Filters.Add(WorldFilter)
370 Если (DataStorage)
372   Если (const UTedsOutlinerWidgetFactory* Factory = DataStorage->FindFactory<UTedsOutlinerWidgetFactory>())
374     Вызывает Factory->CallExternalFilterProviders(Filters, DataStorage)
378 Вызывает AddFavoriteFilters(DataStorage, Filters)
379 Вызывает AddAlertFilters(DataStorage, Filters)
380 Вызывает AddSCCFilters(DataStorage, Filters)
```

<a id="sym-238428"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 383 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TMap<FName,TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

AST · строки 383–571

```
385 Объявляет — using namespace UE::Editor::Outliner;
387 Объявляет — auto IsLevelALevelInstance = [](const FTypedElementLevelColumn& LevelColumn, const FTypedElementWorldColumn& WorldColumn) { if (const ULevel* Level = LevelColumn.Level.Get()) { if (const UWorld* World = WorldColumn.World.Get()) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>()) { const ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetOwningLevelInstance(Level); return LevelInstance != nullptr; } } } return false; };
405 Объявляет — const FName HideTemporaryName = TEXT("HideTemporary");
406 Вызывает Filters.Add(HideTemporaryName, MakeShared<FTedsOutlinerFilter>( HideTemporaryName, LOCTEXT("ToggleHideTemporaryObjects", "Hide Temporary Objects"), LOCTEXT("ToggleHideTemporaryObjectsToolTip", "When enabled, hides temporary/run-time objects."), NAME_None, nullptr, [DataStorage, IsLevelALevelInstance](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn) { if (DataStorage) { if (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow())) { if (const UObject* Object = ObjectColumn->Object.Get()) { if (Object->HasAnyFlags(RF_Transient)) { if (Context.CurrentTableHasColumns<FPieObjectTag>()) { return true; } if (const FTypedElementLevelColumn* LevelColumn = DataStorage->GetColumn<FTypedElementLevelColumn>(Context.GetCurrentRow())) { return IsLevelALevelInstance(*LevelColumn, WorldColumn); } return false; } } } } return true; }))
441 Объявляет — const FName HideLevelInstanceContentName = TEXT("HideLevelInstanceContent");
442 Вызывает Filters.Add(HideLevelInstanceContentName, MakeShared<FTedsOutlinerFilter>( HideLevelInstanceContentName, LOCTEXT("ToggleHideLevelInstanceContent", "Hide Level Instance Content"), LOCTEXT("ToggleHideLevelInstancesToolTip", "When enabled, hides all level instance content."), NAME_None, nullptr, [DataStorage, IsLevelALevelInstance](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn) { if (DataStorage) { if (const FTypedElementLevelColumn* LevelColumn = DataStorage->GetColumn<FTypedElementLevelColumn>(Context.GetCurrentRow())) { return !IsLevelALevelInstance(*LevelColumn, WorldColumn); } if (const FFolderCompatibilityColumn* FolderColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(Context.GetCurrentRow())) { const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(FolderColumn->Folder.GetRootObjectPtr()); return LevelInstance == nullptr; } } return true; }))
467 Объявляет — const FName ShowOnlySelectedName = TEXT("ShowOnlySelected");
468 Вызывает Filters.Add(ShowOnlySelectedName, MakeShared<FTedsOutlinerFilter>( ShowOnlySelectedName, LOCTEXT("ToggleShowOnlySelected", "Only Selected"), LOCTEXT("ToggleShowOnlySelectedToolTip", "When enabled, only displays objects that are currently selected."), NAME_None, nullptr, DataStorage->RegisterQuery( Select() .Where() .All<FTypedElementSelectionColumn>() .Compile()) ))
482 Объявляет — const FName ShowOnlyCurrentLevelName = TEXT("ShowOnlyCurrentLevel");
483 Вызывает Filters.Add(ShowOnlyCurrentLevelName, MakeShared<FTedsOutlinerFilter>( ShowOnlyCurrentLevelName, LOCTEXT("ToggleShowOnlyCurrentLevel", "Only in Current Level"), LOCTEXT("ToggleShowOnlyCurrentLevelToolTip", "When enabled, only shows objects that are in the Current Level."), NAME_None, nullptr, [DataStorage](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { if (DataStorage) { if (Context.CurrentTableHasColumns<FEditorDataStorageLevelTag>()) { if (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow())) { if (UObject* Object = ObjectColumn->Object.Get()) { if (const ULevel* Level = Cast<ULevel>(Object)) { return Level->IsCurrentLevel(); } } } } if (const FTypedElementLevelColumn* LevelColumn = DataStorage->GetColumn<FTypedElementLevelColumn>(Context.GetCurrentRow())) { if (const ULevel* Level = LevelColumn->Level.Get()) { return Level->IsCurrentLevel(); } } } return false; }))
519 Объявляет — const FName ShowOnlyInCurrentDataLayerName = TEXT("ShowOnlyInCurrentDataLayer");
520 Вызывает Filters.Add(ShowOnlyInCurrentDataLayerName, MakeShared<FTedsSceneOutlinerCurrentDataLayerFilter>(ShowOnlyInCurrentDataLayerName))
523 Объявляет — const FName ShowOnlyInCurrentContentBundleName = TEXT("ShowOnlyInCurrentContentBundle");
524 Вызывает Filters.Add(ShowOnlyInCurrentContentBundleName, MakeShared<FTedsSceneOutlinerCurrentContentBundleFilter>(ShowOnlyInCurrentContentBundleName))
527 Объявляет — const FName HideComponentsFilterName = TEXT("HideComponentsFilter");
528 Вызывает Filters.Add(HideComponentsFilterName, MakeShared<FTedsOutlinerFilter>( HideComponentsFilterName, LOCTEXT("ToggleHideActorComponents", "Hide Actor Components"), LOCTEXT("ToggleHideActorComponentsToolTip", "When enabled, hides components belonging to actors."), NAME_None, nullptr, DataStorage->RegisterQuery( Select() .Where() .None<FActorComponentTypeTag>() .Compile()), true, true ))
544 Объявляет — const FName HideUnloadedActorsFilterName = TEXT("HideUnloadedActorsFilter");
545 Вызывает Filters.Add(HideUnloadedActorsFilterName, MakeShared<FTedsOutlinerFilter>( HideUnloadedActorsFilterName, LOCTEXT("ToggleHideUnloadedActors", "Hide Unloaded Actors"), LOCTEXT("ToggleHideUnloadedActorsToolTip", "When enabled, hides all unloaded world partition actors."), NAME_None, nullptr, [](TConstQueryContext<CurrentTableInfo> Context) { return !Context.CurrentTableHasColumns<FActorDescTag>(); }))
557 Объявляет — const FName HideEmptyFoldersFilterName = TEXT("HideEmptyFoldersFilter");
558 Объявляет — const FHierarchyHandle Hierarchy = DataStorage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
559 Объявляет — const UScriptStruct* FolderParentTag = DataStorage->GetParentTagType(Hierarchy);
561 Вызывает Filters.Add(HideEmptyFoldersFilterName, MakeShared<FTedsOutlinerFilter>( HideEmptyFoldersFilterName, LOCTEXT("ToggleHideEmptyFolders", "Hide Empty Folders"), LOCTEXT("ToggleHideEmptyFoldersToolTip", "When enabled, hides all empty folders."), NAME_None, nullptr, [FolderParentTag](TConstQueryContext<CurrentTableInfo> Context) { return !Context.CurrentTableHasColumns<FFolderCompatibilityColumn>() || Context.CurrentTableHasColumns({FolderParentTag}); }))
```

<a id="sym-238429"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 388 · function

```
FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0502(const FTypedElementLevelColumn& LevelColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 388–402

```
387 Захват лямбды — []
389 Если (const ULevel* Level = LevelColumn.Level.Get())
391   Если (const UWorld* World = WorldColumn.World.Get())
393     Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>())
395       Объявляет — const ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetOwningLevelInstance(Level);
396       Возвращает LevelInstance != nullptr
401 Возвращает false
```

<a id="sym-238430"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 413 · function

```
FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0602(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 413–438

```
412 Захват лямбды — [DataStorage, IsLevelALevelInstance]
414 Если (DataStorage)
416   Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow()))
418     Если (const UObject* Object = ObjectColumn->Object.Get())
420       Если (Object->HasAnyFlags(RF_Transient))
422         Если (Context.CurrentTableHasColumns<FPieObjectTag>())
424           Возвращает true
427         Если (const FTypedElementLevelColumn* LevelColumn = DataStorage->GetColumn<FTypedElementLevelColumn>(Context.GetCurrentRow()))
429           Возвращает IsLevelALevelInstance(*LevelColumn, WorldColumn)
432         Возвращает false
437 Возвращает true
```

<a id="sym-238431"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 449 · function

```
FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0702(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 449–464

```
448 Захват лямбды — [DataStorage, IsLevelALevelInstance]
450 Если (DataStorage)
452   Если (const FTypedElementLevelColumn* LevelColumn = DataStorage->GetColumn<FTypedElementLevelColumn>(Context.GetCurrentRow()))
454     Возвращает !IsLevelALevelInstance(*LevelColumn, WorldColumn)
456   Если (const FFolderCompatibilityColumn* FolderColumn = DataStorage->GetColumn<FFolderCompatibilityColumn>(Context.GetCurrentRow()))
458     Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(FolderColumn->Folder.GetRootObjectPtr());
459     Возвращает LevelInstance == nullptr
463 Возвращает true
```

<a id="sym-238432"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 490 · function

```
FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0802(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context)
```

Лямбда AST · строки 490–516

```
489 Захват лямбды — [DataStorage]
491 Если (DataStorage)
493   Если (Context.CurrentTableHasColumns<FEditorDataStorageLevelTag>())
495     Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow()))
497       Если (UObject* Object = ObjectColumn->Object.Get())
499         Если (const ULevel* Level = Cast<ULevel>(Object))
501           Возвращает Level->IsCurrentLevel()
506   Если (const FTypedElementLevelColumn* LevelColumn = DataStorage->GetColumn<FTypedElementLevelColumn>(Context.GetCurrentRow()))
508     Если (const ULevel* Level = LevelColumn->Level.Get())
510       Возвращает Level->IsCurrentLevel()
515 Возвращает false
```

<a id="sym-238433"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 552 · function

```
FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0902(TConstQueryContext<CurrentTableInfo> Context)
```

Лямбда AST · строки 552–554

```
551 Захват лямбды — []
553 Возвращает !Context.CurrentTableHasColumns<FActorDescTag>()
```

<a id="sym-238434"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 568 · function

```
FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters::__anone137c4ad0a02(TConstQueryContext<CurrentTableInfo> Context)
```

Лямбда AST · строки 568–570

```
567 Захват лямбды — [FolderParentTag]
569 Возвращает !Context.CurrentTableHasColumns<FFolderCompatibilityColumn>() || Context.CurrentTableHasColumns({FolderParentTag})
```

<a id="sym-238435"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 573 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

AST · строки 573–659

```
575 Объявляет — TSharedPtr<UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter> LocalWorldFilter = WorldFilter;
577 Записывает в OutlinerParams.OnInitializeViewMenuExtender значение UE::Editor::Outliner::FOnExtendViewMenu::CreateLambda([LocalWorldFilter](TSharedPtr<FExtender> Extender) { Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([LocalWorldFilter](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World")); auto SetUserChosenWorld = [LocalWorldFilter](const TWeakObjectPtr<UWorld>& InWorld) { if (LocalWorldFilter) { LocalWorldFilter->SetUserChosenWorld(InWorld); } }; auto IsCurrentUserChosenWorld = [LocalWorldFilter](const TWeakObjectPtr<UWorld>& InWorld) { if (LocalWorldFilter) { const TWeakObjectPtr<UWorld> UserChosenWorld = LocalWorldFilter->GetUserChosenWorld(); return (UserChosenWorld == InWorld) || (InWorld.IsExplicitlyNull() && !UserChosenWorld.IsValid()); } return false; }; MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateLambda([SetUserChosenWorld, IsCurrentUserChosenWorld](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("Worlds", LOCTEXT("WorldsHeading", "Worlds")); { MenuBuilder.AddMenuEntry( LOCTEXT("AutoWorld", "Auto"), LOCTEXT("AutoWorldToolTip", "Automatically pick the world to display based on context."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld]() { SetUserChosenWorld(TWeakObjectPtr<UWorld>()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld]() { return IsCurrentUserChosenWorld(TWeakObjectPtr<UWorld>()); }) ), NAME_None, EUserInterfaceActionType::RadioButton ); for (const FWorldContext& Context : GEngine->GetWorldContexts()) { UWorld* World = Context.World(); if (World && (World->WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Editor)) { MenuBuilder.AddMenuEntry( SceneOutliner::GetWorldDescription(World), LOCTEXT("ChooseWorldToolTip", "Display actors for this world."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld, World]() { SetUserChosenWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld, World]() { return IsCurrentUserChosenWorld(World); })), NAME_None, EUserInterfaceActionType::RadioButton ); } } } MenuBuilder.EndSection(); })); MenuBuilder.EndSection(); })); })
```

<a id="sym-238436"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 579 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02(TSharedPtr<FExtender> Extender)
```

Лямбда AST · строки 579–658

```
578 Захват лямбды — [LocalWorldFilter]
580 Вызывает Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([LocalWorldFilter](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World")); auto SetUserChosenWorld = [LocalWorldFilter](const TWeakObjectPtr<UWorld>& InWorld) { if (LocalWorldFilter) { LocalWorldFilter->SetUserChosenWorld(InWorld); } }; auto IsCurrentUserChosenWorld = [LocalWorldFilter](const TWeakObjectPtr<UWorld>& InWorld) { if (LocalWorldFilter) { const TWeakObjectPtr<UWorld> UserChosenWorld = LocalWorldFilter->GetUserChosenWorld(); return (UserChosenWorld == InWorld) || (InWorld.IsExplicitlyNull() && !UserChosenWorld.IsValid()); } return false; }; MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateLambda([SetUserChosenWorld, IsCurrentUserChosenWorld](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("Worlds", LOCTEXT("WorldsHeading", "Worlds")); { MenuBuilder.AddMenuEntry( LOCTEXT("AutoWorld", "Auto"), LOCTEXT("AutoWorldToolTip", "Automatically pick the world to display based on context."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld]() { SetUserChosenWorld(TWeakObjectPtr<UWorld>()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld]() { return IsCurrentUserChosenWorld(TWeakObjectPtr<UWorld>()); }) ), NAME_None, EUserInterfaceActionType::RadioButton ); for (const FWorldContext& Context : GEngine->GetWorldContexts()) { UWorld* World = Context.World(); if (World && (World->WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Editor)) { MenuBuilder.AddMenuEntry( SceneOutliner::GetWorldDescription(World), LOCTEXT("ChooseWorldToolTip", "Display actors for this world."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld, World]() { SetUserChosenWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld, World]() { return IsCurrentUserChosenWorld(World); })), NAME_None, EUserInterfaceActionType::RadioButton ); } } } MenuBuilder.EndSection(); })); MenuBuilder.EndSection(); }))
```

<a id="sym-238437"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 581 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 581–657

```
580 Захват лямбды — [LocalWorldFilter]
582 Вызывает MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World"))
584 Объявляет — auto SetUserChosenWorld = [LocalWorldFilter](const TWeakObjectPtr<UWorld>& InWorld) { if (LocalWorldFilter) { LocalWorldFilter->SetUserChosenWorld(InWorld); } };
592 Объявляет — auto IsCurrentUserChosenWorld = [LocalWorldFilter](const TWeakObjectPtr<UWorld>& InWorld) { if (LocalWorldFilter) { const TWeakObjectPtr<UWorld> UserChosenWorld = LocalWorldFilter->GetUserChosenWorld(); return (UserChosenWorld == InWorld) || (InWorld.IsExplicitlyNull() && !UserChosenWorld.IsValid()); } return false; };
602 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateLambda([SetUserChosenWorld, IsCurrentUserChosenWorld](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("Worlds", LOCTEXT("WorldsHeading", "Worlds")); { MenuBuilder.AddMenuEntry( LOCTEXT("AutoWorld", "Auto"), LOCTEXT("AutoWorldToolTip", "Automatically pick the world to display based on context."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld]() { SetUserChosenWorld(TWeakObjectPtr<UWorld>()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld]() { return IsCurrentUserChosenWorld(TWeakObjectPtr<UWorld>()); }) ), NAME_None, EUserInterfaceActionType::RadioButton ); for (const FWorldContext& Context : GEngine->GetWorldContexts()) { UWorld* World = Context.World(); if (World && (World->WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Editor)) { MenuBuilder.AddMenuEntry( SceneOutliner::GetWorldDescription(World), LOCTEXT("ChooseWorldToolTip", "Display actors for this world."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld, World]() { SetUserChosenWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld, World]() { return IsCurrentUserChosenWorld(World); })), NAME_None, EUserInterfaceActionType::RadioButton ); } } } MenuBuilder.EndSection(); }))
656 Вызывает MenuBuilder.EndSection()
```

<a id="sym-238438"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 585 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0d02(const TWeakObjectPtr<UWorld>& InWorld)
```

Лямбда AST · строки 585–590

```
584 Захват лямбды — [LocalWorldFilter]
586 Если (LocalWorldFilter)
588   Вызывает LocalWorldFilter->SetUserChosenWorld(InWorld)
```

<a id="sym-238439"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 593 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0e02(const TWeakObjectPtr<UWorld>& InWorld)
```

Лямбда AST · строки 593–600

```
592 Захват лямбды — [LocalWorldFilter]
594 Если (LocalWorldFilter)
596   Объявляет — const TWeakObjectPtr<UWorld> UserChosenWorld = LocalWorldFilter->GetUserChosenWorld();
597   Возвращает (UserChosenWorld == InWorld) || (InWorld.IsExplicitlyNull() && !UserChosenWorld.IsValid())
599 Возвращает false
```

<a id="sym-238440"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 606 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 606–654

```
605 Захват лямбды — [SetUserChosenWorld, IsCurrentUserChosenWorld]
607 Вызывает MenuBuilder.BeginSection("Worlds", LOCTEXT("WorldsHeading", "Worlds"))
609 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoWorld", "Auto"), LOCTEXT("AutoWorldToolTip", "Automatically pick the world to display based on context."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld]() { SetUserChosenWorld(TWeakObjectPtr<UWorld>()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld]() { return IsCurrentUserChosenWorld(TWeakObjectPtr<UWorld>()); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
628 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
630   Объявляет — UWorld* World = Context.World();
631   Если (World && (World->WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Editor))
633     Вызывает MenuBuilder.AddMenuEntry( SceneOutliner::GetWorldDescription(World), LOCTEXT("ChooseWorldToolTip", "Display actors for this world."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SetUserChosenWorld, World]() { SetUserChosenWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([IsCurrentUserChosenWorld, World]() { return IsCurrentUserChosenWorld(World); })), NAME_None, EUserInterfaceActionType::RadioButton )
653 Вызывает MenuBuilder.EndSection()
```

<a id="sym-238441"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 615 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1002()
```

Лямбда AST · строки 615–617

```
614 Захват лямбды — [SetUserChosenWorld]
616 Вызывает SetUserChosenWorld(TWeakObjectPtr<UWorld>())
```

<a id="sym-238442"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 620 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1102()
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [IsCurrentUserChosenWorld]
621 Возвращает IsCurrentUserChosenWorld(TWeakObjectPtr<UWorld>())
```

<a id="sym-238443"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 639 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1202()
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — [SetUserChosenWorld, World]
640 Вызывает SetUserChosenWorld(World)
```

<a id="sym-238444"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 644 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender::__anone137c4ad0b02::__anone137c4ad0c02::__anone137c4ad0f02::__anone137c4ad1302()
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [IsCurrentUserChosenWorld, World]
645 Возвращает IsCurrentUserChosenWorld(World)
```

<a id="sym-238445"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnItemDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 661 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetOnItemDoubleClick(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

AST · строки 661–743

```
663 Объявляет — using namespace UE::Editor::DataStorage;
664 Объявляет — using namespace UE::Editor::Outliner;
666 Записывает в OutlinerParams.OnItemDoubleClick значение FOnOutlinerItemDoubleClick::CreateLambda( [](ICoreProvider* Storage, RowHandle OutlinerRow, RowHandle Row) -> FReply { if (!Storage) { return FReply::Unhandled(); } // Folder double-click: toggle expansion or toggle current folder if (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row)) { if (const FTedsSceneOutlinerSettingsCacheColumn* CachedSettingsColumn = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow)) { if (const bool* CachedFolderDoubleClick = CachedSettingsColumn->CachedSettings.Find(DoubleClickTogglesCurrentFolderOption)) { if (*CachedFolderDoubleClick) { if (const FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(Row)) { if (UWorld* World = WorldColumn->World.Get()) { const FScopedTransaction Transaction(LOCTEXT("ToggleCurrentActorFolder", "Toggle Current Actor Folder")); const FFolder& Folder = FolderColumn->Folder; if (FActorFolders::Get().GetActorEditorContextFolder(*World) == Folder) { FActorFolders::Get().SetActorEditorContextFolder(*World, FFolder::GetWorldRootFolder(World)); } else { FActorFolders::Get().SetActorEditorContextFolder(*World, Folder); } } } } else { if (const FSceneOutlinerColumn* OutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRow); OutlinerColumn && OutlinerColumn->Outliner.IsValid()) { if (TSharedPtr<ISceneOutliner> Outliner = OutlinerColumn->Outliner.Pin()) { if (const FSceneOutlinerTreeItemPtr TreeItem = Outliner->GetTreeItem(Row)) { Outliner->SetItemExpansion(TreeItem, !Outliner->GetTree().IsItemExpanded(TreeItem)); } } } } } } return FReply::Handled(); } // Alt+double-click: LevelInstance enter/exit edit if (FSlateApplication::Get().GetModifierKeys().IsAltDown()) { if (const FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(Row)) { if (UObject* Object = ObjectColumn->Object.Get(); ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Object)) { if (LevelInstance->CanEnterEdit()) { LevelInstance->EnterEdit(); return FReply::Handled(); } if (LevelInstance->CanExitEdit()) { LevelInstance->ExitEdit(); return FReply::Handled(); } } } } return FReply::Unhandled(); })
```

<a id="sym-238446"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnItemDoubleClick::__anone137c4ad1402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 669 · function

```
FReply FTedsSceneOutlinerWidgetConstructor::GetOnItemDoubleClick::__anone137c4ad1402(ICoreProvider* Storage, RowHandle OutlinerRow, RowHandle Row)
```

Лямбда AST · строки 669–742

```
668 Захват лямбды — []
670 Если (!Storage)
672   Возвращает FReply::Unhandled()
676 Если (const FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row))
678   Если (const FTedsSceneOutlinerSettingsCacheColumn* CachedSettingsColumn = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow))
680     Если (const bool* CachedFolderDoubleClick = CachedSettingsColumn->CachedSettings.Find(DoubleClickTogglesCurrentFolderOption))
682       Если (*CachedFolderDoubleClick)
684         Если (const FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(Row))
686           Если (UWorld* World = WorldColumn->World.Get())
688             Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleCurrentActorFolder", "Toggle Current Actor Folder"));
689             Объявляет — const FFolder& Folder = FolderColumn->Folder;
690             Если (FActorFolders::Get().GetActorEditorContextFolder(*World) == Folder)
692               Вызывает FActorFolders::Get().SetActorEditorContextFolder(*World, FFolder::GetWorldRootFolder(World))
694             Иначе
696               Вызывает FActorFolders::Get().SetActorEditorContextFolder(*World, Folder)
701       Иначе
703         Если (const FSceneOutlinerColumn* OutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(OutlinerRow); OutlinerColumn && OutlinerColumn->Outliner.IsValid())
706           Если (TSharedPtr<ISceneOutliner> Outliner = OutlinerColumn->Outliner.Pin())
708             Если (const FSceneOutlinerTreeItemPtr TreeItem = Outliner->GetTreeItem(Row))
710               Вызывает Outliner->SetItemExpansion(TreeItem, !Outliner->GetTree().IsItemExpanded(TreeItem))
718   Возвращает FReply::Handled()
722 Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
724   Если (const FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(Row))
726     Если (UObject* Object = ObjectColumn->Object.Get(); ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Object))
728       Если (LevelInstance->CanEnterEdit())
730         Вызывает LevelInstance->EnterEdit()
731         Возвращает FReply::Handled()
733       Если (LevelInstance->CanExitEdit())
735         Вызывает LevelInstance->ExitEdit()
736         Возвращает FReply::Handled()
741 Возвращает FReply::Unhandled()
```

<a id="sym-238447"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCanPopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 745 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetOnCanPopulate(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

AST · строки 745–774

```
747 Объявляет — using namespace UE::Editor::DataStorage;
748 Объявляет — using namespace UE::Editor::Outliner;
750 Записывает в OutlinerParams.OnCanPopulate значение FOnCanPopulate::CreateLambda( [](ICoreProvider* Storage, RowHandle OutlinerRow) { if (Storage) { if (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow)) { if (const bool* bUpdateInPIE = SettingsCache->CachedSettings.Find(UpdateInPIEOption); bUpdateInPIE && !*bUpdateInPIE) { if (const FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(OutlinerRow)) { if (const UWorld* World = WorldColumn->World.Get()) { if (const UGameViewportClient* GameViewport = World->GetGameViewport()) { return !GameViewport->Viewport || !GameViewport->Viewport->HasFocus(); } } } } } } return true; })
```

<a id="sym-238448"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCanPopulate::__anone137c4ad1502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 752 · function

```
FTedsSceneOutlinerWidgetConstructor::GetOnCanPopulate::__anone137c4ad1502(ICoreProvider* Storage, RowHandle OutlinerRow)
```

Лямбда AST · строки 752–773

```
751 Захват лямбды — []
753 Если (Storage)
755   Если (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow))
757     Если (const bool* bUpdateInPIE = SettingsCache->CachedSettings.Find(UpdateInPIEOption); bUpdateInPIE && !*bUpdateInPIE)
759       Если (const FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(OutlinerRow))
761         Если (const UWorld* World = WorldColumn->World.Get())
763           Если (const UGameViewportClient* GameViewport = World->GetGameViewport())
765             Возвращает !GameViewport->Viewport || !GameViewport->Viewport->HasFocus()
772 Возвращает true
```

<a id="sym-238449"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 776 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 776–837

```
778 Объявляет — using namespace UE::Editor::Outliner;
780 Записывает в OutlinerParams.OnExtendOptionsMenu значение FOnExtendOptionsMenu::CreateLambda( [OutlinerId = TabIdentifier, Storage = DataStorage](FMenuBuilder& MenuBuilder) { const RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, FMapKeyView(OutlinerId)); MenuBuilder.AddMenuEntry( LOCTEXT("FolderDoubleClickToggleCurrentFolderLabel", "Double Click toggles Current Folder"), LOCTEXT("FolderDoubleClickToggleCurrentFolderTooltip", "When enabled, double clicking on a folder will toggle its Current Folder state instead of its expansion."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OutlinerId, OutlinerRow, Storage]() { ToggleAndSaveOption(Storage, OutlinerRow, OutlinerId, DoubleClickTogglesCurrentFolderOption); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Storage, OutlinerRow]() { if (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow)) { const bool* bDoubleClickFolderOption = SettingsCache->CachedSettings.Find(DoubleClickTogglesCurrentFolderOption); return bDoubleClickFolderOption && *bDoubleClickFolderOption; } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuEntry( LOCTEXT("ShouldUpdateContentWhileInPIEFocusedLabel", "Update In PIE"), LOCTEXT("ShouldUpdateContentWhileInPIEFocusedTooltip", "When enabled, the Outliner will update in PIE."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OutlinerId, OutlinerRow, Storage]() { ToggleAndSaveOption(Storage, OutlinerRow, OutlinerId, UpdateInPIEOption); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Storage, OutlinerRow]() { if (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow)) { const bool* bUpdateInPIEOption = SettingsCache->CachedSettings.Find(UpdateInPIEOption); return bUpdateInPIEOption && *bUpdateInPIEOption; } return true; }), FIsActionButtonVisible::CreateLambda([]() { const IWorldPartitionEditorModule* WorldPartitionModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionModule ? !WorldPartitionModule->GetDisablePIE() : true; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); })
```

<a id="sym-238450"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 782 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 782–836

```
781 Захват лямбды — [OutlinerId = TabIdentifier, Storage = DataStorage]
783 Объявляет — const RowHandle OutlinerRow = Storage->LookupMappedRow(MappingDomain, FMapKeyView(OutlinerId));
784 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FolderDoubleClickToggleCurrentFolderLabel", "Double Click toggles Current Folder"), LOCTEXT("FolderDoubleClickToggleCurrentFolderTooltip", "When enabled, double clicking on a folder will toggle its Current Folder state instead of its expansion."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OutlinerId, OutlinerRow, Storage]() { ToggleAndSaveOption(Storage, OutlinerRow, OutlinerId, DoubleClickTogglesCurrentFolderOption); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Storage, OutlinerRow]() { if (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow)) { const bool* bDoubleClickFolderOption = SettingsCache->CachedSettings.Find(DoubleClickTogglesCurrentFolderOption); return bDoubleClickFolderOption && *bDoubleClickFolderOption; } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
808 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShouldUpdateContentWhileInPIEFocusedLabel", "Update In PIE"), LOCTEXT("ShouldUpdateContentWhileInPIEFocusedTooltip", "When enabled, the Outliner will update in PIE."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OutlinerId, OutlinerRow, Storage]() { ToggleAndSaveOption(Storage, OutlinerRow, OutlinerId, UpdateInPIEOption); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Storage, OutlinerRow]() { if (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow)) { const bool* bUpdateInPIEOption = SettingsCache->CachedSettings.Find(UpdateInPIEOption); return bUpdateInPIEOption && *bUpdateInPIEOption; } return true; }), FIsActionButtonVisible::CreateLambda([]() { const IWorldPartitionEditorModule* WorldPartitionModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionModule ? !WorldPartitionModule->GetDisablePIE() : true; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-238451"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 790 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1702()
```

Лямбда AST · строки 790–792

```
789 Захват лямбды — [OutlinerId, OutlinerRow, Storage]
791 Вызывает ToggleAndSaveOption(Storage, OutlinerRow, OutlinerId, DoubleClickTogglesCurrentFolderOption)
```

<a id="sym-238452"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 795 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1802()
```

Лямбда AST · строки 795–802

```
794 Захват лямбды — [Storage, OutlinerRow]
796 Если (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow))
798   Объявляет — const bool* bDoubleClickFolderOption = SettingsCache->CachedSettings.Find(DoubleClickTogglesCurrentFolderOption);
799   Возвращает bDoubleClickFolderOption && *bDoubleClickFolderOption
801 Возвращает false
```

<a id="sym-238453"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 814 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1902()
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [OutlinerId, OutlinerRow, Storage]
815 Вызывает ToggleAndSaveOption(Storage, OutlinerRow, OutlinerId, UpdateInPIEOption)
```

<a id="sym-238454"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 819 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1a02()
```

Лямбда AST · строки 819–826

```
818 Захват лямбды — [Storage, OutlinerRow]
820 Если (const FTedsSceneOutlinerSettingsCacheColumn* SettingsCache = Storage->GetColumn<FTedsSceneOutlinerSettingsCacheColumn>(OutlinerRow))
822   Объявляет — const bool* bUpdateInPIEOption = SettingsCache->CachedSettings.Find(UpdateInPIEOption);
823   Возвращает bUpdateInPIEOption && *bUpdateInPIEOption
825 Возвращает true
```

<a id="sym-238455"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 828 · function

```
FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender::__anone137c4ad1602::__anone137c4ad1b02()
```

Лямбда AST · строки 828–831

```
827 Захват лямбды — []
829 Объявляет — const IWorldPartitionEditorModule* WorldPartitionModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
830 Возвращает WorldPartitionModule ? !WorldPartitionModule->GetDisablePIE() : true
```

<a id="sym-238456"></a>

## FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 839 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

AST · строки 839–889

```
841 Объявляет — using namespace UE::Editor::DataStorage;
843 Записывает в OutlinerParams.ExpansionStateBridge.SetExpansionState значение ([](RowHandle Row, bool bIsExpanded) { if (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)) { FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row); FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(Row); // Currently only folders handle expansion state via TEDS if (FolderColumn && WorldColumn && WorldColumn->World.IsValid()) { // Since folders are eventually going to use TEDS as the source of truth, we don't need sync procesors and tags. Just directly // set the value via the API for now and eventually we can just directly add/remove the tag FActorFolders::Get().SetIsFolderExpanded(*WorldColumn->World.Get(), FolderColumn->Folder, bIsExpanded); } } })
859 Записывает в OutlinerParams.ExpansionStateBridge.GetExpansionState значение ([](RowHandle Row) -> bool { if (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)) { // Folders can directly check FExpandedInUITag right now if (Storage->HasColumns<FFolderCompatibilityColumn>(Row)) { return Storage->HasColumns<FExpandedInUITag>(Row); } // Actor have to check their default expansion state in the AActor class else if (Storage->HasColumns<FTypedElementActorTag>(Row)) { if (FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(Row)) { if (AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { return Actor->bDefaultOutlinerExpansionState; } } } // Unloaded actors are collapsed by default else if (Storage->HasColumns<FActorDescTag>(Row)) { return false; } } // All other types are treated as expanded by default return true; })
```

<a id="sym-238457"></a>

## FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge::__anone137c4ad1c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 844 · function

```
FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge::__anone137c4ad1c02(RowHandle Row, bool bIsExpanded)
```

Лямбда AST · строки 844–857

```
843 Захват лямбды — []
845 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
847   Объявляет — FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(Row);
848   Объявляет — FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(Row);
850   Если (FolderColumn && WorldColumn && WorldColumn->World.IsValid())
854     Вызывает FActorFolders::Get().SetIsFolderExpanded(*WorldColumn->World.Get(), FolderColumn->Folder, bIsExpanded)
```

<a id="sym-238458"></a>

## FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge::__anone137c4ad1d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 860 · function

```
bool FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge::__anone137c4ad1d02(RowHandle Row)
```

Лямбда AST · строки 860–888

```
859 Захват лямбды — []
861 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
864   Если (Storage->HasColumns<FFolderCompatibilityColumn>(Row))
866     Возвращает Storage->HasColumns<FExpandedInUITag>(Row)
869   Иначе
869     Если (Storage->HasColumns<FTypedElementActorTag>(Row))
871       Если (FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(Row))
873         Если (AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
875           Возвращает Actor->bDefaultOutlinerExpansionState
880     Иначе
880       Если (Storage->HasColumns<FActorDescTag>(Row))
882         Возвращает false
887 Возвращает true
```

<a id="sym-238459"></a>

## FTedsSceneOutlinerWidgetConstructor::GetAdditionalObserverQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 891 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetAdditionalObserverQueries(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

AST · строки 891–912

```
893 Объявляет — using namespace UE::Editor::DataStorage;
895 Объявляет — FQueryDescription OnAddObserver(GetBaseOutlinerQuery());
896 Записывает в OnAddObserver.Callback.Name значение TEXT("Hide row from Outliner on FHideRowFromUITag addition")
897 Записывает в OnAddObserver.Callback.Type значение EQueryCallbackType::ObserveAdd
898 Записывает в OnAddObserver.Callback.ExecutionMode значение EExecutionMode::GameThread
899 Записывает в OnAddObserver.Callback.MonitoredType значение FHideRowFromUITag::StaticStruct()
902 Записывает в OutlinerParams.RemoveObserverQuery значение MoveTemp(OnAddObserver)
904 Объявляет — FQueryDescription OnRemoveObserver(GetBaseOutlinerQuery());
905 Записывает в OnRemoveObserver.Callback.Name значение TEXT("Show row in Outliner on FHideRowFromUITag removal")
906 Записывает в OnRemoveObserver.Callback.Type значение EQueryCallbackType::ObserveRemove
907 Записывает в OnRemoveObserver.Callback.ExecutionMode значение EExecutionMode::GameThread
908 Записывает в OnRemoveObserver.Callback.MonitoredType значение FHideRowFromUITag::StaticStruct()
911 Записывает в OutlinerParams.AddObserverQuery значение MoveTemp(OnRemoveObserver)
```

<a id="sym-238460"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 914 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 914–991

```
916 Объявляет — using namespace UE::Editor::DataStorage;
917 Объявляет — using namespace UE::Editor::Outliner;
919 Записывает в OutlinerParams.OnCustomAddToToolbar значение FOnCustomAddToToolbar::CreateLambda( [DataStorage](TSharedPtr<SHorizontalBox> Toolbar, RowHandle OutlinerRow) { Toolbar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("CreateFolderToolTip", "Create a new folder containing the current selection")) .OnClicked(FOnClicked::CreateLambda([DataStorage, OutlinerRow]() -> FReply { if (!DataStorage) { return FReply::Handled(); } const FSceneOutlinerColumn* OutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(OutlinerRow); const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(OutlinerRow); if (!OutlinerColumn || !WorldColumn) { return FReply::Handled(); } TSharedPtr<SSceneOutliner> Outliner = StaticCastSharedPtr<SSceneOutliner>(OutlinerColumn->Outliner.Pin()); UWorld* World = WorldColumn->World.Get(); if (!Outliner.IsValid() || !World) { return FReply::Handled(); } // Snapshot folder rows in the current selection so they can be moved under the new folder. const TArray<FSceneOutlinerTreeItemPtr> SelectedItems = Outliner->GetTree().GetSelectedItems(); TArray<FFolder> PreviouslySelectedFolders; for (const FSceneOutlinerTreeItemPtr& Item : SelectedItems) { if (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>()) { if (const FFolderCompatibilityColumn* FolderCol = DataStorage->GetColumn<FFolderCompatibilityColumn>(TedsItem->GetRowHandle())) { if (!FolderCol->Folder.IsNone()) { PreviouslySelectedFolders.Add(FolderCol->Folder); } } } } const FFolder NewFolder = Helpers::CreateFolderForSelection(*DataStorage, *Outliner, *World, SelectedItems); if (!NewFolder.IsNone() && !PreviouslySelectedFolders.IsEmpty()) { for (const FFolder& SelectedFolder : PreviouslySelectedFolders) { if (SelectedFolder.GetRootObject() == NewFolder.GetRootObject()) { const FFolder NewPath = FActorFolders::Get().GetFolderName(*World, NewFolder, SelectedFolder.GetLeafName()); FActorFolders::Get().RenameFolderInWorld(*World, SelectedFolder, NewPath); } } } return FReply::Handled(); })) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("SceneOutliner.NewFolderIcon")) ] ]; })
```

<a id="sym-238461"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar::__anone137c4ad1e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 921 · function

```
FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar::__anone137c4ad1e02(TSharedPtr<SHorizontalBox> Toolbar, RowHandle OutlinerRow)
```

Лямбда AST · строки 921–990

```
920 Захват лямбды — [DataStorage]
922 Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("CreateFolderToolTip", "Create a new folder containing the current selection")) .OnClicked(FOnClicked::CreateLambda([DataStorage, OutlinerRow]() -> FReply { if (!DataStorage) { return FReply::Handled(); } const FSceneOutlinerColumn* OutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(OutlinerRow); const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(OutlinerRow); if (!OutlinerColumn || !WorldColumn) { return FReply::Handled(); } TSharedPtr<SSceneOutliner> Outliner = StaticCastSharedPtr<SSceneOutliner>(OutlinerColumn->Outliner.Pin()); UWorld* World = WorldColumn->World.Get(); if (!Outliner.IsValid() || !World) { return FReply::Handled(); } // Snapshot folder rows in the current selection so they can be moved under the new folder. const TArray<FSceneOutlinerTreeItemPtr> SelectedItems = Outliner->GetTree().GetSelectedItems(); TArray<FFolder> PreviouslySelectedFolders; for (const FSceneOutlinerTreeItemPtr& Item : SelectedItems) { if (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>()) { if (const FFolderCompatibilityColumn* FolderCol = DataStorage->GetColumn<FFolderCompatibilityColumn>(TedsItem->GetRowHandle())) { if (!FolderCol->Folder.IsNone()) { PreviouslySelectedFolders.Add(FolderCol->Folder); } } } } const FFolder NewFolder = Helpers::CreateFolderForSelection(*DataStorage, *Outliner, *World, SelectedItems); if (!NewFolder.IsNone() && !PreviouslySelectedFolders.IsEmpty()) { for (const FFolder& SelectedFolder : PreviouslySelectedFolders) { if (SelectedFolder.GetRootObject() == NewFolder.GetRootObject()) { const FFolder NewPath = FActorFolders::Get().GetFolderName(*World, NewFolder, SelectedFolder.GetLeafName()); FActorFolders::Get().RenameFolderInWorld(*World, SelectedFolder, NewPath); } } } return FReply::Handled(); })) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("SceneOutliner.NewFolderIcon")) ] ]
```

<a id="sym-238462"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar::__anone137c4ad1e02::__anone137c4ad1f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 931 · function

```
FReply FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar::__anone137c4ad1e02::__anone137c4ad1f02()
```

Лямбда AST · строки 931–983

```
930 Захват лямбды — [DataStorage, OutlinerRow]
932 Если (!DataStorage)
934   Возвращает FReply::Handled()
937 Объявляет — const FSceneOutlinerColumn* OutlinerColumn = DataStorage->GetColumn<FSceneOutlinerColumn>(OutlinerRow);
938 Объявляет — const FTypedElementWorldColumn* WorldColumn = DataStorage->GetColumn<FTypedElementWorldColumn>(OutlinerRow);
939 Если (!OutlinerColumn || !WorldColumn)
941   Возвращает FReply::Handled()
944 Объявляет — TSharedPtr<SSceneOutliner> Outliner = StaticCastSharedPtr<SSceneOutliner>(OutlinerColumn->Outliner.Pin());
945 Объявляет — UWorld* World = WorldColumn->World.Get();
946 Если (!Outliner.IsValid() || !World)
948   Возвращает FReply::Handled()
952 Объявляет — const TArray<FSceneOutlinerTreeItemPtr> SelectedItems = Outliner->GetTree().GetSelectedItems();
953 Объявляет — TArray<FFolder> PreviouslySelectedFolders;
954 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
956   Если (const FTedsOutlinerTreeItem* TedsItem = Item->CastTo<FTedsOutlinerTreeItem>())
958     Если (const FFolderCompatibilityColumn* FolderCol = DataStorage->GetColumn<FFolderCompatibilityColumn>(TedsItem->GetRowHandle()))
960       Если (!FolderCol->Folder.IsNone())
962         Вызывает PreviouslySelectedFolders.Add(FolderCol->Folder)
968 Объявляет — const FFolder NewFolder = Helpers::CreateFolderForSelection(*DataStorage, *Outliner, *World, SelectedItems);
970 Если (!NewFolder.IsNone() && !PreviouslySelectedFolders.IsEmpty())
972   Перебор — for (const FFolder& SelectedFolder : PreviouslySelectedFolders)
974     Если (SelectedFolder.GetRootObject() == NewFolder.GetRootObject())
976       Объявляет — const FFolder NewPath = FActorFolders::Get().GetFolderName(*World, NewFolder, SelectedFolder.GetLeafName());
977       Вызывает FActorFolders::Get().RenameFolderInWorld(*World, SelectedFolder, NewPath)
982 Возвращает FReply::Handled()
```

<a id="sym-238463"></a>

## FTedsSceneOutlinerWidgetConstructor::ShowRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 994 · function

```
bool FTedsSceneOutlinerWidgetConstructor::ShowRowHandleColumn() const
```

AST · строки 994–997

```
996 Возвращает bShowTedsOutlinerRowHandles
```

<a id="sym-238464"></a>

## FTedsSceneOutlinerWidgetConstructor::ForceShowParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 999 · function

```
bool FTedsSceneOutlinerWidgetConstructor::ForceShowParents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 999–1002

```
1001 Возвращает true
```

<a id="sym-238465"></a>

## FTedsSceneOutlinerWidgetConstructor::UseDefaultObservers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1004 · function

```
bool FTedsSceneOutlinerWidgetConstructor::UseDefaultObservers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1004–1007

```
1006 Возвращает true
```

<a id="sym-238466"></a>

## FTedsSceneOutlinerWidgetConstructor::ShowViewButton

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1009 · function

```
bool FTedsSceneOutlinerWidgetConstructor::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1009–1012

```
1011 Возвращает true
```

<a id="sym-238467"></a>

## FTedsSceneOutlinerWidgetConstructor::GetHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1014 · function

```
TSharedPtr<UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface> FTedsSceneOutlinerWidgetConstructor::GetHierarchyData(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

AST · строки 1014–1023

```
1016 Объявляет — using namespace UE::Editor::Outliner;
1018 Объявляет — const TArray<FHierarchyHandle> Hierarchies{ DataStorage->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName) };
1022 Возвращает MakeShared<FTedsOutlinerMultiHierarchyInterface>(MakeShared<FHierarchyViewerMultiData>(*DataStorage, Hierarchies))
```

<a id="sym-238468"></a>

## FTedsSceneOutlinerWidgetConstructor::GetSelectionSet

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1025 · function

```
UTypedElementSelectionSet * FTedsSceneOutlinerWidgetConstructor::GetSelectionSet() const
```

AST · строки 1025–1033

```
1027 Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName).GetLevelEditorInstance();
1028 Если (TSharedPtr<ILevelEditor> LevelEditorPinned = LevelEditor.Pin())
1030   Возвращает LevelEditorPinned->GetMutableElementSelectionSet()
1032 Возвращает nullptr
```

<a id="sym-238469"></a>

## FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1036 · function

```
TMap<FName,TVariant<UE::Editor::DataStorage::QueryHandle,UE::Editor::DataStorage::Queries::TConstQueryFunction<bool>>> FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

AST · строки 1036–1076

```
1038 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1039 Если (DataStorage)
1041   Возвращает { { FName("UnsavedAssetsFilter"), TVariant<QueryHandle, TConstQueryFunction<bool>>( TInPlaceType<QueryHandle>(), DataStorage->RegisterQuery( Select() .Where() .All<FTedsPackageDirtyTag>() .Compile())) }, { FName("UncontrolledAssetsFilter"), TVariant<QueryHandle, TConstQueryFunction<bool>>( TInPlaceType<TConstQueryFunction<bool>>(), BuildConstQueryFunction<bool>([DataStorage](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns) { Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsUncontrolled = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsUncontrolled = SccState->bIsExternallyEdited; } } Result.Add(Row, bIsUncontrolled); }, PackageRefColumns); }) ) }, }
1075 Возвращает {}
```

<a id="sym-238470"></a>

## FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap::__anone137c4ad2002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1057 · function

```
FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap::__anone137c4ad2002()
```

Лямбда AST · строки 1057–1070

```
1055 Захват лямбды — [DataStorage]
1058 Вызывает Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsUncontrolled = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsUncontrolled = SccState->bIsExternallyEdited; } } Result.Add(Row, bIsUncontrolled); }, PackageRefColumns)
```

<a id="sym-238471"></a>

## FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap::__anone137c4ad2002::__anone137c4ad2102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1059 · function

```
FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap::__anone137c4ad2002::__anone137c4ad2102(RowHandle Row, const FTypedElementPackageReference& PackageRefColumn)
```

Лямбда AST · строки 1059–1069

```
1058 Захват лямбды — [&Result, DataStorage]
1060 Объявляет — bool bIsUncontrolled = false;
1061 Если (DataStorage)
1063   Если (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row))
1065     Записывает в bIsUncontrolled значение SccState->bIsExternallyEdited
1068 Вызывает Result.Add(Row, bIsUncontrolled)
```

<a id="sym-238472"></a>

## FTedsSceneOutlinerWidgetConstructor::GetLevelEditorSceneOutlinerInitOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1079 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetLevelEditorSceneOutlinerInitOptions(FSceneOutlinerInitializationOptions & OutInitOptions) const
```

AST · строки 1079–1086

```
1081 Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName).GetLevelEditorInstance();
1082 Если (TSharedPtr<ILevelEditor> LevelEditorPinned = LevelEditor.Pin())
1084   Вызывает LevelEditorPinned->GetSceneOutlinerInitializationOptions(TabIdentifier, OutInitOptions)
```

<a id="sym-238473"></a>

## FTedsSceneOutlinerWidgetConstructor::AddFavoriteFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1088 · function

```
void FTedsSceneOutlinerWidgetConstructor::AddFavoriteFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

AST · строки 1088–1107

```
1090 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1092 Объявляет — const TSharedRef<FFilterCategory> FavoriteFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("FavoriteFilters", "Favorites"), LOCTEXT("FavoriteFiltersTooltip", "Filter by Favorite state"));
1095 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "FilterByFavorites", LOCTEXT("FavoriteFilterDisplayName", "Favorite"), LOCTEXT("FavoriteFilterDisplayNameToolTip", "Filter by Favorites"), FName("Icons.Star"), FavoriteFiltersCategory, DataStorage->RegisterQuery( Select() .Where() .All<FFavoriteTag>() .Compile()) ))
```

<a id="sym-238474"></a>

## FTedsSceneOutlinerWidgetConstructor::AddAlertFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1109 · function

```
void FTedsSceneOutlinerWidgetConstructor::AddAlertFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

AST · строки 1109–1159

```
1111 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1113 Объявляет — const TSharedPtr<FFilterCategory> AlertFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("AlertFilterCategory", "Alerts"), LOCTEXT("AlertFilterCategoryTooltip", "Filters for items in the Outliner that have any alerts (warning or errors)"));
1117 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "Warning", LOCTEXT("WarningFilterName", "Warning"), LOCTEXT("WarningFilterTooltip", "Only show items that have a warning."), NAME_None, AlertFilterCategory, [](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTedsAlertColumn> AlertColumns) { Context.ForEachRow([&Result](RowHandle Row, const FTedsAlertColumn& AlertColumn) { Result.Add(Row, AlertColumn.AlertType == FTedsAlertColumnType::Warning); }, AlertColumns); }))
1132 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "Error", LOCTEXT("ErrorFilterName", "Error"), LOCTEXT("ErrorFilterTooltip", "Only show items that have an error."), NAME_None, AlertFilterCategory, [](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTedsAlertColumn> AlertColumns) { Context.ForEachRow([&Result](RowHandle Row, const FTedsAlertColumn& AlertColumn) { Result.Add(Row, AlertColumn.AlertType == FTedsAlertColumnType::Error); }, AlertColumns); }))
1147 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "Alert", LOCTEXT("AlertFilterName", "Any Alerts"), LOCTEXT("AlertFilterTooltip", "Only show items that have any alerts (warning or error)."), NAME_None, AlertFilterCategory, DataStorage->RegisterQuery( Select() .Where() .All<FTedsAlertColumn>() .Compile()) ))
```

<a id="sym-238475"></a>

## FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1124 · function

```
FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2202(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTedsAlertColumn> AlertColumns)
```

Лямбда AST · строки 1124–1129

```
1123 Захват лямбды — []
1125 Вызывает Context.ForEachRow([&Result](RowHandle Row, const FTedsAlertColumn& AlertColumn) { Result.Add(Row, AlertColumn.AlertType == FTedsAlertColumnType::Warning); }, AlertColumns)
```

<a id="sym-238476"></a>

## FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2202::__anone137c4ad2302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1126 · function

```
FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2202::__anone137c4ad2302(RowHandle Row, const FTedsAlertColumn& AlertColumn)
```

Лямбда AST · строки 1126–1128

```
1125 Захват лямбды — [&Result]
1127 Вызывает Result.Add(Row, AlertColumn.AlertType == FTedsAlertColumnType::Warning)
```

<a id="sym-238477"></a>

## FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1139 · function

```
FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2402(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTedsAlertColumn> AlertColumns)
```

Лямбда AST · строки 1139–1144

```
1138 Захват лямбды — []
1140 Вызывает Context.ForEachRow([&Result](RowHandle Row, const FTedsAlertColumn& AlertColumn) { Result.Add(Row, AlertColumn.AlertType == FTedsAlertColumnType::Error); }, AlertColumns)
```

<a id="sym-238478"></a>

## FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2402::__anone137c4ad2502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1141 · function

```
FTedsSceneOutlinerWidgetConstructor::AddAlertFilters::__anone137c4ad2402::__anone137c4ad2502(RowHandle Row, const FTedsAlertColumn& AlertColumn)
```

Лямбда AST · строки 1141–1143

```
1140 Захват лямбды — [&Result]
1142 Вызывает Result.Add(Row, AlertColumn.AlertType == FTedsAlertColumnType::Error)
```

<a id="sym-238479"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1161 · function

```
void FTedsSceneOutlinerWidgetConstructor::AddSCCFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

AST · строки 1161–1254

```
1163 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1166 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.RevisionControl.AutoPopulateState"));
1168 Если (!CVar || !CVar->GetBool())
1170   Завершает вызов без значения
1173 Объявляет — const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName);
1174 Если (!Storage)
1176   Завершает вызов без значения
1180 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1181 Объявляет — const TSharedPtr<FFilterCategory> SCCFilterCategory = LevelEditorModule.GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::SourceControl());
1184 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "CheckedOut", LOCTEXT("CheckedOutFilterName", "Checked Out"), LOCTEXT("CheckedOutFilterTooltip", "Only show items that you have checked out or pending for add."), NAME_None, SCCFilterCategory, BuildConstQueryFunction<bool>([DataStorage](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns) { Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsLocked = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsLocked = SccState->bIsLocked; } } Result.Add(Row, bIsLocked); }, PackageRefColumns); })))
1208 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "NotCurrent", LOCTEXT("NotCurrentFilterName", "Not at Head Revision"), LOCTEXT("NotCurrentFilterTooltip", "Only show items that have a new revision available."), NAME_None, SCCFilterCategory, BuildConstQueryFunction<bool>([DataStorage](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns) { Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsNotCurrent = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsNotCurrent = SccState->bIsNotCurrent; } } Result.Add(Row, bIsNotCurrent); }, PackageRefColumns); })))
1232 Вызывает Filters.Add(MakeShared<UE::Editor::Outliner::FTedsOutlinerFilter>( "CheckedOutByOther", LOCTEXT("CheckedOutByOthersFilterName", "Checked Out by Other"), LOCTEXT("CheckedOutByOthersFilterTooltip", "Only show items that are checked out by someone else."), NAME_None, SCCFilterCategory, BuildConstQueryFunction<bool>([DataStorage](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns) { Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsExternallyEdited = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsExternallyEdited = SccState->bIsExternallyEdited; } } Result.Add(Row, bIsExternallyEdited); }, PackageRefColumns); })))
```

<a id="sym-238480"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1192 · function

```
FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2602(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns)
```

Лямбда AST · строки 1192–1205

```
1190 Захват лямбды — [DataStorage]
1193 Вызывает Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsLocked = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsLocked = SccState->bIsLocked; } } Result.Add(Row, bIsLocked); }, PackageRefColumns)
```

<a id="sym-238481"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2602::__anone137c4ad2702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1194 · function

```
FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2602::__anone137c4ad2702(RowHandle Row, const FTypedElementPackageReference& PackageRefColumn)
```

Лямбда AST · строки 1194–1204

```
1193 Захват лямбды — [&Result, DataStorage]
1195 Объявляет — bool bIsLocked = false;
1196 Если (DataStorage)
1198   Если (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row))
1200     Записывает в bIsLocked значение SccState->bIsLocked
1203 Вызывает Result.Add(Row, bIsLocked)
```

<a id="sym-238482"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1216 · function

```
FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2802(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns)
```

Лямбда AST · строки 1216–1229

```
1214 Захват лямбды — [DataStorage]
1217 Вызывает Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsNotCurrent = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsNotCurrent = SccState->bIsNotCurrent; } } Result.Add(Row, bIsNotCurrent); }, PackageRefColumns)
```

<a id="sym-238483"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2802::__anone137c4ad2902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1218 · function

```
FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2802::__anone137c4ad2902(RowHandle Row, const FTypedElementPackageReference& PackageRefColumn)
```

Лямбда AST · строки 1218–1228

```
1217 Захват лямбды — [&Result, DataStorage]
1219 Объявляет — bool bIsNotCurrent = false;
1220 Если (DataStorage)
1222   Если (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row))
1224     Записывает в bIsNotCurrent значение SccState->bIsNotCurrent
1227 Вызывает Result.Add(Row, bIsNotCurrent)
```

<a id="sym-238484"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1240 · function

```
FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2a02(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementPackageReference> PackageRefColumns)
```

Лямбда AST · строки 1240–1253

```
1238 Захват лямбды — [DataStorage]
1241 Вызывает Context.ForEachRow([&Result, DataStorage](RowHandle Row, const FTypedElementPackageReference& PackageRefColumn) { bool bIsExternallyEdited = false; if (DataStorage) { if (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row)) { bIsExternallyEdited = SccState->bIsExternallyEdited; } } Result.Add(Row, bIsExternallyEdited); }, PackageRefColumns)
```

<a id="sym-238485"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2a02::__anone137c4ad2b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1242 · function

```
FTedsSceneOutlinerWidgetConstructor::AddSCCFilters::__anone137c4ad2a02::__anone137c4ad2b02(RowHandle Row, const FTypedElementPackageReference& PackageRefColumn)
```

Лямбда AST · строки 1242–1252

```
1241 Захват лямбды — [&Result, DataStorage]
1243 Объявляет — bool bIsExternallyEdited = false;
1244 Если (DataStorage)
1246   Если (const FSccStateColumn* SccState = DataStorage->GetColumn<FSccStateColumn>(PackageRefColumn.Row))
1248     Записывает в bIsExternallyEdited значение SccState->bIsExternallyEdited
1251 Вызывает Result.Add(Row, bIsExternallyEdited)
```

<a id="sym-238486"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::FTedsSceneOutlinerActorEditorContextSubsystemFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1256 · function

```
FTedsSceneOutlinerActorEditorContextSubsystemFilter::FTedsSceneOutlinerActorEditorContextSubsystemFilter(const FName & InFilterName,const FText InFilterDisplayName,const FText InFilterTooltip,const UE::Editor::DataStorage::Queries::TConstQueryFunction<bool> & InFilterQuery)
```

AST · строки 1256–1270

```
1258 Инициализирует — : FTedsOutlinerFilter( InFilterName, InFilterDisplayName, InFilterTooltip, NAME_None, nullptr, InFilterQuery)
1266 Объявляет — using namespace UE::Editor::DataStorage;
1268 Записывает в WorldPartitionModule значение FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor")
1269 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-238487"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::~FTedsSceneOutlinerActorEditorContextSubsystemFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1272 · function

```
FTedsSceneOutlinerActorEditorContextSubsystemFilter::~FTedsSceneOutlinerActorEditorContextSubsystemFilter()
```

AST · строки 1272–1281

```
1274 Если (OnActorEditorContextSubsystemChangedDelegate.IsValid())
1276   Если (UActorEditorContextSubsystem* ActorEditorContextSubsystem = UActorEditorContextSubsystem::Get())
1278     Вызывает ActorEditorContextSubsystem->OnActorEditorContextSubsystemChanged().Remove(OnActorEditorContextSubsystemChangedDelegate)
```

<a id="sym-238488"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::ActiveStateChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1283 · function

```
void FTedsSceneOutlinerActorEditorContextSubsystemFilter::ActiveStateChanged(bool bActive)
```

AST · строки 1283–1300

```
1285 Если (UActorEditorContextSubsystem* ActorEditorContextSubsystem = UActorEditorContextSubsystem::Get())
1287   Если (bActive)
1289     Записывает в OnActorEditorContextSubsystemChangedDelegate значение ActorEditorContextSubsystem->OnActorEditorContextSubsystemChanged() .AddRaw(this, &FTedsSceneOutlinerActorEditorContextSubsystemFilter::OnActorEditorContextSubsystemChanged)
1292   Иначе
1294     Вызывает ActorEditorContextSubsystem->OnActorEditorContextSubsystemChanged().Remove(OnActorEditorContextSubsystemChangedDelegate)
1295     Вызывает OnActorEditorContextSubsystemChangedDelegate.Reset()
1299 Вызывает FTedsOutlinerFilter::ActiveStateChanged(bActive)
```

<a id="sym-238489"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::OnActorEditorContextSubsystemChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1302 · function

```
void FTedsSceneOutlinerActorEditorContextSubsystemFilter::OnActorEditorContextSubsystemChanged() const
```

AST · строки 1302–1309

```
1304 Если (const TSharedPtr<UE::Editor::Outliner::FTedsOutlinerImpl> TedsOutlinerImplPin = TedsOutlinerImpl.Pin(); TedsOutlinerImplPin.IsValid() && WorldPartitionModule)
1307   Вызывает TedsOutlinerImplPin->FullRefresh()
```

<a id="sym-238490"></a>

## __anone137c4ad2c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1319 · function

```
__anone137c4ad2c02(UE::Editor::DataStorage::Queries::TConstQueryContext<UE::Editor::DataStorage::Queries::SingleRowInfo, UE::Editor::DataStorage::Queries::CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 1319–1364

```
1317 Захват лямбды — [this]
1320 Объявляет — using namespace UE::Editor::DataStorage;
1322 Объявляет — const AWorldDataLayers* WorldDataLayers = WorldColumn.World.IsValid() ? WorldColumn.World->GetCurrentLevel()->GetWorldDataLayers() : nullptr;
1323 Если (!DataStorage || !WorldDataLayers || WorldDataLayers->GetActorEditorContextDataLayers().IsEmpty())
1325   Возвращает true
1328 Если (Context.CurrentTableHasColumns<FWorldPartitionDataLayerColumn>())
1330   Если (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid())
1333     Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle)
1335       Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(WorldColumn.World.Get());
1336       Перебор — for (const UDataLayerInstance* const DataLayerInstance : DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray()))
1338         Если (DataLayerInstance->IsInActorEditorContext())
1340           Возвращает true
1343       Возвращает false
1347   Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow()))
1349     Если (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
1351       Перебор — for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances())
1353         Если (DataLayerInstance->IsInActorEditorContext())
1355           Возвращает true
1358       Возвращает false
1363 Возвращает false
```

<a id="sym-238491"></a>

## FTedsSceneOutlinerCurrentDataLayerFilter::FTedsSceneOutlinerCurrentDataLayerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1311 · function

```
FTedsSceneOutlinerCurrentDataLayerFilter::FTedsSceneOutlinerCurrentDataLayerFilter(const FName & InFilterName)
```

AST · строки 1311–1365

```
1312 Инициализирует — : FTedsSceneOutlinerActorEditorContextSubsystemFilter( InFilterName, LOCTEXT("ToggleShowOnlyCurrentDataLayers", "Only in any Current Data Layers"), LOCTEXT("ToggleShowOnlyCurrentDataLayersToolTip", "When enabled, only shows Actors that are in any Current Data Layers."), UE::Editor::DataStorage::Queries::BuildConstQueryFunction<bool>( [this](UE::Editor::DataStorage::Queries::TConstQueryContext<UE::Editor::DataStorage::Queries::SingleRowInfo, UE::Editor::DataStorage::Queries::CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn) { using namespace UE::Editor::DataStorage; const AWorldDataLayers* WorldDataLayers = WorldColumn.World.IsValid() ? WorldColumn.World->GetCurrentLevel()->GetWorldDataLayers() : nullptr; if (!DataStorage || !WorldDataLayers || WorldDataLayers->GetActorEditorContextDataLayers().IsEmpty()) { return true; } if (Context.CurrentTableHasColumns<FWorldPartitionDataLayerColumn>()) { if (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid()) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle) { const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(WorldColumn.World.Get()); for (const UDataLayerInstance* const DataLayerInstance : DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray())) { if (DataLayerInstance->IsInActorEditorContext()) { return true; } } return false; } } if (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow())) { if (const AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get())) { for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances()) { if (DataLayerInstance->IsInActorEditorContext()) { return true; } } return false; } } } return false; }))
1365 Пустое тело функции.
```

<a id="sym-238492"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1367 · function

```
void FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 1367–1455

```
1369 Объявляет — using namespace UE::Editor::DataStorage;
1370 Объявляет — using namespace UE::Editor::Outliner;
1372 Записывает в OutlinerParams.OnRegisterInteractiveFilters значение FOnRegisterInteractiveFilters::CreateLambda( [DataStorage](SSceneOutliner& Outliner) { using namespace UE::Editor::DataStorage::Queries; // Inside-LI rule: a row contained in a non-editing LI is non-interactive. Rows outside any LI defer to the next filter. Outliner.AddInteractiveFilter(MakeShared<TSceneOutlinerPredicateFilter<FTedsOutlinerTreeItem>>( FTedsOutlinerTreeItem::FFilterPredicate::CreateLambda([](const RowHandle) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FTedsOutlinerTreeItem::FInteractivePredicate::CreateLambda([DataStorage](const RowHandle InRow) -> bool { if (!DataStorage) { return true; } const RowHandle ContainingLevelInstanceRow = Helpers::LevelInstance::FindContainingLevelInstanceRow(DataStorage, InRow); if (ContainingLevelInstanceRow != InvalidRowHandle && !DataStorage->HasColumns<FLevelInstanceEditingColumn>(ContainingLevelInstanceRow)) { return false; } return true; }) )); static QueryHandle LevelInstanceEditingCountQuery = DataStorage->RegisterQuery( Count() .Where() .All<FLevelInstanceEditingColumn>() .Compile()); // Outside-LI rule: while a LI is being edited, a row that is not inside any LI is non-interactive unless it belongs to the edit hierarchy. Outliner.AddInteractiveFilter(MakeShared<TSceneOutlinerPredicateFilter<FTedsOutlinerTreeItem>>( FTedsOutlinerTreeItem::FFilterPredicate::CreateLambda([](const RowHandle) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FTedsOutlinerTreeItem::FInteractivePredicate::CreateLambda([DataStorage](const RowHandle InRow) -> bool { if (!DataStorage) { return true; } const FQueryResult EditingCountResult = DataStorage->RunQuery(LevelInstanceEditingCountQuery); if (EditingCountResult.Count == 0) { return true; } if (Helpers::LevelInstance::FindContainingLevelInstanceRow(DataStorage, InRow) != InvalidRowHandle) { return true; } if (DataStorage->GetColumn<FFolderCompatibilityColumn>(InRow)) { return false; } if (DataStorage->HasColumns<FTypedElementActorTag>(InRow)) { // The LI Actor should remain editable if (DataStorage->HasColumns<FLevelInstanceTag>(InRow) && DataStorage->HasColumns<FLevelInstanceEditingColumn>(InRow)) { return true; } return Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy(DataStorage, InRow); } if (DataStorage->HasColumns<FActorDescTag>(InRow)) { return false; } return true; }) )); })
```

<a id="sym-238493"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1374 · function

```
FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02(SSceneOutliner& Outliner)
```

Лямбда AST · строки 1374–1454

```
1373 Захват лямбды — [DataStorage]
1375 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1378 Вызывает Outliner.AddInteractiveFilter(MakeShared<TSceneOutlinerPredicateFilter<FTedsOutlinerTreeItem>>( FTedsOutlinerTreeItem::FFilterPredicate::CreateLambda([](const RowHandle) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FTedsOutlinerTreeItem::FInteractivePredicate::CreateLambda([DataStorage](const RowHandle InRow) -> bool { if (!DataStorage) { return true; } const RowHandle ContainingLevelInstanceRow = Helpers::LevelInstance::FindContainingLevelInstanceRow(DataStorage, InRow); if (ContainingLevelInstanceRow != InvalidRowHandle && !DataStorage->HasColumns<FLevelInstanceEditingColumn>(ContainingLevelInstanceRow)) { return false; } return true; }) ))
1402 Объявляет — static QueryHandle LevelInstanceEditingCountQuery = DataStorage->RegisterQuery( Count() .Where() .All<FLevelInstanceEditingColumn>() .Compile());
1409 Вызывает Outliner.AddInteractiveFilter(MakeShared<TSceneOutlinerPredicateFilter<FTedsOutlinerTreeItem>>( FTedsOutlinerTreeItem::FFilterPredicate::CreateLambda([](const RowHandle) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FTedsOutlinerTreeItem::FInteractivePredicate::CreateLambda([DataStorage](const RowHandle InRow) -> bool { if (!DataStorage) { return true; } const FQueryResult EditingCountResult = DataStorage->RunQuery(LevelInstanceEditingCountQuery); if (EditingCountResult.Count == 0) { return true; } if (Helpers::LevelInstance::FindContainingLevelInstanceRow(DataStorage, InRow) != InvalidRowHandle) { return true; } if (DataStorage->GetColumn<FFolderCompatibilityColumn>(InRow)) { return false; } if (DataStorage->HasColumns<FTypedElementActorTag>(InRow)) { // The LI Actor should remain editable if (DataStorage->HasColumns<FLevelInstanceTag>(InRow) && DataStorage->HasColumns<FLevelInstanceEditingColumn>(InRow)) { return true; } return Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy(DataStorage, InRow); } if (DataStorage->HasColumns<FActorDescTag>(InRow)) { return false; } return true; }) ))
```

<a id="sym-238494"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad2e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1380 · function

```
FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad2e02(const RowHandle)
```

Лямбда AST · строки 1380–1382

```
1379 Захват лямбды — []
1381 Возвращает true
```

<a id="sym-238495"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad2f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1385 · function

```
bool FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad2f02(const RowHandle InRow)
```

Лямбда AST · строки 1385–1398

```
1384 Захват лямбды — [DataStorage]
1386 Если (!DataStorage)
1388   Возвращает true
1391 Объявляет — const RowHandle ContainingLevelInstanceRow = Helpers::LevelInstance::FindContainingLevelInstanceRow(DataStorage, InRow);
1392 Если (ContainingLevelInstanceRow != InvalidRowHandle && !DataStorage->HasColumns<FLevelInstanceEditingColumn>(ContainingLevelInstanceRow))
1395   Возвращает false
1397 Возвращает true
```

<a id="sym-238496"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad3002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1411 · function

```
FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad3002(const RowHandle)
```

Лямбда AST · строки 1411–1413

```
1410 Захват лямбды — []
1412 Возвращает true
```

<a id="sym-238497"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad3102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1416 · function

```
bool FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters::__anone137c4ad2d02::__anone137c4ad3102(const RowHandle InRow)
```

Лямбда AST · строки 1416–1452

```
1415 Захват лямбды — [DataStorage]
1417 Если (!DataStorage)
1419   Возвращает true
1422 Объявляет — const FQueryResult EditingCountResult = DataStorage->RunQuery(LevelInstanceEditingCountQuery);
1423 Если (EditingCountResult.Count == 0)
1425   Возвращает true
1428 Если (Helpers::LevelInstance::FindContainingLevelInstanceRow(DataStorage, InRow) != InvalidRowHandle)
1430   Возвращает true
1433 Если (DataStorage->GetColumn<FFolderCompatibilityColumn>(InRow))
1435   Возвращает false
1437 Если (DataStorage->HasColumns<FTypedElementActorTag>(InRow))
1440   Если (DataStorage->HasColumns<FLevelInstanceTag>(InRow) && DataStorage->HasColumns<FLevelInstanceEditingColumn>(InRow))
1443     Возвращает true
1445   Возвращает Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy(DataStorage, InRow)
1447 Если (DataStorage->HasColumns<FActorDescTag>(InRow))
1449   Возвращает false
1451 Возвращает true
```

<a id="sym-238498"></a>

## __anone137c4ad3202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1465 · function

```
__anone137c4ad3202(UE::Editor::DataStorage::Queries::TConstQueryContext<UE::Editor::DataStorage::Queries::SingleRowInfo, UE::Editor::DataStorage::Queries::CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 1465–1494

```
1463 Захват лямбды — [this]
1466 Объявляет — using namespace UE::Editor::DataStorage;
1468 Если (WorldPartitionModule && WorldPartitionModule->IsEditingContentBundle() )
1471   Если (Context.CurrentTableHasColumns<FWorldPartitionContentBundleColumn>())
1473     Если (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid())
1476       Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle)
1478         Объявляет — const FGuid& Guid = ActorDescInstance->GetContentBundleGuid();
1479         Возвращает Guid.IsValid() && WorldPartitionModule->IsEditingContentBundle(Guid)
1482     Если (const FTypedElementUObjectColumn* ObjColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow()))
1484       Если (const AActor* Actor = Cast<AActor>(ObjColumn->Object.Get()))
1486         Объявляет — const FGuid& Guid = Actor->GetContentBundleGuid();
1487         Возвращает Guid.IsValid() && WorldPartitionModule->IsEditingContentBundle(Guid)
1491   Возвращает false
1493 Возвращает true
```

<a id="sym-238499"></a>

## FTedsSceneOutlinerCurrentContentBundleFilter::FTedsSceneOutlinerCurrentContentBundleFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SceneOutlinerWidget.cpp, строка 1457 · function

```
FTedsSceneOutlinerCurrentContentBundleFilter::FTedsSceneOutlinerCurrentContentBundleFilter(const FName & InFilterName)
```

AST · строки 1457–1495

```
1458 Инициализирует — : FTedsSceneOutlinerActorEditorContextSubsystemFilter( InFilterName, LOCTEXT("ToggleShowOnlyCurrentContentBundle", "Only in Current Content Bundle"), LOCTEXT("ToggleShowOnlyCurrentContentBundleToolTip", "When enabled, only shows Actors that are in the Current Content Bundle."), UE::Editor::DataStorage::Queries::BuildConstQueryFunction<bool>( [this](UE::Editor::DataStorage::Queries::TConstQueryContext<UE::Editor::DataStorage::Queries::SingleRowInfo, UE::Editor::DataStorage::Queries::CurrentTableInfo> Context, const FTypedElementWorldColumn& WorldColumn) { using namespace UE::Editor::DataStorage; if (WorldPartitionModule && WorldPartitionModule->IsEditingContentBundle() ) { // Only Unloaded Actors and Actors can have content bundles if (Context.CurrentTableHasColumns<FWorldPartitionContentBundleColumn>()) { if (const FWorldPartitionHandleColumn* HandleColumn = DataStorage->GetColumn<FWorldPartitionHandleColumn>(Context.GetCurrentRow()); HandleColumn && HandleColumn->Handle.IsValid()) { if (const FWorldPartitionActorDescInstance* const ActorDescInstance = *HandleColumn->Handle) { const FGuid& Guid = ActorDescInstance->GetContentBundleGuid(); return Guid.IsValid() && WorldPartitionModule->IsEditingContentBundle(Guid); } } if (const FTypedElementUObjectColumn* ObjColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Context.GetCurrentRow())) { if (const AActor* Actor = Cast<AActor>(ObjColumn->Object.Get())) { const FGuid& Guid = Actor->GetContentBundleGuid(); return Guid.IsValid() && WorldPartitionModule->IsEditingContentBundle(Guid); } } } return false; } return true; }))
1495 Пустое тело функции.
```

<a id="sym-238500"></a>

## USocketWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SocketWidget.cpp, строка 16 · function

```
void USocketWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 16–24

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorageUi.RegisterWidgetFactory<FSocketWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTedsActorSocketColumn>())
```

<a id="sym-238501"></a>

## FSocketWidgetConstructor::FSocketWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SocketWidget.cpp, строка 26 · function

```
FSocketWidgetConstructor::FSocketWidgetConstructor()
```

AST · строки 26–29

```
27 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
28 Пустое тело функции.
```

<a id="sym-238502"></a>

## FSocketWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SocketWidget.cpp, строка 31 · function

```
TSharedPtr<SWidget> FSocketWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 31–58

```
38 Объявляет — using namespace UE::Editor::DataStorage;
39 Если (!DataStorage->IsRowAvailable(TargetRow))
41   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
45 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
47 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindText(&FTedsActorSocketColumn::AttachedSocket)) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow)) ]
```

<a id="sym-238503"></a>

## FSocketWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/SocketWidget.cpp, строка 60 · function

```
FText FSocketWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "SocketHeaderDisplayName", "Socket". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–64

```
63 Возвращает LOCTEXT("SocketHeaderDisplayName", "Socket")
```

<a id="sym-238504"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 23 · function

```
FText UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "TypeInfoWidgetSorter", "Type Info Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("TypeInfoWidgetSorter", "Type Info Sorter")
```

<a id="sym-238505"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 28 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetSortType() const
```

AST · строки 28–31

```
30 Возвращает ESortType::HybridSort
```

<a id="sym-238506"></a>

## UE::Editor::DataStorage::GetTypeSortString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 33 · function

```
FString UE::Editor::DataStorage::GetTypeSortString(const ICoreProvider & Storage,RowHandle Row)
```

AST · строки 33–47

```
35 Если (const FTypedElementTypeInfoDisplayOverrideColumn* Override = Storage.GetColumn<FTypedElementTypeInfoDisplayOverrideColumn>(Row))
37   Возвращает Override->TypeDisplayName.ToString()
39 Если (const FTypedElementClassTypeInfoColumn* TypeInfo = Storage.GetColumn<FTypedElementClassTypeInfoColumn>(Row))
41   Если (TObjectPtr<const UClass> TypeInfoPtr = TypeInfo->TypeInfo.Get())
43     Возвращает TypeInfoPtr->GetName()
46 Возвращает FString("")
```

<a id="sym-238507"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 49 · function

```
int32 UE::Editor::DataStorage::FTypeInfoWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 49–52

```
51 Возвращает GetTypeSortString(Storage, Left).Compare(GetTypeSortString(Storage, Right), ESearchCase::IgnoreCase)
```

<a id="sym-238508"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 54 · function

```
FPrefixInfo UE::Editor::DataStorage::FTypeInfoWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 54–58

```
56 Объявляет — const FString TypeName = GetTypeSortString(Storage, Row);
57 Возвращает CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseInsensitive{}, TypeName))
```

<a id="sym-238509"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 60 · function

```
void UE::Editor::DataStorage::FTypeInfoWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 60–63

```
62 Записывает в SearchableString значение GetTypeSortString(Storage, Row)
```

<a id="sym-238510"></a>

## UTypeInfoWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 68 · function

```
void UTypeInfoWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 68–76

```
71 Объявляет — using namespace UE::Editor::DataStorage::Queries;
73 Вызывает DataStorageUi.RegisterWidgetFactory<FTypeInfoWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementClassTypeInfoColumn>() || TColumn<FTypedElementTypeInfoDisplayOverrideColumn>())
```

<a id="sym-238511"></a>

## FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 78 · function

```
FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor()
```

AST · строки 78–81

```
79 Инициализирует — : Super(FTypeInfoWidgetConstructor::StaticStruct())
80 Пустое тело функции.
```

<a id="sym-238512"></a>

## FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 83 · function

```
FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 83–87

```
84 Инициализирует — : Super(InTypeInfo)
85 Пустое тело функции.
```

<a id="sym-238513"></a>

## FTypeInfoWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 89 · function

```
TSharedPtr<SWidget> FTypeInfoWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 89–123

```
93 Объявляет — bool bUseIcon = false;
96 Объявляет — UE::Editor::DataStorage::FMetaDataEntryView MetaDataEntryView = Arguments.FindGeneric("TypeInfoWidget_bUseIcon");
97 Если (MetaDataEntryView.IsSet())
99   Вызывает check(MetaDataEntryView.IsType<bool>())
101   Записывает в bUseIcon значение *MetaDataEntryView.TryGetExact<bool>()
104 Если (bUseIcon)
106   Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) // Icon doesn't really change post creation so this doesn't need to be an attribute .Image(UE::Editor::DataStorage::TableViewerUtils::GetIconForRow(DataStorage, TargetRow))
112 Иначе
114   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ CreateTextWidget(DataStorage, TargetRow, WidgetRow) ]
```

<a id="sym-238514"></a>

## FTypeInfoWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 125 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FTypeInfoWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 125–135

```
130 Объявляет — using namespace UE::Editor::DataStorage;
131 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FTypeInfoWidgetSorter>() })
```

<a id="sym-238515"></a>

## FTypeInfoWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 137 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FTypeInfoWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 137–147

```
142 Объявляет — using namespace UE::Editor::DataStorage;
143 Возвращает TArray<TSharedPtr<const FColumnSearcherInterface>>( { MakeShared<FTypeInfoWidgetSearcher>() })
```

<a id="sym-238516"></a>

## FTypeInfoWidgetConstructor::CreateTextWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 149 · function

```
TSharedRef<SWidget> FTypeInfoWidgetConstructor::CreateTextWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow)
```

AST · строки 149–183

```
152 Объявляет — using namespace UE::Editor::DataStorage;
154 Если (const FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(TargetRow))
156   Если (TSharedPtr<SWidget> HyperlinkWidget = SceneOutliner::FSceneOutlinerHelpers::GetClassHyperlink(ObjectColumn->Object.Get()))
158     Возвращает HyperlinkWidget.ToSharedRef()
163 Объявляет — TSharedPtr<STextBlock> TextBlock = SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([DataStorage, TargetRow]() { if (const FTypedElementTypeInfoDisplayOverrideColumn* Override = DataStorage->GetColumn<FTypedElementTypeInfoDisplayOverrideColumn>(TargetRow)) { return Override->TypeDisplayName; } if (const FTypedElementClassTypeInfoColumn* TypeInfo = DataStorage->GetColumn<FTypedElementClassTypeInfoColumn>(TargetRow)) { if (TObjectPtr<const UClass> TypeInfoPtr = TypeInfo->TypeInfo.Get()) { return TypeInfoPtr->GetDisplayNameText(); } } return FText::GetEmpty(); }) .HighlightText(UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage, WidgetRow));
182 Возвращает TextBlock.ToSharedRef()
```

<a id="sym-238517"></a>

## FTypeInfoWidgetConstructor::CreateTextWidget::__anon9e8362fb0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/TypeInfoWidget.cpp, строка 166 · function

```
FTypeInfoWidgetConstructor::CreateTextWidget::__anon9e8362fb0102()
```

Лямбда AST · строки 166–179

```
165 Захват лямбды — [DataStorage, TargetRow]
167 Если (const FTypedElementTypeInfoDisplayOverrideColumn* Override = DataStorage->GetColumn<FTypedElementTypeInfoDisplayOverrideColumn>(TargetRow))
169   Возвращает Override->TypeDisplayName
171 Если (const FTypedElementClassTypeInfoColumn* TypeInfo = DataStorage->GetColumn<FTypedElementClassTypeInfoColumn>(TargetRow))
173   Если (TObjectPtr<const UClass> TypeInfoPtr = TypeInfo->TypeInfo.Get())
175     Возвращает TypeInfoPtr->GetDisplayNameText()
178 Возвращает FText::GetEmpty()
```

<a id="sym-238518"></a>

## FVisibilityWidgetConstructor::FVisibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/VisibilityWidget.cpp, строка 20 · function

```
FVisibilityWidgetConstructor::FVisibilityWidgetConstructor()
```

AST · строки 20–23

```
21 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
22 Пустое тело функции.
```

<a id="sym-238519"></a>

## UVisibilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/VisibilityWidget.cpp, строка 25 · function

```
void UVisibilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 25–31

```
28 Объявляет — using namespace UE::Editor::DataStorage::Queries;
29 Вызывает DataStorageUi.RegisterWidgetFactory<FVisibilityWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FVisibleInEditorColumn>())
```

<a id="sym-238520"></a>

## FVisibilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/VisibilityWidget.cpp, строка 33 · function

```
TSharedPtr<SWidget> FVisibilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 33–58

```
37 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
39 Объявляет — static const FName NAME_VisibleBrush = TEXT("Level.VisibleIcon16x");
40 Объявляет — static const FName NAME_NotVisibleBrush = TEXT("Level.NotVisibleIcon16x");
42 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Binder.BindData(&FVisibleInEditorColumn::bIsVisibleInEditor, [](bool IsVisible) { if (IsVisible) { return FAppStyle::Get().GetBrush(NAME_VisibleBrush); } return FAppStyle::Get().GetBrush(NAME_NotVisibleBrush); })) ]
```

<a id="sym-238521"></a>

## FVisibilityWidgetConstructor::CreateWidget::__anonb77d26350102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Private/Widgets/VisibilityWidget.cpp, строка 50 · function

```
FVisibilityWidgetConstructor::CreateWidget::__anonb77d26350102(bool IsVisible)
```

Лямбда AST · строки 50–56

```
49 Захват лямбды — []
51 Если (IsVisible)
53   Возвращает FAppStyle::Get().GetBrush(NAME_VisibleBrush)
55 Возвращает FAppStyle::Get().GetBrush(NAME_NotVisibleBrush)
```

<a id="sym-238522"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Columns/TedsOutlinerColumns.h, строка 25 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_OneParam(FOnRefreshColumns,const UE::Editor::Outliner::FTedsOutlinerColumnDescription &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshColumns,const UE::Editor::Outliner::FTedsOutlinerColumnDescription &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-238523"></a>

## FSceneOutlinerRowHandleColumn::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 23 · prototype

```
FSceneOutlinerRowHandleColumn::DECLARE_DELEGATE_RetVal_OneParam(UE::Editor::DataStorage::RowHandle,FGetRowHandle,const ISceneOutlinerTreeItem &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (UE::Editor::DataStorage::RowHandle,FGetRowHandle,const ISceneOutlinerTreeItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-238524"></a>

## FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 25 · prototype

```
FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn(ISceneOutliner & SceneOutliner)
```

[Разбор связанной реализации](symbols-0238.md#sym-237783)

<a id="sym-238525"></a>

## FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 26 · prototype

```
FSceneOutlinerRowHandleColumn::FSceneOutlinerRowHandleColumn(ISceneOutliner & SceneOutliner,const FGetRowHandle & InGetRowHandle)
```

[Разбор связанной реализации](symbols-0238.md#sym-237784)

<a id="sym-238526"></a>

## FSceneOutlinerRowHandleColumn::~FSceneOutlinerRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 28 · prototype

```
FSceneOutlinerRowHandleColumn::~FSceneOutlinerRowHandleColumn()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238527"></a>

## FSceneOutlinerRowHandleColumn::GetID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 30 · prototype

```
FName FSceneOutlinerRowHandleColumn::GetID()
```

[Разбор связанной реализации](symbols-0238.md#sym-237787)

<a id="sym-238528"></a>

## FSceneOutlinerRowHandleColumn::GetColumnID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 34 · prototype

```
FName FSceneOutlinerRowHandleColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-0238.md#sym-237788)

Комментарий исходника

```

Begin ISceneOutlinerColumn Implementation
```

<a id="sym-238529"></a>

## FSceneOutlinerRowHandleColumn::ConstructHeaderRowColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 35 · prototype

```
SHeaderRow::FColumn::FArguments FSceneOutlinerRowHandleColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0238.md#sym-237789)

<a id="sym-238530"></a>

## FSceneOutlinerRowHandleColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 36 · prototype

```
const TSharedRef<SWidget> FSceneOutlinerRowHandleColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0238.md#sym-237790)

<a id="sym-238531"></a>

## FSceneOutlinerRowHandleColumn::PopulateSearchStrings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 37 · prototype

```
void FSceneOutlinerRowHandleColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237791)

<a id="sym-238532"></a>

## FSceneOutlinerRowHandleColumn::SupportsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 38 · function

```
bool FSceneOutlinerRowHandleColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-238533"></a>

## FSceneOutlinerRowHandleColumn::SortItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 39 · prototype

```
void FSceneOutlinerRowHandleColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237792)

<a id="sym-238534"></a>

## FSceneOutlinerRowHandleColumn::CreateWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerRowHandleColumn.h, строка 45 · prototype

```
void FSceneOutlinerRowHandleColumn::CreateWidgetConstructor()
```

[Разбор связанной реализации](symbols-0238.md#sym-237785)

<a id="sym-238535"></a>

## USceneOutlinerTedsBridgeFactory::~USceneOutlinerTedsBridgeFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 30 · prototype

```
USceneOutlinerTedsBridgeFactory::~USceneOutlinerTedsBridgeFactory()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238536"></a>

## USceneOutlinerTedsBridgeFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 32 · prototype

```
void USceneOutlinerTedsBridgeFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237794)

<a id="sym-238537"></a>

## USceneOutlinerTedsBridgeFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 33 · prototype

```
void USceneOutlinerTedsBridgeFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237795)

<a id="sym-238538"></a>

## USceneOutlinerTedsBridgeFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 34 · prototype

```
void USceneOutlinerTedsBridgeFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237796)

<a id="sym-238539"></a>

## USceneOutlinerTedsBridgeFactory::FindOutlinerColumnFromTedsColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 36 · prototype

```
FName USceneOutlinerTedsBridgeFactory::FindOutlinerColumnFromTedsColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> TEDSColumns) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237797)

<a id="sym-238540"></a>

## USceneOutlinerTedsBridgeFactory::RemoveTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 37 · prototype

```
void USceneOutlinerTedsBridgeFactory::RemoveTedsColumnMappingToOutlinerColumn(TWeakObjectPtr<const UScriptStruct> TEDSColumnToRemove)
```

[Разбор связанной реализации](symbols-0238.md#sym-237798)

<a id="sym-238541"></a>

## USceneOutlinerTedsBridgeFactory::AddTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Compatibility/SceneOutlinerTedsBridge.h, строка 38 · prototype

```
void USceneOutlinerTedsBridgeFactory::AddTedsColumnMappingToOutlinerColumn(TWeakObjectPtr<const UScriptStruct> TEDSColumnToAdd,const FName & OutlinerColumnId)
```

[Разбор связанной реализации](symbols-0238.md#sym-237799)

<a id="sym-238542"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetActorFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/ActorUtilities.h, строка 27 · prototype

```
UE_API AActor * UE::Editor::DataStorage::Operations::Utilities::GetActorFromRow(const ICoreProvider & Storage,RowHandle Row)
```

[Разбор связанной реализации](symbols-0238.md#sym-237807)

Комментарий исходника

```
Returns the actor assigned to the given row.
```

<a id="sym-238543"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetLevel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/ActorUtilities.h, строка 32 · prototype

```
UE_API ULevel * UE::Editor::DataStorage::Operations::Utilities::GetTargetLevel(const ICoreProvider & Storage,RowHandle TargetRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237808)

Комментарий исходника

```
Resolves the owning ULevel of an arbitrary drop target row.
```

<a id="sym-238544"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/ActorUtilities.h, строка 35 · prototype

```
UE_API bool UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevel(FActorLevelPair & OutResult,const ICoreProvider & Storage,RowHandle InputRow,FText * OutError)
```

[Разбор связанной реализации](symbols-0238.md#sym-237809)

Комментарий исходника

```
Returns the actor and level assigned to the target column of the input row.
```

<a id="sym-238545"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevelWithAssetValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/ActorUtilities.h, строка 38 · prototype

```
UE_API bool UE::Editor::DataStorage::Operations::Utilities::GetTargetActorOrLevelWithAssetValidation(FActorLevelPair & OutResult,const ICoreProvider & Storage,RowHandle InputRow,const FAssetData & AssetData,FText * OutError)
```

[Разбор связанной реализации](symbols-0238.md#sym-237810)

Комментарий исходника

```
Returns the actor and level assigned to the target column of the input row.
```

<a id="sym-238546"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetClass

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 21 · prototype

```
UE_API UClass * UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetClass(const ICoreProvider & Storage,RowHandle InputRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237812)

Комментарий исходника

```
Returns the asset class assigned to the source column's row of the given input row.
```

<a id="sym-238547"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 24 · prototype

```
UE_API const FAssetData * UE::Editor::DataStorage::Operations::Utilities::GetSourceAssetData(const ICoreProvider & Storage,RowHandle InputRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237813)

Комментарий исходника

```
Returns the asset data assigned to the source column's row of the given input row.
```

<a id="sym-238548"></a>

## UE::Editor::DataStorage::Operations::Utilities::AssetDataPassesFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 27 · prototype

```
UE_API bool UE::Editor::DataStorage::Operations::Utilities::AssetDataPassesFilter(TNotNull<const UObject * > TargetObject,const FAssetData & AssetData,FText * OutError)
```

[Разбор связанной реализации](symbols-0238.md#sym-237814)

Комментарий исходника

```
Tests if the given asset data is allowed to be referenced by the target object.
```

<a id="sym-238549"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 30 · prototype

```
UE_API UObject * UE::Editor::DataStorage::Operations::Utilities::GetTargetObject(const ICoreProvider & Storage,RowHandle InputRow,FText * OutError)
```

[Разбор связанной реализации](symbols-0238.md#sym-237815)

Комментарий исходника

```
Returns the target object.
```

<a id="sym-238550"></a>

## UE::Editor::DataStorage::Operations::Utilities::GetTargetObjectWithAssetValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 33 · prototype

```
UE_API UObject * UE::Editor::DataStorage::Operations::Utilities::GetTargetObjectWithAssetValidation(const ICoreProvider & Storage,RowHandle InputRow,const FAssetData & AssetData,FText * OutError)
```

[Разбор связанной реализации](symbols-0238.md#sym-237816)

Комментарий исходника

```
Returns the target object and tests if it passes the asset filter.
```

<a id="sym-238551"></a>

## UE::Editor::DataStorage::Operations::Utilities::PrePlaceActorValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 36 · prototype

```
UE_API bool UE::Editor::DataStorage::Operations::Utilities::PrePlaceActorValidation(TNotNull<const UObject * > TargetObject,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0238.md#sym-237817)

Комментарий исходника

```
Calls the LevelEditorDragDropHandler pre-place callback.
```

<a id="sym-238552"></a>

## UE::Editor::DataStorage::Operations::Utilities::PostPlaceActorValidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/AssetUtilities.h, строка 38 · prototype

```
UE_API void UE::Editor::DataStorage::Operations::Utilities::PostPlaceActorValidation(TNotNull<const UObject * > TargetObject,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0238.md#sym-237818)

Комментарий исходника

```
Calls the LevelEditorDragDropHandler post-place callback.
```

<a id="sym-238553"></a>

## UE::Editor::DataStorage::Operations::RegisterReparentActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/RegisterDropOperations.h, строка 16 · prototype

```
UE_API void UE::Editor::DataStorage::Operations::RegisterReparentActor(ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237824)

<a id="sym-238554"></a>

## UE::Editor::DataStorage::Operations::RegisterReparentFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/RegisterDropOperations.h, строка 17 · prototype

```
UE_API void UE::Editor::DataStorage::Operations::RegisterReparentFolder(ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237829)

<a id="sym-238555"></a>

## UE::Editor::DataStorage::Operations::RegisterDropOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Operations/DragAndDrop/RegisterDropOperations.h, строка 19 · function

```
void UE::Editor::DataStorage::Operations::RegisterDropOperations(ICoreProvider & Storage)
```

AST · строки 19–23

```
21 Вызывает RegisterReparentActor(Storage)
22 Вызывает RegisterReparentFolder(Storage)
```

<a id="sym-238556"></a>

## UE::Editor::DataStorage::BuildNaturalSortKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Sorting/NaturalSortKey.h, строка 16 · prototype

```
FString UE::Editor::DataStorage::BuildNaturalSortKey(FStringView Label)
```

[Разбор связанной реализации](symbols-0238.md#sym-237847)

Комментарий исходника

```
Builds a byte-sortable natural-order key from a label string.

The returned FString has the property that byte-wise lexicographic comparison produces natural ordering (e.g. "Actor2" sorts before "Actor10"). 
This makes the key safe to use both as a HybridSort prefix (via TSortStringView) and in the Compare() tiebreaker, guaranteeing the two paths agree.
```

<a id="sym-238557"></a>

## UE::Editor::DataStorage::CompareNaturalSortKeys

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Sorting/NaturalSortKey.h, строка 26 · prototype

```
int32 UE::Editor::DataStorage::CompareNaturalSortKeys(FStringView A,FStringView B)
```

[Разбор связанной реализации](symbols-0238.md#sym-237848)

Комментарий исходника

```
Byte-wise compare of two BuildNaturalSortKey outputs. Unlike FString::Compare and
FStringView::Compare (both null-terminated via Strcmp/Strncmp),
this respects the full string length and correctly handles the embedded 0x0000 TCHARs emitted by BuildNaturalSortKey (hi-bytes of the length/zeros fields).

Returns <0 if A sorts before B, >0 if after, 0 if equal. 
On prefix-equal inputs, the shorter key sorts first, matching UE::ComparisonUtility::CompareNaturalOrder.
```

<a id="sym-238558"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 35 · prototype

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const QueryHandle & InFilterQuery,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0238.md#sym-237927)

Комментарий исходника

```
Constructor for a TEDS Outliner Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterToolTip Tooltip to describe the function of the Filter
@param InFilterIconName Name of an icon in the App Style Set to display in the Add Filter Menu
@param InCategory Group to place the filter in the Add Filter Menu
@param InFilterQuery QueryHandle of a registered query to filter for (must be the same syntax as the Outliner Query)
@param bInteractiveFilter Whether this filter is visible in the Add Filter Menu and toggleable or is hidden and enabled by default
@param bActiveByDefault Whether this filter should be active by default and turned on when the SceneOutliner is Init
```

<a id="sym-238559"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 46 · prototype

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const QueryHandle & InFilterQuery,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0238.md#sym-237928)

Комментарий исходника

```
Constructor for a TEDS Outliner Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterQuery QueryHandle of a registered query to filter for (must be the same syntax as the Outliner Query)
@param bInteractiveFilter Whether this filter is visible in the Add Filter Menu and toggleable or is hidden and enabled by default
@param bActiveByDefault Whether this filter should be active by default and turned on when the SceneOutliner is Init
```

<a id="sym-238560"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 60 · prototype

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const TConstQueryFunction<bool> & InFilterQuery,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0238.md#sym-237929)

Комментарий исходника

```
Constructor for a TEDS Outliner Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterToolTip Tooltip to describe the function of the Filter
@param InFilterIconName Name of an icon in the App Style Set to display in the Add Filter Menu
@param InCategory Group to place the filter in the Add Filter Menu
@param InFilterQuery QueryFunction to filter for, Batching should be used for improved performance if possible
@param bInteractiveFilter Whether this filter is visible in the Add Filter Menu and toggleable or is hidden and enabled by default
@param bActiveByDefault Whether this filter should be active by default and turned on when the SceneOutliner is Init
```

<a id="sym-238561"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 71 · prototype

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const TConstQueryFunction<bool> & InFilterQuery,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0238.md#sym-237930)

Комментарий исходника

```
Constructor for a TEDS Outliner Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterQuery QueryFunction to filter for, Batching should be used for improved performance if possible
@param bInteractiveFilter Whether this filter is visible in the Add Filter Menu and toggleable or is hidden and enabled by default
@param bActiveByDefault Whether this filter should be active by default and turned on when the SceneOutliner is Init
```

<a id="sym-238562"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 90 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,FilterFunction && InFilterQuery,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

AST · строки 90–101

```
92 Инициализирует — : FTedsOutlinerFilter( InFilterName, InFilterDisplayName, InFilterToolTip, InFilterIconName, InCategory, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(InFilterQuery)), bInteractiveFilter, bActiveByDefault)
101 Пустое тело функции.
```

<a id="sym-238563"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 116 · function

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const FName & InFilterName,const FText & InFilterDisplayName,FilterFunction && InFilterQuery,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

AST · строки 116–127

```
118 Инициализирует — : FTedsOutlinerFilter( InFilterName, InFilterDisplayName, FText::FromString(InFilterName.ToString()), FName(), nullptr, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(InFilterQuery)), bInteractiveFilter, bActiveByDefault)
127 Пустое тело функции.
```

<a id="sym-238564"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 136 · prototype

```
UE::Editor::Outliner::FTedsOutlinerFilter::FTedsOutlinerFilter(const UClass * InClass,const TSharedPtr<FFilterCategory> & InCategory=nullptr,const bool bInteractiveFilter=true,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0238.md#sym-237931)

Комментарий исходника

```
Constructor for a TEDS Outliner Class Filter
@param InClass UClass to filter for on the TypeInfo Column
@param InCategory Group to place the filter in the Add Filter Menu
@param bInteractiveFilter Whether this filter is visible in the Add Filter Menu and toggleable or is hidden and enabled by default
@param bActiveByDefault Whether this filter should be active by default and turned on when the SceneOutliner is Init
```

<a id="sym-238565"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::IsInteractiveFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 139 · function

```
bool UE::Editor::Outliner::FTedsOutlinerFilter::IsInteractiveFilter() const
```

AST · строки 139–139

```
139 Возвращает bInteractiveFilter
```

<a id="sym-238566"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::ActiveStateChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 142 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerFilter::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-0238.md#sym-237933)

Комментарий исходника

```
Notification that the filter became active or inactive
```

<a id="sym-238567"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::PassesFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 145 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerFilter::PassesFilter(SceneOutliner::FilterBarType InItem) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237934)

Комментарий исходника

```
Returns whether the specified Item passes the Filter's restrictions
```

<a id="sym-238568"></a>

## UE::Editor::Outliner::FTedsOutlinerFilter::SetSceneOutlinerImpl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFilter.h, строка 149 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerFilter::SetSceneOutlinerImpl(const TSharedPtr<FTedsOutlinerImpl> & InTedsOutlinerImpl)
```

[Разбор связанной реализации](symbols-0238.md#sym-237932)

Комментарий исходника

```
Sets a SceneOutlinerImpl to be used by this Filter
```

<a id="sym-238569"></a>

## UE::Editor::Outliner::Helpers::SelectDescendantActors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFolderHelpers.h, строка 21 · prototype

```
void UE::Editor::Outliner::Helpers::SelectDescendantActors(SSceneOutliner & Outliner,const TArray<FSceneOutlinerTreeItemPtr> & Roots,bool bSelectImmediateChildrenOnly)
```

[Разбор связанной реализации](symbols-0238.md#sym-237942)

Комментарий исходника

```
Selects descendant actors via a single batched GEditor selection operation.
```

<a id="sym-238570"></a>

## UE::Editor::Outliner::Helpers::CreateFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFolderHelpers.h, строка 24 · prototype

```
FFolder UE::Editor::Outliner::Helpers::CreateFolder(DataStorage::ICoreProvider & Storage,const SSceneOutliner & Outliner,UWorld & World,const FSceneOutlinerTreeItemPtr & ParentFolder=nullptr)
```

Комментарий исходника

```
Creates a new folder
```

<a id="sym-238571"></a>

## UE::Editor::Outliner::Helpers::CreateFolderForSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerFolderHelpers.h, строка 27 · prototype

```
FFolder UE::Editor::Outliner::Helpers::CreateFolderForSelection(DataStorage::ICoreProvider & Storage,const SSceneOutliner & Outliner,UWorld & World,const TArray<FSceneOutlinerTreeItemPtr> & SelectedFolderItems)
```

Комментарий исходника

```
Creates a new folder for the current selection
```

<a id="sym-238572"></a>

## UE::Editor::Outliner::Helpers::GetTreeItemFromRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 23 · prototype

```
FSceneOutlinerTreeItemPtr UE::Editor::Outliner::Helpers::GetTreeItemFromRowHandle(const DataStorage::ICoreProvider * Storage,TSharedRef<ISceneOutliner> InOutliner,DataStorage::RowHandle InRowHandle)
```

[Разбор связанной реализации](symbols-0238.md#sym-237945)

Комментарий исходника

```
Get the internal Outliner tree item from the row handle from the specific Outliner
```

<a id="sym-238573"></a>

## UE::Editor::Outliner::Helpers::RegisterOutlinerDealiaser

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 27 · prototype

```
bool UE::Editor::Outliner::Helpers::RegisterOutlinerDealiaser(DataStorage::ICoreProvider * Storage,TSharedRef<ISceneOutliner> InOutliner,const FTreeItemIDDealiaser & InDealiaser)
```

[Разбор связанной реализации](symbols-0238.md#sym-237946)

Комментарий исходника

```
Register a dealiaser for the given outliner, overriding any previously registered ones.
Returns false if the registration failed, mostly commonly because the Outliner doesn't have a unique OutlinerIdentifier specificed
```

<a id="sym-238574"></a>

## UE::Editor::Outliner::Helpers::GetTedsOutlinerTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 30 · prototype

```
FName UE::Editor::Outliner::Helpers::GetTedsOutlinerTableName()
```

[Разбор связанной реализации](symbols-0238.md#sym-237947)

Комментарий исходника

```
Get the name of the Teds table that all Outliners are stored in
```

<a id="sym-238575"></a>

## UE::Editor::Outliner::Helpers::RefreshLevelEditorOutliners

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 33 · prototype

```
void UE::Editor::Outliner::Helpers::RefreshLevelEditorOutliners()
```

[Разбор связанной реализации](symbols-0238.md#sym-237948)

Комментарий исходника

```
Refresh all the Outliners currently open in the level editor
```

<a id="sym-238576"></a>

## UE::Editor::Outliner::Helpers::OrderColumnGroup

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 37 · prototype

```
bool UE::Editor::Outliner::Helpers::OrderColumnGroup(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumnGroup,const FTedsOutlinerColumnDescription & InColumnDescription,const uint8 InDefaultStartingPriorityIndex,TMap<TWeakObjectPtr<const UScriptStruct>,uint8> & OutOrderedColumnMap)
```

[Разбор связанной реализации](symbols-0238.md#sym-237949)

Комментарий исходника

```
Orders a given array of Columns within the same priority group and relations defined by the
ColumnDescription and returns evaluated priorities to the OutOrderedColumnMap. Returns true if the ordering was successful
```

<a id="sym-238577"></a>

## UE::Editor::Outliner::Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 43 · prototype

```
bool UE::Editor::Outliner::Helpers::OrderColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns,const FTedsOutlinerColumnDescription & InColumnDescription,TMap<TWeakObjectPtr<const UScriptStruct>,uint8> & OutOrderedColumnMap)
```

[Разбор связанной реализации](symbols-0238.md#sym-237950)

Комментарий исходника

```
Orders a given array of Columns using priority groups and relations defined by the
ColumnDescription and returns evaluated priorities to the OutOrderedColumnMap. Returns true if the ordering was successful
```

<a id="sym-238578"></a>

## UE::Editor::Outliner::Helpers::GetHighlightTextAttribute

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 48 · prototype

```
TAttribute<FText> UE::Editor::Outliner::Helpers::GetHighlightTextAttribute(DataStorage::ICoreProvider * DataStorage,DataStorage::RowHandle WidgetRow)
```

Комментарий исходника

```
Returns a TAttribute<FText> bound to FHighlightTextColumn on the parent table viewer row.
Returns an empty FText attribute if the column is not present (safe no-op in non-outliner contexts).
```

<a id="sym-238579"></a>

## UE::Editor::Outliner::Helpers::FindOutlinerColumnFromTedsColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 51 · prototype

```
FName UE::Editor::Outliner::Helpers::FindOutlinerColumnFromTedsColumns(const DataStorage::ICoreProvider * Storage,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> TEDSColumns)
```

[Разбор связанной реализации](symbols-0238.md#sym-237952)

Комментарий исходника

```
Get the name of the Outliner column corresponding to the given TEDS column (if any)
```

<a id="sym-238580"></a>

## UE::Editor::Outliner::Helpers::RemoveTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 54 · prototype

```
void UE::Editor::Outliner::Helpers::RemoveTedsColumnMappingToOutlinerColumn(DataStorage::ICoreProvider * Storage,TWeakObjectPtr<const UScriptStruct> TEDSColumnToRemove)
```

[Разбор связанной реализации](symbols-0238.md#sym-237953)

Комментарий исходника

```
Remove a Teds Column from the TEDSToOutlinerDefaultColumnMapping
```

<a id="sym-238581"></a>

## UE::Editor::Outliner::Helpers::AddTedsColumnMappingToOutlinerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 56 · prototype

```
void UE::Editor::Outliner::Helpers::AddTedsColumnMappingToOutlinerColumn(DataStorage::ICoreProvider * Storage,TWeakObjectPtr<const UScriptStruct> TEDSColumnToAdd,const FName & OutlinerColumnId)
```

[Разбор связанной реализации](symbols-0238.md#sym-237954)

Комментарий исходника

```
Add a Teds Column to the TEDSToOutlinerDefaultColumnMapping
```

<a id="sym-238582"></a>

## UE::Editor::Outliner::Helpers::CheckValidFilterQueryHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 59 · prototype

```
bool UE::Editor::Outliner::Helpers::CheckValidFilterQueryHandle(const DataStorage::QueryHandle & InQueryHandle)
```

[Разбор связанной реализации](symbols-0238.md#sym-237955)

Комментарий исходника

```
Helper function to check if the given QueryHandle is valid to be used in a filter (is not an observer).
```

<a id="sym-238583"></a>

## UE::Editor::Outliner::Helpers::ConvertLegacyFiltersToTedsFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 64 · prototype

```
void UE::Editor::Outliner::Helpers::ConvertLegacyFiltersToTedsFilters(FSceneOutlinerFilterBarOptions & LegacyFilters,TArray<TSharedPtr<FTedsOutlinerFilter>> & TedsFilters,const TMap<FName,TVariant<DataStorage::QueryHandle,DataStorage::Queries::TConstQueryFunction<bool>>> & FilterConversionMap,TMap<FName,TArray<TSharedPtr<FFilterCategory>>> & OutTypeFilterCategoryMap)
```

Комментарий исходника

```
Helper function to convert legacy filters to Teds counterparts. All class filters will be automatically converted, any custom filters
will need to have a mapped filter function counterpart to be converted successfully. OutFilterCategoryMap is populated with the additional
categories for class filters that belonged to multiple categories in the legacy system.
```

<a id="sym-238584"></a>

## UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 69 · prototype

```
TAttribute<FSlateColor> UE::Editor::Outliner::Helpers::GetLabelWidgetForegroundColor(TNotNull<DataStorage::ICoreProvider * > DataStorage,DataStorage::RowHandle DataRow,DataStorage::RowHandle WidgetRow)
```

[Разбор связанной реализации](symbols-0238.md#sym-237957)

Комментарий исходника

```
Helper function to get the Outliner Display color for a text/icon item label widget
```

<a id="sym-238585"></a>

## UE::Editor::Outliner::Helpers::GetRowHandleFromOutlinerItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 73 · prototype

```
DataStorage::RowHandle UE::Editor::Outliner::Helpers::GetRowHandleFromOutlinerItem(DataStorage::ICoreProvider & DataStorage,const DataStorage::ICompatibilityProvider & Compatibility,const DataStorage::RowHandle OutlinerRow,const ISceneOutlinerTreeItem & Item)
```

Комментарий исходника

```
Helper function to resolve the row handle from a SceneOutlinerTreeItem
```

<a id="sym-238586"></a>

## UE::Editor::Outliner::Helpers::LevelInstance::FindContainingLevelInstanceRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 81 · prototype

```
DataStorage::RowHandle UE::Editor::Outliner::Helpers::LevelInstance::FindContainingLevelInstanceRow(const DataStorage::ICoreProvider * DataStorage,DataStorage::RowHandle InRow)
```

Комментарий исходника

```
Walk the EditorObjectHierarchy ancestors of InRow until a row carrying FLevelInstanceTag is found
```

<a id="sym-238587"></a>

## UE::Editor::Outliner::Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHelpers.h, строка 86 · prototype

```
bool UE::Editor::Outliner::Helpers::LevelInstance::IsInEditingLevelInstanceHierarchy(const DataStorage::ICoreProvider * DataStorage,DataStorage::RowHandle InRow)
```

Комментарий исходника

```
Returns true if any EditorObjectHierarchy ancestor of InRow carries FLevelInstanceEditingColumn
```

<a id="sym-238588"></a>

## UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::~ITedsOutlinerHierarchyDataInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 20 · prototype

```
UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::~ITedsOutlinerHierarchyDataInterface()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238589"></a>

## UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 31 · prototype

```
UE_API void UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::RegisterQueries(DataStorage::ICoreProvider & Storage,const DataStorage::FQueryDescription & OutlinerQueryDescription,TWeakPtr<ISceneOutliner> Outliner,bool bUsingQueryConditionsSyntax)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-238590"></a>

## UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 35 · prototype

```
UE_API void UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::UnregisterQueries(DataStorage::ICoreProvider & Storage)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-238591"></a>

## UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::ForEachImmediateParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 41 · prototype

```
UE_API void UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface::ForEachImmediateParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,FParentIterationCallback Callback)
```

[Разбор связанной реализации](symbols-0238.md#sym-237974)

Комментарий исходника

```
Iterate over the immediate parents of InRow. In the simple case this is just one parent, but if this is a complex hierarchy combining multiple
individual ones there could be multiple immediate parents
```

<a id="sym-238592"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::FTedsOutlinerMultiHierarchyInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 49 · prototype

```
UE_API UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::FTedsOutlinerMultiHierarchyInterface(TSharedRef<DataStorage::FHierarchyViewerMultiData> InHierarchyData)
```

[Разбор связанной реализации](symbols-0238.md#sym-237975)

Комментарий исходника

```
@see FHierarchyViewerMultiData, which is used to specify the ordered list of hierarchies
```

<a id="sym-238593"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 51 · prototype

```
UE_API DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::GetParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237976)

<a id="sym-238594"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 53 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::WalkDepthFirst(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,DataStorage::ICoreProvider::FHierarchyIterationCallback VisitFn,DataStorage::ICoreProvider::ETraversalOrder TraversalOrder=DataStorage::ICoreProvider::ETraversalOrder::PreOrder) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237977)

<a id="sym-238595"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 57 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::RegisterQueries(DataStorage::ICoreProvider & Storage,const DataStorage::FQueryDescription & OutlinerQueryDescription,TWeakPtr<ISceneOutliner> Outliner,bool bUsingQueryConditionsSyntax)
```

[Разбор связанной реализации](symbols-0238.md#sym-237978)

<a id="sym-238596"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 60 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::UnregisterQueries(DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237981)

<a id="sym-238597"></a>

## UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::ForEachImmediateParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 62 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMultiHierarchyInterface::ForEachImmediateParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,FParentIterationCallback Callback)
```

[Разбор связанной реализации](symbols-0238.md#sym-237982)

<a id="sym-238598"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 80 · prototype

```
UE::Editor::Outliner::FTedsOutlinerHierarchyData::DECLARE_DELEGATE_RetVal_OneParam(DataStorage::RowHandle,FGetParentRowHandle,const void *)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (DataStorage::RowHandle,FGetParentRowHandle,const void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-238599"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 83 · prototype

```
UE::Editor::Outliner::FTedsOutlinerHierarchyData::DECLARE_DELEGATE_RetVal_OneParam(TArrayView<DataStorage::RowHandle>,FGetChildrenRowsHandles,void *)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (TArrayView<DataStorage::RowHandle>,FGetChildrenRowsHandles,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-238600"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 86 · prototype

```
UE::Editor::Outliner::FTedsOutlinerHierarchyData::DECLARE_DELEGATE_TwoParams(FSetParentRowHandle,void *,DataStorage::RowHandle)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetParentRowHandle,void *,DataStorage::RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-238601"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::FTedsOutlinerHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 88 · function

```
UE::Editor::Outliner::FTedsOutlinerHierarchyData::FTedsOutlinerHierarchyData(const UScriptStruct * InHierarchyColumn,const FGetParentRowHandle & InGetParent,const FSetParentRowHandle & InSetParent,const FGetChildrenRowsHandles & InGetChildren)
```

AST · строки 88–95

```
89 Инициализирует — : HierarchyColumn(InHierarchyColumn) , GetParent(InGetParent) , GetChildren(InGetChildren) , SetParent(InSetParent)
93 Пустое тело функции.
```

<a id="sym-238602"></a>

## UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 110 · prototype

```
FTedsOutlinerHierarchyData UE::Editor::Outliner::FTedsOutlinerHierarchyData::GetDefaultHierarchyData()
```

[Разбор связанной реализации](symbols-0238.md#sym-237984)

Комментарий исходника

```
Get the default hierarchy data for the TEDS Outliner that uses FTableRowParentColumn to get the parent
```

<a id="sym-238603"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::FTedsOutlinerLegacyHierarchyInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 117 · prototype

```
UE_API UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::FTedsOutlinerLegacyHierarchyInterface(FTedsOutlinerHierarchyData InHierarchyData)
```

[Разбор связанной реализации](symbols-0238.md#sym-237987)

<a id="sym-238604"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 118 · prototype

```
UE_API DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::GetParent(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237988)

<a id="sym-238605"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 119 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::WalkDepthFirst(const DataStorage::ICoreProvider & Storage,DataStorage::RowHandle InRow,DataStorage::ICoreProvider::FHierarchyIterationCallback VisitFn,DataStorage::ICoreProvider::ETraversalOrder TraversalOrder=DataStorage::ICoreProvider::ETraversalOrder::PreOrder) const
```

[Разбор связанной реализации](symbols-0238.md#sym-237989)

<a id="sym-238606"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 121 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::RegisterQueries(DataStorage::ICoreProvider & Storage,const DataStorage::FQueryDescription & OutlinerQueryDescription,TWeakPtr<ISceneOutliner> Outliner,bool bUsingQueryConditionsSyntax)
```

[Разбор связанной реализации](symbols-0238.md#sym-237992)

<a id="sym-238607"></a>

## UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerHierarchyInterfaces.h, строка 122 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerLegacyHierarchyInterface::UnregisterQueries(DataStorage::ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0238.md#sym-237994)

<a id="sym-238608"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 53 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_OneParam(FOnExtendViewMenu,TSharedPtr<FExtender>)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendViewMenu,TSharedPtr<FExtender>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-238609"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 54 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnOutlinerItemDoubleClick,ICoreProvider *,DataStorage::RowHandle,DataStorage::RowHandle)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnOutlinerItemDoubleClick,ICoreProvider *,DataStorage::RowHandle,DataStorage::RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-238610"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 55 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_OneParam(FOnExtendOptionsMenu,FMenuBuilder &)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendOptionsMenu,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-238611"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 56 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCanPopulate,ICoreProvider *,DataStorage::RowHandle)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanPopulate,ICoreProvider *,DataStorage::RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-238612"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 57 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_TwoParams(FOnCustomAddToToolbar,TSharedPtr<SHorizontalBox>,DataStorage::RowHandle)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomAddToToolbar,TSharedPtr<SHorizontalBox>,DataStorage::RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-238613"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 58 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_OneParam(FOnRegisterInteractiveFilters,SSceneOutliner &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRegisterInteractiveFilters,SSceneOutliner &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-238614"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnParams::FColumnPriorityRelation::FColumnPriorityRelation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 81 · prototype

```
UE::Editor::Outliner::FTedsOutlinerColumnParams::FColumnPriorityRelation::FColumnPriorityRelation(const EColumnPriorityRelation InPriorityRelation=EColumnPriorityRelation::None,const TWeakObjectPtr<const UScriptStruct> & InRelatedColumn=nullptr)
```

[Разбор связанной реализации](symbols-0239.md#sym-238001)

<a id="sym-238615"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 89 · prototype

```
UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams(const ESceneOutlinerColumnVisibility InInitialVisibility=ESceneOutlinerColumnVisibility::Visible,const EColumnPriorityGroup InPriorityGroup=EColumnPriorityGroup::Middle,const FColumnPriorityRelation & InPriorityRelation=FColumnPriorityRelation ())
```

[Разбор связанной реализации](symbols-0239.md#sym-238002)

<a id="sym-238616"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 94 · prototype

```
UE::Editor::Outliner::FTedsOutlinerColumnParams::FTedsOutlinerColumnParams(const EColumnPriorityGroup InPriorityGroup,const FColumnPriorityRelation & InPriorityRelation=FColumnPriorityRelation ())
```

[Разбор связанной реализации](symbols-0239.md#sym-238003)

<a id="sym-238617"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 109 · prototype

```
UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns={},const TMap<TWeakObjectPtr<const UScriptStruct>,FTedsOutlinerColumnParams> & InColumnParams={},const TArray<TSharedPtr<FColumnMetaData>> & InColumnMetaData={},const FMetaData & InGenericMetaData=FMetaData ())
```

[Разбор связанной реализации](symbols-0239.md#sym-238004)

<a id="sym-238618"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 115 · prototype

```
UE::Editor::Outliner::FTedsOutlinerColumnDescription::FTedsOutlinerColumnDescription(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns,const FMetaData & InGenericMetaData)
```

[Разбор связанной реализации](symbols-0239.md#sym-238005)

<a id="sym-238619"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 118 · prototype

```
const TArray<TWeakObjectPtr<const UScriptStruct>> & UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumns() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238006)

<a id="sym-238620"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetEffectiveColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 121 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetEffectiveColumns() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238007)

Комментарий исходника

```
Returns GetColumns() with ExcludedColumns filtered out.
```

<a id="sym-238621"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 123 · prototype

```
const FTedsOutlinerColumnParams * UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindColumnParams(const TWeakObjectPtr<const UScriptStruct> & InColumn) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238008)

<a id="sym-238622"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindOrAddColumnParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 124 · prototype

```
FTedsOutlinerColumnParams & UE::Editor::Outliner::FTedsOutlinerColumnDescription::FindOrAddColumnParams(const TWeakObjectPtr<const UScriptStruct> & InColumn)
```

[Разбор связанной реализации](symbols-0239.md#sym-238009)

<a id="sym-238623"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumnMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 125 · prototype

```
const TArray<TSharedPtr<FColumnMetaData>> & UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetColumnMetaData() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238010)

<a id="sym-238624"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetGenericMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 126 · prototype

```
FMetaData UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetGenericMetaData() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238011)

<a id="sym-238625"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::ExcludeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 129 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerColumnDescription::ExcludeColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InColumns)
```

[Разбор связанной реализации](symbols-0239.md#sym-238012)

Комментарий исходника

```
Mark columns as excluded.
```

<a id="sym-238626"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::IncludeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 132 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerColumnDescription::IncludeColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InColumns)
```

[Разбор связанной реализации](symbols-0239.md#sym-238013)

Комментарий исходника

```
Re-include columns that were previously excluded.
```

<a id="sym-238627"></a>

## UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetExcludedColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 134 · prototype

```
const TSet<TWeakObjectPtr<const UScriptStruct>> & UE::Editor::Outliner::FTedsOutlinerColumnDescription::GetExcludedColumns() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238014)

<a id="sym-238628"></a>

## UE::Editor::Outliner::FTedsOutlinerParams::FTedsOutlinerParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 159 · prototype

```
UE::Editor::Outliner::FTedsOutlinerParams::FTedsOutlinerParams(SSceneOutliner * InSceneOutliner)
```

[Разбор связанной реализации](symbols-0239.md#sym-238015)

<a id="sym-238629"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 243 · prototype

```
UE_API TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidget(DataStorage::ICoreProvider & Storage,DataStorage::IUiProvider & StorageUi,const DataStorage::IUiProvider::FPurposeID & Purpose,DataStorage::RowHandle TargetRow,const DataStorage::RowHandle OutlinerWidgetRow,ISceneOutlinerTreeItem & TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & RowItem,bool bInteractable=true)
```

[Разбор связанной реализации](symbols-0239.md#sym-238029)

Комментарий исходника

```
Helper function to create a label widget for a given row
```

<a id="sym-238630"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::FTedsOutlinerImpl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 253 · prototype

```
UE_API UE::Editor::Outliner::FTedsOutlinerImpl::FTedsOutlinerImpl(const FTedsOutlinerParams & InParams,ISceneOutlinerMode * InMode,bool bInHybridMode)
```

[Разбор связанной реализации](symbols-0239.md#sym-238016)

<a id="sym-238631"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::~FTedsOutlinerImpl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 254 · prototype

```
UE_API UE::Editor::Outliner::FTedsOutlinerImpl::~FTedsOutlinerImpl()
```

[Разбор связанной реализации](symbols-0239.md#sym-238025)

<a id="sym-238632"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::Init

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 256 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::Init()
```

[Разбор связанной реализации](symbols-0239.md#sym-238019)

<a id="sym-238633"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::FullRefresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 257 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::FullRefresh() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238022)

<a id="sym-238634"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 258 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsAdded(DataStorage::FRowHandleArrayView InRows)
```

[Разбор связанной реализации](symbols-0239.md#sym-238023)

<a id="sym-238635"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 259 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::OnMonitoredRowsRemoved(DataStorage::FRowHandleArrayView InRows)
```

[Разбор связанной реализации](symbols-0239.md#sym-238024)

<a id="sym-238636"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 262 · prototype

```
UE_API DataStorage::ICoreProvider * UE::Editor::Outliner::FTedsOutlinerImpl::GetStorage() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238073)

Комментарий исходника

```
TEDS construct getters
```

<a id="sym-238637"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageUI

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 263 · prototype

```
UE_API DataStorage::IUiProvider * UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageUI() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238074)

<a id="sym-238638"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageCompatibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 264 · prototype

```
UE_API DataStorage::ICompatibilityProvider * UE::Editor::Outliner::FTedsOutlinerImpl::GetStorageCompatibility() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238075)

<a id="sym-238639"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetSelectionSet

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 266 · prototype

```
UE_API UTypedElementSelectionSet * UE::Editor::Outliner::FTedsOutlinerImpl::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238076)

<a id="sym-238640"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 269 · prototype

```
UE_API FOnTedsOutlinerSelectionChanged & UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0239.md#sym-238077)

Комментарий исходника

```
Delegate fired when the selection changes, only if SelectionSet is set
```

<a id="sym-238641"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SetPendingSelectionType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 272 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::SetPendingSelectionType(ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0239.md#sym-238049)

Комментарий исходника

```
Set the selection type to broadcast with the next OnSelectionChanged event
```

<a id="sym-238642"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnHierarchyChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 275 · prototype

```
UE_API ISceneOutlinerHierarchy::FHierarchyChangedEvent & UE::Editor::Outliner::FTedsOutlinerImpl::OnHierarchyChanged()
```

[Разбор связанной реализации](symbols-0239.md#sym-238078)

Комментарий исходника

```
Delegate fired when the hierarchy changes due to item addition/removal/move
```

<a id="sym-238643"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 278 · prototype

```
UE::Editor::Outliner::FTedsOutlinerImpl::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsItemCompatible,const ISceneOutlinerTreeItem &)
```

Явное объявление · строки 278–278

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsItemCompatible,const ISceneOutlinerTreeItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-238644"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 283 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::SetSelection(const TArray<DataStorage::RowHandle> & InSelectedRows)
```

[Разбор связанной реализации](symbols-0239.md#sym-238028)

Комментарий исходника

```
Update the selection to the input rows, only if SelectionSet is set
This will use the TypedElementSelectionInterface to select/deselect elements
```

<a id="sym-238645"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidgetForItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 286 · prototype

```
UE_API TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerImpl::CreateLabelWidgetForItem(DataStorage::RowHandle TargetRow,ISceneOutlinerTreeItem & TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & RowItem,bool bIsInteractable=true) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238030)

Комментарий исходника

```
Helper function to create a label widget for a given row
```

<a id="sym-238646"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 289 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQuery(const FName & QueryName,const QueryHandle & InQueryHandle)
```

[Разбор связанной реализации](symbols-0239.md#sym-238031)

Комментарий исходника

```
Add an external query description to the Outliner
```

<a id="sym-238647"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 290 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQuery(const FName & QueryName)
```

[Разбор связанной реализации](symbols-0239.md#sym-238032)

<a id="sym-238648"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AppendExternalQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 293 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::AppendExternalQueries(DataStorage::FQueryDescription & OutQuery)
```

Комментарий исходника

```
Append all external queries into the given query description
```

<a id="sym-238649"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 296 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::AddExternalQueryFunction(const FName & QueryName,const TConstQueryFunction<bool> & InQueryFunction)
```

Комментарий исходника

```
Add an external query function to the Outliner
```

<a id="sym-238650"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 297 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RemoveExternalQueryFunction(const FName & QueryName)
```

[Разбор связанной реализации](symbols-0239.md#sym-238035)

<a id="sym-238651"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::AddClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 300 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::AddClassQueryFunction(const FName & ClassName,const TConstQueryFunction<bool> & InClassQueryFunction)
```

[Разбор связанной реализации](symbols-0239.md#sym-238036)

Комментарий исходника

```
Add an external class query function to the Outliner (uses OR)
```

<a id="sym-238652"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RemoveClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 301 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RemoveClassQueryFunction(const FName & ClassName)
```

[Разбор связанной реализации](symbols-0239.md#sym-238037)

<a id="sym-238653"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateItemsFromQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 304 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::CreateItemsFromQuery(TArray<FSceneOutlinerTreeItemPtr> & OutItems,ISceneOutlinerMode * InMode)
```

[Разбор связанной реализации](symbols-0239.md#sym-238054)

Комментарий исходника

```
Outliner specific functionality
```

<a id="sym-238654"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateChildren

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 305 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238055)

<a id="sym-238655"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetParentRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 308 · prototype

```
UE_API DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerImpl::GetParentRow(DataStorage::RowHandle InRowHandle)
```

[Разбор связанной реализации](symbols-0239.md#sym-238057)

Комментарий исходника

```
Get the parent row for a given row
```

<a id="sym-238656"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::ShouldForceShowParentRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 310 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerImpl::ShouldForceShowParentRows() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238058)

<a id="sym-238657"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RefreshQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 313 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RefreshQueries() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238059)

Комментарий исходника

```
Refresh the primary query node and its filters; use instead of RecompileQueries if the queries have not changed
```

<a id="sym-238658"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 316 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RecompileQueries()
```

[Разбор связанной реализации](symbols-0239.md#sym-238060)

Комментарий исходника

```
Recompile all queries used by this table viewer
```

<a id="sym-238659"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 319 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::UnregisterQueries()
```

[Разбор связанной реализации](symbols-0239.md#sym-238065)

Комментарий исходника

```
Unregister all queries used by this table viewer
```

<a id="sym-238660"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 321 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::Tick()
```

[Разбор связанной реализации](symbols-0239.md#sym-238068)

<a id="sym-238661"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 324 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerImpl::IsSorting() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238069)

Комментарий исходника

```
Sorting delegates
```

<a id="sym-238662"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 325 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerImpl::OnSort(FName ColumnName,TSharedPtr<const DataStorage::FColumnSorterInterface> ColumnSorter,EColumnSortMode::Type Direction,EColumnSortPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0239.md#sym-238070)

<a id="sym-238663"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::SortItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 327 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerImpl::SortItems(TArray<FSceneOutlinerTreeItemPtr> & Items,EColumnSortMode::Type Direction) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238071)

<a id="sym-238664"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetOutlinerRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 329 · prototype

```
UE_API DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerImpl::GetOutlinerRowHandle() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238050)

<a id="sym-238665"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::IncludeExcludeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 332 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::IncludeExcludeColumns(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> IncludedColumns,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ExcludedColumns)
```

[Разбор связанной реализации](symbols-0239.md#sym-238051)

Комментарий исходника

```
Exclude and include one or more columns from this outliner.
```

<a id="sym-238666"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetTotalRowCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 334 · prototype

```
UE_API int32 UE::Editor::Outliner::FTedsOutlinerImpl::GetTotalRowCount() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238052)

<a id="sym-238667"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetExpansionStateBridge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 336 · prototype

```
UE_API const FTedsOutlinerExpansionStateBridge & UE::Editor::Outliner::FTedsOutlinerImpl::GetExpansionStateBridge() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238053)

<a id="sym-238668"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 340 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::ClearSelection() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238066)

<a id="sym-238669"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::PostDataStorageUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 341 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::PostDataStorageUpdate()
```

[Разбор связанной реализации](symbols-0239.md#sym-238067)

<a id="sym-238670"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CreateFilterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 343 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::CreateFilterQueries()
```

[Разбор связанной реализации](symbols-0239.md#sym-238017)

<a id="sym-238671"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::CanDisplayRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 346 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerImpl::CanDisplayRow(DataStorage::RowHandle ItemRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238038)

Комментарий исходника

```
Check if this row can be displayed in this table viewer
```

<a id="sym-238672"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegisterTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 349 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RegisterTedsOutliner()
```

[Разбор связанной реализации](symbols-0239.md#sym-238039)

Комментарий исходника

```
Register this Teds Outliner with TEDS
```

<a id="sym-238673"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::ClearColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 351 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::ClearColumns() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238041)

<a id="sym-238674"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 352 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerImpl::RegenerateColumns(const FTedsOutlinerColumnDescription & ColumnDescription)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 959](symbols-0239.md#sym-238051)

<a id="sym-238675"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChangedHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 355 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerImpl::OnSelectionChangedHandler(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0239.md#sym-238048)

<a id="sym-238676"></a>

## UE::Editor::Outliner::FTedsOutlinerImpl::GetRowHandleFromOutlinerItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerImpl.h, строка 356 · prototype

```
RowHandle UE::Editor::Outliner::FTedsOutlinerImpl::GetRowHandleFromOutlinerItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238047)

<a id="sym-238677"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 22 · prototype

```
UE::Editor::Outliner::FTedsOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const DataStorage::RowHandle)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const DataStorage::RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-238678"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 23 · prototype

```
UE::Editor::Outliner::FTedsOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const DataStorage::RowHandle)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const DataStorage::RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-238679"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::Filter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 25 · function

```
bool UE::Editor::Outliner::FTedsOutlinerTreeItem::Filter(FFilterPredicate Pred) const
```

Возвращает результат Pred.Execute с аргументами RowHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Pred.Execute(RowHandle)
```

<a id="sym-238680"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetInteractiveState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 30 · function

```
bool UE::Editor::Outliner::FTedsOutlinerTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

Возвращает результат Pred.Execute с аргументами RowHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Pred.Execute(RowHandle)
```

<a id="sym-238681"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::FTedsOutlinerTreeItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 35 · prototype

```
UE::Editor::Outliner::FTedsOutlinerTreeItem::FTedsOutlinerTreeItem(const DataStorage::RowHandle & InRowHandle,const TWeakPtr<const FTedsOutlinerImpl> & InTedsOutlinerImpl)
```

[Разбор связанной реализации](symbols-0239.md#sym-238079)

<a id="sym-238682"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::IsValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 38 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerTreeItem::IsValid() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238080)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem Implementation
```

<a id="sym-238683"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetID

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 39 · prototype

```
FSceneOutlinerTreeItemID UE::Editor::Outliner::FTedsOutlinerTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238081)

<a id="sym-238684"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRootObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 40 · prototype

```
FFolder::FRootObject UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRootObject() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238082)

<a id="sym-238685"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetDisplayString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 41 · prototype

```
FString UE::Editor::Outliner::FTedsOutlinerTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238083)

<a id="sym-238686"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::CanInteract

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 42 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238084)

<a id="sym-238687"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateLabelWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0239.md#sym-238085)

<a id="sym-238688"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 45 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-0239.md#sym-238086)

Комментарий исходника

```
Generate a context menu for this item. Only called if *only* this item is selected.
```

<a id="sym-238689"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::OnExpansionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 46 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerTreeItem::OnExpansionChanged()
```

[Разбор связанной реализации](symbols-0239.md#sym-238087)

<a id="sym-238690"></a>

## UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerItem.h, строка 51 · prototype

```
DataStorage::RowHandle UE::Editor::Outliner::FTedsOutlinerTreeItem::GetRowHandle() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238088)

<a id="sym-238691"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 27 · prototype

```
UE_API UE::Editor::Outliner::FTedsOutlinerMode::FTedsOutlinerMode(const FTedsOutlinerParams & InParams)
```

[Разбор связанной реализации](symbols-0239.md#sym-238091)

<a id="sym-238692"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::~FTedsOutlinerMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 28 · prototype

```
UE_API UE::Editor::Outliner::FTedsOutlinerMode::~FTedsOutlinerMode()
```

[Разбор связанной реализации](symbols-0239.md#sym-238095)

<a id="sym-238693"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::Rebuild

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 31 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::Rebuild()
```

[Разбор связанной реализации](symbols-0239.md#sym-238096)

Комментарий исходника

```
ISceneOutlinerMode interface
```

<a id="sym-238694"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::SynchronizeSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 32 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::SynchronizeSelection()
```

[Разбор связанной реализации](symbols-0239.md#sym-238102)

<a id="sym-238695"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 33 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-0239.md#sym-238104)

<a id="sym-238696"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanInteract

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 34 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238106)

<a id="sym-238697"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetSelectionMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 35 · function

```
ESelectionMode::Type UE::Editor::Outliner::FTedsOutlinerMode::GetSelectionMode() const
```

AST · строки 35–35

```
35 Возвращает ESelectionMode::Multi
```

<a id="sym-238698"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanSupportDragAndDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 36 · function

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-238699"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateDragDropOperation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 37 · prototype

```
UE_API TSharedPtr<FDragDropOperation> UE::Editor::Outliner::FTedsOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238107)

<a id="sym-238700"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ParseDragDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 38 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238108)

<a id="sym-238701"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ValidateDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 39 · prototype

```
UE_API FSceneOutlinerDragValidationInfo UE::Editor::Outliner::FTedsOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238109)

<a id="sym-238702"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 40 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238110)

<a id="sym-238703"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 41 · prototype

```
UE_API TSharedPtr<SWidget> UE::Editor::Outliner::FTedsOutlinerMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0239.md#sym-238111)

<a id="sym-238704"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 42 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0239.md#sym-238103)

<a id="sym-238705"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 43 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::Tick()
```

[Разбор связанной реализации](symbols-0239.md#sym-238113)

<a id="sym-238706"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanPopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 44 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanPopulate() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238114)

<a id="sym-238707"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShowViewButton

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 45 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::ShowViewButton() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238116)

<a id="sym-238708"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::InitializeViewMenuExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 46 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0239.md#sym-238117)

<a id="sym-238709"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShowFilterOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 47 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::ShowFilterOptions() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238119)

<a id="sym-238710"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 48 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0239.md#sym-238097)

<a id="sym-238711"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnItemRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 49 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0239.md#sym-238099)

<a id="sym-238712"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetStatusText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 50 · prototype

```
UE_API FText UE::Editor::Outliner::FTedsOutlinerMode::GetStatusText() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238143)

<a id="sym-238713"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetStatusTextColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 51 · prototype

```
UE_API FSlateColor UE::Editor::Outliner::FTedsOutlinerMode::GetStatusTextColor() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238144)

<a id="sym-238714"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShowStatusBar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 52 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::ShowStatusBar() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238145)

<a id="sym-238715"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::BindCommands

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 53 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

[Разбор связанной реализации](symbols-0239.md#sym-238120)

<a id="sym-238716"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanRenameItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 54 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238124)

<a id="sym-238717"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanDelete

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 55 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanDelete() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238125)

<a id="sym-238718"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCut

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 56 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanCut() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238127)

<a id="sym-238719"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCopy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 57 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanCopy() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238129)

<a id="sym-238720"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanPaste

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 58 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanPaste() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238131)

<a id="sym-238721"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetRootObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 59 · prototype

```
UE_API FFolder::FRootObject UE::Editor::Outliner::FTedsOutlinerMode::GetRootObject() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238133)

<a id="sym-238722"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanCustomizeToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 60 · prototype

```
UE_API bool UE::Editor::Outliner::FTedsOutlinerMode::CanCustomizeToolbar() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238134)

<a id="sym-238723"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CustomAddToToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 61 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::CustomAddToToolbar(TSharedPtr<class SHorizontalBox> Toolbar)
```

[Разбор связанной реализации](symbols-0239.md#sym-238122)

<a id="sym-238724"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetFilteredRowCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 64 · prototype

```
UE_API int32 UE::Editor::Outliner::FTedsOutlinerMode::GetFilteredRowCount() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238135)

<a id="sym-238725"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CreateHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 68 · prototype

```
UE_API TUniquePtr<ISceneOutlinerHierarchy> UE::Editor::Outliner::FTedsOutlinerMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-0239.md#sym-238115)

<a id="sym-238726"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 70 · prototype

```
UE_API void UE::Editor::Outliner::FTedsOutlinerMode::OnSelectionChanged(ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0239.md#sym-238100)

Комментарий исходника

```
Called by TedsOutlinerImpl when the selection in TEDS changes
```

<a id="sym-238727"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnToggleAlwaysFrameSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 73 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnToggleAlwaysFrameSelection()
```

[Разбор связанной реализации](symbols-0239.md#sym-238139)

Комментарий исходника

```
Functions to expose default SceneOutliner Options to the UI
```

<a id="sym-238728"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::ShouldAlwaysFrameSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 74 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerMode::ShouldAlwaysFrameSelection() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238140)

<a id="sym-238729"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnToggleCollapseOutlinerTreeOnNewSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 76 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnToggleCollapseOutlinerTreeOnNewSelection()
```

[Разбор связанной реализации](symbols-0239.md#sym-238141)

<a id="sym-238730"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CollapseOutlinerTreeOnNewSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 77 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CollapseOutlinerTreeOnNewSelection() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238142)

<a id="sym-238731"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetMutableConfig

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 85 · prototype

```
struct:FTedsOutlinerModeConfig * UE::Editor::Outliner::FTedsOutlinerMode::GetMutableConfig()
```

[Разбор связанной реализации](symbols-0239.md#sym-238136)

Комментарий исходника

```
Get a mutable version of the TedsOutliner config for setting values.
@returns		The config for this TedsOutliner.
@note		If OutlinerIdentifier is not set for this outliner, it is not possible to store settings.
```

<a id="sym-238732"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::GetConstConfig

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 92 · prototype

```
const FTedsOutlinerModeConfig * UE::Editor::Outliner::FTedsOutlinerMode::GetConstConfig() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238137)

Комментарий исходника

```
Get a const version of the TedsOutliner config for getting values.
@returns		The config for this TedsOutliner.
@note		If OutlinerIdentifier is not set for this outliner, it is not possible to store settings.
```

<a id="sym-238733"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::SaveConfig

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 95 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerMode::SaveConfig()
```

[Разбор связанной реализации](symbols-0239.md#sym-238138)

Комментарий исходника

```
Save the config for this TedsOutliner
```

<a id="sym-238734"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::CanExecuteRename

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 98 · prototype

```
bool UE::Editor::Outliner::FTedsOutlinerMode::CanExecuteRename()
```

[Разбор связанной реализации](symbols-0239.md#sym-238123)

Комментарий исходника

```
Bound to the rename command.
```

<a id="sym-238735"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::OnExecuteRename

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 99 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerMode::OnExecuteRename()
```

[Разбор связанной реализации](symbols-0239.md#sym-238121)

<a id="sym-238736"></a>

## UE::Editor::Outliner::FTedsOutlinerMode::RegisterPendingItemActions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerMode.h, строка 107 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerMode::RegisterPendingItemActions(DataStorage::RowHandle Row,uint8 ItemActions)
```

[Разбор связанной реализации](symbols-0239.md#sym-238098)

Комментарий исходника

```
Register Select/Rename/ScrollIntoView actions to apply to a row's TreeItem the next time it is added to the tree.
NewItemActions (what OnItemAdded writes to) gets cleared at SSceneOutliner::Populate whenever PendingOperations is empty. 
For TEDS, the new row surfaces via RowMonitor on the next TEDS tick so a Populate pass with empty PendingOperations can fire in between, wiping the entry before SSceneOutliner::AddItemToTree ever sees it.
RegisterPendingItemActions bypasses that by storing the mask on the TEDS side and consuming it in FTedsOutlinerMode::OnItemAdded after the race window.
```

<a id="sym-238737"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::FTedsOutlinerModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 38 · prototype

```
UE::Editor::Outliner::FTedsOutlinerModule::FTedsOutlinerModule()
```

[Разбор связанной реализации](symbols-0239.md#sym-238153)

<a id="sym-238738"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 48 · prototype

```
TSharedRef<ISceneOutliner> UE::Editor::Outliner::FTedsOutlinerModule::CreateTedsOutliner(const FSceneOutlinerInitializationOptions & InInitOptions,const FTedsOutlinerParams & InInitTedsOptions) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238154)

Комментарий исходника

```
Creates a TEDS-Outliner widget

@param	InInitOptions						Programmer-driven configuration for the scene outliner
@param	InInitTedsOptions				Programmer-driven configuration for the TEDS queries that drive the outliner

@return	New scene outliner widget
```

<a id="sym-238739"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 52 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0239.md#sym-238157)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-238740"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 53 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0239.md#sym-238160)

<a id="sym-238741"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::GetLevelEditorTedsOutlinerColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 56 · prototype

```
FTedsOutlinerColumnDescription UE::Editor::Outliner::FTedsOutlinerModule::GetLevelEditorTedsOutlinerColumnDescription()
```

[Разбор связанной реализации](symbols-0239.md#sym-238161)

Комментарий исходника

```
Get the column description the default table viewer uses
```

<a id="sym-238742"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::GetTedsOutlinerTabName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 59 · prototype

```
FName UE::Editor::Outliner::FTedsOutlinerModule::GetTedsOutlinerTabName()
```

[Разбор связанной реализации](symbols-0239.md#sym-238168)

Комментарий исходника

```
The name of the tab the default table viewer is opened in
```

<a id="sym-238743"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::RegisterLevelEditorTedsOutlinerTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 63 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerModule::RegisterLevelEditorTedsOutlinerTab()
```

[Разбор связанной реализации](symbols-0239.md#sym-238165)

<a id="sym-238744"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::UnregisterLevelEditorTedsOutlinerTab

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 64 · prototype

```
void UE::Editor::Outliner::FTedsOutlinerModule::UnregisterLevelEditorTedsOutlinerTab()
```

[Разбор связанной реализации](symbols-0239.md#sym-238167)

<a id="sym-238745"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::OpenLevelEditorTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 65 · prototype

```
TSharedRef<SDockTab> UE::Editor::Outliner::FTedsOutlinerModule::OpenLevelEditorTedsOutliner(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0239.md#sym-238164)

<a id="sym-238746"></a>

## UE::Editor::Outliner::FTedsOutlinerModule::CreateLevelEditorTedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 66 · prototype

```
TSharedRef<SWidget> UE::Editor::Outliner::FTedsOutlinerModule::CreateLevelEditorTedsOutliner()
```

[Разбор связанной реализации](symbols-0239.md#sym-238162)

<a id="sym-238747"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::FTedsSceneOutlinerWorldFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 80 · prototype

```
UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::FTedsSceneOutlinerWorldFilter(const FName & InFilterName,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay=nullptr)
```

[Разбор связанной реализации](symbols-0239.md#sym-238170)

<a id="sym-238748"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::~FTedsSceneOutlinerWorldFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 82 · prototype

```
UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::~FTedsSceneOutlinerWorldFilter()
```

[Разбор связанной реализации](symbols-0239.md#sym-238171)

<a id="sym-238749"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::BuildWorldFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 84 · prototype

```
void UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::BuildWorldFilter()
```

[Разбор связанной реализации](symbols-0239.md#sym-238172)

<a id="sym-238750"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::QueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 86 · prototype

```
void UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::QueryFunction(TConstQueryContext<RowBatchInfo> Context,TResult<bool> & Result,TConstBatch<FTypedElementWorldColumn> WorldColumns)
```

[Разбор связанной реализации](symbols-0239.md#sym-238173)

<a id="sym-238751"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::SetUserChosenWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 88 · prototype

```
void UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::SetUserChosenWorld(const TWeakObjectPtr<UWorld> & InWorld)
```

[Разбор связанной реализации](symbols-0239.md#sym-238175)

<a id="sym-238752"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetRepresentingWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 90 · prototype

```
TWeakObjectPtr<UWorld> UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetRepresentingWorld() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238177)

<a id="sym-238753"></a>

## UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetUserChosenWorld

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/TedsOutlinerModule.h, строка 92 · prototype

```
TWeakObjectPtr<UWorld> UE::Editor::Outliner::FTedsSceneOutlinerWorldFilter::GetUserChosenWorld() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238176)

<a id="sym-238754"></a>

## UE::Editor::DataStorage::FOutlinerActorLayersWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 19 · prototype

```
void UE::Editor::DataStorage::FOutlinerActorLayersWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const Layers::FActorLayersColumn & Column) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238198)

<a id="sym-238755"></a>

## UOutlinerActorLayersWidgetFactory::~UOutlinerActorLayersWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 29 · prototype

```
UOutlinerActorLayersWidgetFactory::~UOutlinerActorLayersWidgetFactory()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238756"></a>

## UOutlinerActorLayersWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 31 · prototype

```
void UOutlinerActorLayersWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238192)

<a id="sym-238757"></a>

## FOutlinerActorLayersWidgetConstructor::FOutlinerActorLayersWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 41 · prototype

```
UE_API FOutlinerActorLayersWidgetConstructor::FOutlinerActorLayersWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238193)

<a id="sym-238758"></a>

## FOutlinerActorLayersWidgetConstructor::~FOutlinerActorLayersWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 42 · prototype

```
FOutlinerActorLayersWidgetConstructor::~FOutlinerActorLayersWidgetConstructor()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238759"></a>

## FOutlinerActorLayersWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 44 · prototype

```
UE_API FText FOutlinerActorLayersWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238194)

<a id="sym-238760"></a>

## FOutlinerActorLayersWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 48 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerActorLayersWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238195)

<a id="sym-238761"></a>

## FOutlinerActorLayersWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerActorLayersWidget.h, строка 55 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerActorLayersWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238197)

<a id="sym-238762"></a>

## UOutlinerCDOTextWidgetFactory::~UOutlinerCDOTextWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerCDOTextWidget.h, строка 22 · prototype

```
UOutlinerCDOTextWidgetFactory::~UOutlinerCDOTextWidgetFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238763"></a>

## UOutlinerCDOTextWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerCDOTextWidget.h, строка 24 · prototype

```
void UOutlinerCDOTextWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238199)

<a id="sym-238764"></a>

## FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerCDOTextWidget.h, строка 34 · prototype

```
FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238200)

<a id="sym-238765"></a>

## FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerCDOTextWidget.h, строка 35 · prototype

```
FOutlinerCDOTextWidgetConstructor::FOutlinerCDOTextWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238201)

<a id="sym-238766"></a>

## FOutlinerCDOTextWidgetConstructor::~FOutlinerCDOTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerCDOTextWidget.h, строка 36 · prototype

```
FOutlinerCDOTextWidgetConstructor::~FOutlinerCDOTextWidgetConstructor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238767"></a>

## FOutlinerCDOTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerCDOTextWidget.h, строка 38 · prototype

```
TSharedPtr<SWidget> FOutlinerCDOTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238202)

<a id="sym-238768"></a>

## UOutlinerContentBundleWidgetFactory::~UOutlinerContentBundleWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerContentBundleWidget.h, строка 19 · prototype

```
UOutlinerContentBundleWidgetFactory::~UOutlinerContentBundleWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238769"></a>

## UOutlinerContentBundleWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerContentBundleWidget.h, строка 21 · prototype

```
void UOutlinerContentBundleWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238204)

<a id="sym-238770"></a>

## FOutlinerContentBundleWidgetConstructor::FOutlinerContentBundleWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerContentBundleWidget.h, строка 31 · prototype

```
UE_API FOutlinerContentBundleWidgetConstructor::FOutlinerContentBundleWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238205)

<a id="sym-238771"></a>

## FOutlinerContentBundleWidgetConstructor::~FOutlinerContentBundleWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerContentBundleWidget.h, строка 32 · prototype

```
FOutlinerContentBundleWidgetConstructor::~FOutlinerContentBundleWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238772"></a>

## FOutlinerContentBundleWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerContentBundleWidget.h, строка 34 · prototype

```
UE_API FText FOutlinerContentBundleWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238206)

<a id="sym-238773"></a>

## FOutlinerContentBundleWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerContentBundleWidget.h, строка 38 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerContentBundleWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238207)

<a id="sym-238774"></a>

## UOutlinerDataLayerWidgetFactory::~UOutlinerDataLayerWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerDataLayerWidget.h, строка 19 · prototype

```
UOutlinerDataLayerWidgetFactory::~UOutlinerDataLayerWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238775"></a>

## UOutlinerDataLayerWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerDataLayerWidget.h, строка 21 · prototype

```
void UOutlinerDataLayerWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238208)

<a id="sym-238776"></a>

## FOutlinerDataLayerWidgetConstructor::FOutlinerDataLayerWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerDataLayerWidget.h, строка 31 · prototype

```
UE_API FOutlinerDataLayerWidgetConstructor::FOutlinerDataLayerWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238209)

<a id="sym-238777"></a>

## FOutlinerDataLayerWidgetConstructor::~FOutlinerDataLayerWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerDataLayerWidget.h, строка 32 · prototype

```
FOutlinerDataLayerWidgetConstructor::~FOutlinerDataLayerWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238778"></a>

## FOutlinerDataLayerWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerDataLayerWidget.h, строка 34 · prototype

```
UE_API FText FOutlinerDataLayerWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238210)

<a id="sym-238779"></a>

## FOutlinerDataLayerWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerDataLayerWidget.h, строка 38 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerDataLayerWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238211)

<a id="sym-238780"></a>

## UOutlinerIconWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 20 · prototype

```
void UOutlinerIconWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238235)

<a id="sym-238781"></a>

## FOutlinerIconWidgetLogic::~FOutlinerIconWidgetLogic

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 26 · prototype

```
FOutlinerIconWidgetLogic::~FOutlinerIconWidgetLogic()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238782"></a>

## FOutlinerIconWidgetLogic::GetOverrideBadgeFirstLayer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 28 · prototype

```
const FSlateBrush * FOutlinerIconWidgetLogic::GetOverrideBadgeFirstLayer(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238236)

<a id="sym-238783"></a>

## FOutlinerIconWidgetLogic::GetOverrideBadgeSecondLayer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 30 · prototype

```
const FSlateBrush * FOutlinerIconWidgetLogic::GetOverrideBadgeSecondLayer(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238237)

<a id="sym-238784"></a>

## FOutlinerIconWidgetLogic::GetOverrideTooltip

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 32 · prototype

```
FText FOutlinerIconWidgetLogic::GetOverrideTooltip(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238238)

<a id="sym-238785"></a>

## FOutlinerIconWidgetLogic::GetOverriddenState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 35 · prototype

```
EOverriddenState FOutlinerIconWidgetLogic::GetOverriddenState(const UE::Editor::DataStorage::ICoreProvider & Storage,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238239)

<a id="sym-238786"></a>

## FOutlinerIconWidgetConstructor::FOutlinerIconWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 45 · prototype

```
FOutlinerIconWidgetConstructor::FOutlinerIconWidgetConstructor(const UScriptStruct * InTypeInfo=StaticStruct ())
```

[Разбор связанной реализации](symbols-0239.md#sym-238240)

<a id="sym-238787"></a>

## FOutlinerIconWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 47 · prototype

```
TSharedPtr<SWidget> FOutlinerIconWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238241)

<a id="sym-238788"></a>

## FOutlinerIconWidgetConstructor::GetLogic

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIconWidget.h, строка 55 · prototype

```
const FOutlinerIconWidgetLogic & FOutlinerIconWidgetConstructor::GetLogic() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238245)

<a id="sym-238789"></a>

## UOutlinerIdNameWidgetFactory::~UOutlinerIdNameWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIdNameWidget.h, строка 19 · prototype

```
UOutlinerIdNameWidgetFactory::~UOutlinerIdNameWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238790"></a>

## UOutlinerIdNameWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIdNameWidget.h, строка 21 · prototype

```
void UOutlinerIdNameWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238246)

<a id="sym-238791"></a>

## FOutlinerIdNameWidgetConstructor::FOutlinerIdNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIdNameWidget.h, строка 31 · prototype

```
UE_API FOutlinerIdNameWidgetConstructor::FOutlinerIdNameWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238247)

<a id="sym-238792"></a>

## FOutlinerIdNameWidgetConstructor::~FOutlinerIdNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIdNameWidget.h, строка 32 · prototype

```
FOutlinerIdNameWidgetConstructor::~FOutlinerIdNameWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238793"></a>

## FOutlinerIdNameWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIdNameWidget.h, строка 34 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerIdNameWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238248)

<a id="sym-238794"></a>

## FOutlinerIdNameWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerIdNameWidget.h, строка 41 · prototype

```
UE_API FText FOutlinerIdNameWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238249)

<a id="sym-238795"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 19 · prototype

```
int32 UE::Editor::DataStorage::FLevelWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238286)

<a id="sym-238796"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 20 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FLevelWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238287)

<a id="sym-238797"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 21 · prototype

```
ESortType UE::Editor::DataStorage::FLevelWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238285)

<a id="sym-238798"></a>

## UE::Editor::DataStorage::FLevelWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 22 · prototype

```
FText UE::Editor::DataStorage::FLevelWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238284)

<a id="sym-238799"></a>

## UE::Editor::DataStorage::FLevelWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 28 · prototype

```
void UE::Editor::DataStorage::FLevelWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238288)

<a id="sym-238800"></a>

## UOutlinerLevelWidgetFactory::~UOutlinerLevelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 38 · prototype

```
UOutlinerLevelWidgetFactory::~UOutlinerLevelWidgetFactory()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238801"></a>

## UOutlinerLevelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 40 · prototype

```
void UOutlinerLevelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238290)

<a id="sym-238802"></a>

## FOutlinerLevelHeaderWidgetConstructor::FOutlinerLevelHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 50 · prototype

```
UE_API FOutlinerLevelHeaderWidgetConstructor::FOutlinerLevelHeaderWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238291)

<a id="sym-238803"></a>

## FOutlinerLevelHeaderWidgetConstructor::~FOutlinerLevelHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 51 · prototype

```
FOutlinerLevelHeaderWidgetConstructor::~FOutlinerLevelHeaderWidgetConstructor()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238804"></a>

## FOutlinerLevelHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 53 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerLevelHeaderWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238292)

<a id="sym-238805"></a>

## FOutlinerLevelWidgetConstructor::FOutlinerLevelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 67 · prototype

```
UE_API FOutlinerLevelWidgetConstructor::FOutlinerLevelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238293)

<a id="sym-238806"></a>

## FOutlinerLevelWidgetConstructor::~FOutlinerLevelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 68 · prototype

```
FOutlinerLevelWidgetConstructor::~FOutlinerLevelWidgetConstructor()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238807"></a>

## FOutlinerLevelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 70 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerLevelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238294)

<a id="sym-238808"></a>

## FOutlinerLevelWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 77 · prototype

```
UE_API FText FOutlinerLevelWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238296)

<a id="sym-238809"></a>

## FOutlinerLevelWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 81 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerLevelWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238297)

<a id="sym-238810"></a>

## FOutlinerLevelWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerLevelWidget.h, строка 86 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerLevelWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238298)

<a id="sym-238811"></a>

## UE::Editor::DataStorage::FMobilityWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 21 · prototype

```
void UE::Editor::DataStorage::FMobilityWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const FTedsActorMobilityColumn & Column) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238300)

<a id="sym-238812"></a>

## UOutlinerMobilityWidgetFactory::~UOutlinerMobilityWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 31 · prototype

```
UOutlinerMobilityWidgetFactory::~UOutlinerMobilityWidgetFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238813"></a>

## UOutlinerMobilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 33 · prototype

```
void UOutlinerMobilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238301)

<a id="sym-238814"></a>

## FOutlinerMobilityWidgetConstructor::FOutlinerMobilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 43 · prototype

```
UE_API FOutlinerMobilityWidgetConstructor::FOutlinerMobilityWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238302)

<a id="sym-238815"></a>

## FOutlinerMobilityWidgetConstructor::~FOutlinerMobilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 44 · prototype

```
FOutlinerMobilityWidgetConstructor::~FOutlinerMobilityWidgetConstructor()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238816"></a>

## FOutlinerMobilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 46 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerMobilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238303)

<a id="sym-238817"></a>

## FOutlinerMobilityWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerMobilityWidget.h, строка 53 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerMobilityWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238305)

<a id="sym-238818"></a>

## UOutlinerPinnedFactory::~UOutlinerPinnedFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 28 · prototype

```
UOutlinerPinnedFactory::~UOutlinerPinnedFactory()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238819"></a>

## UOutlinerPinnedFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 30 · prototype

```
void UOutlinerPinnedFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238308)

<a id="sym-238820"></a>

## FOutlinerPinnedWidgetConstructor::FOutlinerPinnedWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 39 · prototype

```
FOutlinerPinnedWidgetConstructor::FOutlinerPinnedWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238306)

<a id="sym-238821"></a>

## FOutlinerPinnedWidgetConstructor::~FOutlinerPinnedWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 40 · prototype

```
FOutlinerPinnedWidgetConstructor::~FOutlinerPinnedWidgetConstructor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238822"></a>

## FOutlinerPinnedWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 42 · prototype

```
FText FOutlinerPinnedWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238307)

<a id="sym-238823"></a>

## FOutlinerPinnedWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 46 · prototype

```
TSharedPtr<SWidget> FOutlinerPinnedWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238309)

<a id="sym-238824"></a>

## FOutlinerPinnedHeaderConstructor::FOutlinerPinnedHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 60 · prototype

```
FOutlinerPinnedHeaderConstructor::FOutlinerPinnedHeaderConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238310)

<a id="sym-238825"></a>

## FOutlinerPinnedHeaderConstructor::~FOutlinerPinnedHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 61 · prototype

```
FOutlinerPinnedHeaderConstructor::~FOutlinerPinnedHeaderConstructor()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238826"></a>

## FOutlinerPinnedHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 63 · prototype

```
TSharedPtr<SWidget> FOutlinerPinnedHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238311)

<a id="sym-238827"></a>

## TWidgetTypeTraits::SupportsInvalidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 74 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-238828"></a>

## STedsPinnedWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 83 · function

```
STedsPinnedWidget::SLATE_BEGIN_ARGS(STedsPinnedWidget)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-238829"></a>

## STedsPinnedWidget::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 84 · prototype

```
STedsPinnedWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-238830"></a>

## STedsPinnedWidget::OnMouseButtonDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 89 · prototype

```
UE_API FReply STedsPinnedWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238316)

<a id="sym-238831"></a>

## STedsPinnedWidget::OnMouseButtonDown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 90 · prototype

```
UE_API FReply STedsPinnedWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238317)

<a id="sym-238832"></a>

## STedsPinnedWidget::HandleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 92 · prototype

```
UE_API FReply STedsPinnedWidget::HandleClick()
```

[Разбор связанной реализации](symbols-0239.md#sym-238315)

<a id="sym-238833"></a>

## STedsPinnedWidget::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 93 · prototype

```
UE_API FSlateColor STedsPinnedWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238318)

<a id="sym-238834"></a>

## STedsPinnedWidget::SetIsPinned

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 96 · prototype

```
UE_API void STedsPinnedWidget::SetIsPinned(RowHandle InRow,bool bPinned)
```

[Разбор связанной реализации](symbols-0239.md#sym-238319)

Комментарий исходника

```
Toggle the pinned state of InRow in the data storage
```

<a id="sym-238835"></a>

## STedsPinnedWidget::CommitPinnedState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 104 · prototype

```
UE_API void STedsPinnedWidget::CommitPinnedState(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row,bool bPinned)
```

[Разбор связанной реализации](symbols-0239.md#sym-238320)

<a id="sym-238836"></a>

## STedsPinnedWidget::GetSelectedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 106 · prototype

```
UE_API void STedsPinnedWidget::GetSelectedRows(TArray<RowHandle> & OutSelectedRows) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238321)

<a id="sym-238837"></a>

## STedsPinnedWidget::GetDataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerPinnedWidget.h, строка 108 · prototype

```
UE_API UE::Editor::DataStorage::ICoreProvider * STedsPinnedWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0239.md#sym-238323)

<a id="sym-238838"></a>

## UOutlinerSubPackageWidgetFactory::~UOutlinerSubPackageWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerSubPackageWidget.h, строка 19 · prototype

```
UOutlinerSubPackageWidgetFactory::~UOutlinerSubPackageWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238839"></a>

## UOutlinerSubPackageWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerSubPackageWidget.h, строка 21 · prototype

```
void UOutlinerSubPackageWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238324)

<a id="sym-238840"></a>

## FOutlinerSubPackageWidgetConstructor::FOutlinerSubPackageWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerSubPackageWidget.h, строка 31 · prototype

```
UE_API FOutlinerSubPackageWidgetConstructor::FOutlinerSubPackageWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238325)

<a id="sym-238841"></a>

## FOutlinerSubPackageWidgetConstructor::~FOutlinerSubPackageWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerSubPackageWidget.h, строка 32 · prototype

```
FOutlinerSubPackageWidgetConstructor::~FOutlinerSubPackageWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238842"></a>

## FOutlinerSubPackageWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerSubPackageWidget.h, строка 34 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerSubPackageWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238326)

<a id="sym-238843"></a>

## FOutlinerSubPackageWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerSubPackageWidget.h, строка 41 · prototype

```
UE_API FText FOutlinerSubPackageWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238327)

<a id="sym-238844"></a>

## UOutlinerTextWidgetFactory::~UOutlinerTextWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 23 · prototype

```
UOutlinerTextWidgetFactory::~UOutlinerTextWidgetFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238845"></a>

## UOutlinerTextWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 25 · prototype

```
void UOutlinerTextWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238337)

<a id="sym-238846"></a>

## FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 35 · prototype

```
FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238338)

<a id="sym-238847"></a>

## FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 36 · prototype

```
FOutlinerTextWidgetConstructor::FOutlinerTextWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238339)

<a id="sym-238848"></a>

## FOutlinerTextWidgetConstructor::~FOutlinerTextWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 37 · prototype

```
FOutlinerTextWidgetConstructor::~FOutlinerTextWidgetConstructor()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238849"></a>

## FOutlinerTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 39 · prototype

```
TSharedPtr<SWidget> FOutlinerTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238340)

<a id="sym-238850"></a>

## FOutlinerTextWidgetConstructor::OnCommitText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 47 · prototype

```
void FOutlinerTextWidgetConstructor::OnCommitText(const FText & NewText,ETextCommit::Type Type,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow)
```

[Разбор связанной реализации](symbols-0239.md#sym-238341)

Комментарий исходника

```
! Updates the label columns with the given text.
```

<a id="sym-238851"></a>

## FOutlinerTextWidgetConstructor::OnVerifyText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 48 · prototype

```
bool FOutlinerTextWidgetConstructor::OnVerifyText(const FText & Label,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0239.md#sym-238342)

<a id="sym-238852"></a>

## FOutlinerTextWidgetConstructor::CreateEditableWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 54 · prototype

```
TSharedPtr<SWidget> FOutlinerTextWidgetConstructor::CreateEditableWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238343)

Комментарий исходника

```
! Virtual relay function so that deriving Constructors may edit the editable
! widget without having to override the whole CreateWidget procedure.
```

<a id="sym-238853"></a>

## FOutlinerTextWidgetConstructor::CreateNonEditableWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 63 · prototype

```
TSharedPtr<SWidget> FOutlinerTextWidgetConstructor::CreateNonEditableWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238344)

Комментарий исходника

```
! Virtual relay function so that deriving Constructors may edit the non-editable
! widget without having to override the whole CreateWidget procedure.
```

<a id="sym-238854"></a>

## FOutlinerTextWidgetConstructor::CreateEditableTextBlock

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 71 · prototype

```
TSharedPtr<SInlineEditableTextBlock> FOutlinerTextWidgetConstructor::CreateEditableTextBlock(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238345)

Комментарий исходника

```
! The actual function that creates the editable widget.
```

<a id="sym-238855"></a>

## FOutlinerTextWidgetConstructor::CreateNonEditableTextBlock

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerTextWidget.h, строка 77 · prototype

```
TSharedPtr<STextBlock> FOutlinerTextWidgetConstructor::CreateNonEditableTextBlock(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238346)

Комментарий исходника

```
! The actual function that creates the non-editable widget.
```

<a id="sym-238856"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 19 · prototype

```
void UE::Editor::DataStorage::FUncachedLightsWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238348)

<a id="sym-238857"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 25 · prototype

```
ESortType UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238349)

<a id="sym-238858"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 27 · prototype

```
FText UE::Editor::DataStorage::FUncachedLightsWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238350)

<a id="sym-238859"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 29 · prototype

```
int32 UE::Editor::DataStorage::FUncachedLightsWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238351)

<a id="sym-238860"></a>

## UE::Editor::DataStorage::FUncachedLightsWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 31 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FUncachedLightsWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238352)

<a id="sym-238861"></a>

## UOutlinerUncachedLightsWidgetFactory::~UOutlinerUncachedLightsWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 41 · prototype

```
UOutlinerUncachedLightsWidgetFactory::~UOutlinerUncachedLightsWidgetFactory()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238862"></a>

## UOutlinerUncachedLightsWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 43 · prototype

```
void UOutlinerUncachedLightsWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238353)

<a id="sym-238863"></a>

## FOutlinerUncachedLightsWidgetConstructor::FOutlinerUncachedLightsWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 53 · prototype

```
UE_API FOutlinerUncachedLightsWidgetConstructor::FOutlinerUncachedLightsWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238354)

<a id="sym-238864"></a>

## FOutlinerUncachedLightsWidgetConstructor::~FOutlinerUncachedLightsWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 54 · prototype

```
FOutlinerUncachedLightsWidgetConstructor::~FOutlinerUncachedLightsWidgetConstructor()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238865"></a>

## FOutlinerUncachedLightsWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 56 · prototype

```
UE_API TSharedPtr<SWidget> FOutlinerUncachedLightsWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238355)

<a id="sym-238866"></a>

## FOutlinerUncachedLightsWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 63 · prototype

```
UE_API FText FOutlinerUncachedLightsWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238357)

<a id="sym-238867"></a>

## FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 67 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238358)

<a id="sym-238868"></a>

## FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUncachedLightsWidget.h, строка 71 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerUncachedLightsWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238359)

<a id="sym-238869"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 16 · prototype

```
int32 UE::Editor::DataStorage::FUnsavedWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238362)

<a id="sym-238870"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 17 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FUnsavedWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238363)

<a id="sym-238871"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 18 · prototype

```
ESortType UE::Editor::DataStorage::FUnsavedWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238361)

<a id="sym-238872"></a>

## UE::Editor::DataStorage::FUnsavedWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 19 · prototype

```
FText UE::Editor::DataStorage::FUnsavedWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238360)

<a id="sym-238873"></a>

## UOutlinerUnsavedWidgetFactory::~UOutlinerUnsavedWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 29 · prototype

```
UOutlinerUnsavedWidgetFactory::~UOutlinerUnsavedWidgetFactory()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238874"></a>

## UOutlinerUnsavedWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 31 · prototype

```
void UOutlinerUnsavedWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238364)

<a id="sym-238875"></a>

## FOutlinerUnsavedWidgetConstructor::FOutlinerUnsavedWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 41 · prototype

```
FOutlinerUnsavedWidgetConstructor::FOutlinerUnsavedWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238365)

<a id="sym-238876"></a>

## FOutlinerUnsavedWidgetConstructor::~FOutlinerUnsavedWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 42 · prototype

```
FOutlinerUnsavedWidgetConstructor::~FOutlinerUnsavedWidgetConstructor()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238877"></a>

## FOutlinerUnsavedWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 44 · prototype

```
TSharedPtr<SWidget> FOutlinerUnsavedWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238368)

<a id="sym-238878"></a>

## FOutlinerUnsavedWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 51 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FOutlinerUnsavedWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238370)

<a id="sym-238879"></a>

## FOutlinerUnsavedWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 56 · prototype

```
FText FOutlinerUnsavedWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238371)

<a id="sym-238880"></a>

## FOutlinerUnsavedHeaderConstructor::FOutlinerUnsavedHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 66 · prototype

```
FOutlinerUnsavedHeaderConstructor::FOutlinerUnsavedHeaderConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238366)

<a id="sym-238881"></a>

## FOutlinerUnsavedHeaderConstructor::~FOutlinerUnsavedHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 67 · prototype

```
FOutlinerUnsavedHeaderConstructor::~FOutlinerUnsavedHeaderConstructor()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238882"></a>

## FOutlinerUnsavedHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerUnsavedWidget.h, строка 69 · prototype

```
TSharedPtr<SWidget> FOutlinerUnsavedHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238367)

<a id="sym-238883"></a>

## UOutlinerVisibilityWidgetFactory::~UOutlinerVisibilityWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 31 · prototype

```
UOutlinerVisibilityWidgetFactory::~UOutlinerVisibilityWidgetFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238884"></a>

## UOutlinerVisibilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 33 · prototype

```
void UOutlinerVisibilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238373)

<a id="sym-238885"></a>

## UOutlinerVisibilityHeaderFactory::~UOutlinerVisibilityHeaderFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 42 · prototype

```
UOutlinerVisibilityHeaderFactory::~UOutlinerVisibilityHeaderFactory()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238886"></a>

## UOutlinerVisibilityHeaderFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 44 · prototype

```
void UOutlinerVisibilityHeaderFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238376)

<a id="sym-238887"></a>

## FOutlinerVisibilityWidgetConstructor::FOutlinerVisibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 53 · prototype

```
FOutlinerVisibilityWidgetConstructor::FOutlinerVisibilityWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238372)

<a id="sym-238888"></a>

## FOutlinerVisibilityWidgetConstructor::~FOutlinerVisibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 54 · prototype

```
FOutlinerVisibilityWidgetConstructor::~FOutlinerVisibilityWidgetConstructor()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238889"></a>

## FOutlinerVisibilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 56 · prototype

```
TSharedPtr<SWidget> FOutlinerVisibilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238374)

<a id="sym-238890"></a>

## FOutlinerVisibilityHeaderConstructor::FOutlinerVisibilityHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 70 · prototype

```
FOutlinerVisibilityHeaderConstructor::FOutlinerVisibilityHeaderConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238375)

<a id="sym-238891"></a>

## FOutlinerVisibilityHeaderConstructor::~FOutlinerVisibilityHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 71 · prototype

```
FOutlinerVisibilityHeaderConstructor::~FOutlinerVisibilityHeaderConstructor()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238892"></a>

## FOutlinerVisibilityHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 73 · prototype

```
TSharedPtr<SWidget> FOutlinerVisibilityHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238377)

<a id="sym-238893"></a>

## TWidgetTypeTraits::SupportsInvalidation

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 84 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-238894"></a>

## STedsOutlinerVisibilityWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 93 · function

```
STedsOutlinerVisibilityWidget::SLATE_BEGIN_ARGS(STedsOutlinerVisibilityWidget)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-238895"></a>

## STedsOutlinerVisibilityWidget::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 94 · prototype

```
STedsOutlinerVisibilityWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-238896"></a>

## STedsOutlinerVisibilityWidget::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 102 · prototype

```
bool STedsOutlinerVisibilityWidget::IsEnabled() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238382)

Комментарий исходника

```
Returns whether the widget is enabled or not
```

<a id="sym-238897"></a>

## STedsOutlinerVisibilityWidget::CanCommitVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 105 · prototype

```
bool STedsOutlinerVisibilityWidget::CanCommitVisibility(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238383)

Комментарий исходника

```
Returns whether the item on the given row can commit visibility
```

<a id="sym-238898"></a>

## STedsOutlinerVisibilityWidget::GetBrush

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 108 · prototype

```
UE_API const FSlateBrush * STedsOutlinerVisibilityWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238391)

Комментарий исходника

```
Get the brush for this widget
```

<a id="sym-238899"></a>

## STedsOutlinerVisibilityWidget::OnDragDetected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 111 · prototype

```
UE_API FReply STedsOutlinerVisibilityWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238384)

Комментарий исходника

```
Start a new drag/drop operation for this widget
```

<a id="sym-238900"></a>

## STedsOutlinerVisibilityWidget::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 114 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238385)

Комментарий исходника

```
If a visibility drag drop operation has entered this widget, set its item to the new visibility state
```

<a id="sym-238901"></a>

## STedsOutlinerVisibilityWidget::HandleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 116 · prototype

```
UE_API FReply STedsOutlinerVisibilityWidget::HandleClick()
```

[Разбор связанной реализации](symbols-0239.md#sym-238386)

<a id="sym-238902"></a>

## STedsOutlinerVisibilityWidget::OnMouseButtonDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 118 · prototype

```
UE_API FReply STedsOutlinerVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238387)

<a id="sym-238903"></a>

## STedsOutlinerVisibilityWidget::OnMouseButtonDown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 121 · prototype

```
UE_API FReply STedsOutlinerVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238388)

Комментарий исходника

```
Called when the mouse button is pressed down on this widget
```

<a id="sym-238904"></a>

## STedsOutlinerVisibilityWidget::OnMouseButtonUp

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 124 · prototype

```
UE_API FReply STedsOutlinerVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238389)

Комментарий исходника

```
Process a mouse up message
```

<a id="sym-238905"></a>

## STedsOutlinerVisibilityWidget::OnMouseCaptureLost

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 127 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0239.md#sym-238390)

Комментарий исходника

```
Called when this widget had captured the mouse, but that capture has been revoked for some reason.
```

<a id="sym-238906"></a>

## STedsOutlinerVisibilityWidget::ShouldPropagateVisibilityChangeOnChildren

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 130 · function

```
bool STedsOutlinerVisibilityWidget::ShouldPropagateVisibilityChangeOnChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-238907"></a>

## STedsOutlinerVisibilityWidget::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 132 · prototype

```
UE_API FSlateColor STedsOutlinerVisibilityWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238392)

<a id="sym-238908"></a>

## STedsOutlinerVisibilityWidget::IsVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 135 · prototype

```
UE_API bool STedsOutlinerVisibilityWidget::IsVisible() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238393)

Комментарий исходника

```
Check if the TargetRow Object is Visible
```

<a id="sym-238909"></a>

## STedsOutlinerVisibilityWidget::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 138 · prototype

```
UE_API bool STedsOutlinerVisibilityWidget::IsSelected() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238394)

Комментарий исходника

```
Check if the TargetRow Object is Selected
```

<a id="sym-238910"></a>

## STedsOutlinerVisibilityWidget::SetIsVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 141 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::SetIsVisible(RowHandle InRow,const bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsToAppendTo=nullptr)
```

[Разбор связанной реализации](symbols-0239.md#sym-238395)

Комментарий исходника

```
Set the item this widget is responsible for to be hidden or shown
```

<a id="sym-238911"></a>

## STedsOutlinerVisibilityWidget::CommitVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 159 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::CommitVisibility(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row,bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsToAppendTo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238396)

Комментарий исходника

```
Commit the visibility state into the Rows DataStorage. Will trigger a SyncBackToWorld manually but the object is never dirtied.
```

<a id="sym-238912"></a>

## STedsOutlinerVisibilityWidget::SetVisibility_Recursive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 163 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::SetVisibility_Recursive(UE::Editor::DataStorage::ICoreProvider & DataStorage,RowHandle Row,TSharedPtr<UE::Editor::DataStorage::IHierarchyViewerDataInterface> HierarchyData,bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsToAppendTo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238397)

Комментарий исходника

```
Recursive internal method to set visibility on a row and all its children.
```

<a id="sym-238913"></a>

## STedsOutlinerVisibilityWidget::SetVisibility_Recursive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 168 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::SetVisibility_Recursive(UE::Editor::DataStorage::ICoreProvider & DataStorage,FSceneOutlinerTreeItemPtr TreeItem,bool bVisible,UE::Editor::DataStorage::FRowHandleArray * ChangedRowsToAppendTo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238399)

Комментарий исходника

```
Legacy method to work on Outliner tree items since they don't use the new hierarchy interface yet.
```

<a id="sym-238914"></a>

## STedsOutlinerVisibilityWidget::GetTreeItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 172 · prototype

```
UE_API FSceneOutlinerTreeItemPtr STedsOutlinerVisibilityWidget::GetTreeItem(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238400)

Комментарий исходника

```
Returns the tree item associated with this widget.
```

<a id="sym-238915"></a>

## STedsOutlinerVisibilityWidget::GetDataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 174 · prototype

```
UE_API UE::Editor::DataStorage::ICoreProvider * STedsOutlinerVisibilityWidget::GetDataStorage()
```

[Разбор связанной реализации](symbols-0239.md#sym-238401)

<a id="sym-238916"></a>

## STedsOutlinerVisibilityWidget::GetDataStorageUI

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 175 · prototype

```
UE_API UE::Editor::DataStorage::ICoreProvider * STedsOutlinerVisibilityWidget::GetDataStorageUI()
```

[Разбор связанной реализации](symbols-0239.md#sym-238402)

<a id="sym-238917"></a>

## STedsOutlinerVisibilityWidget::GetDataStorageCompatibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 176 · prototype

```
UE_API UE::Editor::DataStorage::ICompatibilityProvider * STedsOutlinerVisibilityWidget::GetDataStorageCompatibility()
```

[Разбор связанной реализации](symbols-0239.md#sym-238403)

<a id="sym-238918"></a>

## STedsOutlinerVisibilityWidget::GetSelectedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerVisibilityWidget.h, строка 178 · prototype

```
UE_API void STedsOutlinerVisibilityWidget::GetSelectedRows(TArray<RowHandle> & OutSelectedRows) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238404)

<a id="sym-238919"></a>

## UOutlinerWorldLevelLabelWidgetFactory::~UOutlinerWorldLevelLabelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerWorldLevelLabelWidget.h, строка 15 · prototype

```
UOutlinerWorldLevelLabelWidgetFactory::~UOutlinerWorldLevelLabelWidgetFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238920"></a>

## UOutlinerWorldLevelLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerWorldLevelLabelWidget.h, строка 17 · prototype

```
void UOutlinerWorldLevelLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238406)

<a id="sym-238921"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerWorldLevelLabelWidget.h, строка 27 · prototype

```
FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238407)

<a id="sym-238922"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerWorldLevelLabelWidget.h, строка 28 · prototype

```
FOutlinerWorldLevelLabelWidgetConstructor::FOutlinerWorldLevelLabelWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238408)

<a id="sym-238923"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::~FOutlinerWorldLevelLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerWorldLevelLabelWidget.h, строка 29 · prototype

```
FOutlinerWorldLevelLabelWidgetConstructor::~FOutlinerWorldLevelLabelWidgetConstructor()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238924"></a>

## FOutlinerWorldLevelLabelWidgetConstructor::CreateEditableWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/OutlinerWorldLevelLabelWidget.h, строка 32 · prototype

```
TSharedPtr<SWidget> FOutlinerWorldLevelLabelWidgetConstructor::CreateEditableWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238409)

<a id="sym-238925"></a>

## UTedsOutlinerWidgetFactory::~UTedsOutlinerWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 45 · prototype

```
UTedsOutlinerWidgetFactory::~UTedsOutlinerWidgetFactory()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238926"></a>

## UTedsOutlinerWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 47 · prototype

```
UE_API void UTedsOutlinerWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238416)

<a id="sym-238927"></a>

## UTedsOutlinerWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 49 · prototype

```
UE_API void UTedsOutlinerWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238417)

<a id="sym-238928"></a>

## UTedsOutlinerWidgetFactory::RegisterExternalFilterProvider

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 54 · prototype

```
UE_API void UTedsOutlinerWidgetFactory::RegisterExternalFilterProvider(FName ProviderName,FExternalFilterProvider Provider)
```

[Разбор связанной реализации](symbols-0239.md#sym-238410)

<a id="sym-238929"></a>

## UTedsOutlinerWidgetFactory::UnregisterExternalFilterProvider

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 55 · prototype

```
UE_API void UTedsOutlinerWidgetFactory::UnregisterExternalFilterProvider(FName ProviderName)
```

[Разбор связанной реализации](symbols-0239.md#sym-238411)

<a id="sym-238930"></a>

## UTedsOutlinerWidgetFactory::CallExternalFilterProviders

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 56 · prototype

```
UE_API void UTedsOutlinerWidgetFactory::CallExternalFilterProviders(TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters,UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238412)

<a id="sym-238931"></a>

## FTedsSceneOutlinerWidgetConstructor::FTedsSceneOutlinerWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 68 · prototype

```
FTedsSceneOutlinerWidgetConstructor::FTedsSceneOutlinerWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238418)

<a id="sym-238932"></a>

## FTedsSceneOutlinerWidgetConstructor::~FTedsSceneOutlinerWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 69 · prototype

```
FTedsSceneOutlinerWidgetConstructor::~FTedsSceneOutlinerWidgetConstructor()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238933"></a>

## FTedsSceneOutlinerWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 75 · prototype

```
TSharedPtr<SWidget> FTedsSceneOutlinerWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238419)

Комментарий исходника

```
Constructs the Outliner Widget. If overridden, ensure that the resulting SSceneOutliner is
referenced in an added FSceneOutlinerColumn on the WidgetRow and the TabIdentifier is gotten via metadata
```

<a id="sym-238934"></a>

## FTedsSceneOutlinerWidgetConstructor::PostOutlinerCreated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 83 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::PostOutlinerCreated(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle OutlinerRow)
```

[Разбор связанной реализации](symbols-0239.md#sym-238420)

Комментарий исходника

```
Called after the Outliner and its row are created. Override to perform post-creation setup such as adding the settings cache column
```

<a id="sym-238935"></a>

## FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 85 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetSceneOutlinerInitializationOptions(FSceneOutlinerInitializationOptions & InitOptions)
```

[Разбор связанной реализации](symbols-0239.md#sym-238422)

Комментарий исходника

```
Adds parameters to the default (non-TEDS) SceneOutlinerInitializationOptions used to create the SSceneOutliner
```

<a id="sym-238936"></a>

## FTedsSceneOutlinerWidgetConstructor::GetQueryDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 87 · prototype

```
UE::Editor::DataStorage::FQueryDescription FTedsSceneOutlinerWidgetConstructor::GetQueryDescription() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238425)

Комментарий исходника

```
Gets the query description that will be used to populate rows in this Teds Outliner
```

<a id="sym-238937"></a>

## FTedsSceneOutlinerWidgetConstructor::GetColumnDescription

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 89 · prototype

```
UE::Editor::Outliner::FTedsOutlinerColumnDescription FTedsSceneOutlinerWidgetConstructor::GetColumnDescription() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238426)

Комментарий исходника

```
Gets the columns to display in this Teds Outliner and any additional metadata
```

<a id="sym-238938"></a>

## FTedsSceneOutlinerWidgetConstructor::GetFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 91 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238427)

Комментарий исходника

```
Adds FTedsOutlinerFilters to an array used to populate the Outliner FilterBar
```

<a id="sym-238939"></a>

## FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 94 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetShowOptionsFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TMap<FName,TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238428)

Комментарий исходника

```
Adds FTedsOutlinerFilters to an array used to populate the Outliner Show Options
```

<a id="sym-238940"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 96 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetInitializeViewMenuExtender(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

[Разбор связанной реализации](symbols-0239.md#sym-238435)

<a id="sym-238941"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnItemDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 98 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetOnItemDoubleClick(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

[Разбор связанной реализации](symbols-0239.md#sym-238445)

Комментарий исходника

```
Binds the delegate called before default double-click behavior
```

<a id="sym-238942"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCanPopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 100 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetOnCanPopulate(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

[Разбор связанной реализации](symbols-0239.md#sym-238447)

Комментарий исходника

```
Binds the delegate called during Tick for whether the Outliner should Populate
```

<a id="sym-238943"></a>

## FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 102 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetInitializeOptionsMenuExtender(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0239.md#sym-238449)

Комментарий исходника

```
Binds the delegate that injects entries into the "Options" section of the View Menu
```

<a id="sym-238944"></a>

## FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 104 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetExpansionStateBridge(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

[Разбор связанной реализации](symbols-0239.md#sym-238456)

Комментарий исходника

```
Binds the delegate called on item expansion state change
```

<a id="sym-238945"></a>

## FTedsSceneOutlinerWidgetConstructor::GetAdditionalObserverQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 106 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetAdditionalObserverQueries(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams)
```

[Разбор связанной реализации](symbols-0239.md#sym-238459)

Комментарий исходника

```
Gets any additional observer queries
```

<a id="sym-238946"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 108 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetOnCustomAddToToolbar(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0239.md#sym-238460)

Комментарий исходника

```
Binds the delegate fired by the mode's CustomAddToToolbar so the widget can extend the outliner toolbar
```

<a id="sym-238947"></a>

## FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 110 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetOnRegisterInteractiveFilters(UE::Editor::Outliner::FTedsOutlinerParams & OutlinerParams,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0239.md#sym-238492)

Комментарий исходника

```
Registers interactive filters
```

<a id="sym-238948"></a>

## FTedsSceneOutlinerWidgetConstructor::ShowRowHandleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 112 · prototype

```
bool FTedsSceneOutlinerWidgetConstructor::ShowRowHandleColumn() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238463)

Комментарий исходника

```
Whether we should add the Row Handle column to the Outliner, by default this is controlled by a CVar
```

<a id="sym-238949"></a>

## FTedsSceneOutlinerWidgetConstructor::ForceShowParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 114 · prototype

```
bool FTedsSceneOutlinerWidgetConstructor::ForceShowParents() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238464)

Комментарий исходника

```
Whether Parent rows should be force added back when filtered or searched out
```

<a id="sym-238950"></a>

## FTedsSceneOutlinerWidgetConstructor::UseDefaultObservers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 116 · prototype

```
bool FTedsSceneOutlinerWidgetConstructor::UseDefaultObservers() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238465)

Комментарий исходника

```
Whether the Teds Outliner will create observers to track addition/removal of rows and update
```

<a id="sym-238951"></a>

## FTedsSceneOutlinerWidgetConstructor::ShowViewButton

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 118 · prototype

```
bool FTedsSceneOutlinerWidgetConstructor::ShowViewButton() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238466)

Комментарий исходника

```
Whether the Teds Outliner will create a view button (settings cog) pre-populated with hierarchy actions
```

<a id="sym-238952"></a>

## FTedsSceneOutlinerWidgetConstructor::GetHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 120 · prototype

```
TSharedPtr<UE::Editor::Outliner::ITedsOutlinerHierarchyDataInterface> FTedsSceneOutlinerWidgetConstructor::GetHierarchyData(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238467)

Комментарий исходника

```
Gets the defined hierarchy to show, if nullptr, a flat list will be presented
```

<a id="sym-238953"></a>

## FTedsSceneOutlinerWidgetConstructor::GetSelectionSet

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 122 · prototype

```
UTypedElementSelectionSet * FTedsSceneOutlinerWidgetConstructor::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238468)

Комментарий исходника

```
Gets the selection set to use for this Outliner, if nullptr it doesn't propagate tree selection through TypedElementSelectionInterface
```

<a id="sym-238954"></a>

## FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 125 · prototype

```
TMap<FName,TVariant<UE::Editor::DataStorage::QueryHandle,UE::Editor::DataStorage::Queries::TConstQueryFunction<bool>>> FTedsSceneOutlinerWidgetConstructor::GetLegacyFilterConversionMap(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238469)

<a id="sym-238955"></a>

## FTedsSceneOutlinerWidgetConstructor::GetLevelEditorSceneOutlinerInitOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 129 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::GetLevelEditorSceneOutlinerInitOptions(FSceneOutlinerInitializationOptions & OutInitOptions) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238472)

Комментарий исходника

```
Gets the FSceneOutlinerInitializationOptions defined in the Level Editor for the Scene Outliner to be used as the default
```

<a id="sym-238956"></a>

## FTedsSceneOutlinerWidgetConstructor::AddFavoriteFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 134 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::AddFavoriteFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238473)

<a id="sym-238957"></a>

## FTedsSceneOutlinerWidgetConstructor::AddAlertFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 135 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::AddAlertFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238474)

<a id="sym-238958"></a>

## FTedsSceneOutlinerWidgetConstructor::AddSCCFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 136 · prototype

```
void FTedsSceneOutlinerWidgetConstructor::AddSCCFilters(UE::Editor::DataStorage::ICoreProvider * DataStorage,TArray<TSharedPtr<UE::Editor::Outliner::FTedsOutlinerFilter>> & Filters) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238479)

<a id="sym-238959"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::FTedsSceneOutlinerActorEditorContextSubsystemFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 145 · prototype

```
FTedsSceneOutlinerActorEditorContextSubsystemFilter::FTedsSceneOutlinerActorEditorContextSubsystemFilter(const FName & InFilterName,const FText InFilterDisplayName,const FText InFilterTooltip,const UE::Editor::DataStorage::Queries::TConstQueryFunction<bool> & InFilterQuery)
```

[Разбор связанной реализации](symbols-0239.md#sym-238486)

<a id="sym-238960"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::~FTedsSceneOutlinerActorEditorContextSubsystemFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 148 · prototype

```
FTedsSceneOutlinerActorEditorContextSubsystemFilter::~FTedsSceneOutlinerActorEditorContextSubsystemFilter()
```

[Разбор связанной реализации](symbols-0239.md#sym-238487)

<a id="sym-238961"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::ActiveStateChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 150 · prototype

```
void FTedsSceneOutlinerActorEditorContextSubsystemFilter::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-0239.md#sym-238488)

<a id="sym-238962"></a>

## FTedsSceneOutlinerActorEditorContextSubsystemFilter::OnActorEditorContextSubsystemChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 151 · prototype

```
void FTedsSceneOutlinerActorEditorContextSubsystemFilter::OnActorEditorContextSubsystemChanged() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238489)

<a id="sym-238963"></a>

## FTedsSceneOutlinerCurrentDataLayerFilter::FTedsSceneOutlinerCurrentDataLayerFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 164 · prototype

```
FTedsSceneOutlinerCurrentDataLayerFilter::FTedsSceneOutlinerCurrentDataLayerFilter(const FName & InFilterName)
```

[Разбор связанной реализации](symbols-0239.md#sym-238491)

<a id="sym-238964"></a>

## FTedsSceneOutlinerCurrentContentBundleFilter::FTedsSceneOutlinerCurrentContentBundleFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SceneOutlinerWidget.h, строка 170 · prototype

```
FTedsSceneOutlinerCurrentContentBundleFilter::FTedsSceneOutlinerCurrentContentBundleFilter(const FName & InFilterName)
```

[Разбор связанной реализации](symbols-0239.md#sym-238499)

<a id="sym-238965"></a>

## USocketWidgetFactory::~USocketWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SocketWidget.h, строка 19 · prototype

```
USocketWidgetFactory::~USocketWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238966"></a>

## USocketWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SocketWidget.h, строка 21 · prototype

```
void USocketWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238500)

<a id="sym-238967"></a>

## FSocketWidgetConstructor::FSocketWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SocketWidget.h, строка 31 · prototype

```
UE_API FSocketWidgetConstructor::FSocketWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238501)

<a id="sym-238968"></a>

## FSocketWidgetConstructor::~FSocketWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SocketWidget.h, строка 32 · prototype

```
FSocketWidgetConstructor::~FSocketWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238969"></a>

## FSocketWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SocketWidget.h, строка 34 · prototype

```
UE_API TSharedPtr<SWidget> FSocketWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238502)

<a id="sym-238970"></a>

## FSocketWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/SocketWidget.h, строка 41 · prototype

```
UE_API FText FSocketWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238503)

<a id="sym-238971"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 19 · prototype

```
FText UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238504)

<a id="sym-238972"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 20 · prototype

```
ESortType UE::Editor::DataStorage::FTypeInfoWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0239.md#sym-238505)

<a id="sym-238973"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 21 · prototype

```
int32 UE::Editor::DataStorage::FTypeInfoWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238507)

<a id="sym-238974"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 22 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FTypeInfoWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238508)

<a id="sym-238975"></a>

## UE::Editor::DataStorage::FTypeInfoWidgetSearcher::GetSearchableString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 28 · prototype

```
void UE::Editor::DataStorage::FTypeInfoWidgetSearcher::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238509)

<a id="sym-238976"></a>

## UTypeInfoWidgetFactory::~UTypeInfoWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 38 · prototype

```
UTypeInfoWidgetFactory::~UTypeInfoWidgetFactory()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238977"></a>

## UTypeInfoWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 40 · prototype

```
void UTypeInfoWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238510)

<a id="sym-238978"></a>

## FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 50 · prototype

```
UE_API FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238511)

<a id="sym-238979"></a>

## FTypeInfoWidgetConstructor::~FTypeInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 51 · prototype

```
FTypeInfoWidgetConstructor::~FTypeInfoWidgetConstructor()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238980"></a>

## FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 54 · prototype

```
UE_API FTypeInfoWidgetConstructor::FTypeInfoWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0239.md#sym-238512)

<a id="sym-238981"></a>

## FTypeInfoWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 56 · prototype

```
UE_API TSharedPtr<SWidget> FTypeInfoWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238513)

<a id="sym-238982"></a>

## FTypeInfoWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 63 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FTypeInfoWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238514)

<a id="sym-238983"></a>

## FTypeInfoWidgetConstructor::ConstructColumnSearchers

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 68 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FTypeInfoWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238515)

<a id="sym-238984"></a>

## FTypeInfoWidgetConstructor::CreateTextWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/TypeInfoWidget.h, строка 75 · prototype

```
TSharedRef<SWidget> FTypeInfoWidgetConstructor::CreateTextWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow)
```

[Разбор связанной реализации](symbols-0239.md#sym-238516)

<a id="sym-238985"></a>

## UVisibilityWidgetFactory::~UVisibilityWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/VisibilityWidget.h, строка 23 · prototype

```
UVisibilityWidgetFactory::~UVisibilityWidgetFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238986"></a>

## UVisibilityWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/VisibilityWidget.h, строка 25 · prototype

```
UE_API void UVisibilityWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0239.md#sym-238519)

<a id="sym-238987"></a>

## FVisibilityWidgetConstructor::FVisibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/VisibilityWidget.h, строка 34 · prototype

```
UE_API FVisibilityWidgetConstructor::FVisibilityWidgetConstructor()
```

[Разбор связанной реализации](symbols-0239.md#sym-238518)

<a id="sym-238988"></a>

## FVisibilityWidgetConstructor::~FVisibilityWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/VisibilityWidget.h, строка 35 · prototype

```
FVisibilityWidgetConstructor::~FVisibilityWidgetConstructor()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-238989"></a>

## FVisibilityWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Public/Widgets/VisibilityWidget.h, строка 37 · prototype

```
UE_API TSharedPtr<SWidget> FVisibilityWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0239.md#sym-238520)

<a id="sym-238990"></a>

## UE::Editor::DataStorage::Testing::__anonc9d371960111::KeyCompare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/NaturalSortKeyTests.cpp, строка 21 · function

```
int32 UE::Editor::DataStorage::Testing::__anonc9d371960111::KeyCompare(const TCHAR * A,const TCHAR * B)
```

AST · строки 21–26

```
23 Возвращает CompareNaturalSortKeys( BuildNaturalSortKey(FStringView(A)), BuildNaturalSortKey(FStringView(B)))
```

<a id="sym-238991"></a>

## __anonc9d371960202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/NaturalSortKeyTests.cpp, строка 61 · function

```
bool __anonc9d371960202(const TCHAR* A, const TCHAR* B)
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — []
62 Объявляет — const int32 Forward = KeyCompare(A, B);
63 Объявляет — const int32 Reverse = KeyCompare(B, A);
64 Возвращает (Forward < 0 && Reverse > 0) || (Forward > 0 && Reverse < 0) || (Forward == 0 && Reverse == 0)
```

<a id="sym-238992"></a>

## GetPriorityFromMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 12 · function

```
uint8 GetPriorityFromMap(const TWeakObjectPtr<const UScriptStruct> & ColumnType,const TMap<TWeakObjectPtr<const UScriptStruct>,uint8> & PriorityMap)
```

AST · строки 12–19

```
14 Если (const uint8* Priority = PriorityMap.Find(ColumnType))
16   Возвращает *Priority
18 Возвращает UINT8_MAX
```

<a id="sym-238993"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 44 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-238994"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 45 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-238995"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 70 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-238996"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 71 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-238997"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 101 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-238998"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 102 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-238999"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 132 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-239000"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 133 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

