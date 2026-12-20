# Записи 1020001–1021000

[По модулям](README.md) · [Предыдущий том](symbols-1020.md) · [Следующий том](symbols-1022.md)

<a id="sym-1020001"></a>

## FContentBrowserDataFilterCacheIDOwner::FContentBrowserDataFilterCacheIDOwner

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 433 · function

```
FContentBrowserDataFilterCacheIDOwner::FContentBrowserDataFilterCacheIDOwner(FContentBrowserDataFilterCacheIDOwner && Other)
```

AST · строки 433–439

```
434 Инициализирует — : ID(Other.ID) , DataSource(MoveTemp(Other.DataSource))
437 Записывает в Other.ID значение INDEX_NONE
438 Вызывает Other.DataSource.Reset()
```

<a id="sym-1020002"></a>

## FContentBrowserDataFilterCacheIDOwner::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 441 · function

```
FContentBrowserDataFilterCacheIDOwner & FContentBrowserDataFilterCacheIDOwner::operator =(FContentBrowserDataFilterCacheIDOwner && Other)
```

Границы Ctags · строки 441–449

```
443 Записывает в ID значение Other.ID
444 Записывает в Other.ID значение INDEX_NONE
445 Записывает в Other.DataSource значение MoveTemp(Other.DataSource)
446 Вызывает Other.DataSource.Reset()
448 Возвращает *this
```

<a id="sym-1020003"></a>

## FContentBrowserDataFilterCacheIDOwner::~FContentBrowserDataFilterCacheIDOwner

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 451 · function

```
FContentBrowserDataFilterCacheIDOwner::~FContentBrowserDataFilterCacheIDOwner()
```

Передаёт управление ClearCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает ClearCachedData()
```

<a id="sym-1020004"></a>

## FContentBrowserDataFilterCacheIDOwner::FContentBrowserDataFilterCacheIDOwner

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 456 · prototype

```
FContentBrowserDataFilterCacheIDOwner::FContentBrowserDataFilterCacheIDOwner(const FContentBrowserDataFilterCacheIDOwner &)
```

Явное объявление · строки 456–456

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1020005"></a>

## FContentBrowserDataFilterCacheIDOwner::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 457 · prototype

```
FContentBrowserDataFilterCacheIDOwner & FContentBrowserDataFilterCacheIDOwner::operator =(const FContentBrowserDataFilterCacheIDOwner &)
```

Явное объявление · строки 457–457

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1020006"></a>

## FContentBrowserDataFilterCacheIDOwner::Initialaze

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 459 · prototype

```
UE_API void FContentBrowserDataFilterCacheIDOwner::Initialaze(UContentBrowserDataSubsystem * InContentBrowserDataSubsystem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019554)

<a id="sym-1020007"></a>

## FContentBrowserDataFilterCacheIDOwner::RemoveUnusedCachedData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 461 · prototype

```
UE_API void FContentBrowserDataFilterCacheIDOwner::RemoveUnusedCachedData(TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019555)

<a id="sym-1020008"></a>

## FContentBrowserDataFilterCacheIDOwner::ClearCachedData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 463 · prototype

```
UE_API void FContentBrowserDataFilterCacheIDOwner::ClearCachedData() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019556)

<a id="sym-1020009"></a>

## FContentBrowserDataFilterCacheIDOwner::Reset

Source/Editor/ContentBrowserData/Public/ContentBrowserDataFilter.h, строка 465 · prototype

```
UE_API void FContentBrowserDataFilterCacheIDOwner::Reset()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019557)

<a id="sym-1020010"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowserData/Public/ContentBrowserDataLegacyBridge.h, строка 21 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGetCustomSourceAssets,const FARFilter &,TArray<FAssetData> &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetCustomSourceAssets,const FARFilter &,TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1020011"></a>

## DECLARE_DELEGATE_FiveParams

Source/Editor/ContentBrowserData/Public/ContentBrowserDataLegacyBridge.h, строка 24 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnCreateNewAsset,const FName,const FName,UClass *,UFactory *,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateNewAsset,const FName,const FName,UClass *,UFactory *,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1020012"></a>

## ContentBrowserDataLegacyBridge::OnCreateNewAsset

Source/Editor/ContentBrowserData/Public/ContentBrowserDataLegacyBridge.h, строка 40 · prototype

```
FOnCreateNewAsset & ContentBrowserDataLegacyBridge::OnCreateNewAsset()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019558)

Комментарий исходника

```
Called to begin user controlled asset creation via the asset data source (if available)
```

<a id="sym-1020013"></a>

## UContentBrowserDataMenuContext_AddNewMenu::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowserData/Public/ContentBrowserDataMenuContexts.h, строка 27 · prototype

```
UContentBrowserDataMenuContext_AddNewMenu::DECLARE_DELEGATE_OneParam(FOnBeginItemCreation,const FContentBrowserItemDataTemporaryContext &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginItemCreation,const FContentBrowserItemDataTemporaryContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1020014"></a>

## UContentBrowserDataMenuContext_FileMenu::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowserData/Public/ContentBrowserDataMenuContexts.h, строка 68 · prototype

```
UContentBrowserDataMenuContext_FileMenu::DECLARE_DELEGATE_OneParam(FOnShowInPathsView,TArrayView<const FContentBrowserItem>)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowInPathsView,TArrayView<const FContentBrowserItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1020015"></a>

## UContentBrowserDataMenuContext_FileMenu::DECLARE_DELEGATE

Source/Editor/ContentBrowserData/Public/ContentBrowserDataMenuContexts.h, строка 70 · prototype

```
UContentBrowserDataMenuContext_FileMenu::DECLARE_DELEGATE(FOnRefreshView)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1020016"></a>

## UContentBrowserDataSource::BeginDestroy

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 148 · prototype

```
UE_API void UContentBrowserDataSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019566)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1020017"></a>

## UContentBrowserDataSource::GetModularFeatureTypeName

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 153 · prototype

```
UE_API FName UContentBrowserDataSource::GetModularFeatureTypeName()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019561)

Комментарий исходника

```
Get the name used when registering data source modular feature instances for use with the Content Browser Data Subsystem.
```

<a id="sym-1020018"></a>

## UContentBrowserDataSource::RegisterDataSource

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 159 · prototype

```
UE_API void UContentBrowserDataSource::RegisterDataSource()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019562)

Комментарий исходника

```
Register this data source instance for use with the Content Browser Data Subsystem.
@note This does not activate the data source. @see the EnabledDataSources array in the Content Browser Data Subsystem for more information on activation.
```

<a id="sym-1020019"></a>

## UContentBrowserDataSource::UnregisterDataSource

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 164 · prototype

```
UE_API void UContentBrowserDataSource::UnregisterDataSource()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019563)

Комментарий исходника

```
Unregister this data source instance from the Content Browser Data Subsystem.
```

<a id="sym-1020020"></a>

## UContentBrowserDataSource::SetDataSink

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 170 · prototype

```
UE_API void UContentBrowserDataSource::SetDataSink(IContentBrowserItemDataSink * InDataSink)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019567)

Комментарий исходника

```
Set the data sink that can be used to communicate with the Content Browser Data Subsystem.
This is set to a valid instance when the data source is activated, and set to null when it is deactivated.
```

<a id="sym-1020021"></a>

## UContentBrowserDataSource::IsInitialized

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 176 · prototype

```
UE_API bool UContentBrowserDataSource::IsInitialized() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019568)

Комментарий исходника

```
True if this data source is currently initialized.
A data source should be initialized before it is registered.
```

<a id="sym-1020022"></a>

## UContentBrowserDataSource::Initialize

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 184 · prototype

```
UE_API void UContentBrowserDataSource::Initialize(const bool InAutoRegister=true)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019564)

Комментарий исходника

```
Initialize this data source instance, optionally registering it once the initialization has finished (@see RegisterDataSource).
@note This function is non-virtual because its signature may change on derived types, and so should be called directly on an instance of the correct type.

@param InAutoRegister True to automatically register this instance once initialization has finished.
```

<a id="sym-1020023"></a>

## UContentBrowserDataSource::Shutdown

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 190 · prototype

```
UE_API void UContentBrowserDataSource::Shutdown()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019565)

Комментарий исходника

```
Shutdown this data source instance.
@note This is called during the BeginDestroy phase of object destruction.
```

<a id="sym-1020024"></a>

## UContentBrowserDataSource::Tick

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 196 · prototype

```
UE_API void UContentBrowserDataSource::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019569)

Комментарий исходника

```
Tick this data source instance.
@note Called once every 0.1 seconds, prior to the Content Browser Data Subsystem emitting any pending item update notifications.
```

<a id="sym-1020025"></a>

## UContentBrowserDataSource::IsVirtualPathUnderMountRoot

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 201 · prototype

```
UE_API bool UContentBrowserDataSource::IsVirtualPathUnderMountRoot(const FName InPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019573)

Комментарий исходника

```
Test whether the given virtual path is under the virtual mount root that was passed to Initialize.
@note This also returns true if the given virtual path *is* the virtual mount root.
```

<a id="sym-1020026"></a>

## UContentBrowserDataSource::CompileFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 213 · prototype

```
UE_API void UContentBrowserDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019585)

Комментарий исходника

```
Given a path and a data filter, produce an optimized filter that can be used to efficiently enumerate items that match it, and also query whether an item would pass it.
@note This function *must not* block waiting on content discovery! It should use the current state as known at this point in time.
@note A compiled filter should be short-lived (no more than 1 frame).
@see EnumerateItemsMatchingFilter and DoesItemPassFilter.

@param InPath The virtual path to search for items under.
@param InFilter Rules describing how items should be filtered.
@param OutCompiledFilter The compiled filter instance to fill with the result.
```

<a id="sym-1020027"></a>

## UContentBrowserDataSource::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 224 · prototype

```
UE_API void UContentBrowserDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019586)

Комментарий исходника

```
Enumerate items that match the given compiled filter, invoking the callback for each matching item.
@note This function *must not* block waiting on content discovery! It should use the current state as known at this point in time.
@see CompileFilter.

@param InFilter The compiled filter used to find matching items.
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
@param InSink Parameter provided to receive output as either a callback or an array.
```

<a id="sym-1020028"></a>

## UContentBrowserDataSource::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 225 · prototype

```
UE_API void UContentBrowserDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019587)

<a id="sym-1020029"></a>

## UContentBrowserDataSource::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 236 · prototype

```
UE_API void UContentBrowserDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019589)

Комментарий исходника

```
Enumerate items that have the given virtual path, optionally filtering by type, and invoking the callback for each matching item.
@note This function *must not* block waiting on content discovery! It should use the current state as known at this point in time.

@param InPath The virtual path to find items for.
@param InItemTypeFilter The types of items we want to find.
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
@param InSink Parameter provided to receive output as either a callback or an array.
```

<a id="sym-1020030"></a>

## UContentBrowserDataSource::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 237 · prototype

```
UE_API void UContentBrowserDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019590)

<a id="sym-1020031"></a>

## UContentBrowserDataSource::EnumerateItemsAtPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 247 · prototype

```
UE_API bool UContentBrowserDataSource::EnumerateItemsAtPaths(const TArrayView<FContentBrowserItemPath> InPaths,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019592)

Комментарий исходника

```
Enumerate the items (folders and/or files) that exist at the given content browser paths.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.

@param InPaths The paths to search for
@param InItemTypeFilter The types of items we want to find.
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
```

<a id="sym-1020032"></a>

## UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 259 · prototype

```
UE_API void UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019593)

Комментарий исходника

```
Enumerate items at the given user provided path, optionally filtering by type, and invoking the callback for each matching item.
The user provided path can be any path format the data source supports other than a virtual path. The data source will deduce the path type.
@note This function *must not* block waiting on content discovery! It should use the current state as known at this point in time.

@param InPath The user provided path to find items for.
@param InItemTypeFilter The types of items we want to find.
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
@param InSink Parameter provided to receive output as either a callback or an array.
```

<a id="sym-1020033"></a>

## UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 260 · prototype

```
UE_API void UContentBrowserDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019594)

<a id="sym-1020034"></a>

## UContentBrowserDataSource::EnumerateItemsForObjects

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 269 · prototype

```
UE_API bool UContentBrowserDataSource::EnumerateItemsForObjects(const TArrayView<UObject * > InObjects,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019596)

Комментарий исходника

```
Enumerate the items (files) that exist for the given objects.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.

@param InObjects The objects to enumerate
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
```

<a id="sym-1020035"></a>

## UContentBrowserDataSource::GetAliasesForPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 277 · prototype

```
UE_API TArray<FContentBrowserItemPath> UContentBrowserDataSource::GetAliasesForPath(const FSoftObjectPath & InInternalPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019597)

Комментарий исходника

```
Get a list of other paths that the data source may be using to represent a specific path

@param InInternalPath The internal path (or object path) of an asset to get aliases for
@return All alternative paths that represent the input path (not including the input path itself)
```

<a id="sym-1020036"></a>

## UContentBrowserDataSource::GetItemAliasedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 286 · prototype

```
UE_API bool UContentBrowserDataSource::GetItemAliasedPath(const FContentBrowserItemData & InItemData,FSoftObjectPath & OutObjectPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019598)

Комментарий исходника

```
Get the source asset path of an alias.

@param InItemData The content browser item of an alias
@param OutObjectPath The soft object path to fill with the result
@return True if @code InItemData @endcode is an alias and a path was found, false otherwise
```

<a id="sym-1020037"></a>

## UContentBrowserDataSource::GetAliasesForPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 289 · prototype

```
UE_API TArray<FContentBrowserItemPath> UContentBrowserDataSource::GetAliasesForPath(FName InInternalPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019599)

<a id="sym-1020038"></a>

## UContentBrowserDataSource::IsDiscoveringItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 294 · prototype

```
UE_API bool UContentBrowserDataSource::IsDiscoveringItems(FText * OutStatus=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019600)

Комментарий исходника

```
Query whether this data source instance is currently discovering content, and retrieve an optional status message that can be shown in the UI.
```

<a id="sym-1020039"></a>

## UContentBrowserDataSource::PrioritizeSearchPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 300 · prototype

```
UE_API bool UContentBrowserDataSource::PrioritizeSearchPath(const FName InPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019601)

Комментарий исходника

```
If possible, attempt to prioritize content discovery for the given virtual path.
@note This will be called in response to a user attempting to browse content under the given virtual path.
```

<a id="sym-1020040"></a>

## UContentBrowserDataSource::IsFolderVisible

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 309 · prototype

```
UE_API bool UContentBrowserDataSource::IsFolderVisible(const FName Path,const EContentBrowserIsFolderVisibleFlags Flags,const FContentBrowserFolderContentsFilter & ContentsFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019602)

Комментарий исходника

```
Query whether the given virtual folder should be visible in the UI.
@note This function must be able to answer the question quickly or not at all (and assume visible). It *must not* block doing something like a file system scan.
@param Path Virtual path of folder e.g. /All/GameData/Stuff
@param Flags Currently unused
@param ContentsFilter Optional filter for limiting visibility to only folders with a certain type of contents based on desired view filtering. If this is unset, folders may be visible regardless of their contents or empty status.
```

<a id="sym-1020041"></a>

## UContentBrowserDataSource::CanCreateFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 319 · prototype

```
UE_API bool UContentBrowserDataSource::CanCreateFolder(const FName InPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019603)

Комментарий исходника

```
Query whether a folder can be created at the given virtual path, optionally providing error information if it cannot.

@param InPath The virtual path of the folder that is being queried.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the folder can be created, false otherwise.
```

<a id="sym-1020042"></a>

## UContentBrowserDataSource::CreateFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 329 · prototype

```
UE_API bool UContentBrowserDataSource::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019604)

Комментарий исходника

```
Attempt to begin the process of asynchronously creating a folder at the given virtual path, populating a temporary item that can be finalized or canceled by the user.

@param InPath The initial virtual path of the folder that is being created.
@param OutPendingItem Temporary item context to fill with information about the pending folder item.

@return True if the pending folder was created, false otherwise.
```

<a id="sym-1020043"></a>

## UContentBrowserDataSource::DoesItemPassFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 341 · prototype

```
UE_API bool UContentBrowserDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019605)

Комментарий исходника

```
Query whether the given item passes the given compiled filter. Should be called after ConvertItemForFilter

@see CompileFilter.

@param InItem The item to query.
@param InFilter The compiled filter used to test matching items.

@return True if the item passes the filter, false otherwise.
```

<a id="sym-1020044"></a>

## UContentBrowserDataSource::ConvertItemForFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 354 · prototype

```
UE_API bool UContentBrowserDataSource::ConvertItemForFilter(FContentBrowserItemData & Item,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019606)

Комментарий исходника

```
Let the compiled filter decide the payload and the type of the item 
Some Compiled filter might change the type/payload of the item. This allow these filter to work properly and should be called before the filtering (see DoesItemPassFilter)
@see CompileFilter

@param Item The item that might be converted
@param InFilter The compiled filter used to possibly convert the matching items.

@return True if the item was converted by the filter.
```

<a id="sym-1020045"></a>

## UContentBrowserDataSource::GetItemAttribute

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 366 · prototype

```
UE_API bool UContentBrowserDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019607)

Комментарий исходника

```
Query the value of the given attribute on the given item.

@param InItem The item to query.
@param InIncludeMetaData True if we should also include any additional meta-data for the value.
@param InAttributeKey The name of the attribute to query.
@param OutAttributeValue The attribute value to fill with the result.

@return True if the attribute was found and its value was filled, false otherwise.
```

<a id="sym-1020046"></a>

## UContentBrowserDataSource::GetItemAttributes

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 377 · prototype

```
UE_API bool UContentBrowserDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019608)

Комментарий исходника

```
Query the values of all attributes on the given item.

@param InItem The item to query.
@param InIncludeMetaData True if we should also include any additional meta-data for the values.
@param OutAttributeValues Map to fill with any attributes available on this item, along with their values.

@return True attributes were found and their values reported, false otherwise.
```

<a id="sym-1020047"></a>

## UContentBrowserDataSource::GetItemPhysicalPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 388 · prototype

```
UE_API bool UContentBrowserDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019609)

Комментарий исходника

```
Query the physical (on-disk) path of the given item.
@note Not all items or data sources will map to an physical path (eg, some may be purely virtualized views of data that doesn't exist on disk).

@param InItem The item to query.
@param OutDiskPath The string to fill with the result.

@return True if the physical path was found and the result filled, false otherwise.
```

<a id="sym-1020048"></a>

## UContentBrowserDataSource::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 398 · prototype

```
UE_API bool UContentBrowserDataSource::GetItemAssetAccessSpecifier(const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019610)

Комментарий исходника

```
Query the EAssetAccessSpecifier of the item

@param InItem The item to query.
@param OutAssetAccessSpecifier The EAssetAccessSpecifier reference that will be filled.

@return True if OutAssetAccessSpecifier was filled.
```

<a id="sym-1020049"></a>

## UContentBrowserDataSource::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 407 · prototype

```
UE_API bool UContentBrowserDataSource::CanModifyItemAssetAccessSpecifier(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019611)

Комментарий исходника

```
Query the item's ability to modify its EAssetAccessSpecifier

@param InItem The item to query.

@return True if the item has an EAssetAccessSpecifier that can be modified.
```

<a id="sym-1020050"></a>

## UContentBrowserDataSource::IsItemDirty

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 416 · prototype

```
UE_API bool UContentBrowserDataSource::IsItemDirty(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019612)

Комментарий исходника

```
Query whether the given item is considered dirty (ie, has unsaved changes).

@param InItem The item to query.

@return True if the item is considered dirty, false otherwise.
```

<a id="sym-1020051"></a>

## UContentBrowserDataSource::CanEditItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 426 · prototype

```
UE_API bool UContentBrowserDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019613)

Комментарий исходника

```
Query whether the given item is can be edited, optionally providing error information if it cannot.

@param InItem The item to query.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be edited, false otherwise.
```

<a id="sym-1020052"></a>

## UContentBrowserDataSource::EditItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 435 · prototype

```
UE_API bool UContentBrowserDataSource::EditItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019614)

Комментарий исходника

```
Attempt to open the given item for editing.

@param InItem The item to edit.

@return True if the item was opened for editing, false otherwise.
```

<a id="sym-1020053"></a>

## UContentBrowserDataSource::BulkEditItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 445 · prototype

```
UE_API bool UContentBrowserDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019615)

Комментарий исходника

```
Attempt to open the given item for editing.
@note The default implementation of this will call EditItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to edit.

@return True if any items were opened for editing, false otherwise.
```

<a id="sym-1020054"></a>

## UContentBrowserDataSource::CanViewItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 455 · prototype

```
UE_API bool UContentBrowserDataSource::CanViewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019616)

Комментарий исходника

```
Query whether the given item is can be viewed (a read-only asset editor), optionally providing error information if it cannot.

@param InItem The item to query.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be viewed in a read-only editor, false otherwise.
```

<a id="sym-1020055"></a>

## UContentBrowserDataSource::ViewItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 464 · prototype

```
UE_API bool UContentBrowserDataSource::ViewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019617)

Комментарий исходника

```
Attempt to open the given item for read-only viewing.

@param InItem The item to view.

@return True if the item was opened for read-only viewing, false otherwise.
```

<a id="sym-1020056"></a>

## UContentBrowserDataSource::BulkViewItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 474 · prototype

```
UE_API bool UContentBrowserDataSource::BulkViewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019618)

Комментарий исходника

```
Attempt to open the given items for read-only viewing.
@note The default implementation of this will call ViewItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to view.

@return True if any items were opened for read-only viewing, false otherwise.
```

<a id="sym-1020057"></a>

## UContentBrowserDataSource::CanPreviewItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 484 · prototype

```
UE_API bool UContentBrowserDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019619)

Комментарий исходника

```
Query whether the given item is can be previewed, optionally providing error information if it cannot.

@param InItem The item to query.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be previewed, false otherwise.
```

<a id="sym-1020058"></a>

## UContentBrowserDataSource::PreviewItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 493 · prototype

```
UE_API bool UContentBrowserDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019620)

Комментарий исходника

```
Attempt to preview the given item.

@param InItem The item to preview.

@return True if the item was previewed, false otherwise.
```

<a id="sym-1020059"></a>

## UContentBrowserDataSource::BulkPreviewItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 503 · prototype

```
UE_API bool UContentBrowserDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019621)

Комментарий исходника

```
Attempt to preview the given items.
@note The default implementation of this will call PreviewItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to preview.

@return True if any items were previewed, false otherwise.
```

<a id="sym-1020060"></a>

## UContentBrowserDataSource::CanDuplicateItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 513 · prototype

```
UE_API bool UContentBrowserDataSource::CanDuplicateItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019622)

Комментарий исходника

```
Query whether the given item is can be duplicated, optionally providing error information if it cannot.

@param InItem The item to query.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be duplicated, false otherwise.
```

<a id="sym-1020061"></a>

## UContentBrowserDataSource::DuplicateItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 524 · prototype

```
UE_API bool UContentBrowserDataSource::DuplicateItem(const FContentBrowserItemData & InItem,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019623)

Комментарий исходника

```
Attempt to begin the process of asynchronously duplicating the given item, populating a temporary item that can be finalized or canceled by the user.
@note This duplicates the item at its current path and assigns it a default unique name.

@param InItem The item to duplicate.
@param OutPendingItem Temporary item context to fill with information about the pending duplicated item.

@return True if the pending item was created, false otherwise.
```

<a id="sym-1020062"></a>

## UContentBrowserDataSource::BulkDuplicateItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 535 · prototype

```
UE_API bool UContentBrowserDataSource::BulkDuplicateItems(TArrayView<const FContentBrowserItemData> InItems,TArray<FContentBrowserItemData> & OutNewItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019624)

Комментарий исходника

```
Attempt to synchronously duplicate the given items.
@note This duplicates the items at their current paths and assigns them a default unique name.

@param InItems The items to duplicate.
@param OutNewItems The new items duplicated from the originals.

@return True if any items were duplicated, false otherwise.
```

<a id="sym-1020063"></a>

## UContentBrowserDataSource::CanSaveItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 546 · prototype

```
UE_API bool UContentBrowserDataSource::CanSaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019625)

Комментарий исходника

```
Query whether the given item is can be saved, optionally providing error information if it cannot.

@param InItem The item to query.
@param InSaveFlags Flags controlling the rules behind when the item should be saved.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be saved, false otherwise.
```

<a id="sym-1020064"></a>

## UContentBrowserDataSource::SaveItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 556 · prototype

```
UE_API bool UContentBrowserDataSource::SaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019626)

Комментарий исходника

```
Attempt to save the given item.

@param InItem The item to save.
@param InSaveFlags Flags controlling the rules behind when the item should be saved.

@return True if the item was saved, false otherwise.
```

<a id="sym-1020065"></a>

## UContentBrowserDataSource::BulkSaveItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 567 · prototype

```
UE_API bool UContentBrowserDataSource::BulkSaveItems(TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019627)

Комментарий исходника

```
Attempt to save the given items.
@note The default implementation of this will call SaveItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to save.
@param InSaveFlags Flags controlling the rules behind when the item should be saved.

@return True if any items were saved, false otherwise.
```

<a id="sym-1020066"></a>

## UContentBrowserDataSource::CanDeleteItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 577 · prototype

```
UE_API bool UContentBrowserDataSource::CanDeleteItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019628)

Комментарий исходника

```
Query whether the given item is can be deleted, optionally providing error information if it cannot.

@param InItem The item to query.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be deleted, false otherwise.
```

<a id="sym-1020067"></a>

## UContentBrowserDataSource::DeleteItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 586 · prototype

```
UE_API bool UContentBrowserDataSource::DeleteItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019629)

Комментарий исходника

```
Attempt to delete the given item.

@param InItem The item to delete.

@return True if the item was deleted, false otherwise.
```

<a id="sym-1020068"></a>

## UContentBrowserDataSource::BulkDeleteItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 596 · prototype

```
UE_API bool UContentBrowserDataSource::BulkDeleteItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019630)

Комментарий исходника

```
Attempt to delete the given items.
@note The default implementation of this will call DeleteItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to delete.

@return True if any items were deleted, false otherwise.
```

<a id="sym-1020069"></a>

## UContentBrowserDataSource::CanPrivatizeItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 606 · prototype

```
UE_API bool UContentBrowserDataSource::CanPrivatizeItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019631)

Комментарий исходника

```
Query whether the given item can be privatized, optionally providing error information if it cannot.

@param InItem The item to query.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item was deleted, false otherwise.
```

<a id="sym-1020070"></a>

## UContentBrowserDataSource::PrivatizeItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 615 · prototype

```
UE_API bool UContentBrowserDataSource::PrivatizeItem(const FContentBrowserItemData & InItem,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019632)

Комментарий исходника

```
Attempt to mark the given item as private (NotExternallyReferenceable).

@param InItem The item to mark private.

@return True if the item was marked private, false otherwise
```

<a id="sym-1020071"></a>

## UContentBrowserDataSource::BulkPrivatizeItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 625 · prototype

```
UE_API bool UContentBrowserDataSource::BulkPrivatizeItems(TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019633)

Комментарий исходника

```
Attempt to mark the given items as InAssetAccessSpecifier

@param InItems The items to be marked InAssetAccessSpecifier.
@param InAssetAccessSpecifier The AssetAccessSpecifier to be marked the assets as.

@return True if any items were marked InAssetAccessSpecifier, false otherwise
```

<a id="sym-1020072"></a>

## UContentBrowserDataSource::CanRenameItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 636 · prototype

```
UE_API bool UContentBrowserDataSource::CanRenameItem(const FContentBrowserItemData & InItem,const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019634)

Комментарий исходника

```
Query whether the given item is can be renamed, optionally providing error information if it cannot.

@param InItem The item to query.
@param InNewName Optional name that will be tested for validity alongside the general ability to rename this item.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be renamed, false otherwise.
```

<a id="sym-1020073"></a>

## UContentBrowserDataSource::RenameItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 647 · prototype

```
UE_API bool UContentBrowserDataSource::RenameItem(const FContentBrowserItemData & InItem,const FString & InNewName,FContentBrowserItemData & OutNewItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019635)

Комментарий исходника

```
Attempt to rename the given item.

@param InItem The item to rename.
@param InNewName The new name to give the item.
@param OutNewItem The item after it has been renamed.

@return True if the item was renamed, false otherwise.
```

<a id="sym-1020074"></a>

## UContentBrowserDataSource::CanCopyItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 658 · prototype

```
UE_API bool UContentBrowserDataSource::CanCopyItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019636)

Комментарий исходника

```
Query whether the given item is can be copied, optionally providing error information if it cannot.

@param InItem The item to query.
@param InDestPath The virtual path that the item will be copied to.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be copied, false otherwise.
```

<a id="sym-1020075"></a>

## UContentBrowserDataSource::CopyItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 668 · prototype

```
UE_API bool UContentBrowserDataSource::CopyItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019637)

Комментарий исходника

```
Attempt to copy the given item to the given virtual path.

@param InItem The item to copy.
@param InDestPath The virtual path that the item will be copied to.

@return True if the item was copied, false otherwise.
```

<a id="sym-1020076"></a>

## UContentBrowserDataSource::BulkCopyItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 679 · prototype

```
UE_API bool UContentBrowserDataSource::BulkCopyItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019638)

Комментарий исходника

```
Attempt to copy the given items to the given virtual path.
@note The default implementation of this will call CopyItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to copy.
@param InDestPath The virtual path that the item will be copied to.

@return True if any items were copied, false otherwise.
```

<a id="sym-1020077"></a>

## UContentBrowserDataSource::CanMoveItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 690 · prototype

```
UE_API bool UContentBrowserDataSource::CanMoveItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019639)

Комментарий исходника

```
Query whether the given item is can be moved, optionally providing error information if it cannot.

@param InItem The item to query.
@param InDestPath The virtual path that the item will be moved to.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be moved, false otherwise.
```

<a id="sym-1020078"></a>

## UContentBrowserDataSource::MoveItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 700 · prototype

```
UE_API bool UContentBrowserDataSource::MoveItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019640)

Комментарий исходника

```
Attempt to move the given item to the given virtual path.

@param InItem The item to move.
@param InDestPath The virtual path that the item will be moved to.

@return True if the item was moved, false otherwise.
```

<a id="sym-1020079"></a>

## UContentBrowserDataSource::BulkMoveItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 711 · prototype

```
UE_API bool UContentBrowserDataSource::BulkMoveItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019641)

Комментарий исходника

```
Attempt to move the given items to the given virtual path.
@note The default implementation of this will call MoveItem for each item. Override if you can provide a more efficient implementation.

@param InItems The items to move.
@param InDestPath The virtual path that the item will be moved to.

@return True if any items were moved, false otherwise.
```

<a id="sym-1020080"></a>

## UContentBrowserDataSource::AppendItemReference

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 722 · prototype

```
UE_API bool UContentBrowserDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019642)

Комментарий исходника

```
Attempt to append any path references for the given item to the given string.
@note Used when copying item references to the clipboard.

@param InItem The item to query.
@param InOutStr The string to append to (LINE_TERMINATOR delimited).

@return True if references were appended, false otherwise.
```

<a id="sym-1020081"></a>

## UContentBrowserDataSource::AppendItemObjectPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 733 · prototype

```
UE_API bool UContentBrowserDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019643)

Комментарий исходника

```
Attempt to append any object path for the given item to the given string.
@note Used when copying item object path to the clipboard.

@param InItem The item to query.
@param InOutStr The string to append to (LINE_TERMINATOR delimited).

@return True if package name were appended, false otherwise.
```

<a id="sym-1020082"></a>

## UContentBrowserDataSource::AppendItemPackageName

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 744 · prototype

```
UE_API bool UContentBrowserDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019644)

Комментарий исходника

```
Attempt to append any package name for the given item to the given string.
@note Used when copying item package name to the clipboard.

@param InItem The item to query.
@param InOutStr The string to append to (LINE_TERMINATOR delimited).

@return True if package name were appended, false otherwise.
```

<a id="sym-1020083"></a>

## UContentBrowserDataSource::UpdateThumbnail

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 754 · prototype

```
UE_API bool UContentBrowserDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019645)

Комментарий исходника

```
Attempt to update the thumbnail associated with the given item.

@param InItems The items to query.
@param InThumbnail The thumbnail to update.

@return True if the thumbnail was updated, false otherwise.
```

<a id="sym-1020084"></a>

## UContentBrowserDataSource::CreateCustomDragOperation

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 764 · prototype

```
UE_API TSharedPtr<FDragDropOperation> UContentBrowserDataSource::CreateCustomDragOperation(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019646)

Комментарий исходника

```
Called to provide custom drag and drop handling when starting a drag event.
@note If you override this then you are responsible for *all* drag and drop handling (including the default move/copy behavior) via the HandleDrag functions below!

@param InItems The items being dragged.

@return A custom drag operation, or null to allow another data source (or the default handler) to deal with it instead.
```

<a id="sym-1020085"></a>

## UContentBrowserDataSource::HandleDragEnterItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 774 · prototype

```
UE_API bool UContentBrowserDataSource::HandleDragEnterItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019647)

Комментарий исходника

```
Called to provide custom drag and drop handling when a drag event enters an item, such as performing validation and reporting error information.

@param InItem The item that the drag entered.
@param InDragDropEvent The drag and drop event.

@return True if this data source can handle the drag event (even if it won't because it's invalid), or false to allow another data source (or the default handler) to deal with it instead.
```

<a id="sym-1020086"></a>

## UContentBrowserDataSource::HandleDragOverItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 784 · prototype

```
UE_API bool UContentBrowserDataSource::HandleDragOverItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019648)

Комментарий исходника

```
Called to provide custom drag and drop handling while a drag event is over an item, such as performing validation and reporting error information.

@param InItem The item that is the current drop target.
@param InDragDropEvent The drag and drop event.

@return True if this data source can handle the drag event (even if it won't because it's invalid), or false to allow another data source (or the default handler) to deal with it instead.
```

<a id="sym-1020087"></a>

## UContentBrowserDataSource::HandleDragLeaveItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 794 · prototype

```
UE_API bool UContentBrowserDataSource::HandleDragLeaveItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019649)

Комментарий исходника

```
Called to provide custom drag and drop handling when a drag event leaves an item, such as clearing any error information set during earlier validation.

@param InItem The item that the drag left.
@param InDragDropEvent The drag and drop event.

@return True if this data source can handle the drag event (even if it won't because it's invalid), or false to allow another data source (or the default handler) to deal with it instead.
```

<a id="sym-1020088"></a>

## UContentBrowserDataSource::HandleDragDropOnItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 804 · prototype

```
UE_API bool UContentBrowserDataSource::HandleDragDropOnItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019650)

Комментарий исходника

```
Called to provide custom drag and drop handling when a drag event is dropped on an item.

@param InItem The item that was the drop target.
@param InDragDropEvent The drag and drop event.

@return True if this data source can handle the drag event (even if it didn't because it was invalid), or false to allow another data source (or the default handler) to deal with it instead.
```

<a id="sym-1020089"></a>

## UContentBrowserDataSource::TryGetCollectionId

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 814 · prototype

```
UE_API bool UContentBrowserDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019651)

Комментарий исходника

```
Attempt to retrieve the identifier that should be used when storing a reference to the given item within a collection.

@param InItem The item to query.
@param OutCollectionId The collection ID to fill.

@return True if the ID was retrieved, false otherwise.
```

<a id="sym-1020090"></a>

## UContentBrowserDataSource::Legacy_TryGetPackagePath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 826 · prototype

```
UE_API bool UContentBrowserDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019652)

Комментарий исходника

```
Attempt to retrieve the package path associated with the given item.
@note This exists to allow the Content Browser to interface with external callbacks that only operate on package paths and should ideally be avoided for new code.
@note Only items which historically represented package paths within the Content Browser should return data from this function (ie, assets and classes).

@param InItem The item to query.
@param InOutStr The package path to fill.

@return True if the package path was retrieved, false otherwise.
```

<a id="sym-1020091"></a>

## UContentBrowserDataSource::Legacy_TryGetAssetData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 838 · prototype

```
UE_API bool UContentBrowserDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019653)

Комментарий исходника

```
Attempt to retrieve the asset data associated with the given item.
@note This exists to allow the Content Browser to interface with external callbacks that only operate on asset data and should ideally be avoided for new code.
@note Only items which historically represented asset data within the Content Browser should return data from this function (ie, assets and classes).

@param InItem The item to query.
@param InOutStr The asset data to fill.

@return True if the asset data was retrieved, false otherwise.
```

<a id="sym-1020092"></a>

## UContentBrowserDataSource::Legacy_TryConvertPackagePathToVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 850 · prototype

```
UE_API bool UContentBrowserDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019654)

Комментарий исходника

```
Attempt to convert the given package path to a virtual path associated with this data source.
@note This exists to allow the Content Browser to interface with public APIs that only operate on package paths and should ideally be avoided for new code.
@note This function only adjusts the path to something that could represent a virtualized item within this data source, but it doesn't guarantee that an item actually exists at that path.

@param InPackagePath The package path to query.
@param OutPath The virtualized path to fill.

@return True if the package path was mapped, false otherwise.
```

<a id="sym-1020093"></a>

## UContentBrowserDataSource::Legacy_TryConvertAssetDataToVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 863 · prototype

```
UE_API bool UContentBrowserDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019655)

Комментарий исходника

```
Attempt to convert the given asset data to a virtual path associated with this data source.
@note This exists to allow the Content Browser to interface with public APIs that only operate on asset data and should ideally be avoided for new code.
@note This function only adjusts the path to something that could represent a virtualized item within this data source, but it doesn't guarantee that an item actually exists at that path.

@param InAssetData The asset data to query.
@param InUseFolderPaths True if this conversion is for the paths view (so should use the parent folder of an asset), or false if it is for the asset view.
@param OutPath The virtualized path to fill.

@return True if the asset data was mapped, false otherwise.
```

<a id="sym-1020094"></a>

## UContentBrowserDataSource::SetVirtualPathTreeNeedsRebuild

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 868 · prototype

```
UE_API void UContentBrowserDataSource::SetVirtualPathTreeNeedsRebuild()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019571)

Комментарий исходника

```
Sets a flag to force rebuild of virtual path tree with next call to RefreshVirtualPathTreeIfNeeded()
```

<a id="sym-1020095"></a>

## UContentBrowserDataSource::RefreshVirtualPathTreeIfNeeded

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 873 · prototype

```
UE_API void UContentBrowserDataSource::RefreshVirtualPathTreeIfNeeded()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019572)

Комментарий исходника

```
Call after a change that could affect rules of virtual path generation.
```

<a id="sym-1020096"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 882 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FStringView InPath,FStringBuilderBase & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019574)

Комментарий исходника

```
Attempt to convert the given virtual path
@note Does test if virtual portion of path exists
@note Does not test if internal portion of path exists

@return None if virtual path prefix of InPath does not exist, Virtual if path exists and is fully virtual (stops before it reaches internal root), Internal if virtual path part of prefix exists and there is text after the virtual prefix
```

<a id="sym-1020097"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 883 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FStringView InPath,FString & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019575)

<a id="sym-1020098"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 884 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FStringView InPath,FName & OutPath) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 112](symbols-1020.md#sym-1019573)

<a id="sym-1020099"></a>

## UContentBrowserDataSource::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 885 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSource::TryConvertVirtualPath(const FName InPath,FName & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019576)

<a id="sym-1020100"></a>

## UContentBrowserDataSource::BuildRootPathVirtualTree

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 890 · prototype

```
UE_API void UContentBrowserDataSource::BuildRootPathVirtualTree()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019570)

Комментарий исходника

```
Rebuilds the tree of virtual paths that ends with internal roots
```

<a id="sym-1020101"></a>

## UContentBrowserDataSource::GetRootPathVirtualTree

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 892 · function

```
const FContentBrowserVirtualPathTree & UContentBrowserDataSource::GetRootPathVirtualTree() const
```

Границы Ctags · строки 892–892

```
892 Возвращает RootPathVirtualTree
```

<a id="sym-1020102"></a>

## UContentBrowserDataSource::CreateVirtualFolderItem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 897 · prototype

```
UE_API FContentBrowserItemData UContentBrowserDataSource::CreateVirtualFolderItem(const FName InFolderPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019658)

Комментарий исходника

```
Creates item data for a fully virtual folder.
```

<a id="sym-1020103"></a>

## UContentBrowserDataSource::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 908 · prototype

```
UE_API bool UContentBrowserDataSource::TryConvertVirtualPathToInternal(const FName InPath,FName & OutInternalPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019577)

Комментарий исходника

```
Convert a virtualized path to its internal form, based on the mount root set on this data source.
@note The default implementation expects to produce a package path like result, eg) "/Folder/Folder/File".

@param InPath The virtualized path to query.
@param OutInternalPath The internal path to fill.

@return True if the virtual path was mapped, false otherwise.
```

<a id="sym-1020104"></a>

## UContentBrowserDataSource::TryConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 919 · prototype

```
UE_API bool UContentBrowserDataSource::TryConvertInternalPathToVirtual(const FName InInternalPath,FName & OutPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019578)

Комментарий исходника

```
Convert an internal path to its virtualized form, based on the mount root set on this data source.
@note The default implementation expects to consume a package path like input, eg) "/Folder/Folder/File".

@param InInternalPath The internal path to query.
@param OutPath The virtual path to fill.

@return True if the internal path was mapped, false otherwise.
```

<a id="sym-1020105"></a>

## UContentBrowserDataSource::RemoveUnusedCachedFilterData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 924 · prototype

```
UE_API void UContentBrowserDataSource::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019579)

Комментарий исходника

```
Tell the data source to remove any cached data for the filter compilation that might not be needed any more.
```

<a id="sym-1020106"></a>

## UContentBrowserDataSource::ClearCachedFilterData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 929 · prototype

```
UE_API void UContentBrowserDataSource::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019580)

Комментарий исходника

```
Tell the data source to remove the cached data for the filter compilation for this specific owner.
```

<a id="sym-1020107"></a>

## UContentBrowserDataSource::QueueItemDataUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 939 · prototype

```
UE_API void UContentBrowserDataSource::QueueItemDataUpdate(FContentBrowserItemDataUpdate && InUpdate)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019656)

Комментарий исходника

```
Queue an incremental item data update, for data sources that can provide delta-updates.
These updates are flushed out at the end of the next call to Tick on the Content Browser Data Subsystem.

@param InUpdate The update describing how the item has changed.
```

<a id="sym-1020108"></a>

## UContentBrowserDataSource::NotifyItemDataRefreshed

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 945 · prototype

```
UE_API void UContentBrowserDataSource::NotifyItemDataRefreshed()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019657)

Комментарий исходника

```
Notify a wholesale item data update, for data sources that can't provide delta-updates.
```

<a id="sym-1020109"></a>

## UContentBrowserDataSource::RootPathAdded

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 950 · prototype

```
UE_API void UContentBrowserDataSource::RootPathAdded(const FStringView InInternalPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019581)

Комментарий исходника

```
Adds internal root path to virtual path tree
```

<a id="sym-1020110"></a>

## UContentBrowserDataSource::RootPathRemoved

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSource.h, строка 955 · prototype

```
UE_API void UContentBrowserDataSource::RootPathRemoved(const FStringView InInternalPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019583)

Комментарий исходника

```
Removes internal root path from virtual path tree
```

<a id="sym-1020111"></a>

## ENUM_CLASS_FLAGS

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 69 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserIsFolderVisibleFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1020112"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 72 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnContentBrowserItemDataUpdated,TArrayView<const FContentBrowserItemDataUpdate>)
```

Явное объявление · строки 72–72

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentBrowserItemDataUpdated,TArrayView<const FContentBrowserItemDataUpdate>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1020113"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 75 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnContentBrowserItemDataRefreshed)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentBrowserItemDataRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1020114"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 78 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnContentBrowserItemDataDiscoveryComplete)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentBrowserItemDataDiscoveryComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1020115"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 81 · prototype

```
DECLARE_DELEGATE_TwoParams(FContentBrowserGenerateVirtualPathDelegate,const FStringView,FStringBuilderBase &)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FContentBrowserGenerateVirtualPathDelegate,const FStringView,FStringBuilderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1020116"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 84 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FContentBrowserUsePluginVersePathDelegate,const TSharedRef<IPlugin> &)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FContentBrowserUsePluginVersePathDelegate,const TSharedRef<IPlugin> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1020117"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 87 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<IContentBrowserHideFolderIfEmptyFilter>,FContentBrowserCreateHideFolderIfEmptyFilter)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IContentBrowserHideFolderIfEmptyFilter>,FContentBrowserCreateHideFolderIfEmptyFilter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1020118"></a>

## UContentBrowserDataSubsystem::UContentBrowserDataSubsystem

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 121 · prototype

```
UE_API UContentBrowserDataSubsystem::UContentBrowserDataSubsystem()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019666)

<a id="sym-1020119"></a>

## UContentBrowserDataSubsystem::Initialize

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 123 · prototype

```
UE_API void UContentBrowserDataSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019667)

Комментарий исходника

```
~ UEditorSubsystem interface
```

<a id="sym-1020120"></a>

## UContentBrowserDataSubsystem::Deinitialize

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 124 · prototype

```
UE_API void UContentBrowserDataSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019669)

<a id="sym-1020121"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 125 · prototype

```
UE_API void UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(const FStringView InPath,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019738)

<a id="sym-1020122"></a>

## UContentBrowserDataSubsystem::ActivateDataSource

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 132 · prototype

```
UE_API bool UContentBrowserDataSubsystem::ActivateDataSource(const FName Name)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019670)

Комментарий исходника

```
Attempt to activate the named data source.
@return True if the data source was available and not already active, false otherwise.
```

<a id="sym-1020123"></a>

## UContentBrowserDataSubsystem::DeactivateDataSource

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 139 · prototype

```
UE_API bool UContentBrowserDataSubsystem::DeactivateDataSource(const FName Name)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019671)

Комментарий исходника

```
Attempt to deactivate the named data source.
@return True if the data source was available and active, false otherwise.
```

<a id="sym-1020124"></a>

## UContentBrowserDataSubsystem::ActivateAllDataSources

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 145 · prototype

```
UE_API void UContentBrowserDataSubsystem::ActivateAllDataSources()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019672)

Комментарий исходника

```
Activate all available data sources.
```

<a id="sym-1020125"></a>

## UContentBrowserDataSubsystem::DeactivateAllDataSources

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 151 · prototype

```
UE_API void UContentBrowserDataSubsystem::DeactivateAllDataSources()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019673)

Комментарий исходника

```
Deactivate all active data sources.
```

<a id="sym-1020126"></a>

## UContentBrowserDataSubsystem::GetAvailableDataSources

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 157 · prototype

```
UE_API TArray<FName> UContentBrowserDataSubsystem::GetAvailableDataSources() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019674)

Комментарий исходника

```
Get the list of current available data sources.
```

<a id="sym-1020127"></a>

## UContentBrowserDataSubsystem::GetActiveDataSources

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 163 · prototype

```
UE_API TArray<FName> UContentBrowserDataSubsystem::GetActiveDataSources() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019675)

Комментарий исходника

```
Get the list of current active data sources.
```

<a id="sym-1020128"></a>

## UContentBrowserDataSubsystem::OnItemDataUpdated

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 168 · prototype

```
UE_API FOnContentBrowserItemDataUpdated & UContentBrowserDataSubsystem::OnItemDataUpdated()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019676)

Комментарий исходника

```
Delegate called for incremental item data updates from data sources that can provide delta-updates.
```

<a id="sym-1020129"></a>

## UContentBrowserDataSubsystem::OnItemDataRefreshed

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 173 · prototype

```
UE_API FOnContentBrowserItemDataRefreshed & UContentBrowserDataSubsystem::OnItemDataRefreshed()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019677)

Комментарий исходника

```
Delegate called for wholesale item data updates from data sources that can't provide delta-updates, or when the set of active data sources is modified.
```

<a id="sym-1020130"></a>

## UContentBrowserDataSubsystem::OnItemDataDiscoveryComplete

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 179 · prototype

```
UE_API FOnContentBrowserItemDataDiscoveryComplete & UContentBrowserDataSubsystem::OnItemDataDiscoveryComplete()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019678)

Комментарий исходника

```
Delegate called when all active data sources have completed their initial content discovery scan.
@note May be called multiple times if new data sources are registered after the current set of active data sources have completed their initial scan.
```

<a id="sym-1020131"></a>

## UContentBrowserDataSubsystem::CompileFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 185 · prototype

```
UE_API void UContentBrowserDataSubsystem::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019679)

Комментарий исходника

```
Take a raw data filter and convert it into a compiled version that could be re-used for multiple queries using the same data (typically this is only useful for post-filtering multiple items).
@note The compiled filter is only valid until the data source changes, so only keep it for a short time (typically within a function call, or 1-frame).
```

<a id="sym-1020132"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 190 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019680)

Комментарий исходника

```
Enumerate the items (folders and/or files) that match a previously compiled filter.
```

<a id="sym-1020133"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 192 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019682)

<a id="sym-1020134"></a>

## UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 194 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019683)

<a id="sym-1020135"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 200 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019684)

Комментарий исходника

```
Enumerate the items (folders and/or files) that exist under the given virtual path.
```

<a id="sym-1020136"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 203 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019686)

<a id="sym-1020137"></a>

## UContentBrowserDataSubsystem::EnumerateItemsUnderPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 207 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019687)

Комментарий исходника

```
Version which allows passing an array or a callback, allows sources to presize the array for large queries
```

<a id="sym-1020138"></a>

## UContentBrowserDataSubsystem::GetItemsUnderPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 215 · prototype

```
UE_API TArray<FContentBrowserItem> UContentBrowserDataSubsystem::GetItemsUnderPath(const FName InPath,const FContentBrowserDataFilter & InFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019688)

Комментарий исходника

```
Get the items (folders and/or files) that exist under the given virtual path.
```

<a id="sym-1020139"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 221 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019691)

Комментарий исходника

```
Enumerate the items (folders and/or files) that exist at the given virtual path.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.
```

<a id="sym-1020140"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 222 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019693)

<a id="sym-1020141"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 232 · prototype

```
UE_API bool UContentBrowserDataSubsystem::EnumerateItemsAtPaths(const TArrayView<struct FContentBrowserItemPath> InItemPaths,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019694)

Комментарий исходника

```
Enumerate the items (files) that exist at the given paths.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.

@param InItemPaths The paths to enumerate
@param InItemTypeFilter The types of items we want to find.
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
```

<a id="sym-1020142"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 239 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItem &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019695)

Комментарий исходника

```
Enumerate the items (folders and/or files) that exist at the given user provided path.
The user provided path can be any path format any of the data sources support other than a virtual path. The data sources will deduce the path type.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.
```

<a id="sym-1020143"></a>

## UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 240 · prototype

```
UE_API void UContentBrowserDataSubsystem::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019697)

<a id="sym-1020144"></a>

## UContentBrowserDataSubsystem::EnumerateItemsForObjects

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 249 · prototype

```
UE_API bool UContentBrowserDataSubsystem::EnumerateItemsForObjects(const TArrayView<UObject * > InObjects,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback) const
```

Комментарий исходника

```
Enumerate the items (files) that exist for the given objects.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.

@param InObjects The objects to enumerate
@param InCallback The function to invoke for each matching item (return true to continue enumeration).
```

<a id="sym-1020145"></a>

## UContentBrowserDataSubsystem::GetItemsAtPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 256 · prototype

```
UE_API TArray<FContentBrowserItem> UContentBrowserDataSubsystem::GetItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019699)

Комментарий исходника

```
Get the items (folders and/or files) that exist at the given virtual path.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.
```

<a id="sym-1020146"></a>

## UContentBrowserDataSubsystem::GetItemAtPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 262 · prototype

```
UE_API FContentBrowserItem UContentBrowserDataSubsystem::GetItemAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019701)

Комментарий исходника

```
Get the first item (folder and/or file) that exists at the given virtual path.
```

<a id="sym-1020147"></a>

## UContentBrowserDataSubsystem::GetItemsAtUserProvidedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 269 · prototype

```
UE_API TArray<FContentBrowserItem> UContentBrowserDataSubsystem::GetItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019703)

Комментарий исходника

```
Get the items (folders and/or files) that exist at the given user provided path.
The user provided path can be any path format any of the data sources support other than a virtual path. The data sources will deduce the path type.
@note Multiple items may have the same virtual path if they are different types, or come from different data sources.
```

<a id="sym-1020148"></a>

## UContentBrowserDataSubsystem::GetAliasesForPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 277 · prototype

```
UE_API TArray<FContentBrowserItemPath> UContentBrowserDataSubsystem::GetAliasesForPath(const FSoftObjectPath & InInternalPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019706)

Комментарий исходника

```
Get a list of other paths that the data source may be using to represent a specific path

@param The internal path (or object path) of an asset to get aliases for
@return All alternative paths that represent the input path (not including the input path itself)
```

<a id="sym-1020149"></a>

## UContentBrowserDataSubsystem::GetAliasesForPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 278 · prototype

```
UE_API TArray<FContentBrowserItemPath> UContentBrowserDataSubsystem::GetAliasesForPath(const FContentBrowserItemPath InPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019705)

<a id="sym-1020150"></a>

## UContentBrowserDataSubsystem::GetAliasesForPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 279 · prototype

```
UE_API TArray<FContentBrowserItemPath> UContentBrowserDataSubsystem::GetAliasesForPath(const FName InInternalPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019707)

<a id="sym-1020151"></a>

## UContentBrowserDataSubsystem::IsDiscoveringItems

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 284 · prototype

```
UE_API bool UContentBrowserDataSubsystem::IsDiscoveringItems(TArray<FText> * OutStatus=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019708)

Комментарий исходника

```
Query whether any data sources are currently discovering content, and retrieve optional status messages that can be shown in the UI.
```

<a id="sym-1020152"></a>

## UContentBrowserDataSubsystem::PrioritizeSearchPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 289 · prototype

```
UE_API bool UContentBrowserDataSubsystem::PrioritizeSearchPath(const FName InPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019709)

Комментарий исходника

```
If possible, attempt to prioritize content discovery for the given virtual path.
```

<a id="sym-1020153"></a>

## UContentBrowserDataSubsystem::IsFolderVisible

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 296 · prototype

```
UE_API bool UContentBrowserDataSubsystem::IsFolderVisible(const FName Path,const EContentBrowserIsFolderVisibleFlags Flags=EContentBrowserIsFolderVisibleFlags::Default) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019710)

Комментарий исходника

```
Query whether the given virtual folder should be visible in the UI.
@param Path Virtual path of folder e.g. /All/GameData/Stuff
@param Flags Currently unused
```

<a id="sym-1020154"></a>

## UContentBrowserDataSubsystem::IsFolderVisible

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 304 · prototype

```
UE_API bool UContentBrowserDataSubsystem::IsFolderVisible(const FName Path,const EContentBrowserIsFolderVisibleFlags Flags,const FContentBrowserFolderContentsFilter & ContentsFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019711)

Комментарий исходника

```
Query whether the given virtual folder should be visible in the UI.
@param Path Virtual path of folder e.g. /All/GameData/Stuff
@param Flags Currently unused
@param ContentsFilter Filter for limiting visibility to only folders with a certain type of contents based on desired view filtering.
```

<a id="sym-1020155"></a>

## UContentBrowserDataSubsystem::IsFolderVisibleIfHidingEmpty

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 310 · prototype

```
UE_API bool UContentBrowserDataSubsystem::IsFolderVisibleIfHidingEmpty(const FName InPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019712)

Комментарий исходника

```
Query whether the given virtual folder should be visible if the UI is asking to hide empty content folders.
```

<a id="sym-1020156"></a>

## UContentBrowserDataSubsystem::CanCreateFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 320 · prototype

```
UE_API bool UContentBrowserDataSubsystem::CanCreateFolder(const FName InPath,FText * OutErrorMsg) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019713)

Комментарий исходника

```
Query whether a folder can be created at the given virtual path, optionally providing error information if it cannot.

@param InPath The virtual path of the folder that is being queried.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the folder can be created, false otherwise.
```

<a id="sym-1020157"></a>

## UContentBrowserDataSubsystem::CreateFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 329 · prototype

```
UE_API FContentBrowserItemTemporaryContext UContentBrowserDataSubsystem::CreateFolder(const FName InPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019714)

Комментарий исходника

```
Attempt to begin the process of asynchronously creating a folder at the given virtual path, returning a temporary item that can be finalized or canceled by the user.

@param InPath The initial virtual path of the folder that is being created.

@return The pending folder item to create (test for validity).
```

<a id="sym-1020158"></a>

## UContentBrowserDataSubsystem::CreateFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 339 · prototype

```
UE_API FContentBrowserItemTemporaryContext UContentBrowserDataSubsystem::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019715)

Комментарий исходника

```
Attempt to begin the process of asynchronously creating a folder at the given virtual path, returning a temporary item that can be finalized or canceled by the user.

@param InPath The initial virtual path of the folder that is being created.
@param HideFolderIfEmptyFilter Current empty folder filter used to permit new folder operations on hidden folders.

@return The pending folder item to create (test for validity).
```

<a id="sym-1020159"></a>

## UContentBrowserDataSubsystem::Legacy_TryConvertPackagePathToVirtualPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 346 · prototype

```
UE_API void UContentBrowserDataSubsystem::Legacy_TryConvertPackagePathToVirtualPaths(const FName InPackagePath,TFunctionRef<bool (FName)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019716)

Комментарий исходника

```
Attempt to convert the given package path to virtual paths associated with the active data sources (callback will be called for each successful conversion).
@note This exists to allow the Content Browser to interface with public APIs that only operate on package paths and should ideally be avoided for new code.
@note This function only adjusts the path to something that could represent a virtualized item within this data source, but it doesn't guarantee that an item actually exists at that path.
```

<a id="sym-1020160"></a>

## UContentBrowserDataSubsystem::Legacy_TryConvertAssetDataToVirtualPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 353 · prototype

```
UE_API void UContentBrowserDataSubsystem::Legacy_TryConvertAssetDataToVirtualPaths(const FAssetData & InAssetData,const bool InUseFolderPaths,TFunctionRef<bool (FName)> InCallback)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019717)

Комментарий исходника

```
Attempt to convert the given asset data to a virtual paths associated with the active data sources (callback will be called for each successful conversion).
@note This exists to allow the Content Browser to interface with public APIs that only operate on asset data and should ideally be avoided for new code.
@note This function only adjusts the path to something that could represent a virtualized item within this data source, but it doesn't guarantee that an item actually exists at that path.
```

<a id="sym-1020161"></a>

## UContentBrowserDataSubsystem::RefreshVirtualPathTreeIfNeeded

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 358 · prototype

```
UE_API void UContentBrowserDataSubsystem::RefreshVirtualPathTreeIfNeeded()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019718)

Комментарий исходника

```
Rebuild the virtual path tree if rules have changed.
```

<a id="sym-1020162"></a>

## UContentBrowserDataSubsystem::SetVirtualPathTreeNeedsRebuild

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 363 · prototype

```
UE_API void UContentBrowserDataSubsystem::SetVirtualPathTreeNeedsRebuild()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019719)

Комментарий исходника

```
Call when rules of virtual path generation have changed beyond content browser settings.
```

<a id="sym-1020163"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 368 · prototype

```
UE_API void UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(const FStringView InPath,FName & OutPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019741)

Комментарий исходника

```
Converts an internal path to a virtual path based on current rules
```

<a id="sym-1020164"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 369 · prototype

```
UE_API void UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(FName InPath,FName & OutPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019742)

<a id="sym-1020165"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 370 · prototype

```
UE_API FName UContentBrowserDataSubsystem::ConvertInternalPathToVirtual(FName InPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019743)

<a id="sym-1020166"></a>

## UContentBrowserDataSubsystem::ConvertInternalPathsToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 371 · prototype

```
UE_API TArray<FString> UContentBrowserDataSubsystem::ConvertInternalPathsToVirtual(const TArray<FString> & InPaths)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019744)

<a id="sym-1020167"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 377 · prototype

```
UE_API FText UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay(const FStringView InVirtualPath,const EContentBrowserItemTypeFilter InLeafType) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019745)

Комментарий исходника

```
Converts a virtual path to a display path, where each path segment is replaced with the display name of its corresponding FContentBrowserItem.
This path will display similar to the Content Browser's navigation bar.
```

<a id="sym-1020168"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 378 · prototype

```
UE_API FText UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay(FName InVirtualPath,const EContentBrowserItemTypeFilter InLeafType) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019747)

<a id="sym-1020169"></a>

## UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 379 · prototype

```
UE_API FText UContentBrowserDataSubsystem::ConvertVirtualPathToDisplay(const FContentBrowserItem & InItem) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019748)

<a id="sym-1020170"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 384 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(const FStringView InPath,FStringBuilderBase & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019761)

Комментарий исходника

```
Converts virtual path back into an internal or invariant path
```

<a id="sym-1020171"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 385 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(const FStringView InPath,FString & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019762)

<a id="sym-1020172"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 386 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(const FStringView InPath,FName & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019763)

<a id="sym-1020173"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 387 · prototype

```
UE_API EContentBrowserPathType UContentBrowserDataSubsystem::TryConvertVirtualPath(const FName InPath,FName & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019764)

<a id="sym-1020174"></a>

## UContentBrowserDataSubsystem::TryConvertVirtualPathsToInternal

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 392 · prototype

```
UE_API TArray<FString> UContentBrowserDataSubsystem::TryConvertVirtualPathsToInternal(const TArray<FString> & InVirtualPaths) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019765)

Комментарий исходника

```
Returns array of paths converted to internal.
```

<a id="sym-1020175"></a>

## UContentBrowserDataSubsystem::SetPathViewSpecialSortFolders

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 397 · prototype

```
UE_API void UContentBrowserDataSubsystem::SetPathViewSpecialSortFolders(const TArray<FName> & InSpecialSortFolders)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019735)

Комментарий исходника

```
Customize list of folders that appear first in content browser based on internal or invariant paths
```

<a id="sym-1020176"></a>

## UContentBrowserDataSubsystem::GetPathViewSpecialSortFolders

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 402 · prototype

```
UE_API const TArray<FName> & UContentBrowserDataSubsystem::GetPathViewSpecialSortFolders() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019737)

Комментарий исходника

```
Returns reference to list of paths that appear first in content browser based on internal or invariant paths
```

<a id="sym-1020177"></a>

## UContentBrowserDataSubsystem::GetDefaultPathViewSpecialSortFolders

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 407 · prototype

```
UE_API const TArray<FName> & UContentBrowserDataSubsystem::GetDefaultPathViewSpecialSortFolders() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019736)

Комментарий исходника

```
Returns reference to default list of paths that appear first in content browser based on internal or invariant paths
```

<a id="sym-1020178"></a>

## UContentBrowserDataSubsystem::SetGenerateVirtualPathPrefixDelegate

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 412 · prototype

```
UE_API void UContentBrowserDataSubsystem::SetGenerateVirtualPathPrefixDelegate(const FContentBrowserGenerateVirtualPathDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019750)

Комментарий исходника

```
Set delegate used to generate a virtual path.
```

<a id="sym-1020179"></a>

## UContentBrowserDataSubsystem::OnGenerateVirtualPathPrefix

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 417 · prototype

```
UE_API FContentBrowserGenerateVirtualPathDelegate & UContentBrowserDataSubsystem::OnGenerateVirtualPathPrefix()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019751)

Комментарий исходника

```
Delegate called to generate a virtual path. Can be set to override default behavior.
```

<a id="sym-1020180"></a>

## UContentBrowserDataSubsystem::UsePluginVersePath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 422 · prototype

```
UE_API bool UContentBrowserDataSubsystem::UsePluginVersePath(const TSharedRef<IPlugin> & Plugin)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019752)

Комментарий исходника

```
Return whether the plugin VersePath should be its path in the content browser, if it has one
```

<a id="sym-1020181"></a>

## UContentBrowserDataSubsystem::SetUsePluginVersePathDelegate

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 427 · prototype

```
UE_API void UContentBrowserDataSubsystem::SetUsePluginVersePathDelegate(FContentBrowserUsePluginVersePathDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019753)

Комментарий исходника

```
Set delegate to check whether the plugin VersePath should be its path in the content browser, if it has one
```

<a id="sym-1020182"></a>

## UContentBrowserDataSubsystem::GetUsePluginVersePathDelegate

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 432 · prototype

```
UE_API FContentBrowserUsePluginVersePathDelegate & UContentBrowserDataSubsystem::GetUsePluginVersePathDelegate()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019754)

Комментарий исходника

```
Delegate to check whether the plugin VersePath should be its path in the content browser, if it has one
```

<a id="sym-1020183"></a>

## UContentBrowserDataSubsystem::CreateHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 438 · prototype

```
UE_API TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> UContentBrowserDataSubsystem::CreateHideFolderIfEmptyFilter() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019755)

Комментарий исходника

```
Creates the default IContentBrowserHideFolderIfEmptyFilter, and combines it with the results of any additional registered FContentBrowserCreateHideFolderIfEmptyFilter delegates.
@note The filter is only valid until any dependent data changes, so only keep it for a short time (typically within a function call tree).
```

<a id="sym-1020184"></a>

## UContentBrowserDataSubsystem::RegisterCreateHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 444 · prototype

```
UE_API FDelegateHandle UContentBrowserDataSubsystem::RegisterCreateHideFolderIfEmptyFilter(FContentBrowserCreateHideFolderIfEmptyFilter Delegate)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019756)

Комментарий исходника

```
Registers/deregisters a delegate used to create a filter used to filter out empty folders. If multiple delegates are registered they will get or'd togeather.
Intended for content folders that always exist but do not generally contain assets, such as /Game/Collections
```

<a id="sym-1020185"></a>

## UContentBrowserDataSubsystem::UnregisterCreateHideFolderIfEmptyFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 445 · prototype

```
UE_API void UContentBrowserDataSubsystem::UnregisterCreateHideFolderIfEmptyFilter(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019757)

<a id="sym-1020186"></a>

## UContentBrowserDataSubsystem::GetAllFolderPrefix

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 450 · prototype

```
UE_API const FString & UContentBrowserDataSubsystem::GetAllFolderPrefix() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019759)

Комментарий исходника

```
Prefix to use when generating virtual paths and "Show All Folder" option is enabled
```

<a id="sym-1020187"></a>

## UContentBrowserDataSubsystem::GetEditableFolderPermissionList

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 456 · prototype

```
UE_API TSharedRef<FPathPermissionList> & UContentBrowserDataSubsystem::GetEditableFolderPermissionList()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019760)

Комментарий исходника

```
Permission list that controls whether content in a given folder path can be edited.
Note: This does not control if the folder path is writable or if content can be deleted.
```

<a id="sym-1020188"></a>

## UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::InitializeCacheIDOwner

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 468 · prototype

```
void UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::InitializeCacheIDOwner(UContentBrowserDataSubsystem & Subsystem,FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019720)

<a id="sym-1020189"></a>

## UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::RemoveUnusedCachedData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 469 · prototype

```
void UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::RemoveUnusedCachedData(const UContentBrowserDataSubsystem & Subsystem,const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019721)

<a id="sym-1020190"></a>

## UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::ClearCachedData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 470 · prototype

```
void UContentBrowserDataSubsystem::FContentBrowserFilterCacheApi::ClearCachedData(const UContentBrowserDataSubsystem & Subsystem,const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019722)

<a id="sym-1020191"></a>

## UContentBrowserDataSubsystem::InitializeCacheIDOwner

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 475 · prototype

```
UE_API void UContentBrowserDataSubsystem::InitializeCacheIDOwner(FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019723)

<a id="sym-1020192"></a>

## UContentBrowserDataSubsystem::RemoveUnusedCachedFilterData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 477 · prototype

```
UE_API void UContentBrowserDataSubsystem::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019724)

<a id="sym-1020193"></a>

## UContentBrowserDataSubsystem::ClearCachedFilterData

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 479 · prototype

```
UE_API void UContentBrowserDataSubsystem::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019725)

<a id="sym-1020194"></a>

## UContentBrowserDataSubsystem::HandleDataSourceRegistered

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 487 · prototype

```
UE_API void UContentBrowserDataSubsystem::HandleDataSourceRegistered(const FName & Type,class IModularFeature * Feature)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019726)

Комментарий исходника

```
Called to handle a data source modular feature being registered.
@note Will activate the data source if it is in the EnabledDataSources array.
```

<a id="sym-1020195"></a>

## UContentBrowserDataSubsystem::HandleDataSourceUnregistered

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 493 · prototype

```
UE_API void UContentBrowserDataSubsystem::HandleDataSourceUnregistered(const FName & Type,class IModularFeature * Feature)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019727)

Комментарий исходника

```
Called to handle a data source modular feature being unregistered.
@note Will deactivate the data source if it is in the ActiveDataSources map.
```

<a id="sym-1020196"></a>

## UContentBrowserDataSubsystem::Tick

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 499 · prototype

```
UE_API void UContentBrowserDataSubsystem::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019728)

Комментарий исходника

```
Tick this subsystem.
@note Called once every 0.1 seconds.
```

<a id="sym-1020197"></a>

## UContentBrowserDataSubsystem::AllowModifiedItemDataUpdates

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 504 · prototype

```
UE_API bool UContentBrowserDataSubsystem::AllowModifiedItemDataUpdates() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019732)

Комментарий исходника

```
Returns true if item data modifications are being processed.
```

<a id="sym-1020198"></a>

## UContentBrowserDataSubsystem::OnBeginPIE

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 509 · prototype

```
UE_API void UContentBrowserDataSubsystem::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019733)

Комментарий исходника

```
Called when Play in Editor begins.
```

<a id="sym-1020199"></a>

## UContentBrowserDataSubsystem::OnEndPIE

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 514 · prototype

```
UE_API void UContentBrowserDataSubsystem::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019734)

Комментарий исходника

```
Called when Play in Editor stops.
```

<a id="sym-1020200"></a>

## UContentBrowserDataSubsystem::OnContentPathMounted

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 520 · prototype

```
UE_API void UContentBrowserDataSubsystem::OnContentPathMounted(const FString & AssetPath,const FString & ContentPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019729)

Комментарий исходника

```
Called when Content added to delay content browser tick for a frame
Prevents content browser from slowing down initialization by ticking as content is loaded
```

<a id="sym-1020201"></a>

## UContentBrowserDataSubsystem::QueueItemDataUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 523 · prototype

```
UE_API void UContentBrowserDataSubsystem::QueueItemDataUpdate(FContentBrowserItemDataUpdate && InUpdate)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019730)

Комментарий исходника

```
~ IContentBrowserItemDataSink interface
```

<a id="sym-1020202"></a>

## UContentBrowserDataSubsystem::NotifyItemDataRefreshed

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 526 · prototype

```
UE_API void UContentBrowserDataSubsystem::NotifyItemDataRefreshed()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019731)

<a id="sym-1020203"></a>

## FScopedSuppressContentBrowserDataTick::FScopedSuppressContentBrowserDataTick

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 651 · function

```
FScopedSuppressContentBrowserDataTick::FScopedSuppressContentBrowserDataTick(UContentBrowserDataSubsystem * InContentBrowserData)
```

AST · строки 651–656

```
652 Инициализирует — : ContentBrowserData(InContentBrowserData)
654 Вызывает check(ContentBrowserData)
655 Операция — ++ContentBrowserData->TickSuppressionCount
```

<a id="sym-1020204"></a>

## FScopedSuppressContentBrowserDataTick::~FScopedSuppressContentBrowserDataTick

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 658 · function

```
FScopedSuppressContentBrowserDataTick::~FScopedSuppressContentBrowserDataTick()
```

AST · строки 658–662

```
660 Вызывает checkf(ContentBrowserData->TickSuppressionCount > 0, TEXT("TickSuppressionCount underflow!"))
661 Операция — --ContentBrowserData->TickSuppressionCount
```

<a id="sym-1020205"></a>

## FScopedSuppressContentBrowserDataTick::FScopedSuppressContentBrowserDataTick

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 664 · prototype

```
FScopedSuppressContentBrowserDataTick::FScopedSuppressContentBrowserDataTick(const FScopedSuppressContentBrowserDataTick &)
```

Явное объявление · строки 664–664

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1020206"></a>

## FScopedSuppressContentBrowserDataTick::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserDataSubsystem.h, строка 665 · prototype

```
FScopedSuppressContentBrowserDataTick & FScopedSuppressContentBrowserDataTick::operator =(const FScopedSuppressContentBrowserDataTick &)
```

Явное объявление · строки 665–665

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1020207"></a>

## ContentBrowserDataUtils::CalculateFolderDepthOfPath

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 20 · prototype

```
int32 ContentBrowserDataUtils::CalculateFolderDepthOfPath(const FStringView InPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019766)

Комментарий исходника

```
Returns number of folders in forward slashed path (Eg, 1 for "/Path", 2 for "/Path/Name")
```

<a id="sym-1020208"></a>

## ContentBrowserDataUtils::IsTopLevelFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 23 · prototype

```
bool ContentBrowserDataUtils::IsTopLevelFolder(const FStringView InFolderPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019767)

Комментарий исходника

```
Returns true if folder has a depth of 1
```

<a id="sym-1020209"></a>

## ContentBrowserDataUtils::IsTopLevelFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 26 · prototype

```
bool ContentBrowserDataUtils::IsTopLevelFolder(const FName InFolderPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019768)

Комментарий исходника

```
Returns true if folder has a depth of 1
```

<a id="sym-1020210"></a>

## ContentBrowserDataUtils::GetMaxFolderDepthRequiredForAttributeFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 29 · prototype

```
int32 ContentBrowserDataUtils::GetMaxFolderDepthRequiredForAttributeFilter()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019769)

Комментарий исходника

```
Return the test depth after which it is not needed to test the attribute filter if the parent folder was tested
```

<a id="sym-1020211"></a>

## ContentBrowserDataUtils::PathPassesAttributeFilter

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 40 · prototype

```
bool ContentBrowserDataUtils::PathPassesAttributeFilter(const FStringView InPath,const int32 InAlreadyCheckedDepth,const EContentBrowserItemAttributeFilter InAttributeFilter)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019770)

Комментарий исходника

```
Tests internal path against attribute filter

@param InPath Invariant path to test
@param InAlreadyCheckedDepth Number of folders deep that have already been tested to avoid re-testing during recursion. Pass 0 if portion of path not already tested.
@param InItemAttributeFilter Filter to test against

@return True if passes filter
```

<a id="sym-1020212"></a>

## ContentBrowserDataUtils::GetFolderItemDisplayNameOverride

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 52 · prototype

```
FText ContentBrowserDataUtils::GetFolderItemDisplayNameOverride(const FName InFolderPath,const FString & InFolderItemName,const bool bIsClassesFolder,const bool bIsCookedPath=false)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019772)

Комментарий исходника

```
Get display name override if there is one for InFolderPath

@param InFolderPath Internal path to get display name override for
@param InFolderItemName Short name of InFolderPath (rightmost folder name)
@param bIsClassesFolder True if this folder is a classes folder
@param bIsCookedPath True if this folder only contains cooked content (recursively), or false if it contains any uncooked content

@return Override display name or empty string
```

<a id="sym-1020213"></a>

## ContentBrowserDataUtils::IsPrimaryAsset

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 54 · prototype

```
bool ContentBrowserDataUtils::IsPrimaryAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019773)

<a id="sym-1020214"></a>

## ContentBrowserDataUtils::IsPrimaryAsset

Source/Editor/ContentBrowserData/Public/ContentBrowserDataUtils.h, строка 56 · prototype

```
bool ContentBrowserDataUtils::IsPrimaryAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019774)

<a id="sym-1020215"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 52 · prototype

```
FContentBrowserItem::FContentBrowserItem()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020216"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 57 · prototype

```
UE_API FContentBrowserItem::FContentBrowserItem(FContentBrowserItemData && InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019775)

Комментарий исходника

```
Construct this composite item from the given internal item(s).
```

<a id="sym-1020217"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 58 · prototype

```
UE_API FContentBrowserItem::FContentBrowserItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019776)

<a id="sym-1020218"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 59 · prototype

```
UE_API FContentBrowserItem::FContentBrowserItem(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019777)

<a id="sym-1020219"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 64 · prototype

```
FContentBrowserItem::FContentBrowserItem(const FContentBrowserItem &)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020220"></a>

## FContentBrowserItem::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 65 · prototype

```
FContentBrowserItem & FContentBrowserItem::operator =(const FContentBrowserItem &)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020221"></a>

## FContentBrowserItem::FContentBrowserItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 70 · prototype

```
FContentBrowserItem::FContentBrowserItem(FContentBrowserItem &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020222"></a>

## FContentBrowserItem::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 71 · prototype

```
FContentBrowserItem & FContentBrowserItem::operator =(FContentBrowserItem &&)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020223"></a>

## FContentBrowserItem::IsValid

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 76 · prototype

```
UE_API bool FContentBrowserItem::IsValid() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019780)

Комментарий исходника

```
Check to see whether this item is valid (contains at least one internal item).
```

<a id="sym-1020224"></a>

## FContentBrowserItem::Append

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 81 · prototype

```
UE_API void FContentBrowserItem::Append(const FContentBrowserItem & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019781)

Комментарий исходника

```
Append the given item to this one, asserting if the combination isn't possible.
```

<a id="sym-1020225"></a>

## FContentBrowserItem::TryAppend

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 87 · prototype

```
UE_API bool FContentBrowserItem::TryAppend(const FContentBrowserItem & InOther,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019782)

Комментарий исходника

```
Attempt to append the given item to this one, providing error information if the combination isn't possible.
@return True if the combination was possible, false otherwise.
```

<a id="sym-1020226"></a>

## FContentBrowserItem::Append

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 92 · prototype

```
UE_API void FContentBrowserItem::Append(const FContentBrowserItemData & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019783)

Комментарий исходника

```
Append the given item to this one, asserting if the combination isn't possible.
```

<a id="sym-1020227"></a>

## FContentBrowserItem::TryAppend

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 98 · prototype

```
UE_API bool FContentBrowserItem::TryAppend(const FContentBrowserItemData & InOther,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019784)

Комментарий исходника

```
Attempt to append the given item to this one, providing error information if the combination isn't possible.
@return True if the combination was possible, false otherwise.
```

<a id="sym-1020228"></a>

## FContentBrowserItem::Remove

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 103 · prototype

```
UE_API void FContentBrowserItem::Remove(const FContentBrowserItem & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019785)

Комментарий исходника

```
Remove the given item from this one, asserting if the removal wasn't possible.
```

<a id="sym-1020229"></a>

## FContentBrowserItem::TryRemove

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 109 · prototype

```
UE_API bool FContentBrowserItem::TryRemove(const FContentBrowserItem & InOther,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019786)

Комментарий исходника

```
Attempt to remove the given item from this one, providing error information if the removal wasn't possible.
@return True if the removal was possible, false otherwise.
```

<a id="sym-1020230"></a>

## FContentBrowserItem::Remove

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 114 · prototype

```
UE_API void FContentBrowserItem::Remove(const FContentBrowserItemData & InOther)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019788)

Комментарий исходника

```
Remove the given item from this one, asserting if the removal wasn't possible.
```

<a id="sym-1020231"></a>

## FContentBrowserItem::TryRemove

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 120 · prototype

```
UE_API bool FContentBrowserItem::TryRemove(const FContentBrowserItemData & InOther,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019789)

Комментарий исходника

```
Attempt to remove the given item from this one, providing error information if the removal wasn't possible.
@return True if the removal was possible, false otherwise.
```

<a id="sym-1020232"></a>

## FContentBrowserItem::TryRemove

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 126 · prototype

```
UE_API FContentBrowserItemData FContentBrowserItem::TryRemove(const FContentBrowserMinimalItemData & InKey,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019790)

Комментарий исходника

```
Attempt to remove an item matching the given minimal representation from this one, providing error information if the removal wasn't possible.
@return A valid item data (IsValid) if anything was removed, an invalid one otherwise.
```

<a id="sym-1020233"></a>

## FContentBrowserItem::GetInternalItems

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 131 · prototype

```
UE_API FItemDataArrayView FContentBrowserItem::GetInternalItems() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019778)

Комментарий исходника

```
Get the array of internal items that comprise this composite item.
```

<a id="sym-1020234"></a>

## FContentBrowserItem::GetPrimaryInternalItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 136 · prototype

```
UE_API const FContentBrowserItemData * FContentBrowserItem::GetPrimaryInternalItem() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019779)

Комментарий исходника

```
Get the primary internal item from this composite item, if any.
```

<a id="sym-1020235"></a>

## FContentBrowserItem::IsFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 142 · prototype

```
UE_API bool FContentBrowserItem::IsFolder() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019792)

Комментарий исходника

```
Check to see whether this item is a folder.
@note Equivalent to testing whether EContentBrowserItemFlags::Type_Folder is set on GetItemFlags().
```

<a id="sym-1020236"></a>

## FContentBrowserItem::IsFile

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 148 · prototype

```
UE_API bool FContentBrowserItem::IsFile() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019793)

Комментарий исходника

```
Check to see whether this item is a file.
@note Equivalent to testing whether EContentBrowserItemFlags::Type_File is set on GetItemFlags().
```

<a id="sym-1020237"></a>

## FContentBrowserItem::IsInPlugin

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 154 · prototype

```
UE_API bool FContentBrowserItem::IsInPlugin() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019794)

Комментарий исходника

```
Check to see whether this item is in a plugin.
@note Equivalent to testing whether EContentBrowserItemFlags::Category_Plugin is set on GetItemFlags().
```

<a id="sym-1020238"></a>

## FContentBrowserItem::IsSupported

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 161 · prototype

```
UE_API bool FContentBrowserItem::IsSupported() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019795)

Комментарий исходника

```
Check if the item is representing a supported item
The content browser can also display some unsupported asset
@note Equivalent to testing whether EContentBrowserItemFlags::Misc_Unsupported is not set on GetItemFlags()
```

<a id="sym-1020239"></a>

## FContentBrowserItem::IsTemporary

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 167 · prototype

```
UE_API bool FContentBrowserItem::IsTemporary() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019796)

Комментарий исходника

```
Check to see whether this item is temporary.
@note Equivalent to testing whether any of EContentBrowserItemFlags::Temporary_MASK is set on GetItemFlags().
```

<a id="sym-1020240"></a>

## FContentBrowserItem::IsDisplayOnlyFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 173 · prototype

```
UE_API bool FContentBrowserItem::IsDisplayOnlyFolder() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019797)

Комментарий исходника

```
Check to see whether this item is a display only folder.
@note Equivalent to testing whether all of EContentBrowserItemFlags::Category_MASK are unset on GetItemFlags().
```

<a id="sym-1020241"></a>

## FContentBrowserItem::GetItemFlags

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 178 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItem::GetItemFlags() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019798)

Комментарий исходника

```
Get the flags denoting basic state information for this item instance.
```

<a id="sym-1020242"></a>

## FContentBrowserItem::GetItemType

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 184 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItem::GetItemType() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019799)

Комментарий исходника

```
Get the flags denoting the item type information for this item instance.
@note Equivalent to applying EContentBrowserItemFlags::Type_MASK to GetItemFlags().
```

<a id="sym-1020243"></a>

## FContentBrowserItem::GetItemCategory

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 190 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItem::GetItemCategory() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019800)

Комментарий исходника

```
Get the flags denoting the item category information for this item instance.
@note Equivalent to applying EContentBrowserItemFlags::Category_MASK to GetItemFlags().
```

<a id="sym-1020244"></a>

## FContentBrowserItem::GetItemTemporaryReason

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 196 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItem::GetItemTemporaryReason() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019801)

Комментарий исходника

```
Get the flags denoting the item temporary reason information for this item instance.
@note Equivalent to applying EContentBrowserItemFlags::Temporary_MASK to GetItemFlags().
```

<a id="sym-1020245"></a>

## FContentBrowserItem::GetVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 201 · prototype

```
UE_API FName FContentBrowserItem::GetVirtualPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019802)

Комментарий исходника

```
Get the complete virtual path that uniquely identifies this item within its owner data source (eg, "/MyRoot/MyFolder/MyFile").
```

<a id="sym-1020246"></a>

## FContentBrowserItem::GetInvariantPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 206 · prototype

```
UE_API FName FContentBrowserItem::GetInvariantPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019803)

Комментарий исходника

```
Gets the path that will not change based on toggling "Show All Folder", "Organize Folders" or other rules (eg,. "/Plugins").
```

<a id="sym-1020247"></a>

## FContentBrowserItem::GetInternalPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 211 · prototype

```
UE_API FName FContentBrowserItem::GetInternalPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019804)

Комментарий исходника

```
Gets the internal path if it has one (eg,. "/Game").
```

<a id="sym-1020248"></a>

## FContentBrowserItem::GetItemName

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 216 · prototype

```
UE_API FName FContentBrowserItem::GetItemName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019805)

Комментарий исходника

```
Get the leaf-name of this item (eg, "MyFile").
```

<a id="sym-1020249"></a>

## FContentBrowserItem::GetDisplayName

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 221 · prototype

```
UE_API FText FContentBrowserItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019806)

Комментарий исходника

```
Get the user-facing name of this item (eg, "MyFile").
```

<a id="sym-1020250"></a>

## FContentBrowserItem::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 230 · prototype

```
UE_API bool FContentBrowserItem::GetItemAssetAccessSpecifier(EAssetAccessSpecifier & OutAssetAccessSpecifier) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019807)

Комментарий исходника

```
Query the EAssetAccessSpecifier of the item.

@param OutAssetAccessSpecifier The EAssetAccessSpecifier reference that will be filled.

@return True if OutAssetAccessSpecifier was filled.
```

<a id="sym-1020251"></a>

## FContentBrowserItem::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 237 · prototype

```
UE_API bool FContentBrowserItem::CanModifyItemAssetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019808)

Комментарий исходника

```
Query the item's ability to modify its EAssetAccessSpecifier.

@return True if the item has an EAssetAccessSpecifier that can be modified.
```

<a id="sym-1020252"></a>

## FContentBrowserItem::GetItemAttribute

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 247 · prototype

```
UE_API FContentBrowserItemDataAttributeValue FContentBrowserItem::GetItemAttribute(const FName InAttributeKey,const bool InIncludeMetaData=false) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019810)

Комментарий исходника

```
Query the value of the given attribute on this item.

@param InAttributeKey The name of the attribute to query.
@param InIncludeMetaData True if we should also include any additional meta-data for the value.

@return The attribute value (test for validity).
```

<a id="sym-1020253"></a>

## FContentBrowserItem::GetItemAttributes

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 256 · prototype

```
UE_API FContentBrowserItemDataAttributeValues FContentBrowserItem::GetItemAttributes(const bool InIncludeMetaData=false) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019811)

Комментарий исходника

```
Query the values of all attributes on this item.

@param InIncludeMetaData True if we should also include any additional meta-data for the values.

@return Map of any attributes available on this item, along with their values.
```

<a id="sym-1020254"></a>

## FContentBrowserItem::GetItemPhysicalPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 265 · prototype

```
UE_API bool FContentBrowserItem::GetItemPhysicalPath(FString & OutDiskPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019812)

Комментарий исходника

```
Query the physical (on-disk) path of this item.

@param OutDiskPath The string to fill with the result.

@return True if the physical path was found and the result filled, false otherwise.
```

<a id="sym-1020255"></a>

## FContentBrowserItem::IsDirty

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 271 · prototype

```
UE_API bool FContentBrowserItem::IsDirty() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019813)

Комментарий исходника

```
Query whether this item is considered dirty (ie, has unsaved changes).
@return True if the item is considered dirty, false otherwise.
```

<a id="sym-1020256"></a>

## FContentBrowserItem::CanEdit

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 280 · prototype

```
UE_API bool FContentBrowserItem::CanEdit(FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019814)

Комментарий исходника

```
Query whether this item is can be edited, optionally providing error information if it cannot.

@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be edited, false otherwise.
```

<a id="sym-1020257"></a>

## FContentBrowserItem::Edit

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 286 · prototype

```
UE_API bool FContentBrowserItem::Edit() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019815)

Комментарий исходника

```
Attempt to open this item for editing.
@return True if the item was opened for editing, false otherwise.
```

<a id="sym-1020258"></a>

## FContentBrowserItem::CanPreview

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 295 · prototype

```
UE_API bool FContentBrowserItem::CanPreview(FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019816)

Комментарий исходника

```
Query whether this item is can be previewed, optionally providing error information if it cannot.

@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be previewed, false otherwise.
```

<a id="sym-1020259"></a>

## FContentBrowserItem::CanView

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 304 · prototype

```
UE_API bool FContentBrowserItem::CanView(FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019817)

Комментарий исходника

```
Query whether the given item is can be viewed (a read-only asset editor), optionally providing error information if it cannot.

@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be viewed in a read-only editor, false otherwise.
```

<a id="sym-1020260"></a>

## FContentBrowserItem::Preview

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 310 · prototype

```
UE_API bool FContentBrowserItem::Preview() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019818)

Комментарий исходника

```
Attempt to preview this item.
@return True if the item was previewed, false otherwise.
```

<a id="sym-1020261"></a>

## FContentBrowserItem::CanDuplicate

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 319 · prototype

```
UE_API bool FContentBrowserItem::CanDuplicate(FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019819)

Комментарий исходника

```
Query whether this item is can be duplicated, optionally providing error information if it cannot.

@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be duplicated, false otherwise.
```

<a id="sym-1020262"></a>

## FContentBrowserItem::Duplicate

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 327 · prototype

```
UE_API FContentBrowserItemDataTemporaryContext FContentBrowserItem::Duplicate() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019820)

Комментарий исходника

```
Attempt to begin the process of asynchronously duplicating this item, populating a temporary item that can be finalized or canceled by the user.
@note This duplicates the item at its current path and assigns it a default unique name.

@return The temporary context of the duplicate item (test for validity).
```

<a id="sym-1020263"></a>

## FContentBrowserItem::CanSave

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 337 · prototype

```
UE_API bool FContentBrowserItem::CanSave(const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019821)

Комментарий исходника

```
Query whether this item is can be saved, optionally providing error information if it cannot.

@param InSaveFlags Flags controlling the rules behind when the item should be saved.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be saved, false otherwise.
```

<a id="sym-1020264"></a>

## FContentBrowserItem::Save

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 346 · prototype

```
UE_API bool FContentBrowserItem::Save(const EContentBrowserItemSaveFlags InSaveFlags) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019822)

Комментарий исходника

```
Attempt to save this item.

@param InSaveFlags Flags controlling the rules behind when the item should be saved.

@return True if the item was saved, false otherwise.
```

<a id="sym-1020265"></a>

## FContentBrowserItem::CanDelete

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 355 · prototype

```
UE_API bool FContentBrowserItem::CanDelete(FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019823)

Комментарий исходника

```
Query whether this item is can be deleted, optionally providing error information if it cannot.

@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be deleted, false otherwise.
```

<a id="sym-1020266"></a>

## FContentBrowserItem::Delete

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 361 · prototype

```
UE_API bool FContentBrowserItem::Delete() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019824)

Комментарий исходника

```
Attempt to delete this item.
@return True if the item was deleted, false otherwise.
```

<a id="sym-1020267"></a>

## FContentBrowserItem::CanRename

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 371 · prototype

```
UE_API bool FContentBrowserItem::CanRename(const FString * InNewName,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019825)

Комментарий исходника

```
Query whether this item is can be renamed, optionally providing error information if it cannot.

@param InNewName Optional name that will be tested for validity alongside the general ability to rename this item.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be renamed, false otherwise.
```

<a id="sym-1020268"></a>

## FContentBrowserItem::CanRename

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 382 · prototype

```
UE_API bool FContentBrowserItem::CanRename(const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019826)

Комментарий исходника

```
Query whether this item is can be renamed, optionally providing error information if it cannot.

@param InNewName Optional name that will be tested for validity alongside the general ability to rename this item.
@param HideFolderIfEmptyFilter Current empty folder filter used to permit rename operations to hidden folders.
@param OutErrorMsg Optional error message to fill on failure.

@return True if the item can be renamed, false otherwise.
```

<a id="sym-1020269"></a>

## FContentBrowserItem::Rename

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 392 · prototype

```
UE_API bool FContentBrowserItem::Rename(const FString & InNewName,FContentBrowserItem * OutNewItem=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019827)

Комментарий исходника

```
Attempt to rename this item.

@param InNewName The new name to give the item.
@param OutNewItem The item after it has been renamed.

@return True if the item was renamed, false otherwise.
```

<a id="sym-1020270"></a>

## FContentBrowserItem::CanCopy

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 402 · prototype

```
UE_API bool FContentBrowserItem::CanCopy(const FName InDestPath,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019828)

Комментарий исходника

```
Query whether this item is can be copied, optionally providing error information if it cannot.

@param InDestPath The virtual path that the item will be copied to.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be copied, false otherwise.
```

<a id="sym-1020271"></a>

## FContentBrowserItem::Copy

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 411 · prototype

```
UE_API bool FContentBrowserItem::Copy(const FName InDestPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019829)

Комментарий исходника

```
Attempt to copy this item to the given virtual path.

@param InDestPath The virtual path that the item will be copied to.

@return True if the item was copied, false otherwise.
```

<a id="sym-1020272"></a>

## FContentBrowserItem::CanMove

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 421 · prototype

```
UE_API bool FContentBrowserItem::CanMove(const FName InDestPath,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019830)

Комментарий исходника

```
Query whether this item is can be moved, optionally providing error information if it cannot.

@param InDestPath The virtual path that the item will be moved to.
@param OutErrorMessage Optional error message to fill on failure.

@return True if the item can be moved, false otherwise.
```

<a id="sym-1020273"></a>

## FContentBrowserItem::Move

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 430 · prototype

```
UE_API bool FContentBrowserItem::Move(const FName InDestPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019831)

Комментарий исходника

```
Attempt to move this item to the given virtual path.

@param InDestPath The virtual path that the item will be moved to.

@return True if the item was moved, false otherwise.
```

<a id="sym-1020274"></a>

## FContentBrowserItem::AppendItemReference

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 440 · prototype

```
UE_API bool FContentBrowserItem::AppendItemReference(FString & InOutStr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019832)

Комментарий исходника

```
Attempt to append any path references for this item to the given string.
@note Used when copying item references to the clipboard.

@param InOutStr The string to append to (LINE_TERMINATOR delimited).

@return True if references were appended, false otherwise.
```

<a id="sym-1020275"></a>

## FContentBrowserItem::AppendItemObjectPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 450 · prototype

```
UE_API bool FContentBrowserItem::AppendItemObjectPath(FString & InOutStr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019833)

Комментарий исходника

```
Attempt to append any object path for this item to the given string.
@note Used when copying item object path to the clipboard.

@param InOutStr The string to append to (LINE_TERMINATOR delimited).

@return True if references were appended, false otherwise.
```

<a id="sym-1020276"></a>

## FContentBrowserItem::AppendItemPackageName

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 460 · prototype

```
UE_API bool FContentBrowserItem::AppendItemPackageName(FString & InOutStr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019834)

Комментарий исходника

```
Attempt to append any package name for this item to the given string.
@note Used when copying item package name to the clipboard.

@param InOutStr The string to append to (LINE_TERMINATOR delimited).

@return True if references were appended, false otherwise.
```

<a id="sym-1020277"></a>

## FContentBrowserItem::UpdateThumbnail

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 469 · prototype

```
UE_API bool FContentBrowserItem::UpdateThumbnail(FAssetThumbnail & InThumbnail) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019835)

Комментарий исходника

```
Attempt to update the thumbnail associated with this item.

@param InThumbnail The thumbnail to update.

@return True if the thumbnail was updated, false otherwise.
```

<a id="sym-1020278"></a>

## FContentBrowserItem::TryGetCollectionId

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 478 · prototype

```
UE_API bool FContentBrowserItem::TryGetCollectionId(FSoftObjectPath & OutCollectionId) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019836)

Комментарий исходника

```
Attempt to retrieve the identifier that should be used when storing a reference to this item within a collection.

@param InOutStr The collection ID to fill.

@return True if the ID was retrieved, false otherwise.
```

<a id="sym-1020279"></a>

## FContentBrowserItem::Legacy_TryGetPackagePath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 488 · prototype

```
UE_API bool FContentBrowserItem::Legacy_TryGetPackagePath(FName & OutPackagePath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019837)

Комментарий исходника

```
Attempt to retrieve the package path associated with this item.
@note This exists to allow the Content Browser to interface with external callbacks that only operate on package paths and should ideally be avoided for new code.

@param InOutStr The package path to fill.

@return True if the package path was retrieved, false otherwise.
```

<a id="sym-1020280"></a>

## FContentBrowserItem::Legacy_TryGetAssetData

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 498 · prototype

```
UE_API bool FContentBrowserItem::Legacy_TryGetAssetData(FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019838)

Комментарий исходника

```
Attempt to retrieve the asset data associated with this item.
@note This exists to allow the Content Browser to interface with external callbacks that only operate on asset data and should ideally be avoided for new code.

@param InOutStr The asset data to fill.

@return True if the asset data was retrieved, false otherwise.
```

<a id="sym-1020281"></a>

## FContentBrowserItem::GetItemAliasedPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 506 · prototype

```
UE_API bool FContentBrowserItem::GetItemAliasedPath(FSoftObjectPath & OutObjectPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019839)

Комментарий исходника

```
Attempt to retrieve the source asset path of an alias.

@param OutObjectPath The soft object path to fill with the result
@return True if @code this @endcode is an alias and a path was found, false otherwise
```

<a id="sym-1020282"></a>

## FContentBrowserItem::GetItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 512 · prototype

```
UE_API FContentBrowserItemPath FContentBrowserItem::GetItemPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019840)

Комментарий исходника

```
Creates a ContentBrowserItemPath, potentially looking up internal paths.
@return The Item Path.
```

<a id="sym-1020283"></a>

## UContentBrowserItemLibrary::IsFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 530 · prototype

```
UE_API bool UContentBrowserItemLibrary::IsFolder(const FContentBrowserItem & Item)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019841)

<a id="sym-1020284"></a>

## UContentBrowserItemLibrary::IsFile

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 533 · prototype

```
UE_API bool UContentBrowserItemLibrary::IsFile(const FContentBrowserItem & Item)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019842)

<a id="sym-1020285"></a>

## UContentBrowserItemLibrary::GetVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 536 · prototype

```
UE_API FName UContentBrowserItemLibrary::GetVirtualPath(const FContentBrowserItem & Item)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019843)

<a id="sym-1020286"></a>

## UContentBrowserItemLibrary::GetDisplayName

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 539 · prototype

```
UE_API FText UContentBrowserItemLibrary::GetDisplayName(const FContentBrowserItem & Item)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019844)

<a id="sym-1020287"></a>

## FContentBrowserItemTemporaryContext::IsValid

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 553 · prototype

```
UE_API bool FContentBrowserItemTemporaryContext::IsValid() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019845)

Комментарий исходника

```
Check to see whether this context is valid (has been set to a temporary item).
```

<a id="sym-1020288"></a>

## FContentBrowserItemTemporaryContext::AppendContext

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 558 · prototype

```
UE_API void FContentBrowserItemTemporaryContext::AppendContext(FContentBrowserItemDataTemporaryContext && InContext)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019846)

Комментарий исходника

```
Append the given context to this one.
```

<a id="sym-1020289"></a>

## FContentBrowserItemTemporaryContext::GetItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 563 · prototype

```
UE_API const FContentBrowserItem & FContentBrowserItemTemporaryContext::GetItem() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019847)

Комментарий исходника

```
Get the data representing the temporary item instance.
```

<a id="sym-1020290"></a>

## FContentBrowserItemTemporaryContext::ValidateItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 569 · prototype

```
UE_API bool FContentBrowserItemTemporaryContext::ValidateItem(const FString & InProposedName,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019848)

Комментарий исходника

```
Invoke the delegate used to validate that the proposed item name is valid.
@note Returns True if no validation delegate is bound.
```

<a id="sym-1020291"></a>

## FContentBrowserItemTemporaryContext::FinalizeItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 574 · prototype

```
UE_API FContentBrowserItem FContentBrowserItemTemporaryContext::FinalizeItem(const FString & InProposedName,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019849)

Комментарий исходника

```
Invoke the delegate used to finalize the creation of the temporary item, and return the real item.
```

<a id="sym-1020292"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 599 · prototype

```
FContentBrowserItemKey::FContentBrowserItemKey()
```

Явное объявление · строки 599–599

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020293"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 604 · prototype

```
UE_API FContentBrowserItemKey::FContentBrowserItemKey(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019850)

Комментарий исходника

```
Construct this key from the given item.
```

<a id="sym-1020294"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 605 · prototype

```
UE_API FContentBrowserItemKey::FContentBrowserItemKey(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019851)

<a id="sym-1020295"></a>

## FContentBrowserItemKey::FContentBrowserItemKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 610 · prototype

```
UE_API FContentBrowserItemKey::FContentBrowserItemKey(EContentBrowserItemFlags InItemType,FName InPath,const UContentBrowserDataSource * InDataSource)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019852)

Комментарий исходника

```
Construct this key from the given item type, virtual path, and data source.
```

<a id="sym-1020296"></a>

## FContentBrowserItemKey::operator ==

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 615 · function

```
bool FContentBrowserItemKey::operator ==(const FContentBrowserItemKey & InOther) const
```

AST · строки 615–619

```
617 Возвращает FContentBrowserItemDataKey::operator==(InOther) && DataSource == InOther.DataSource
```

<a id="sym-1020297"></a>

## FContentBrowserItemKey::operator !=

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 624 · function

```
bool FContentBrowserItemKey::operator !=(const FContentBrowserItemKey & InOther) const
```

AST · строки 624–627

```
626 Возвращает !(*this == InOther)
```

<a id="sym-1020298"></a>

## GetTypeHash

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 632 · function

```
uint32 GetTypeHash(const FContentBrowserItemKey & InKey)
```

AST · строки 632–635

```
634 Возвращает HashCombine(GetTypeHash(static_cast<const FContentBrowserItemDataKey&>(InKey)), GetTypeHash(InKey.DataSource))
```

<a id="sym-1020299"></a>

## FContentBrowserItemKey::Initialize

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 641 · prototype

```
UE_API void FContentBrowserItemKey::Initialize(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019853)

Комментарий исходника

```
Internal common function shared by the FContentBrowserItem and FContentBrowserItemData constructors.
```

<a id="sym-1020300"></a>

## FContentBrowserItemUpdate::FContentBrowserItemUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 657 · prototype

```
UE_API FContentBrowserItemUpdate::FContentBrowserItemUpdate(const FContentBrowserItemDataUpdate & InItemDataUpdate)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019854)

Комментарий исходника

```
Create an item update from an internal update event.
```

<a id="sym-1020301"></a>

## FContentBrowserItemUpdate::GetUpdateType

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 662 · prototype

```
UE_API EContentBrowserItemUpdateType FContentBrowserItemUpdate::GetUpdateType() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019855)

Комментарий исходника

```
Get the value denoting the types of updates that can be emitted for an item.
```

<a id="sym-1020302"></a>

## FContentBrowserItemUpdate::GetItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 667 · prototype

```
UE_API const FContentBrowserItem & FContentBrowserItemUpdate::GetItemData() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019856)

Комментарий исходника

```
Get the item data for the update.
```

<a id="sym-1020303"></a>

## FContentBrowserItemUpdate::GetPreviousVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItem.h, строка 672 · prototype

```
UE_API FName FContentBrowserItemUpdate::GetPreviousVirtualPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019857)

Комментарий исходника

```
Get the previous virtual path (UpdateType == Moved).
```

<a id="sym-1020304"></a>

## ENUM_CLASS_FLAGS

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 56 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserItemFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1020305"></a>

## ENUM_CLASS_FLAGS

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 68 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserItemSaveFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1020306"></a>

## IContentBrowserItemDataPayload::~IContentBrowserItemDataPayload

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 105 · prototype

```
IContentBrowserItemDataPayload::~IContentBrowserItemDataPayload()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020307"></a>

## FContentBrowserItemData::FContentBrowserItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 129 · prototype

```
FContentBrowserItemData::FContentBrowserItemData()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020308"></a>

## FContentBrowserItemData::FContentBrowserItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 145 · prototype

```
UE_API FContentBrowserItemData::FContentBrowserItemData(UContentBrowserDataSource * InOwnerDataSource,EContentBrowserItemFlags InItemFlags,FName InVirtualPath,FName InItemName,FText InDisplayNameOverride,TSharedPtr<const IContentBrowserItemDataPayload> InPayload,FName InInternalPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019858)

Комментарий исходника

```
Create an internal Content Browser item.

@param InOwnerDataSource A pointer to the data source that manages the thing represented by this item. This is
usually set, but may be null in rare circumstances (ie, creating a dummy placeholder item with no owner).
@param InItemFlags Flags denoting basic state information for this item instance.
@param InVirtualPath The complete virtual path that uniquely identifies this item within its owner data source
(eg, "/MyRoot/MyFolder/MyFile").
@param InItemName The leaf-name of this item (eg, "MyFile").
@param InDisplayNameOverride The user-facing name of this item (eg, "MyFile"). This will be lazily set to
InItemName if no override is provided.
@param InPayload Any data source defined payload data for this item.
@param InInternalPath Internal path if any (some items such as "virtual folders" may not have an internal path)
```

<a id="sym-1020309"></a>

## FContentBrowserItemData::FContentBrowserItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 157 · prototype

```
FContentBrowserItemData::FContentBrowserItemData(const FContentBrowserItemData &)
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020310"></a>

## FContentBrowserItemData::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 158 · prototype

```
FContentBrowserItemData & FContentBrowserItemData::operator =(const FContentBrowserItemData &)
```

Явное объявление · строки 158–158

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020311"></a>

## FContentBrowserItemData::FContentBrowserItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 163 · prototype

```
FContentBrowserItemData::FContentBrowserItemData(FContentBrowserItemData &&)
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020312"></a>

## FContentBrowserItemData::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 164 · prototype

```
FContentBrowserItemData & FContentBrowserItemData::operator =(FContentBrowserItemData &&)
```

Явное объявление · строки 164–164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020313"></a>

## FContentBrowserItemData::operator ==

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 169 · prototype

```
UE_API bool FContentBrowserItemData::operator ==(const FContentBrowserItemData & InOther) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019859)

Комментарий исходника

```
Comparison support.
```

<a id="sym-1020314"></a>

## FContentBrowserItemData::operator !=

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 170 · prototype

```
UE_API bool FContentBrowserItemData::operator !=(const FContentBrowserItemData & InOther) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019860)

<a id="sym-1020315"></a>

## FContentBrowserItemData::IsValid

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 175 · prototype

```
UE_API bool FContentBrowserItemData::IsValid() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019861)

Комментарий исходника

```
Check to see whether this item is valid (is either a folder or a file).
```

<a id="sym-1020316"></a>

## FContentBrowserItemData::IsFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 181 · prototype

```
UE_API bool FContentBrowserItemData::IsFolder() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019862)

Комментарий исходника

```
Check to see whether this item is a folder.
@note Equivalent to testing whether EContentBrowserItemFlags::Type_Folder is set on GetItemFlags().
```

<a id="sym-1020317"></a>

## FContentBrowserItemData::IsFile

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 187 · prototype

```
UE_API bool FContentBrowserItemData::IsFile() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019863)

Комментарий исходника

```
Check to see whether this item is a file.
@note Equivalent to testing whether EContentBrowserItemFlags::Type_File is set on GetItemFlags().
```

<a id="sym-1020318"></a>

## FContentBrowserItemData::IsPlugin

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 193 · prototype

```
UE_API bool FContentBrowserItemData::IsPlugin() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019864)

Комментарий исходника

```
Check to see whether this item is in a plugin. Folders and files inside plugins return true, folders which
contain and organize plugins do not.
```

<a id="sym-1020319"></a>

## FContentBrowserItemData::IsSupported

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 200 · prototype

```
UE_API bool FContentBrowserItemData::IsSupported() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019865)

Комментарий исходника

```
Check if the item is representing a supported item
The content browser can also display some unsupported asset
@note Equivalent to testing whether EContentBrowserItemFlags::Misc_Unsupported is not set on GetItemFlags()
```

<a id="sym-1020320"></a>

## FContentBrowserItemData::IsTemporary

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 206 · prototype

```
UE_API bool FContentBrowserItemData::IsTemporary() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019866)

Комментарий исходника

```
Check to see whether this item is temporary.
@note Equivalent to testing whether any of EContentBrowserItemFlags::Temporary_MASK is set on GetItemFlags().
```

<a id="sym-1020321"></a>

## FContentBrowserItemData::IsDisplayOnlyFolder

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 212 · prototype

```
UE_API bool FContentBrowserItemData::IsDisplayOnlyFolder() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019867)

Комментарий исходника

```
Check to see whether this item is a display only folder.
@note Equivalent to testing whether all of EContentBrowserItemFlags::Category_MASK are unset on GetItemFlags().
```

<a id="sym-1020322"></a>

## FContentBrowserItemData::GetOwnerDataSource

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 218 · prototype

```
UE_API UContentBrowserDataSource * FContentBrowserItemData::GetOwnerDataSource() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019868)

Комментарий исходника

```
Get the pointer to the data source that manages the thing represented by this item.
@note This is usually set for valid items, but may be null in rare circumstances (ie, creating a dummy placeholder item with no owner).
```

<a id="sym-1020323"></a>

## FContentBrowserItemData::GetItemFlags

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 223 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItemData::GetItemFlags() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019869)

Комментарий исходника

```
Get the flags denoting basic state information for this item instance.
```

<a id="sym-1020324"></a>

## FContentBrowserItemData::GetItemType

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 229 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItemData::GetItemType() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019870)

Комментарий исходника

```
Get the flags denoting the item type information for this item instance.
@note Equivalent to applying EContentBrowserItemFlags::Type_MASK to GetItemFlags().
```

<a id="sym-1020325"></a>

## FContentBrowserItemData::GetItemCategory

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 235 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItemData::GetItemCategory() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019871)

Комментарий исходника

```
Get the flags denoting the item category information for this item instance.
@note Equivalent to applying EContentBrowserItemFlags::Category_MASK to GetItemFlags().
```

<a id="sym-1020326"></a>

## FContentBrowserItemData::GetItemTemporaryReason

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 241 · prototype

```
UE_API EContentBrowserItemFlags FContentBrowserItemData::GetItemTemporaryReason() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019872)

Комментарий исходника

```
Get the flags denoting the item temporary reason information for this item instance.
@note Equivalent to applying EContentBrowserItemFlags::Temporary_MASK to GetItemFlags().
```

<a id="sym-1020327"></a>

## FContentBrowserItemData::GetVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 246 · prototype

```
UE_API FName FContentBrowserItemData::GetVirtualPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019873)

Комментарий исходника

```
Get the complete virtual path that uniquely identifies this item within its owner data source (eg, "/All/MyRoot/MyFolder/MyFile").
```

<a id="sym-1020328"></a>

## FContentBrowserItemData::GetInvariantPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 252 · prototype

```
UE_API FName FContentBrowserItemData::GetInvariantPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019874)

Комментарий исходника

```
Get the complete invariant path that uniquely identifies this item within its owner data source (eg, "/MyRoot/MyFolder/MyFile").
This path will be the same regardless of the options being toggled 'Show All Folder' or 'Organize Folders'
```

<a id="sym-1020329"></a>

## FContentBrowserItemData::GetInternalPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 257 · prototype

```
UE_API FName FContentBrowserItemData::GetInternalPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019875)

Комментарий исходника

```
Get the complete internal path that uniquely identifies this item within its owner data source if it has one (eg, "/MyRoot/MyFolder/MyFile").
```

<a id="sym-1020330"></a>

## FContentBrowserItemData::GetItemName

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 262 · prototype

```
UE_API FName FContentBrowserItemData::GetItemName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019876)

Комментарий исходника

```
Get the leaf-name of this item (eg, "MyFile").
```

<a id="sym-1020331"></a>

## FContentBrowserItemData::GetDisplayName

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 267 · prototype

```
UE_API FText FContentBrowserItemData::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019877)

Комментарий исходника

```
Get the user-facing name of this item (eg, "MyFile").
```

<a id="sym-1020332"></a>

## FContentBrowserItemData::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 276 · prototype

```
UE_API bool FContentBrowserItemData::GetItemAssetAccessSpecifier(EAssetAccessSpecifier & OutAssetAccessSpecifier) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019878)

Комментарий исходника

```
Query the EAssetAccessSpecifier of the item.

@param OutAssetAccessSpecifier The EAssetAccessSpecifier reference that will be filled.

@return True if OutAssetAccessSpecifier was filled.
```

<a id="sym-1020333"></a>

## FContentBrowserItemData::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 283 · prototype

```
UE_API bool FContentBrowserItemData::CanModifyItemAssetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019879)

Комментарий исходника

```
Query the item's ability to modify its EAssetAccessSpecifier.

@return True if the item has an EAssetAccessSpecifier that can be modified.
```

<a id="sym-1020334"></a>

## FContentBrowserItemData::GetPayload

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 288 · prototype

```
UE_API TSharedPtr<const IContentBrowserItemDataPayload> FContentBrowserItemData::GetPayload() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019880)

Комментарий исходника

```
Get any data source defined payload data for this item.
```

<a id="sym-1020335"></a>

## FContentBrowserItemDataAttributeMetaData::FContentBrowserItemDataAttributeMetaData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 323 · prototype

```
FContentBrowserItemDataAttributeMetaData::FContentBrowserItemDataAttributeMetaData()
```

Явное объявление · строки 323–323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020336"></a>

## FContentBrowserItemDataAttributeMetaData::FContentBrowserItemDataAttributeMetaData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 328 · prototype

```
FContentBrowserItemDataAttributeMetaData::FContentBrowserItemDataAttributeMetaData(const FContentBrowserItemDataAttributeMetaData &)
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020337"></a>

## FContentBrowserItemDataAttributeMetaData::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 329 · prototype

```
FContentBrowserItemDataAttributeMetaData & FContentBrowserItemDataAttributeMetaData::operator =(const FContentBrowserItemDataAttributeMetaData &)
```

Явное объявление · строки 329–329

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020338"></a>

## FContentBrowserItemDataAttributeMetaData::FContentBrowserItemDataAttributeMetaData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 334 · prototype

```
FContentBrowserItemDataAttributeMetaData::FContentBrowserItemDataAttributeMetaData(FContentBrowserItemDataAttributeMetaData &&)
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020339"></a>

## FContentBrowserItemDataAttributeMetaData::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 335 · prototype

```
FContentBrowserItemDataAttributeMetaData & FContentBrowserItemDataAttributeMetaData::operator =(FContentBrowserItemDataAttributeMetaData &&)
```

Явное объявление · строки 335–335

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020340"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 367 · prototype

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue()
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020341"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 372 · prototype

```
UE_API FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019881)

Комментарий исходника

```
Construct this attribute value from the given string.
```

<a id="sym-1020342"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 373 · prototype

```
UE_API FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const FString & InStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019882)

<a id="sym-1020343"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 374 · prototype

```
UE_API FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(FString && InStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019883)

<a id="sym-1020344"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 379 · prototype

```
UE_API FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const FName InName)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019884)

Комментарий исходника

```
Construct this attribute value from the given name.
```

<a id="sym-1020345"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 384 · prototype

```
UE_API FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(FText InText)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019885)

Комментарий исходника

```
Construct this attribute value from the given text.
```

<a id="sym-1020346"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 389 · prototype

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(const FContentBrowserItemDataAttributeValue &)
```

Явное объявление · строки 389–389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020347"></a>

## FContentBrowserItemDataAttributeValue::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 390 · prototype

```
FContentBrowserItemDataAttributeValue & FContentBrowserItemDataAttributeValue::operator =(const FContentBrowserItemDataAttributeValue &)
```

Явное объявление · строки 390–390

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020348"></a>

## FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 395 · prototype

```
FContentBrowserItemDataAttributeValue::FContentBrowserItemDataAttributeValue(FContentBrowserItemDataAttributeValue &&)
```

Явное объявление · строки 395–395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020349"></a>

## FContentBrowserItemDataAttributeValue::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 396 · prototype

```
FContentBrowserItemDataAttributeValue & FContentBrowserItemDataAttributeValue::operator =(FContentBrowserItemDataAttributeValue &&)
```

Явное объявление · строки 396–396

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020350"></a>

## FContentBrowserItemDataAttributeValue::IsValid

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 401 · prototype

```
UE_API bool FContentBrowserItemDataAttributeValue::IsValid() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019886)

Комментарий исходника

```
Check to see whether this attribute value is valid (has been set to an internal value).
```

<a id="sym-1020351"></a>

## FContentBrowserItemDataAttributeValue::Reset

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 406 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::Reset()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019887)

Комментарий исходника

```
Reset this attribute value to its empty default state.
```

<a id="sym-1020352"></a>

## FContentBrowserItemDataAttributeValue::GetValueType

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 411 · prototype

```
UE_API EContentBrowserItemDataAttributeValueType FContentBrowserItemDataAttributeValue::GetValueType() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019888)

Комментарий исходника

```
Get the value denoting what type of internal value is stored within this attribute value.
```

<a id="sym-1020353"></a>

## FContentBrowserItemDataAttributeValue::GetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 418 · prototype

```
ValueAttrType FContentBrowserItemDataAttributeValue::GetValue() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020367)

Комментарий исходника

```
Get this attribute value as the requested type, converting its internal value to the given type if required.
@note This function is specialized for FString, FName, and FText, with the generic implementation requiring a LexFromString implementation for the requested type.
```

<a id="sym-1020354"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 426 · prototype

```
void FContentBrowserItemDataAttributeValue::SetValue(ValueAttrType InValue)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020371)

Комментарий исходника

```
Set this attribute value from the given type, converting it to a type we can store internally if required.
@note This function is overloaded for FString, FName, and FText, with the generic implementation requiring a LexToString implementation for the given type.
@note This function will reset the type during the set, so will also clear any currently associated meta-data.
```

<a id="sym-1020355"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 427 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetValue(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019889)

<a id="sym-1020356"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 428 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetValue(const FString & InStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019890)

<a id="sym-1020357"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 429 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetValue(FString && InStr)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019891)

<a id="sym-1020358"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 430 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetValue(const FName InName)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019892)

<a id="sym-1020359"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 431 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetValue(FText InText)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019893)

<a id="sym-1020360"></a>

## FContentBrowserItemDataAttributeValue::GetValueStringView

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 436 · prototype

```
UE_API FStringView FContentBrowserItemDataAttributeValue::GetValueStringView(FStringBuilderBase & ScratchBuffer) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019894)

Комментарий исходника

```
Get this attribute value as a string view, converting its internal value using the scratch buffer if required (if ValueType == Name).
```

<a id="sym-1020361"></a>

## FContentBrowserItemDataAttributeValue::GetValueString

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 442 · prototype

```
UE_API const FString & FContentBrowserItemDataAttributeValue::GetValueString() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019895)

Комментарий исходника

```
Get the internal string value.
@note Only valid when ValueType == String.
```

<a id="sym-1020362"></a>

## FContentBrowserItemDataAttributeValue::GetValueName

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 448 · prototype

```
UE_API FName FContentBrowserItemDataAttributeValue::GetValueName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019896)

Комментарий исходника

```
Get the internal name value.
@note Only valid when ValueType == Name.
```

<a id="sym-1020363"></a>

## FContentBrowserItemDataAttributeValue::GetValueText

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 454 · prototype

```
UE_API FText FContentBrowserItemDataAttributeValue::GetValueText() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019897)

Комментарий исходника

```
Get the internal text value.
@note Only valid when ValueType == Name.
```

<a id="sym-1020364"></a>

## FContentBrowserItemDataAttributeValue::GetMetaData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 459 · prototype

```
UE_API const FContentBrowserItemDataAttributeMetaData & FContentBrowserItemDataAttributeValue::GetMetaData() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019898)

Комментарий исходника

```
Get the meta-data associated with this attribute value.
```

<a id="sym-1020365"></a>

## FContentBrowserItemDataAttributeValue::SetMetaData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 464 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetMetaData(const FContentBrowserItemDataAttributeMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019899)

Комментарий исходника

```
Set the meta-data associated with this attribute value.
```

<a id="sym-1020366"></a>

## FContentBrowserItemDataAttributeValue::SetMetaData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 465 · prototype

```
UE_API void FContentBrowserItemDataAttributeValue::SetMetaData(FContentBrowserItemDataAttributeMetaData && InMetaData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019900)

<a id="sym-1020367"></a>

## FContentBrowserItemDataAttributeValue::GetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 485 · function

```
ValueAttrType FContentBrowserItemDataAttributeValue::GetValue() const
```

AST · строки 485–512

```
487 Объявляет — TStringBuilder<FName::StringBufferSize> NameStr;
489 Объявляет — const TCHAR* StrPtr = nullptr;
490 Выбор ветви — switch (ValueType)
492   Ветка EContentBrowserItemDataAttributeValueType::String
493     Записывает в StrPtr значение *StrValue
494     Выходит из ближайшего цикла или switch — break;
496   Ветка EContentBrowserItemDataAttributeValueType::Name
497     Вызывает NameValue.ToString(NameStr)
498     Записывает в StrPtr значение *NameStr
499     Выходит из ближайшего цикла или switch — break;
501   Ветка EContentBrowserItemDataAttributeValueType::Text
502     Записывает в StrPtr значение *TextValue.ToString()
503     Выходит из ближайшего цикла или switch — break;
506 Объявляет — ValueAttrType Result = ValueAttrType();
507 Если (StrPtr)
509   Вызывает LexFromString(Result, StrPtr)
511 Возвращает Result
```

<a id="sym-1020368"></a>

## FContentBrowserItemDataAttributeValue::GetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 515 · function

```
FString FContentBrowserItemDataAttributeValue::GetValue() const
```

Границы Ctags · строки 515–530

```
517 Выбор ветви — switch (ValueType)
519   Ветка EContentBrowserItemDataAttributeValueType::String
520     Возвращает StrValue
522   Ветка EContentBrowserItemDataAttributeValueType::Name
523     Возвращает NameValue.ToString()
525   Ветка EContentBrowserItemDataAttributeValueType::Text
526     Возвращает TextValue.ToString()
529 Возвращает FString()
```

<a id="sym-1020369"></a>

## FContentBrowserItemDataAttributeValue::GetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 533 · function

```
FText FContentBrowserItemDataAttributeValue::GetValue() const
```

Границы Ctags · строки 533–548

```
535 Выбор ветви — switch (ValueType)
537   Ветка EContentBrowserItemDataAttributeValueType::String
538     Возвращает FText::FromString(StrValue)
540   Ветка EContentBrowserItemDataAttributeValueType::Name
541     Возвращает FText::FromName(NameValue)
543   Ветка EContentBrowserItemDataAttributeValueType::Text
544     Возвращает TextValue
547 Возвращает FText()
```

<a id="sym-1020370"></a>

## FContentBrowserItemDataAttributeValue::GetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 551 · function

```
FName FContentBrowserItemDataAttributeValue::GetValue() const
```

Границы Ctags · строки 551–566

```
553 Выбор ветви — switch (ValueType)
555   Ветка EContentBrowserItemDataAttributeValueType::String
556     Возвращает FName(*StrValue)
558   Ветка EContentBrowserItemDataAttributeValueType::Name
559     Возвращает NameValue
561   Ветка EContentBrowserItemDataAttributeValueType::Text
562     Возвращает FName(*TextValue.ToString())
565 Возвращает FName()
```

<a id="sym-1020371"></a>

## FContentBrowserItemDataAttributeValue::SetValue

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 569 · function

```
void FContentBrowserItemDataAttributeValue::SetValue(ValueAttrType InValue)
```

AST · строки 569–572

```
571 Вызывает SetValue(LexToString(InValue))
```

<a id="sym-1020372"></a>

## FContentBrowserItemDataTemporaryContext::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 585 · prototype

```
FContentBrowserItemDataTemporaryContext::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnValidateItem,const FContentBrowserItemData &,const FString &,FText *)
```

Явное объявление · строки 585–585

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnValidateItem,const FContentBrowserItemData &,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1020373"></a>

## FContentBrowserItemDataTemporaryContext::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 588 · prototype

```
FContentBrowserItemDataTemporaryContext::DECLARE_DELEGATE_RetVal_ThreeParams(FContentBrowserItemData,FOnFinalizeItem,const FContentBrowserItemData &,const FString &,FText *)
```

Явное объявление · строки 588–588

```
Объявляет одноадресный делегат. Аргументы объявления — (FContentBrowserItemData,FOnFinalizeItem,const FContentBrowserItemData &,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1020374"></a>

## FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 594 · prototype

```
FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext()
```

Явное объявление · строки 594–594

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020375"></a>

## FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 603 · prototype

```
UE_API FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext(FContentBrowserItemData && InItemData,FOnValidateItem InOnValidateItem,FOnFinalizeItem InOnFinalizeItem)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019901)

Комментарий исходника

```
Create a context instance.

@param InItemData Data representing the temporary item instance.
@param InOnValidateItem Delegate used to validate that the proposed item name is valid (optional).
@param InOnFinalizeItem Delegate used to finalize the creation of the temporary item, and return the real item.
```

<a id="sym-1020376"></a>

## FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 608 · prototype

```
FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext(const FContentBrowserItemDataTemporaryContext &)
```

Явное объявление · строки 608–608

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020377"></a>

## FContentBrowserItemDataTemporaryContext::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 609 · prototype

```
FContentBrowserItemDataTemporaryContext & FContentBrowserItemDataTemporaryContext::operator =(const FContentBrowserItemDataTemporaryContext &)
```

Явное объявление · строки 609–609

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020378"></a>

## FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 614 · prototype

```
FContentBrowserItemDataTemporaryContext::FContentBrowserItemDataTemporaryContext(FContentBrowserItemDataTemporaryContext &&)
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020379"></a>

## FContentBrowserItemDataTemporaryContext::operator =

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 615 · prototype

```
FContentBrowserItemDataTemporaryContext & FContentBrowserItemDataTemporaryContext::operator =(FContentBrowserItemDataTemporaryContext &&)
```

Явное объявление · строки 615–615

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020380"></a>

## FContentBrowserItemDataTemporaryContext::IsValid

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 620 · prototype

```
UE_API bool FContentBrowserItemDataTemporaryContext::IsValid() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019902)

Комментарий исходника

```
Check to see whether this context is valid (has been set to a temporary item).
```

<a id="sym-1020381"></a>

## FContentBrowserItemDataTemporaryContext::GetItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 625 · prototype

```
UE_API const FContentBrowserItemData & FContentBrowserItemDataTemporaryContext::GetItemData() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019903)

Комментарий исходника

```
Get the data representing the temporary item instance.
```

<a id="sym-1020382"></a>

## FContentBrowserItemDataTemporaryContext::ValidateItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 631 · prototype

```
UE_API bool FContentBrowserItemDataTemporaryContext::ValidateItem(const FString & InProposedName,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019904)

Комментарий исходника

```
Invoke the delegate used to validate that the proposed item name is valid.
@note Returns True if no validation delegate is bound.
```

<a id="sym-1020383"></a>

## FContentBrowserItemDataTemporaryContext::FinalizeItem

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 636 · prototype

```
UE_API FContentBrowserItemData FContentBrowserItemDataTemporaryContext::FinalizeItem(const FString & InProposedName,FText * OutErrorMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019905)

Комментарий исходника

```
Invoke the delegate used to finalize the creation of the temporary item, and return the real item.
```

<a id="sym-1020384"></a>

## FContentBrowserMinimalItemData::FContentBrowserMinimalItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 657 · prototype

```
UE_API FContentBrowserMinimalItemData::FContentBrowserMinimalItemData(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019906)

<a id="sym-1020385"></a>

## FContentBrowserMinimalItemData::FContentBrowserMinimalItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 658 · prototype

```
UE_API FContentBrowserMinimalItemData::FContentBrowserMinimalItemData(EContentBrowserItemFlags InItemType,FName InVirtualPath,const UContentBrowserDataSource * InSource)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019907)

<a id="sym-1020386"></a>

## FContentBrowserMinimalItemData::operator ==

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 660 · function

```
bool FContentBrowserMinimalItemData::operator ==(const FContentBrowserMinimalItemData & Other) const
```

AST · строки 660–663

```
662 Возвращает !(*this != Other)
```

<a id="sym-1020387"></a>

## FContentBrowserMinimalItemData::operator !=

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 664 · function

```
bool FContentBrowserMinimalItemData::operator !=(const FContentBrowserMinimalItemData & Other) const
```

AST · строки 664–667

```
666 Возвращает ItemType != Other.ItemType || VirtualPath != Other.VirtualPath || DataSource != Other.DataSource
```

<a id="sym-1020388"></a>

## FContentBrowserMinimalItemData::ToString

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 670 · prototype

```
UE_API FString FContentBrowserMinimalItemData::ToString() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019908)

Комментарий исходника

```
Return a string representation for debugging.
```

<a id="sym-1020389"></a>

## FContentBrowserMinimalItemData::GetItemType

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 672 · function

```
EContentBrowserItemFlags FContentBrowserMinimalItemData::GetItemType() const
```

AST · строки 672–675

```
674 Возвращает ItemType
```

<a id="sym-1020390"></a>

## FContentBrowserMinimalItemData::GetVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 677 · function

```
FName FContentBrowserMinimalItemData::GetVirtualPath() const
```

AST · строки 677–680

```
679 Возвращает VirtualPath
```

<a id="sym-1020391"></a>

## FContentBrowserMinimalItemData::GetDataSource

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 682 · function

```
const UContentBrowserDataSource * FContentBrowserMinimalItemData::GetDataSource() const
```

AST · строки 682–685

```
684 Возвращает DataSource
```

<a id="sym-1020392"></a>

## FContentBrowserItemDataKey::FContentBrowserItemDataKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 715 · prototype

```
FContentBrowserItemDataKey::FContentBrowserItemDataKey()
```

Явное объявление · строки 715–715

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020393"></a>

## FContentBrowserItemDataKey::FContentBrowserItemDataKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 720 · prototype

```
UE_API FContentBrowserItemDataKey::FContentBrowserItemDataKey(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019909)

Комментарий исходника

```
Construct this key from the given item.
```

<a id="sym-1020394"></a>

## FContentBrowserItemDataKey::FContentBrowserItemDataKey

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 725 · prototype

```
UE_API FContentBrowserItemDataKey::FContentBrowserItemDataKey(EContentBrowserItemFlags InItemType,FName InVirtualPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019910)

Комментарий исходника

```
Construct this key from the given item type and virtual path.
```

<a id="sym-1020395"></a>

## FContentBrowserItemDataKey::operator ==

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 730 · function

```
bool FContentBrowserItemDataKey::operator ==(const FContentBrowserItemDataKey & InOther) const
```

AST · строки 730–734

```
732 Возвращает ItemType == InOther.ItemType && VirtualPath.IsEqual(InOther.VirtualPath, ENameCase::CaseSensitive)
```

<a id="sym-1020396"></a>

## FContentBrowserItemDataKey::operator !=

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 739 · function

```
bool FContentBrowserItemDataKey::operator !=(const FContentBrowserItemDataKey & InOther) const
```

AST · строки 739–742

```
741 Возвращает !(*this == InOther)
```

<a id="sym-1020397"></a>

## GetTypeHash

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 747 · function

```
uint32 GetTypeHash(const FContentBrowserItemDataKey & InKey)
```

AST · строки 747–750

```
749 Возвращает HashCombine(GetTypeHash(InKey.ItemType), GetTypeHash(InKey.VirtualPath))
```

<a id="sym-1020398"></a>

## FContentBrowserItemDataUpdate::MakeItemAddedUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 774 · prototype

```
UE_API FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemAddedUpdate(FContentBrowserItemData InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019911)

Комментарий исходника

```
Create an item update for when a new item is added.
```

<a id="sym-1020399"></a>

## FContentBrowserItemDataUpdate::MakeItemModifiedUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 779 · prototype

```
UE_API FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(FContentBrowserItemData InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019912)

Комментарий исходника

```
Create an item update for when an existing item is updated.
```

<a id="sym-1020400"></a>

## FContentBrowserItemDataUpdate::MakeItemMovedUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 784 · prototype

```
UE_API FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemMovedUpdate(FContentBrowserItemData InItemData,FName InPreviousVirtualPath)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019913)

Комментарий исходника

```
Create an item update for when an existing item is moved (or renamed), including its previous virtual path.
```

<a id="sym-1020401"></a>

## FContentBrowserItemDataUpdate::MakeItemRemovedUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 789 · prototype

```
UE_API FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(FContentBrowserItemData InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019914)

Комментарий исходника

```
Create an item update for when an item is deleted.
```

<a id="sym-1020402"></a>

## FContentBrowserItemDataUpdate::MakeItemUnmountedUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 794 · prototype

```
UE_API FContentBrowserItemDataUpdate FContentBrowserItemDataUpdate::MakeItemUnmountedUpdate(FContentBrowserItemData InItemData)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019915)

Комментарий исходника

```
Create an item update for when an item is unmounted.
```

<a id="sym-1020403"></a>

## FContentBrowserItemDataUpdate::GetUpdateType

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 799 · prototype

```
UE_API EContentBrowserItemUpdateType FContentBrowserItemDataUpdate::GetUpdateType() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019916)

Комментарий исходника

```
Get the value denoting the types of updates that can be emitted for an item.
```

<a id="sym-1020404"></a>

## FContentBrowserItemDataUpdate::GetItemData

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 804 · prototype

```
UE_API const FContentBrowserItemData & FContentBrowserItemDataUpdate::GetItemData() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019917)

Комментарий исходника

```
Get the item data for the update.
```

<a id="sym-1020405"></a>

## FContentBrowserItemDataUpdate::GetPreviousVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 809 · prototype

```
UE_API FName FContentBrowserItemDataUpdate::GetPreviousVirtualPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019918)

Комментарий исходника

```
Get the previous virtual path (UpdateType == Moved).
```

<a id="sym-1020406"></a>

## IContentBrowserItemDataSink::~IContentBrowserItemDataSink

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 831 · prototype

```
IContentBrowserItemDataSink::~IContentBrowserItemDataSink()
```

Явное объявление · строки 831–831

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020407"></a>

## IContentBrowserItemDataSink::QueueItemDataUpdate

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 836 · prototype

```
void IContentBrowserItemDataSink::QueueItemDataUpdate(FContentBrowserItemDataUpdate && InUpdate)
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1020408"></a>

## IContentBrowserItemDataSink::NotifyItemDataRefreshed

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 842 · prototype

```
void IContentBrowserItemDataSink::NotifyItemDataRefreshed()
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1020409"></a>

## IContentBrowserItemDataSink::ConvertInternalPathToVirtual

Source/Editor/ContentBrowserData/Public/ContentBrowserItemData.h, строка 847 · prototype

```
void IContentBrowserItemDataSink::ConvertInternalPathToVirtual(const FStringView InPath,FStringBuilderBase & OutPath)
```

Явное объявление · строки 847–847

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1020410"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 34 · prototype

```
UE_API FContentBrowserItemPath::FContentBrowserItemPath()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019919)

<a id="sym-1020411"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 36 · function

```
FContentBrowserItemPath::FContentBrowserItemPath(const FName InVirtualPath,const FName InInternalPath)
```

AST · строки 36–42

```
37 Инициализирует — : VirtualPath(InVirtualPath) , InternalPath(InInternalPath)
40 Вызывает check(!VirtualPath.IsNone())
41 Вызывает check(!InternalPath.IsNone())
```

<a id="sym-1020412"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 44 · prototype

```
UE_API FContentBrowserItemPath::FContentBrowserItemPath(const FStringView InPath,const EContentBrowserPathType InPathType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019920)

<a id="sym-1020413"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 45 · prototype

```
UE_API FContentBrowserItemPath::FContentBrowserItemPath(const TCHAR * InPath,const EContentBrowserPathType InPathType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019921)

<a id="sym-1020414"></a>

## FContentBrowserItemPath::FContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 46 · prototype

```
UE_API FContentBrowserItemPath::FContentBrowserItemPath(const FName InPath,const EContentBrowserPathType InPathType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019922)

<a id="sym-1020415"></a>

## FContentBrowserItemPath::operator ==

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 48 · function

```
bool FContentBrowserItemPath::operator ==(const FContentBrowserItemPath & Other) const
```

AST · строки 48–51

```
50 Возвращает VirtualPath == Other.VirtualPath && InternalPath == Other.InternalPath
```

<a id="sym-1020416"></a>

## FContentBrowserItemPath::SetPathFromString

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 56 · prototype

```
UE_API void FContentBrowserItemPath::SetPathFromString(const FStringView InPath,const EContentBrowserPathType InPathType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019928)

Комментарий исходника

```
Set the path being stored
```

<a id="sym-1020417"></a>

## FContentBrowserItemPath::SetPathFromName

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 61 · prototype

```
UE_API void FContentBrowserItemPath::SetPathFromName(const FName InPath,const EContentBrowserPathType InPathType)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019929)

Комментарий исходника

```
Set the path being stored
```

<a id="sym-1020418"></a>

## FContentBrowserItemPath::GetVirtualPathName

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 66 · prototype

```
UE_API FName FContentBrowserItemPath::GetVirtualPathName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019923)

Комментарий исходника

```
Returns virtual path as FName (eg, "/All/Plugins/PluginA/MyFile").
```

<a id="sym-1020419"></a>

## FContentBrowserItemPath::GetInternalPathName

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 71 · prototype

```
UE_API FName FContentBrowserItemPath::GetInternalPathName() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019924)

Комментарий исходника

```
Returns internal path if there is one (eg,. "/PluginA/MyFile").
```

<a id="sym-1020420"></a>

## FContentBrowserItemPath::GetVirtualPathString

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 76 · prototype

```
UE_API FString FContentBrowserItemPath::GetVirtualPathString() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019925)

Комментарий исходника

```
Returns virtual path as newly allocated FString (eg, "/All/Plugins/PluginA/MyFile").
```

<a id="sym-1020421"></a>

## FContentBrowserItemPath::GetInternalPathString

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 81 · prototype

```
UE_API FString FContentBrowserItemPath::GetInternalPathString() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019926)

Комментарий исходника

```
Returns internal path as newly allocated FString if there is one or empty FString (eg,. "/PluginA/MyFile").
```

<a id="sym-1020422"></a>

## FContentBrowserItemPath::HasInternalPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 86 · prototype

```
UE_API bool FContentBrowserItemPath::HasInternalPath() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019927)

Комментарий исходника

```
Returns true if there is an internal path
```

<a id="sym-1020423"></a>

## UContentBrowserItemPathExtensions::SetPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 107 · function

```
void UContentBrowserItemPathExtensions::SetPath(FContentBrowserItemPath & ItemPath,const FName InPath,const EContentBrowserPathType InPathType)
```

Передаёт управление ItemPath.SetPathFromName с аргументами InPath, InPathType. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает ItemPath.SetPathFromName(InPath, InPathType)
```

<a id="sym-1020424"></a>

## UContentBrowserItemPathExtensions::GetVirtualPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 116 · function

```
FName UContentBrowserItemPathExtensions::GetVirtualPath(const FContentBrowserItemPath & ItemPath)
```

Возвращает результат ItemPath.GetVirtualPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает ItemPath.GetVirtualPathName()
```

<a id="sym-1020425"></a>

## UContentBrowserItemPathExtensions::GetInternalPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 125 · function

```
FName UContentBrowserItemPathExtensions::GetInternalPath(const FContentBrowserItemPath & ItemPath)
```

AST · строки 125–128

```
127 Возвращает ItemPath.HasInternalPath() ? ItemPath.GetInternalPathName() : NAME_None
```

<a id="sym-1020426"></a>

## UContentBrowserItemPathExtensions::MakeContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 131 · function

```
FContentBrowserItemPath UContentBrowserItemPathExtensions::MakeContentBrowserItemPath(const FName InPath,const EContentBrowserPathType InPathType)
```

Возвращает результат FContentBrowserItemPath с аргументами InPath, InPathType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FContentBrowserItemPath(InPath, InPathType)
```

<a id="sym-1020427"></a>

## UContentBrowserItemPathExtensions::BreakContentBrowserItemPath

Source/Editor/ContentBrowserData/Public/ContentBrowserItemPath.h, строка 137 · function

```
void UContentBrowserItemPathExtensions::BreakContentBrowserItemPath(const FContentBrowserItemPath & ItemPath,FName & VirtualPath,FName & InternalPath)
```

AST · строки 137–141

```
139 Записывает в VirtualPath значение ItemPath.GetVirtualPathName()
140 Записывает в InternalPath значение ItemPath.HasInternalPath() ? ItemPath.GetInternalPathName() : NAME_None
```

<a id="sym-1020428"></a>

## FContentBrowserVirtualPathTree::CachePath

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 26 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::CachePath(FName Path,FName InternalPath,TFunctionRef<void (FName)> OnPathAdded)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019933)

Комментарий исходника

```
Adds the specified path to the tree, creating nodes as needed and calling OnPathAdded for any new paths added. Returns true if the specified path was actually added (as opposed to already existed)
```

<a id="sym-1020429"></a>

## FContentBrowserVirtualPathTree::RemovePath

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 29 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::RemovePath(FName Path,TFunctionRef<void (FName)> OnPathRemoved)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019934)

Комментарий исходника

```
Removes the specified path from the tree, calling OnPathRemoved for any existing paths removed. Returns true if the path was found and removed.
```

<a id="sym-1020430"></a>

## FContentBrowserVirtualPathTree::PathExists

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 32 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::PathExists(FName Path,bool & bIsFullyVirtual) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019936)

Комментарий исходника

```
Checks whether the given path is one that we know about
```

<a id="sym-1020431"></a>

## FContentBrowserVirtualPathTree::PathExists

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 35 · function

```
bool FContentBrowserVirtualPathTree::PathExists(FName Path) const
```

AST · строки 35–39

```
37 Объявляет — bool bHasChildren;
38 Возвращает PathExists(Path, bHasChildren)
```

<a id="sym-1020432"></a>

## FContentBrowserVirtualPathTree::GetAllPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 42 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::GetAllPaths(TSet<FName> & OutPaths) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019937)

Комментарий исходника

```
Get all of the paths we know about
```

<a id="sym-1020433"></a>

## FContentBrowserVirtualPathTree::EnumerateAllPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 45 · prototype

```
UE_API void FContentBrowserVirtualPathTree::EnumerateAllPaths(TFunctionRef<bool (FName)> Callback) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019939)

Комментарий исходника

```
Enumerate all of the paths we know about
```

<a id="sym-1020434"></a>

## FContentBrowserVirtualPathTree::GetSubPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 48 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::GetSubPaths(FName BasePath,TSet<FName> & OutPaths,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019940)

Комментарий исходника

```
Recursively gathers all child paths from the specified base path relative to this node
```

<a id="sym-1020435"></a>

## FContentBrowserVirtualPathTree::EnumerateSubPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 51 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::EnumerateSubPaths(FName BasePath,TFunctionRef<bool (FName,FName)> Callback,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019942)

Комментарий исходника

```
Recursively enumerates all child paths from the specified base path relative to this node
```

<a id="sym-1020436"></a>

## FContentBrowserVirtualPathTree::GetAllocatedSize

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 53 · function

```
SIZE_T FContentBrowserVirtualPathTree::GetAllocatedSize(void) const
```

AST · строки 53–63

```
55 Объявляет — SIZE_T AllocatedSize = ParentPathToChildPaths.GetAllocatedSize() + ChildPathToParentPath.GetAllocatedSize() + VirtualToInternalMounts.GetAllocatedSize();
57 Перебор — for (const TPair<FName, TSet<FName>>& Pair : ParentPathToChildPaths)
59   Обновляет AllocatedSize операцией += с Pair.Value.GetAllocatedSize()
62 Возвращает AllocatedSize
```

<a id="sym-1020437"></a>

## FContentBrowserVirtualPathTree::Reset

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 66 · prototype

```
UE_API void FContentBrowserVirtualPathTree::Reset()
```

[Разбор связанной реализации](symbols-1020.md#sym-1019931)

Комментарий исходника

```
Clears all paths
```

<a id="sym-1020438"></a>

## FContentBrowserVirtualPathTree::GetParentPath

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 69 · prototype

```
UE_API FName FContentBrowserVirtualPathTree::GetParentPath(FName Path) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019943)

Комментарий исходника

```
Returns name of parent virtual path when given a virtual path
```

<a id="sym-1020439"></a>

## FContentBrowserVirtualPathTree::NumPaths

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 72 · prototype

```
UE_API int32 FContentBrowserVirtualPathTree::NumPaths() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019944)

Комментарий исходника

```
Returns number of paths in total
```

<a id="sym-1020440"></a>

## FContentBrowserVirtualPathTree::GetVirtualToInternalMounts

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 75 · function

```
const TMap<FName,FName> & FContentBrowserVirtualPathTree::GetVirtualToInternalMounts() const
```

Границы Ctags · строки 75–78

```
77 Возвращает VirtualToInternalMounts
```

<a id="sym-1020441"></a>

## FContentBrowserVirtualPathTree::GetMountPointFromPath

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 86 · prototype

```
UE_API FStringView FContentBrowserVirtualPathTree::GetMountPointFromPath(const FStringView InPath,bool & bOutHadClassesPrefix)
```

[Разбор связанной реализации](symbols-1020.md#sym-1019932)

Комментарий исходника

```
@note Use FPathViews::GetMountPointNameFromPath instead
Returns name of the first folder in a path
Removes starting forward slash and Classes_ prefix 
Example: "/Classes_A/Textures" returns "A" and sets bOutHadClassesPrefix=true
```

<a id="sym-1020442"></a>

## FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 94 · prototype

```
UE_API EContentBrowserPathType FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal(FStringView InPath,FStringBuilderBase & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019947)

Комментарий исходника

```
Tries to converts virtual path into an internal path.
Returns None if virtual prefix portion of the path does not exist in this path tree
Returns Virtual if virtual prefix portion of the path exists in this path tree and there is no text past the virtual prefix portion
Returns Internal if virtual prefix portion of the path exists in this path tree and there is text afterwards
@Note: When Internal is the return value it does not check to see if the internal path actually exists or not
```

<a id="sym-1020443"></a>

## FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 95 · prototype

```
UE_API EContentBrowserPathType FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal(FStringView InPath,FString & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019948)

<a id="sym-1020444"></a>

## FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 96 · prototype

```
UE_API EContentBrowserPathType FContentBrowserVirtualPathTree::TryConvertVirtualPathToInternal(FName InPath,FName & OutPath) const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019949)

<a id="sym-1020445"></a>

## FContentBrowserVirtualPathTree::IsShowAllFolderEnabled

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 101 · prototype

```
UE_API bool FContentBrowserVirtualPathTree::IsShowAllFolderEnabled() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019945)

Комментарий исходника

```
Is the user option to show the all folder enabled
```

<a id="sym-1020446"></a>

## FContentBrowserVirtualPathTree::GetAllFolderPrefix

Source/Editor/ContentBrowserData/Public/ContentBrowserVirtualPathTree.h, строка 104 · prototype

```
UE_API const FString & FContentBrowserVirtualPathTree::GetAllFolderPrefix() const
```

[Разбор связанной реализации](symbols-1020.md#sym-1019946)

Комментарий исходника

```
Get the string to use when show all folder is enabled
```

<a id="sym-1020447"></a>

## TGetOrEnumerateSink::TGetOrEnumerateSink

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 21 · function

```
TGetOrEnumerateSink::TGetOrEnumerateSink(TFunctionRef<bool (ItemType &&)> InCallback)
```

AST · строки 21–24

```
22 Инициализирует — : Callback(MoveTemp(InCallback))
23 Пустое тело функции.
```

<a id="sym-1020448"></a>

## TGetOrEnumerateSink::TGetOrEnumerateSink

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 25 · function

```
TGetOrEnumerateSink::TGetOrEnumerateSink(TArray<ItemType> & InOutput)
```

AST · строки 25–28

```
26 Инициализирует — : Array(&InOutput)
27 Пустое тело функции.
```

<a id="sym-1020449"></a>

## TGetOrEnumerateSink::TGetOrEnumerateSink

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 31 · prototype

```
TGetOrEnumerateSink::TGetOrEnumerateSink(const TGetOrEnumerateSink &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020450"></a>

## TGetOrEnumerateSink::operator =

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 32 · prototype

```
TGetOrEnumerateSink & TGetOrEnumerateSink::operator =(const TGetOrEnumerateSink &)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020451"></a>

## TGetOrEnumerateSink::TGetOrEnumerateSink

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 35 · prototype

```
TGetOrEnumerateSink::TGetOrEnumerateSink(TGetOrEnumerateSink &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020452"></a>

## TGetOrEnumerateSink::operator =

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 36 · prototype

```
TGetOrEnumerateSink & TGetOrEnumerateSink::operator =(TGetOrEnumerateSink &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1020453"></a>

## TGetOrEnumerateSink::ReserveMore

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 38 · function

```
void TGetOrEnumerateSink::ReserveMore(int32 NumAdditionalItems) const
```

AST · строки 38–44

```
40 Если (Array)
42   Вызывает Array->Reserve(Array->Num() + NumAdditionalItems)
```

<a id="sym-1020454"></a>

## TGetOrEnumerateSink::ProduceItem

Source/Editor/ContentBrowserData/Public/GetOrEnumerateSink.h, строка 46 · function

```
bool TGetOrEnumerateSink::ProduceItem(ItemType && Item) const
```

AST · строки 46–57

```
48 Если (Array)
50   Вызывает Array->Add(MoveTemp(Item))
51   Возвращает true
53 Иначе
55   Возвращает ::Invoke(Callback.GetValue(), MoveTemp(Item))
```

<a id="sym-1020455"></a>

## IContentBrowserDataModule::~IContentBrowserDataModule

Source/Editor/ContentBrowserData/Public/IContentBrowserDataModule.h, строка 14 · prototype

```
IContentBrowserDataModule::~IContentBrowserDataModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020456"></a>

## IContentBrowserDataModule::Get

Source/Editor/ContentBrowserData/Public/IContentBrowserDataModule.h, строка 22 · function

```
IContentBrowserDataModule & IContentBrowserDataModule::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FName ModuleName = "ContentBrowserData";
25 Возвращает FModuleManager::LoadModuleChecked<IContentBrowserDataModule>(ModuleName)
```

<a id="sym-1020457"></a>

## IContentBrowserDataModule::GetPtr

Source/Editor/ContentBrowserData/Public/IContentBrowserDataModule.h, строка 33 · function

```
IContentBrowserDataModule * IContentBrowserDataModule::GetPtr()
```

AST · строки 33–37

```
35 Объявляет — static const FName ModuleName = "ContentBrowserData";
36 Возвращает FModuleManager::GetModulePtr<IContentBrowserDataModule>(ModuleName)
```

<a id="sym-1020458"></a>

## IContentBrowserDataModule::GetSubsystem

Source/Editor/ContentBrowserData/Public/IContentBrowserDataModule.h, строка 39 · prototype

```
UContentBrowserDataSubsystem * IContentBrowserDataModule::GetSubsystem() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1020459"></a>

## FCurveAssetEditorTreeItem::FCurveAssetEditorTreeItem

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 73 · function

```
FCurveAssetEditorTreeItem::FCurveAssetEditorTreeItem(TWeakObjectPtr<UCurveBase> InCurveOwner,const FRichCurveEditInfo & InEditInfo)
```

AST · строки 73–82

```
74 Инициализирует — : CurveOwner(InCurveOwner) , EditInfo(InEditInfo)
77 Если (CurveOwner.IsValid())
79   Записывает в CurveName значение FText::FromName(EditInfo.CurveName)
80   Записывает в CurveColor значение CurveOwner->GetCurveColor(EditInfo)
```

<a id="sym-1020460"></a>

## FCurveAssetEditorTreeItem::GenerateCurveEditorTreeWidget

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 84 · function

```
TSharedPtr<SWidget> FCurveAssetEditorTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 84–111

```
86 Если (InColumnName == ColumnNames.Label)
88   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(STextBlock) .Text(CurveName) .ColorAndOpacity(FSlateColor(CurveColor)) ]
101 Иначе
101   Если (InColumnName == ColumnNames.SelectHeader)
103     Возвращает SNew(SCurveEditorTreeSelect, InCurveEditor, InTreeItemID, TableRow)
105   Иначе
105     Если (InColumnName == ColumnNames.PinHeader)
107       Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, TableRow)
110 Возвращает nullptr
```

<a id="sym-1020461"></a>

## FCurveAssetEditorTreeItem::CreateCurveModels

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 113 · function

```
void FCurveAssetEditorTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 113–125

```
115 Если (!CurveOwner.IsValid())
117   Завершает вызов без значения
120 Объявляет — TUniquePtr<FRichCurveEditorModelRaw> NewCurve = MakeUnique<FRichCurveEditorModelRaw>(static_cast<FRichCurve*>(EditInfo.CurveToEdit), CurveOwner.Get());
121 Вызывает NewCurve->SetShortDisplayName(CurveName)
122 Вызывает NewCurve->SetChannelName(EditInfo.CurveName)
123 Вызывает NewCurve->SetColor(CurveColor)
124 Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
```

<a id="sym-1020462"></a>

## UE::CurveAssetEditor::ResolveCurveModel

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 143 · function

```
TUniquePtr<FCurveModel> UE::CurveAssetEditor::ResolveCurveModel(const CurveEditor::FCurveModelLookUpArgs & InArgs)
```

AST · строки 143–167

```
145 Объявляет — const CurveEditor::FCurveMetaDataIdentifiers* Metadata = InArgs.GetCurveMetaData();
146 Если (!Metadata)
148   Возвращает nullptr
151 Объявляет — UCurveBase* CurveOwner = Cast<UCurveBase>(Metadata->Owner.Get());
152 Если (!CurveOwner)
154   Возвращает nullptr
157 Объявляет — TArray<FRichCurveEditInfo> CurveInfos = CurveOwner->GetCurves();
158 Если (CurveInfos.Num() == 1)
160   Возвращает MakeUnique<FRichCurveEditorModelRaw>(static_cast<FRichCurve*>(CurveInfos[0].CurveToEdit), CurveOwner)
162 Объявляет — const FRichCurveEditInfo* Data = CurveInfos.FindByPredicate([Metadata](const FRichCurveEditInfo& Data) { return Data.CurveName == Metadata->ChannelName; });
166 Возвращает Data ? MakeUnique<FRichCurveEditorModelRaw>(static_cast<FRichCurve*>(Data->CurveToEdit), CurveOwner) : nullptr
```

<a id="sym-1020463"></a>

## UE::CurveAssetEditor::ResolveCurveModel::__anon5c1887bd0102

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 163 · function

```
UE::CurveAssetEditor::ResolveCurveModel::__anon5c1887bd0102(const FRichCurveEditInfo& Data)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [Metadata]
164 Возвращает Data.CurveName == Metadata->ChannelName
```

<a id="sym-1020464"></a>

## FCurveAssetEditor::RegisterTabSpawners

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 171 · function

```
void FCurveAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 171–189

```
173 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_CurveAssetEditor", "Curve Asset Editor"))
175 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
177 Вызывает InTabManager->RegisterTabSpawner( CurveTabId, FOnSpawnTab::CreateSP(this, &FCurveAssetEditor::SpawnTab_CurveAsset) ) .SetDisplayName( LOCTEXT("CurveTab", "Curve") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CurveBase"))
182 Если (ColorCurveDetailsView)
184   Вызывает InTabManager->RegisterTabSpawner(ColorCurveEditorTabId, FOnSpawnTab::CreateSP(this, &FCurveAssetEditor::SpawnTab_ColorCurveEditor)) .SetDisplayName(LOCTEXT("ColorCurveEditorTab", "Color Curve Editor")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CurveBase"))
```

<a id="sym-1020465"></a>

## FCurveAssetEditor::UnregisterTabSpawners

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 191 · function

```
void FCurveAssetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 191–195

```
193 Вызывает InTabManager->UnregisterTabSpawner( CurveTabId )
194 Вызывает InTabManager->UnregisterTabSpawner(ColorCurveEditorTabId)
```

<a id="sym-1020466"></a>

## FCurveAssetEditor::InitCurveAssetEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 197 · function

```
void FCurveAssetEditor::InitCurveAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveBase * CurveToEdit)
```

AST · строки 197–279

```
200 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_CurveAssetEditor_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->SetHideTabWell(true) ->AddTab(CurveTabId, ETabState::OpenedTab) ) );
214 Объявляет — UCurveLinearColor* ColorCurve = Cast<UCurveLinearColor>(CurveToEdit);
215 Если (ColorCurve)
218   Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout("Standalone_CurveAssetEditor_Layout_ColorCurvev3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(CurveTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(ColorCurveEditorTabId, ETabState::OpenedTab) ) ) )
245   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
246   Объявляет — FDetailsViewArgs DetailsViewArgs;
247   Записывает в DetailsViewArgs.bAllowSearch значение false
248   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
250   Записывает в ColorCurveDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
252 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
253 Объявляет — const bool bCreateDefaultToolbar = true;
254 Объявляет — const bool bToolbarFocusable = false;
255 Объявляет — const bool bUseSmallIcons = true;
256 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FCurveAssetEditorModule::CurveAssetEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, CurveToEdit, bToolbarFocusable, bUseSmallIcons)
258 Объявляет — FCurveAssetEditorModule& CurveAssetEditorModule = FModuleManager::LoadModuleChecked<FCurveAssetEditorModule>( "CurveAssetEditor" );
259 Вызывает AddMenuExtender(CurveAssetEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
260 Вызывает AddToolbarExtender(GetToolbarExtender())
270 Если (CurveEditor.IsValid())
272   Вызывает RegenerateMenusAndToolbars()
275 Если (ColorCurve)
277   Вызывает ColorCurveDetailsView->SetObject(ColorCurve)
```

<a id="sym-1020467"></a>

## FCurveAssetEditor::GetToolkitFName

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 281 · function

```
FName FCurveAssetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CurveAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает FName("CurveAssetEditor")
```

<a id="sym-1020468"></a>

## FCurveAssetEditor::GetBaseToolkitName

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 286 · function

```
FText FCurveAssetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Curve Asset Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает LOCTEXT( "AppLabel", "Curve Asset Editor" )
```

<a id="sym-1020469"></a>

## FCurveAssetEditor::GetWorldCentricTabPrefix

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 291 · function

```
FString FCurveAssetEditor::GetWorldCentricTabPrefix() const
```

AST · строки 291–294

```
293 Возвращает LOCTEXT("WorldCentricTabPrefix", "CurveAsset ").ToString()
```

<a id="sym-1020470"></a>

## FCurveAssetEditor::GetWorldCentricTabColorScale

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 296 · function

```
FLinearColor FCurveAssetEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-1020471"></a>

## FCurveAssetEditor::SpawnTab_CurveAsset

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 301 · function

```
TSharedRef<SDockTab> FCurveAssetEditor::SpawnTab_CurveAsset(const FSpawnTabArgs & Args)
```

AST · строки 301–381

```
303 Вызывает check( Args.GetTabId().TabType == CurveTabId )
306 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
307 Объявляет — FCurveEditorInitParams InitParams;
308 Вызывает InitParams.ResolveCurveModelDelegate.BindStatic(&UE::CurveAssetEditor::ResolveCurveModel)
309 Вызывает CurveEditor->InitCurveEditor(InitParams)
310 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
313 Объявляет — TUniquePtr<ICurveEditorBounds> EditorBounds = MakeUnique<FStaticCurveEditorBounds>();
314 Вызывает EditorBounds->SetInputBounds(-1.05, 1.05)
315 Вызывает CurveEditor->SetBounds(MoveTemp(EditorBounds))
317 Записывает в CurveEditorPanel значение SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .TreeContent() [ SNew(SCurveEditorTree, CurveEditor) ]
323 Объявляет — UCurveBase* Curve = Cast<UCurveBase>(GetEditingObject());
324 Если (Curve)
326   Вызывает check(CurveEditor.IsValid())
327   Если (Curve->HasRichCurves())
329     Перебор — for (const FRichCurveEditInfo& CurveData : Curve->GetCurves())
331       Объявляет — TSharedPtr<FCurveAssetEditorTreeItem> TreeItem = MakeShared<FCurveAssetEditorTreeItem>(Curve, CurveData);
334       Объявляет — FCurveEditorTreeItem* NewItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID::Invalid());
335       Вызывает NewItem->SetStrongItem(TreeItem)
340       Перебор — for (const FCurveModelID& CurveModel : NewItem->GetOrCreateCurves(CurveEditor.Get()))
342         Вызывает CurveEditor->PinCurve(CurveModel)
346   Иначе
348     Вызывает UE_LOGF(LogTemp, Error, "Non-rich curves are not supported in the Curve Asset editor at this time.")
354 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) .Label(FText::Format(LOCTEXT("CurveAssetEditorTitle", "{0} Curve Asset"), FText::FromString(GetTabPrefix()))) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ CurveEditorPanel.ToSharedRef() ] ];
367 Объявляет — UCurveLinearColor* ColorCurve = Cast<UCurveLinearColor>(GetEditingObject());
368 Если (ColorCurve)
371   Объявляет — TSharedRef<SColorGradientCurveEditorView> ColorGradientView = SNew(SColorGradientCurveEditorView, CurveEditor.ToSharedRef()) .ViewMinInput(this, &FCurveAssetEditor::GetColorGradientViewMin) .ViewMaxInput(this, &FCurveAssetEditor::GetColorGradientViewMax) .IsEditingEnabled(true);
376   Вызывает ColorGradientView->GetGradientEditor()->SetCurveOwner(ColorCurve)
377   Вызывает CurveEditorPanel->AddView(ColorGradientView)
380 Возвращает NewDockTab
```

<a id="sym-1020472"></a>

## FCurveAssetEditor::SpawnTab_ColorCurveEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 383 · function

```
TSharedRef<SDockTab> FCurveAssetEditor::SpawnTab_ColorCurveEditor(const FSpawnTabArgs & Args)
```

AST · строки 383–396

```
385 Вызывает check(Args.GetTabId().TabType == ColorCurveEditorTabId)
388 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) .Label(LOCTEXT("ColorCurveEditor", "Color Curve Editor")) .TabColorScale(GetTabColorScale()) [ ColorCurveDetailsView.ToSharedRef() ];
395 Возвращает NewDockTab
```

<a id="sym-1020473"></a>

## FCurveAssetEditor::GetToolbarExtender

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 398 · function

```
TSharedPtr<FExtender> FCurveAssetEditor::GetToolbarExtender()
```

Возвращает результат CurveEditorPanel->GetToolbarExtender без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–402

```
401 Возвращает CurveEditorPanel->GetToolbarExtender()
```

<a id="sym-1020474"></a>

## FCurveAssetEditor::GetSnapLabelOrientation

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 404 · function

```
EOrientation FCurveAssetEditor::GetSnapLabelOrientation() const
```

AST · строки 404–409

```
406 Возвращает FMultiBoxSettings::UseSmallToolBarIcons.Get() ? EOrientation::Orient_Horizontal : EOrientation::Orient_Vertical
```

<a id="sym-1020475"></a>

## FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 411 · function

```
TSharedRef<SWidget> FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu()
```

AST · строки 411–458

```
413 Операция — struct FExtrapolationMenus { static void MakePreInfinityExtrapSubMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection( "Pre-Infinity Extrapolation", LOCTEXT( "CurveEditorMenuPreInfinityExtrapHeader", "Extrapolation" ) ); { MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapCycle); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapLinear); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapConstant); } MenuBuilder.EndSection(); } static void MakePostInfinityExtrapSubMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection( "Post-Infinity Extrapolation", LOCTEXT( "CurveEditorMenuPostInfinityExtrapHeader", "Extrapolation" ) ); { MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapCycle); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapLinear); MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapConstant); } MenuBuilder.EndSection(); } }
442 Объявляет — FMenuBuilder MenuBuilder( true, CurveEditor->GetCommands());
444 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().BakeCurve)
445 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().ReduceCurve)
447 Вызывает MenuBuilder.AddSubMenu( LOCTEXT( "PreInfinitySubMenu", "Pre-Infinity" ), LOCTEXT( "PreInfinitySubMenuToolTip", "Pre-Infinity Extrapolation" ), FNewMenuDelegate::CreateStatic( &FExtrapolationMenus::MakePreInfinityExtrapSubMenu ) )
452 Вызывает MenuBuilder.AddSubMenu( LOCTEXT( "PostInfinitySubMenu", "Post-Infinity" ), LOCTEXT( "PostInfinitySubMenuToolTip", "Post-Infinity Extrapolation" ), FNewMenuDelegate::CreateStatic( &FExtrapolationMenus::MakePostInfinityExtrapSubMenu ) )
457 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1020476"></a>

## FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu::FExtrapolationMenus::MakePreInfinityExtrapSubMenu

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 415 · function

```
void FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu::FExtrapolationMenus::MakePreInfinityExtrapSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 415–426

```
417 Вызывает MenuBuilder.BeginSection( "Pre-Infinity Extrapolation", LOCTEXT( "CurveEditorMenuPreInfinityExtrapHeader", "Extrapolation" ) )
419 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapCycle)
420 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset)
421 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate)
422 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapLinear)
423 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPreInfinityExtrapConstant)
425 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1020477"></a>

## FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu::FExtrapolationMenus::MakePostInfinityExtrapSubMenu

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 428 · function

```
void FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu::FExtrapolationMenus::MakePostInfinityExtrapSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 428–439

```
430 Вызывает MenuBuilder.BeginSection( "Post-Infinity Extrapolation", LOCTEXT( "CurveEditorMenuPostInfinityExtrapHeader", "Extrapolation" ) )
432 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapCycle)
433 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset)
434 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate)
435 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapLinear)
436 Вызывает MenuBuilder.AddMenuEntry( FCurveEditorCommands::Get().SetPostInfinityExtrapConstant)
438 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1020478"></a>

## FCurveAssetEditor::GetColorGradientViewMin

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 460 · function

```
float FCurveAssetEditor::GetColorGradientViewMin() const
```

AST · строки 460–466

```
462 Объявляет — double MinBounds, MaxBounds;
463 Вызывает CurveEditor->GetBounds().GetInputBounds(MinBounds, MaxBounds)
465 Возвращает MinBounds
```

<a id="sym-1020479"></a>

## FCurveAssetEditor::GetColorGradientViewMax

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.cpp, строка 468 · function

```
float FCurveAssetEditor::GetColorGradientViewMax() const
```

AST · строки 468–474

```
470 Объявляет — double MinBounds, MaxBounds;
471 Вызывает CurveEditor->GetBounds().GetInputBounds(MinBounds, MaxBounds)
473 Возвращает MaxBounds
```

<a id="sym-1020480"></a>

## FCurveAssetEditor::FCurveAssetEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 26 · function

```
FCurveAssetEditor::FCurveAssetEditor()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1020481"></a>

## FCurveAssetEditor::~FCurveAssetEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 29 · prototype

```
FCurveAssetEditor::~FCurveAssetEditor()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020482"></a>

## FCurveAssetEditor::RegisterTabSpawners

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 31 · prototype

```
void FCurveAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020464)

<a id="sym-1020483"></a>

## FCurveAssetEditor::UnregisterTabSpawners

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 32 · prototype

```
void FCurveAssetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020465)

<a id="sym-1020484"></a>

## FCurveAssetEditor::InitCurveAssetEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 41 · prototype

```
void FCurveAssetEditor::InitCurveAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveBase * CurveToEdit)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020466)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	CurveToEdit				The curve to edit
```

<a id="sym-1020485"></a>

## FCurveAssetEditor::GetToolkitFName

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 44 · prototype

```
FName FCurveAssetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020467)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1020486"></a>

## FCurveAssetEditor::GetBaseToolkitName

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 45 · prototype

```
FText FCurveAssetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020468)

<a id="sym-1020487"></a>

## FCurveAssetEditor::GetWorldCentricTabPrefix

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 46 · prototype

```
FString FCurveAssetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020469)

<a id="sym-1020488"></a>

## FCurveAssetEditor::GetWorldCentricTabColorScale

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 47 · prototype

```
FLinearColor FCurveAssetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020470)

<a id="sym-1020489"></a>

## FCurveAssetEditor::GetToolbarExtender

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 49 · prototype

```
TSharedPtr<FExtender> FCurveAssetEditor::GetToolbarExtender()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020473)

<a id="sym-1020490"></a>

## FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 50 · prototype

```
TSharedRef<SWidget> FCurveAssetEditor::MakeCurveEditorCurveOptionsMenu()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020475)

<a id="sym-1020491"></a>

## FCurveAssetEditor::SpawnTab_CurveAsset

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 55 · prototype

```
TSharedRef<SDockTab> FCurveAssetEditor::SpawnTab_CurveAsset(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020471)

Комментарий исходника

```
Spawns the tab with the curve asset inside
```

<a id="sym-1020492"></a>

## FCurveAssetEditor::SpawnTab_ColorCurveEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 57 · prototype

```
TSharedRef<SDockTab> FCurveAssetEditor::SpawnTab_ColorCurveEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020472)

Комментарий исходника

```
Spawns the details panel for the color curve
```

<a id="sym-1020493"></a>

## FCurveAssetEditor::GetSnapLabelOrientation

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 60 · prototype

```
EOrientation FCurveAssetEditor::GetSnapLabelOrientation() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020474)

Комментарий исходника

```
Get the orientation for the snap value controls.
```

<a id="sym-1020494"></a>

## FCurveAssetEditor::GetColorGradientViewMin

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 63 · prototype

```
float FCurveAssetEditor::GetColorGradientViewMin() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020478)

Комментарий исходника

```
Get the view min range from the Bounds to feed to the Color Gradient Editor when we're editing a color curve.
```

<a id="sym-1020495"></a>

## FCurveAssetEditor::GetColorGradientViewMax

Source/Editor/CurveAssetEditor/Private/CurveAssetEditor.h, строка 65 · prototype

```
float FCurveAssetEditor::GetColorGradientViewMax() const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020479)

Комментарий исходника

```
Get the view max range from the Bounds to feed to the Color Gradient Editor when we're editing a color curve.
```

<a id="sym-1020496"></a>

## IMPLEMENT_MODULE

Source/Editor/CurveAssetEditor/Private/CurveAssetEditorModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FCurveAssetEditorModule,CurveAssetEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1020497"></a>

## FCurveAssetEditorModule::StartupModule

Source/Editor/CurveAssetEditor/Private/CurveAssetEditorModule.cpp, строка 20 · function

```
void FCurveAssetEditorModule::StartupModule()
```

AST · строки 20–24

```
22 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
23 Вызывает FCurveEditorCommands::Register()
```

<a id="sym-1020498"></a>

## FCurveAssetEditorModule::ShutdownModule

Source/Editor/CurveAssetEditor/Private/CurveAssetEditorModule.cpp, строка 26 · function

```
void FCurveAssetEditorModule::ShutdownModule()
```

Передаёт управление MenuExtensibilityManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает MenuExtensibilityManager.Reset()
```

<a id="sym-1020499"></a>

## FCurveAssetEditorModule::CreateCurveAssetEditor

Source/Editor/CurveAssetEditor/Private/CurveAssetEditorModule.cpp, строка 31 · function

```
TSharedRef<ICurveAssetEditor> FCurveAssetEditorModule::CreateCurveAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCurveBase * CurveToEdit)
```

AST · строки 31–36

```
33 Объявляет — TSharedRef< FCurveAssetEditor > NewCurveAssetEditor( new FCurveAssetEditor() );
34 Вызывает NewCurveAssetEditor->InitCurveAssetEditor( Mode, InitToolkitHost, CurveToEdit )
35 Возвращает NewCurveAssetEditor
```

<a id="sym-1020500"></a>

## SColorGradientCurveEditorView::Construct

Source/Editor/CurveAssetEditor/Private/SColorGradientCurveEditorView.cpp, строка 16 · function

```
void SColorGradientCurveEditorView::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 16–37

```
18 Записывает в bPinned значение 1
19 Записывает в bInteractive значение 0
20 Записывает в bAutoSize значение 1
21 Записывает в bAllowEmpty значение 1
22 Вызывает InitCurveEditorReference(InCurveEditor)
24 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(.8f, .8f, .8f, .60f)) .Padding(1.0f) [ SAssignNew(GradientViewer, SColorGradientEditor) .ViewMinInput(InArgs._ViewMinInput) .ViewMaxInput(InArgs._ViewMaxInput) .IsEditingEnabled(InArgs._IsEditingEnabled) ] ]
```

<a id="sym-1020501"></a>

## SColorGradientCurveEditorView::CheckCacheAndInvalidateIfNeeded

Source/Editor/CurveAssetEditor/Private/SColorGradientCurveEditorView.cpp, строка 39 · function

```
void SColorGradientCurveEditorView::CheckCacheAndInvalidateIfNeeded()
```

Передаёт управление RefreshRetainer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–44

```
43 Вызывает RefreshRetainer()
```

<a id="sym-1020502"></a>

## SColorGradientCurveEditorView::SLATE_BEGIN_ARGS

Source/Editor/CurveAssetEditor/Private/SColorGradientCurveEditorView.h, строка 27 · function

```
SColorGradientCurveEditorView::SLATE_BEGIN_ARGS(SColorGradientCurveEditorView)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-1020503"></a>

## SColorGradientCurveEditorView::SLATE_ATTRIBUTE

Source/Editor/CurveAssetEditor/Private/SColorGradientCurveEditorView.h, строка 30 · prototype

```
SColorGradientCurveEditorView::SLATE_ATTRIBUTE(float,ViewMinInput)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Min Bounds for the View (in Seconds)
```

<a id="sym-1020504"></a>

## SColorGradientCurveEditorView::GetGradientEditor

Source/Editor/CurveAssetEditor/Private/SColorGradientCurveEditorView.h, строка 41 · function

```
TSharedRef<SColorGradientEditor> SColorGradientCurveEditorView::GetGradientEditor() const
```

Возвращает результат GradientViewer.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает GradientViewer.ToSharedRef()
```

<a id="sym-1020505"></a>

## SColorGradientCurveEditorView::CheckCacheAndInvalidateIfNeeded

Source/Editor/CurveAssetEditor/Private/SColorGradientCurveEditorView.h, строка 43 · prototype

```
void SColorGradientCurveEditorView::CheckCacheAndInvalidateIfNeeded()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020501)

<a id="sym-1020506"></a>

## FCurveAssetEditorModule::StartupModule

Source/Editor/CurveAssetEditor/Public/CurveAssetEditorModule.h, строка 24 · prototype

```
void FCurveAssetEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020497)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1020507"></a>

## FCurveAssetEditorModule::ShutdownModule

Source/Editor/CurveAssetEditor/Public/CurveAssetEditorModule.h, строка 25 · prototype

```
void FCurveAssetEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020498)

<a id="sym-1020508"></a>

## FCurveAssetEditorModule::CreateCurveAssetEditor

Source/Editor/CurveAssetEditor/Public/CurveAssetEditorModule.h, строка 36 · prototype

```
TSharedRef<ICurveAssetEditor> FCurveAssetEditorModule::CreateCurveAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveBase * CurveToEdit)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020499)

Комментарий исходника

```
Creates an instance of table editor object.  Only virtual so that it can be called across the DLL boundary.

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	CurveToEdit				The Curve to start editing

@return	Interface to the new curve asset editor
```

<a id="sym-1020509"></a>

## FCurveAssetEditorModule::GetMenuExtensibilityManager

Source/Editor/CurveAssetEditor/Public/CurveAssetEditorModule.h, строка 39 · function

```
TSharedPtr<FExtensibilityManager> FCurveAssetEditorModule::GetMenuExtensibilityManager()
```

AST · строки 39–39

```
39 Возвращает MenuExtensibilityManager
```

<a id="sym-1020510"></a>

## FCurveModelID::Unique

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 75 · function

```
FCurveModelID FCurveModelID::Unique()
```

AST · строки 75–82

```
77 Объявляет — static uint32 CurrentID = 1;
79 Объявляет — FCurveModelID ID;
80 Записывает в ID.ID значение CurrentID++
81 Возвращает ID
```

<a id="sym-1020511"></a>

## FCurveEditor::FCurveEditor

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 84 · function

```
FCurveEditor::FCurveEditor()
```

AST · строки 84–102

```
85 Инициализирует — : Bounds(new FStaticCurveEditorBounds) , bBoundTransformUpdatesSuppressed(false) , ActiveCurvesSerialNumber(0) , SuspendBroadcastCount(0)
90 Записывает в Settings значение GetMutableDefault<UCurveEditorSettings>()
91 Записывает в CommandList значение MakeShared<FUICommandList>()
93 Записывает в OutputSnapEnabledAttribute значение true
94 Записывает в InputSnapEnabledAttribute значение true
95 Записывает в InputSnapRateAttribute значение FFrameRate(10, 1)
97 Записывает в GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}s")
98 Записывает в GridLineLabelFormatYAttribute значение LOCTEXT("GridYLabelFormat", "{0}")
100 Вызывает Settings->GetOnCustomColorsChanged().AddRaw(this, &FCurveEditor::OnCustomColorsChanged)
101 Вызывает Settings->GetOnAxisSnappingChanged().AddRaw(this, &FCurveEditor::OnAxisSnappingChanged)
```

<a id="sym-1020512"></a>

## FCurveEditor::~FCurveEditor

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 104 · function

```
FCurveEditor::~FCurveEditor()
```

AST · строки 104–111

```
106 Если (!IsEngineExitRequested() && Settings)
108   Вызывает Settings->GetOnCustomColorsChanged().RemoveAll(this)
109   Вызывает Settings->GetOnAxisSnappingChanged().RemoveAll(this)
```

<a id="sym-1020513"></a>

## FCurveEditor::InitCurveEditor

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 113 · function

```
void FCurveEditor::InitCurveEditor(const FCurveEditorInitParams & InInitParams)
```

AST · строки 113–154

```
115 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::LoadModuleChecked<ICurveEditorModule>("CurveEditor");
117 Записывает в Selection значение FCurveEditorSelection(SharedThis(this))
118 Записывает в ZoomScalingAttr значение InInitParams.ZoomScalingAttr
119 Записывает в ResolveCurveModelDelegate значение InInitParams.ResolveCurveModelDelegate
125 Вызывает EditorExtensions.Append(InInitParams.AdditionalEditorExtensions)
126 Объявляет — TArrayView<const FOnCreateCurveEditorExtension> Extensions = CurveEditorModule.GetEditorExtensions();
127 Цикл — for (int32 DelegateIndex = 0; DelegateIndex < Extensions.Num(); ++DelegateIndex)
129   Вызывает check(Extensions[DelegateIndex].IsBound())
132   Объявляет — TSharedRef<ICurveEditorExtension> NewExtension = Extensions[DelegateIndex].Execute(SharedThis(this));
133   Вызывает EditorExtensions.Add(NewExtension)
137 Объявляет — TArrayView<const FOnCreateCurveEditorToolExtension> Tools = CurveEditorModule.GetToolExtensions();
138 Цикл — for (int32 DelegateIndex = 0; DelegateIndex < Tools.Num(); ++DelegateIndex)
140   Вызывает check(Tools[DelegateIndex].IsBound())
143   Вызывает AddTool(Tools[DelegateIndex].Execute(SharedThis(this)))
146 Записывает в SuspendBroadcastCount значение 0
148 Вызывает GEditor->RegisterForUndo(this)
149 Записывает в TransactionManager значение MakeUnique<UE::CurveEditor::FTransactionManager>(SharedThis(this))
151 Записывает в SelectionCleanser значение MakePimpl<UE::CurveEditor::FSelectionCleanser>(SharedThis(this))
153 Записывает в CurveModelIdCache значение MakePimpl<UE::CurveEditor::FCurveModelIdCache>()
```

<a id="sym-1020514"></a>

## FCurveEditor::GetSupportedTangentTypes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 156 · function

```
int32 FCurveEditor::GetSupportedTangentTypes()
```

AST · строки 156–165

```
158 Возвращает ((int32)ECurveEditorTangentTypes::InterpolationConstant | (int32)ECurveEditorTangentTypes::InterpolationLinear | (int32)ECurveEditorTangentTypes::InterpolationCubicAuto | (int32)ECurveEditorTangentTypes::InterpolationCubicUser | (int32)ECurveEditorTangentTypes::InterpolationCubicBreak | (int32)ECurveEditorTangentTypes::InterpolationCubicWeighted)
```

<a id="sym-1020515"></a>

## FCurveEditor::SetPanel

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 167 · function

```
void FCurveEditor::SetPanel(TSharedPtr<SCurveEditorPanel> InPanel)
```

Выполняет присваивание WeakPanel из InPanel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в WeakPanel значение InPanel
```

<a id="sym-1020516"></a>

## FCurveEditor::GetPanel

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 172 · function

```
TSharedPtr<SCurveEditorPanel> FCurveEditor::GetPanel() const
```

Возвращает результат WeakPanel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает WeakPanel.Pin()
```

<a id="sym-1020517"></a>

## FCurveEditor::SetView

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 177 · function

```
void FCurveEditor::SetView(TSharedPtr<SCurveEditorView> InView)
```

Выполняет присваивание WeakView из InView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в WeakView значение InView
```

<a id="sym-1020518"></a>

## FCurveEditor::GetView

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 182 · function

```
TSharedPtr<SCurveEditorView> FCurveEditor::GetView() const
```

Возвращает результат WeakView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает WeakView.Pin()
```

<a id="sym-1020519"></a>

## FCurveEditor::FindCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 187 · function

```
FCurveModel * FCurveEditor::FindCurve(FCurveModelID CurveID) const
```

AST · строки 187–191

```
189 Объявляет — const TUniquePtr<FCurveModel>* Ptr = CurveData.Find(CurveID);
190 Возвращает Ptr ? Ptr->Get() : nullptr
```

<a id="sym-1020520"></a>

## FCurveEditor::GetCurves

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 193 · function

```
const TMap<FCurveModelID,TUniquePtr<FCurveModel>> & FCurveEditor::GetCurves() const
```

Границы Ctags · строки 193–196

```
195 Возвращает CurveData
```

<a id="sym-1020521"></a>

## FCurveEditor::AddTool

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 198 · function

```
FCurveEditorToolID FCurveEditor::AddTool(TUniquePtr<ICurveEditorToolExtension> && InTool)
```

AST · строки 198–204

```
200 Объявляет — FCurveEditorToolID NewID = FCurveEditorToolID::Unique();
201 Вызывает ToolExtensions.Add(NewID, MoveTemp(InTool))
202 Вызывает ToolExtensions[NewID]->SetToolID(NewID)
203 Возвращает NewID
```

<a id="sym-1020522"></a>

## FCurveEditor::AddAxis

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 206 · function

```
void FCurveEditor::AddAxis(const FName & InIdentifier,TSharedPtr<FCurveEditorAxis> InAxis)
```

Передаёт управление CustomAxes.Add с аргументами InIdentifier, InAxis. Сам вызов записан как отдельная инструкция.

AST · строки 206–210

```
209 Вызывает CustomAxes.Add(InIdentifier, InAxis)
```

<a id="sym-1020523"></a>

## FCurveEditor::FindAxis

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 212 · function

```
TSharedPtr<FCurveEditorAxis> FCurveEditor::FindAxis(const FName & InIdentifier) const
```

Возвращает результат CustomAxes.FindRef с аргументами InIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает CustomAxes.FindRef(InIdentifier)
```

<a id="sym-1020524"></a>

## FCurveEditor::RemoveAxis

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 217 · function

```
void FCurveEditor::RemoveAxis(const FName & InIdentifier)
```

Передаёт управление CustomAxes.Remove с аргументами InIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает CustomAxes.Remove(InIdentifier)
```

<a id="sym-1020525"></a>

## FCurveEditor::ClearAxes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 222 · function

```
void FCurveEditor::ClearAxes()
```

Передаёт управление CustomAxes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает CustomAxes.Empty()
```

<a id="sym-1020526"></a>

## FCurveEditor::AddCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 227 · function

```
FCurveModelID FCurveEditor::AddCurve(TUniquePtr<FCurveModel> && InCurve)
```

AST · строки 227–262

```
229 Вызывает check(InCurve)
234 Объявляет — const FCurveModelID& CurveId = UE::CurveEditor::InitCurveModelIdWithReusedOrNewId(*CurveModelIdCache, *InCurve, CurveData);
235 Если (!ensureMsgf(!CurveData.Contains(CurveId), TEXT("Investigate what caused the double-addition and fix it!")))
237   Возвращает FCurveModelID()
240 Объявляет — FCurveModel *Curve = InCurve.Get();
242 Вызывает CurveData.Add(CurveId, MoveTemp(InCurve))
245 Объявляет — TArray<TUniquePtr<FCurveModel>> ChildCurvesArray;
246 Вызывает Curve->MakeChildCurves(ChildCurvesArray)
247 Перебор — for (TUniquePtr<FCurveModel>& Child : ChildCurvesArray)
249   Вызывает ChildCurves.Add(CurveId, AddCurve(MoveTemp(Child)))
254 Вызывает Curve->OnPostColorChanged().AddSP(this, &FCurveEditor::HandleCurveColorChanged, CurveId)
256 Операция — ++ActiveCurvesSerialNumber
257 Если (IsBroadcasting())
259   Вызывает OnCurveArrayChanged.Broadcast(Curve, true, this)
261 Возвращает CurveId
```

<a id="sym-1020527"></a>

## FCurveEditor::BroadcastCurveChanged

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 264 · function

```
void FCurveEditor::BroadcastCurveChanged(FCurveModel * InCurve)
```

AST · строки 264–270

```
266 Если (IsBroadcasting())
268   Вызывает OnCurveArrayChanged.Broadcast(InCurve, true, this)
```

<a id="sym-1020528"></a>

## FCurveEditor::AddCurveForTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 272 · function

```
FCurveModelID FCurveEditor::AddCurveForTreeItem(TUniquePtr<FCurveModel> && InCurve,FCurveEditorTreeItemID TreeItemID)
```

AST · строки 272–277

```
274 Объявляет — FCurveModelID NewID = AddCurve(MoveTemp(InCurve));
275 Вызывает TreeIDByCurveID.Add(NewID, TreeItemID)
276 Возвращает NewID
```

<a id="sym-1020529"></a>

## FCurveEditor::ResetMinMaxes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 279 · function

```
void FCurveEditor::ResetMinMaxes()
```

AST · строки 279–286

```
281 Объявляет — TSharedPtr<SCurveEditorPanel> Panel = WeakPanel.Pin();
282 Если (Panel.IsValid())
284   Вызывает Panel->ResetMinMaxes()
```

<a id="sym-1020530"></a>

## FCurveEditor::RemoveCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 287 · function

```
void FCurveEditor::RemoveCurve(FCurveModelID InCurveID)
```

AST · строки 287–313

```
289 Цикл — for (auto ChildID = ChildCurves.CreateConstKeyIterator(InCurveID); ChildID; ++ChildID)
291   Вызывает RemoveCurve(ChildID.Value())
293 Вызывает ChildCurves.Remove(InCurveID)
295 Объявляет — TSharedPtr<SCurveEditorPanel> Panel = WeakPanel.Pin();
296 Если (Panel.IsValid())
298   Вызывает Panel->RemoveCurveFromViews(InCurveID)
301 Если (IsBroadcasting())
303   Вызывает OnCurveArrayChanged.Broadcast(FindCurve(InCurveID), false,this)
307 Вызывает CurveData.Remove(InCurveID)
308 Вызывает Selection.Remove(InCurveID)
309 Вызывает PinnedCurves.Remove(InCurveID)
312 Операция — ++ActiveCurvesSerialNumber
```

<a id="sym-1020531"></a>

## FCurveEditor::RemoveAllCurves

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 315 · function

```
void FCurveEditor::RemoveAllCurves()
```

AST · строки 315–332

```
317 Объявляет — TSharedPtr<SCurveEditorPanel> Panel = WeakPanel.Pin();
318 Если (Panel.IsValid())
320   Перебор — for (TPair<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : CurveData)
322     Вызывает Panel->RemoveCurveFromViews(CurvePair.Key)
326 Вызывает CurveData.Empty()
327 Вызывает Selection.Clear()
328 Вызывает PinnedCurves.Empty()
329 Вызывает ChildCurves.Empty()
331 Операция — ++ActiveCurvesSerialNumber
```

<a id="sym-1020532"></a>

## FCurveEditor::IsCurvePinned

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 334 · function

```
bool FCurveEditor::IsCurvePinned(FCurveModelID InCurveID) const
```

Возвращает результат PinnedCurves.Contains с аргументами InCurveID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает PinnedCurves.Contains(InCurveID)
```

<a id="sym-1020533"></a>

## FCurveEditor::PinCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 339 · function

```
void FCurveEditor::PinCurve(FCurveModelID InCurveID)
```

AST · строки 339–343

```
341 Вызывает PinnedCurves.Add(InCurveID)
342 Операция — ++ActiveCurvesSerialNumber
```

<a id="sym-1020534"></a>

## FCurveEditor::UnpinCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 345 · function

```
void FCurveEditor::UnpinCurve(FCurveModelID InCurveID)
```

AST · строки 345–349

```
347 Вызывает PinnedCurves.Remove(InCurveID)
348 Операция — ++ActiveCurvesSerialNumber
```

<a id="sym-1020535"></a>

## FCurveEditor::FindFirstInteractiveView

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 351 · function

```
const SCurveEditorView * FCurveEditor::FindFirstInteractiveView(FCurveModelID InCurveID) const
```

AST · строки 351–365

```
353 Объявляет — TSharedPtr<SCurveEditorPanel> Panel = WeakPanel.Pin();
354 Если (Panel.IsValid())
356   Цикл — for (auto ViewIt = Panel->FindViews(InCurveID); ViewIt; ++ViewIt)
358     Если (ViewIt.Value()->IsInteractive())
360       Возвращает &ViewIt.Value().Get()
364 Возвращает nullptr
```

<a id="sym-1020536"></a>

## FCurveEditor::GetTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 367 · function

```
FCurveEditorTreeItem & FCurveEditor::GetTreeItem(FCurveEditorTreeItemID ItemID)
```

Возвращает результат Tree.GetItem с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 367–370

```
369 Возвращает Tree.GetItem(ItemID)
```

<a id="sym-1020537"></a>

## FCurveEditor::GetTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 372 · function

```
const FCurveEditorTreeItem & FCurveEditor::GetTreeItem(FCurveEditorTreeItemID ItemID) const
```

Возвращает результат Tree.GetItem с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 372–375

```
374 Возвращает Tree.GetItem(ItemID)
```

<a id="sym-1020538"></a>

## FCurveEditor::FindTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 377 · function

```
FCurveEditorTreeItem * FCurveEditor::FindTreeItem(FCurveEditorTreeItemID ItemID)
```

Возвращает результат Tree.FindItem с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает Tree.FindItem(ItemID)
```

<a id="sym-1020539"></a>

## FCurveEditor::FindTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 382 · function

```
const FCurveEditorTreeItem * FCurveEditor::FindTreeItem(FCurveEditorTreeItemID ItemID) const
```

Возвращает результат Tree.FindItem с аргументами ItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Tree.FindItem(ItemID)
```

<a id="sym-1020540"></a>

## FCurveEditor::GetRootTreeItems

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 387 · function

```
const TArray<FCurveEditorTreeItemID> & FCurveEditor::GetRootTreeItems() const
```

Возвращает результат Tree.GetRootItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 387–390

```
389 Возвращает Tree.GetRootItems()
```

<a id="sym-1020541"></a>

## FCurveEditor::GetTreeIDFromCurveID

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 392 · function

```
FCurveEditorTreeItemID FCurveEditor::GetTreeIDFromCurveID(FCurveModelID CurveID) const
```

AST · строки 392–400

```
394 Если (TreeIDByCurveID.Contains(CurveID))
396   Возвращает TreeIDByCurveID[CurveID]
399 Возвращает FCurveEditorTreeItemID()
```

<a id="sym-1020542"></a>

## FCurveEditor::AddTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 402 · function

```
FCurveEditorTreeItem * FCurveEditor::AddTreeItem(FCurveEditorTreeItemID ParentID)
```

Возвращает результат Tree.AddItem с аргументами ParentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает Tree.AddItem(ParentID)
```

<a id="sym-1020543"></a>

## FCurveEditor::RemoveTreeItem

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 407 · function

```
void FCurveEditor::RemoveTreeItem(FCurveEditorTreeItemID ItemID)
```

AST · строки 407–417

```
409 Объявляет — FCurveEditorTreeItem* Item = Tree.FindItem(ItemID);
410 Если (!Item)
412   Завершает вызов без значения
415 Вызывает Tree.RemoveItem(ItemID, this)
416 Операция — ++ActiveCurvesSerialNumber
```

<a id="sym-1020544"></a>

## FCurveEditor::RemoveAllTreeItems

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 419 · function

```
void FCurveEditor::RemoveAllTreeItems()
```

AST · строки 419–427

```
421 Объявляет — TArray<FCurveEditorTreeItemID> RootItems = Tree.GetRootItems();
422 Перебор — for(FCurveEditorTreeItemID ItemID : RootItems)
424   Вызывает Tree.RemoveItem(ItemID, this)
426 Операция — ++ActiveCurvesSerialNumber
```

<a id="sym-1020545"></a>

## FCurveEditor::SetTreeSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 429 · function

```
void FCurveEditor::SetTreeSelection(TArray<FCurveEditorTreeItemID> && TreeItems)
```

AST · строки 429–432

```
431 Вызывает Tree.SetDirectSelection(MoveTemp(TreeItems), this)
```

<a id="sym-1020546"></a>

## FCurveEditor::RemoveFromTreeSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 434 · function

```
void FCurveEditor::RemoveFromTreeSelection(TArrayView<const FCurveEditorTreeItemID> TreeItems)
```

Передаёт управление Tree.RemoveFromSelection с аргументами TreeItems, this. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает Tree.RemoveFromSelection(TreeItems, this)
```

<a id="sym-1020547"></a>

## FCurveEditor::GetTreeSelectionState

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 439 · function

```
ECurveEditorTreeSelectionState FCurveEditor::GetTreeSelectionState(FCurveEditorTreeItemID InTreeItemID) const
```

Возвращает результат Tree.GetSelectionState с аргументами InTreeItemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает Tree.GetSelectionState(InTreeItemID)
```

<a id="sym-1020548"></a>

## FCurveEditor::GetTreeSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 444 · function

```
const TMap<FCurveEditorTreeItemID,ECurveEditorTreeSelectionState> & FCurveEditor::GetTreeSelection() const
```

Возвращает результат Tree.GetSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 444–447

```
446 Возвращает Tree.GetSelection()
```

<a id="sym-1020549"></a>

## FCurveEditor::SetBounds

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 449 · function

```
void FCurveEditor::SetBounds(TUniquePtr<ICurveEditorBounds> && InBounds)
```

AST · строки 449–453

```
451 Вызывает check(InBounds.IsValid())
452 Записывает в Bounds значение MoveTemp(InBounds)
```

<a id="sym-1020550"></a>

## FCurveEditor::ShouldAutoFrame

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 455 · function

```
bool FCurveEditor::ShouldAutoFrame() const
```

Возвращает результат Settings->GetAutoFrameCurveEditor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает Settings->GetAutoFrameCurveEditor()
```

<a id="sym-1020551"></a>

## FCurveEditor::BindCommands

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 461 · function

```
void FCurveEditor::BindCommands()
```

AST · строки 461–607

```
463 Объявляет — using namespace UE::CurveEditor;
464 Объявляет — UCurveEditorSettings* CurveSettings = Settings;
466 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FCurveEditor::DeleteSelection))
468 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FCurveEditor::CutSelection))
469 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FCurveEditor::CopySelection))
470 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FCurveEditor::PasteKeys, FKeyPasteArgs{ .Mode = ECurveEditorPasteMode::OverwriteRange, .Flags = ECurveEditorPasteFlags::Default } ))
473 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().PasteAndMerge, FExecuteAction::CreateSP(this, &FCurveEditor::PasteKeys, FKeyPasteArgs{ .Mode = ECurveEditorPasteMode::Merge, .Flags = ECurveEditorPasteFlags::Default } ))
476 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().PasteRelative, FExecuteAction::CreateSP(this, &FCurveEditor::PasteKeys, FKeyPasteArgs{ .Mode = ECurveEditorPasteMode::OverwriteRange, .Flags = ECurveEditorPasteFlags::Default | ECurveEditorPasteFlags::Relative } ))
480 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ZoomToFit, FExecuteAction::CreateSP(this, &FCurveEditor::ZoomToFit, EAxisList::All))
481 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ZoomToFitHorizontal, FExecuteAction::CreateSP(this, &FCurveEditor::ZoomToFit, EAxisList::X))
482 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ZoomToFitVertical, FExecuteAction::CreateSP(this, &FCurveEditor::ZoomToFit, EAxisList::Y))
483 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ZoomToFitAll, FExecuteAction::CreateSP(this, &FCurveEditor::ZoomToFitAll, EAxisList::All))
485 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleExpandCollapseNodes, FExecuteAction::CreateSP(this, &FCurveEditor::ToggleExpandCollapseNodes, false))
486 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleExpandCollapseNodesAndDescendants, FExecuteAction::CreateSP(this, &FCurveEditor::ToggleExpandCollapseNodes, true))
487 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ExpandAllNodes, FExecuteAction::CreateSP(this, &FCurveEditor::ExpandAllNodes))
488 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().CollapseAllNodes, FExecuteAction::CreateSP(this, &FCurveEditor::CollapseAllNodes))
489 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SortAllNodes, FExecuteAction::CreateSP(this, &FCurveEditor::SortAllNodes))
491 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().TranslateSelectedKeysLeft, FExecuteAction::CreateSP(this, &FCurveEditor::TranslateSelectedKeysLeft))
492 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().TranslateSelectedKeysRight, FExecuteAction::CreateSP(this, &FCurveEditor::TranslateSelectedKeysRight))
494 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SelectAllKeys, FExecuteAction::CreateSP(this, &FCurveEditor::SelectAllKeys))
495 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SelectForward, FExecuteAction::CreateSP(this, &FCurveEditor::SelectForward))
496 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SelectBackward, FExecuteAction::CreateSP(this, &FCurveEditor::SelectBackward))
497 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SelectNone, FExecuteAction::CreateSP(this, &FCurveEditor::SelectNone))
498 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().InvertSelection, FExecuteAction::CreateSP(this, &FCurveEditor::InvertSelection))
500 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().MatchLastTangentToFirst, FExecuteAction::CreateSP(this, &FCurveEditor::MatchLastTangentToFirst,true))
501 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().MatchFirstTangentToLast, FExecuteAction::CreateSP(this, &FCurveEditor::MatchLastTangentToFirst,false))
504 Объявляет — FExecuteAction ToggleInputSnapping = FExecuteAction::CreateSP(this, &FCurveEditor::ToggleInputSnapping);
505 Объявляет — FIsActionChecked IsInputSnappingEnabled = FIsActionChecked::CreateSP(this, &FCurveEditor::IsInputSnappingEnabled);
506 Объявляет — FExecuteAction ToggleOutputSnapping = FExecuteAction::CreateSP(this, &FCurveEditor::ToggleOutputSnapping);
507 Объявляет — FIsActionChecked IsOutputSnappingEnabled = FIsActionChecked::CreateSP(this, &FCurveEditor::IsOutputSnappingEnabled);
509 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleInputSnapping, ToggleInputSnapping, FCanExecuteAction(), IsInputSnappingEnabled)
510 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleOutputSnapping, ToggleOutputSnapping, FCanExecuteAction(), IsOutputSnappingEnabled)
514 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().FlipCurveHorizontal, FExecuteAction::CreateSP(this, &FCurveEditor::FlipCurve, ECurveFlipDirection::Horizontal))
515 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().FlipCurveVertical, FExecuteAction::CreateSP(this, &FCurveEditor::FlipCurve, ECurveFlipDirection::Vertical))
519 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().FlattenTangents, FExecuteAction::CreateSP(this, &FCurveEditor::FlattenSelection), FCanExecuteAction::CreateSP(this, &FCurveEditor::CanFlattenOrStraightenSelection) )
520 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().StraightenTangents, FExecuteAction::CreateSP(this, &FCurveEditor::StraightenSelection), FCanExecuteAction::CreateSP(this, &FCurveEditor::CanFlattenOrStraightenSelection) )
523 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SmartSnapKeys, FExecuteAction::CreateSP(this, &FCurveEditor::SmartSnapSelection), FCanExecuteAction::CreateSP(this, &FCurveEditor::CanSmartSnapSelection))
527 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetRandomCurveColorsForSelected, FExecuteAction::CreateSP(this, &FCurveEditor::SetRandomCurveColorsForSelected), FCanExecuteAction())
528 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetCurveColorsForSelected, FExecuteAction::CreateSP(this, &FCurveEditor::SetCurveColorsForSelected), FCanExecuteAction())
533 Объявляет — FExecuteAction SetAllTangents = FExecuteAction::CreateUObject(Settings, &UCurveEditorSettings::SetTangentVisibility, ECurveEditorTangentVisibility::AllTangents);
534 Объявляет — FExecuteAction SetSelectedKeyTangents = FExecuteAction::CreateUObject(Settings, &UCurveEditorSettings::SetTangentVisibility, ECurveEditorTangentVisibility::SelectedKeys);
535 Объявляет — FExecuteAction SetUserTangents = FExecuteAction::CreateUObject(Settings, &UCurveEditorSettings::SetTangentVisibility, ECurveEditorTangentVisibility::UserTangents);
536 Объявляет — FExecuteAction SetNoTangents = FExecuteAction::CreateUObject(Settings, &UCurveEditorSettings::SetTangentVisibility, ECurveEditorTangentVisibility::NoTangents);
538 Объявляет — FIsActionChecked IsAllTangents = FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::AllTangents; } );
539 Объявляет — FIsActionChecked IsSelectedKeyTangents = FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::SelectedKeys; } );
540 Объявляет — FIsActionChecked IsUserTangents = FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::UserTangents; } );
541 Объявляет — FIsActionChecked IsNoTangents = FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::NoTangents; } );
543 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetAllTangentsVisibility, SetAllTangents, FCanExecuteAction(), IsAllTangents)
544 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetSelectedKeysTangentVisibility, SetSelectedKeyTangents, FCanExecuteAction(), IsSelectedKeyTangents)
545 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetUserTangentsVisibility, SetUserTangents, FCanExecuteAction(), IsUserTangents)
546 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().SetNoTangentsVisibility, SetNoTangents, FCanExecuteAction(), IsNoTangents)
549 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleAutoFrameCurveEditor, FExecuteAction::CreateLambda( [CurveSettings]{ CurveSettings->SetAutoFrameCurveEditor( !CurveSettings->GetAutoFrameCurveEditor() ); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetAutoFrameCurveEditor(); } ) )
555 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleShowTransportControls, FExecuteAction::CreateLambda([this, CurveSettings] { CurveSettings->SetShowTransportControls(!CurveSettings->GetShowTransportControls()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([CurveSettings] { return CurveSettings->GetShowTransportControls(); }) )
561 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleShowBars, FExecuteAction::CreateLambda([this, CurveSettings] { CurveSettings->SetShowBars(!CurveSettings->GetShowBars()); Tree.RecreateModelsFromExistingSelection(this); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([CurveSettings] { return CurveSettings->GetShowBars(); }) )
567 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleSnapTimeToSelection, FExecuteAction::CreateLambda( [CurveSettings]{ CurveSettings->SetSnapTimeToSelection( !CurveSettings->GetSnapTimeToSelection() ); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetSnapTimeToSelection(); } ) )
573 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleShowBufferedCurves, FExecuteAction::CreateLambda( [CurveSettings]{ CurveSettings->SetShowBufferedCurves( !CurveSettings->GetShowBufferedCurves() ); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetShowBufferedCurves(); } ) )
579 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleShowCurveEditorCurveToolTips, FExecuteAction::CreateLambda( [CurveSettings]{ CurveSettings->SetShowCurveEditorCurveToolTips( !CurveSettings->GetShowCurveEditorCurveToolTips() ); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetShowCurveEditorCurveToolTips(); } ) )
584 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().ToggleShowValueIndicatorLines, FExecuteAction::CreateLambda( [CurveSettings]{ CurveSettings->SetShowValueIndicators( !CurveSettings->GetShowValueIndicators() ); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [CurveSettings]{ return CurveSettings->GetShowValueIndicators(); } ) )
591 Вызывает CommandList->MapAction(FCurveEditorCommands::Get().DeactivateCurrentTool, FExecuteAction::CreateSP(this, &FCurveEditor::MakeToolActive, FCurveEditorToolID::Unset()), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]{ return ActiveTool.IsSet() == false; } ) )
597 Перебор — for (TSharedRef<ICurveEditorExtension> Extension : EditorExtensions)
599   Вызывает Extension->BindCommands(CommandList.ToSharedRef())
603 Перебор — for (TPair<FCurveEditorToolID, TUniquePtr<ICurveEditorToolExtension>>& Pair : ToolExtensions)
605   Вызывает Pair.Value->BindCommands(CommandList.ToSharedRef())
```

<a id="sym-1020552"></a>

## FCurveEditor::BindCommands::__anon3199d29d0102

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 538 · function

```
FCurveEditor::BindCommands::__anon3199d29d0102
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — [CurveSettings]
538 Возвращает CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::AllTangents
```

<a id="sym-1020553"></a>

## FCurveEditor::BindCommands::__anon3199d29d0202

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 539 · function

```
FCurveEditor::BindCommands::__anon3199d29d0202
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — [CurveSettings]
539 Возвращает CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::SelectedKeys
```

<a id="sym-1020554"></a>

## FCurveEditor::BindCommands::__anon3199d29d0302

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 540 · function

```
FCurveEditor::BindCommands::__anon3199d29d0302
```

Лямбда AST · строки 540–540

```
540 Захват лямбды — [CurveSettings]
540 Возвращает CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::UserTangents
```

<a id="sym-1020555"></a>

## FCurveEditor::BindCommands::__anon3199d29d0402

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 541 · function

```
FCurveEditor::BindCommands::__anon3199d29d0402
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — [CurveSettings]
541 Возвращает CurveSettings->GetTangentVisibility() == ECurveEditorTangentVisibility::NoTangents
```

<a id="sym-1020556"></a>

## FCurveEditor::BindCommands::__anon3199d29d0502

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 550 · function

```
FCurveEditor::BindCommands::__anon3199d29d0502
```

Лямбда AST · строки 550–550

```
550 Захват лямбды — [CurveSettings]
550 Вызывает CurveSettings->SetAutoFrameCurveEditor( !CurveSettings->GetAutoFrameCurveEditor() )
```

<a id="sym-1020557"></a>

## FCurveEditor::BindCommands::__anon3199d29d0602

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 552 · function

```
FCurveEditor::BindCommands::__anon3199d29d0602
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [CurveSettings]
552 Возвращает CurveSettings->GetAutoFrameCurveEditor()
```

<a id="sym-1020558"></a>

## FCurveEditor::BindCommands::__anon3199d29d0702

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 556 · function

```
FCurveEditor::BindCommands::__anon3199d29d0702
```

Лямбда AST · строки 556–556

```
556 Захват лямбды — [this, CurveSettings]
556 Вызывает CurveSettings->SetShowTransportControls(!CurveSettings->GetShowTransportControls())
```

<a id="sym-1020559"></a>

## FCurveEditor::BindCommands::__anon3199d29d0802

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 558 · function

```
FCurveEditor::BindCommands::__anon3199d29d0802
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [CurveSettings]
558 Возвращает CurveSettings->GetShowTransportControls()
```

<a id="sym-1020560"></a>

## FCurveEditor::BindCommands::__anon3199d29d0902

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 562 · function

```
FCurveEditor::BindCommands::__anon3199d29d0902
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — [this, CurveSettings]
562 Вызывает CurveSettings->SetShowBars(!CurveSettings->GetShowBars())
562 Вызывает Tree.RecreateModelsFromExistingSelection(this)
```

<a id="sym-1020561"></a>

## FCurveEditor::BindCommands::__anon3199d29d0a02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 564 · function

```
FCurveEditor::BindCommands::__anon3199d29d0a02
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — [CurveSettings]
564 Возвращает CurveSettings->GetShowBars()
```

<a id="sym-1020562"></a>

## FCurveEditor::BindCommands::__anon3199d29d0b02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 568 · function

```
FCurveEditor::BindCommands::__anon3199d29d0b02
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — [CurveSettings]
568 Вызывает CurveSettings->SetSnapTimeToSelection( !CurveSettings->GetSnapTimeToSelection() )
```

<a id="sym-1020563"></a>

## FCurveEditor::BindCommands::__anon3199d29d0c02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 570 · function

```
FCurveEditor::BindCommands::__anon3199d29d0c02
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — [CurveSettings]
570 Возвращает CurveSettings->GetSnapTimeToSelection()
```

<a id="sym-1020564"></a>

## FCurveEditor::BindCommands::__anon3199d29d0d02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 574 · function

```
FCurveEditor::BindCommands::__anon3199d29d0d02
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [CurveSettings]
574 Вызывает CurveSettings->SetShowBufferedCurves( !CurveSettings->GetShowBufferedCurves() )
```

<a id="sym-1020565"></a>

## FCurveEditor::BindCommands::__anon3199d29d0e02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 576 · function

```
FCurveEditor::BindCommands::__anon3199d29d0e02
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — [CurveSettings]
576 Возвращает CurveSettings->GetShowBufferedCurves()
```

<a id="sym-1020566"></a>

## FCurveEditor::BindCommands::__anon3199d29d0f02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 580 · function

```
FCurveEditor::BindCommands::__anon3199d29d0f02
```

Лямбда AST · строки 580–580

```
580 Захват лямбды — [CurveSettings]
580 Вызывает CurveSettings->SetShowCurveEditorCurveToolTips( !CurveSettings->GetShowCurveEditorCurveToolTips() )
```

<a id="sym-1020567"></a>

## FCurveEditor::BindCommands::__anon3199d29d1002

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 582 · function

```
FCurveEditor::BindCommands::__anon3199d29d1002
```

Лямбда AST · строки 582–582

```
582 Захват лямбды — [CurveSettings]
582 Возвращает CurveSettings->GetShowCurveEditorCurveToolTips()
```

<a id="sym-1020568"></a>

## FCurveEditor::BindCommands::__anon3199d29d1102

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 585 · function

```
FCurveEditor::BindCommands::__anon3199d29d1102
```

Лямбда AST · строки 585–585

```
585 Захват лямбды — [CurveSettings]
585 Вызывает CurveSettings->SetShowValueIndicators( !CurveSettings->GetShowValueIndicators() )
```

<a id="sym-1020569"></a>

## FCurveEditor::BindCommands::__anon3199d29d1202

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 587 · function

```
FCurveEditor::BindCommands::__anon3199d29d1202
```

Лямбда AST · строки 587–587

```
587 Захват лямбды — [CurveSettings]
587 Возвращает CurveSettings->GetShowValueIndicators()
```

<a id="sym-1020570"></a>

## FCurveEditor::BindCommands::__anon3199d29d1302

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 594 · function

```
FCurveEditor::BindCommands::__anon3199d29d1302
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — [this]
594 Возвращает ActiveTool.IsSet() == false
```

<a id="sym-1020571"></a>

## FCurveEditor::GetToolbarPromotedFilters

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 609 · function

```
TSharedPtr<UE::CurveEditor::FPromotedFilterContainer> FCurveEditor::GetToolbarPromotedFilters() const
```

AST · строки 609–616

```
611 Объявляет — TSharedPtr<UE::CurveEditor::FPromotedFilterContainer> Result = ICurveEditorModule::Get().GetGlobalToolbarPromotedFilters();
612 Вызывает checkf(Result, TEXT("Should be valid for the lifetime of the module"))
615 Возвращает Result
```

<a id="sym-1020572"></a>

## FCurveEditor::GetCurveSnapMetrics

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 618 · function

```
FCurveSnapMetrics FCurveEditor::GetCurveSnapMetrics(FCurveModelID CurveModel) const
```

AST · строки 618–645

```
620 Объявляет — FCurveSnapMetrics CurveMetrics;
622 Объявляет — const SCurveEditorView* View = FindFirstInteractiveView(CurveModel);
623 Если (!View)
625   Возвращает CurveMetrics
629 Объявляет — TArray<float> ViewSpaceGridLines;
630 Вызывает View->GetGridLinesY(SharedThis(this), ViewSpaceGridLines, ViewSpaceGridLines)
633 Объявляет — TArray<double> CurveSpaceGridLines;
634 Вызывает ViewSpaceGridLines.Reserve(ViewSpaceGridLines.Num())
635 Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(CurveModel);
636 Вызывает Algo::Transform(ViewSpaceGridLines, CurveSpaceGridLines, [&CurveSpace](float VSVal) { return CurveSpace.ScreenToValue(VSVal); })
639 Записывает в CurveMetrics.bSnapOutputValues значение OutputSnapEnabledAttribute.Get()
640 Записывает в CurveMetrics.bSnapInputValues значение InputSnapEnabledAttribute.Get()
641 Записывает в CurveMetrics.AllGridLines значение CurveSpaceGridLines
642 Записывает в CurveMetrics.InputSnapRate значение InputSnapRateAttribute.Get()
644 Возвращает CurveMetrics
```

<a id="sym-1020573"></a>

## FCurveEditor::GetCurveSnapMetrics::__anon3199d29d1402

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 636 · function

```
FCurveEditor::GetCurveSnapMetrics::__anon3199d29d1402(float VSVal)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — [&CurveSpace]
636 Возвращает CurveSpace.ScreenToValue(VSVal)
```

<a id="sym-1020574"></a>

## FCurveEditor::ZoomToFit

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 647 · function

```
void FCurveEditor::ZoomToFit(EAxisList::Type Axes)
```

AST · строки 647–658

```
650 Если (Selection.Count() > 0)
652   Вызывает ZoomToFitSelection(Axes)
654 Иначе
656   Вызывает ZoomToFitAll(Axes)
```

<a id="sym-1020575"></a>

## FCurveEditor::ZoomToFitAll

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 660 · function

```
void FCurveEditor::ZoomToFitAll(EAxisList::Type Axes)
```

AST · строки 660–668

```
662 Объявляет — TMap<FCurveModelID, FKeyHandleSet> AllCurves;
663 Перебор — for (FCurveModelID ID : GetEditedCurves())
665   Вызывает AllCurves.Add(ID)
667 Вызывает ZoomToFitInternal(Axes, AllCurves)
```

<a id="sym-1020576"></a>

## FCurveEditor::ZoomToFitCurves

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 670 · function

```
void FCurveEditor::ZoomToFitCurves(TArrayView<const FCurveModelID> CurveModelIDs,EAxisList::Type Axes)
```

AST · строки 670–678

```
672 Объявляет — TMap<FCurveModelID, FKeyHandleSet> AllCurves;
673 Перебор — for (FCurveModelID ID : CurveModelIDs)
675   Вызывает AllCurves.Add(ID)
677 Вызывает ZoomToFitInternal(Axes, AllCurves)
```

<a id="sym-1020577"></a>

## FCurveEditor::ZoomToFitSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 680 · function

```
void FCurveEditor::ZoomToFitSelection(EAxisList::Type Axes)
```

AST · строки 680–683

```
682 Вызывает ZoomToFitInternal(Axes, Selection.GetAll())
```

<a id="sym-1020578"></a>

## FCurveEditor::GetZoomScaleConfig

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 685 · function

```
const FCurveEditorZoomScaleConfig & FCurveEditor::GetZoomScaleConfig() const
```

Границы Ctags · строки 685–692

```
687 Объявляет — const bool bCanCallGet = ZoomScalingAttr.IsBound() || ZoomScalingAttr.IsSet();
688 Объявляет — const FCurveEditorZoomScaleConfig* OverrideConfig = bCanCallGet ? ZoomScalingAttr.Get() : nullptr;
690 Объявляет — static FCurveEditorZoomScaleConfig Default;
691 Возвращает OverrideConfig ? *OverrideConfig : Default
```

<a id="sym-1020579"></a>

## FCurveEditor::ZoomToFitInternal

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 694 · function

```
void FCurveEditor::ZoomToFitInternal(EAxisList::Type Axes,const TMap<FCurveModelID,FKeyHandleSet> & CurveKeySet)
```

AST · строки 694–927

```
696 Объявляет — TArray<FKeyPosition> KeyPositionsScratch;
698 Объявляет — TMap<TTuple<TSharedRef<SCurveEditorView>, FCurveEditorViewAxisID>, TTuple<double, double>> ViewAndAxisToInputBounds;
699 Объявляет — TMap<TTuple<TSharedRef<SCurveEditorView>, FCurveEditorViewAxisID>, TTuple<double, double>> ViewAndAxisToOutputBounds;
701 Объявляет — auto TrackHorizontalBoundsForView = [&ViewAndAxisToInputBounds, Axes](const TSharedRef<SCurveEditorView>& View, FCurveModelID InCurveID, double InputMin, double InputMax) { if (Axes & EAxisList::X) { FCurveEditorViewAxisID HorizontalAxis = View->GetAxisForCurve(InCurveID, ECurveEditorAxisOrientation::Horizontal); if (HorizontalAxis) // Only track horizontal axis zoom for custom axes since every view is implicitly linked to the global curve editor bounds { TTuple<double, double>* ViewBounds = ViewAndAxisToInputBounds.Find(MakeTuple(View, HorizontalAxis)); if (ViewBounds) { ViewBounds->Get<0>() = FMath::Min(ViewBounds->Get<0>(), InputMin); ViewBounds->Get<1>() = FMath::Max(ViewBounds->Get<1>(), InputMax); } else { ViewAndAxisToInputBounds.Add(MakeTuple(View, HorizontalAxis), MakeTuple(InputMin, InputMax)); } } } };
722 Объявляет — auto TrackVerticalBoundsForView = [&ViewAndAxisToOutputBounds, Axes](const TSharedRef<SCurveEditorView>& View, FCurveModelID InCurveID, double OutputMin, double OutputMax) { if (Axes & EAxisList::Y) { FCurveEditorViewAxisID VerticalAxis = View->GetAxisForCurve(InCurveID, ECurveEditorAxisOrientation::Vertical); TTuple<double, double>* ViewBounds = ViewAndAxisToOutputBounds.Find(MakeTuple(View, VerticalAxis)); if (ViewBounds) { ViewBounds->Get<0>() = FMath::Min(ViewBounds->Get<0>(), OutputMin); ViewBounds->Get<1>() = FMath::Max(ViewBounds->Get<1>(), OutputMax); } else { ViewAndAxisToOutputBounds.Add(MakeTuple(View, VerticalAxis), MakeTuple(OutputMin, OutputMax)); } } };
741 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
743 Объявляет — const TRange<FFrameNumber> TimeBounds = TimeSliderController.IsValid() ? TimeSliderController->GetTimeBounds() : TRange<FFrameNumber>();
744 Объявляет — const FFrameRate TickResolution = TimeSliderController.IsValid() ? TimeSliderController->GetTickResolution() : FFrameRate();
745 Объявляет — const bool bHasTimeBounds = TimeBounds.HasLowerBound() && TimeBounds.HasUpperBound();
747 Объявляет — double AllInputMin = TNumericLimits<double>::Max(), AllInputMax = TNumericLimits<double>::Lowest();
749 Объявляет — TSharedPtr<SCurveEditorPanel> Panel = WeakPanel.Pin();
750 Объявляет — TSharedPtr<SCurveEditorView> View = WeakView.Pin();
752 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveKeySet)
754   Объявляет — FCurveModelID CurveID = Pair.Key;
755   Объявляет — const FCurveModel* Curve = FindCurve(CurveID);
756   Если (!Curve)
758     Переходит к следующей итерации — continue;
761   Объявляет — double InputMin = TNumericLimits<double>::Max(), InputMax = TNumericLimits<double>::Lowest();
762   Объявляет — double OutputMin = TNumericLimits<double>::Max(), OutputMax = TNumericLimits<double>::Lowest();
764   Объявляет — int32 NumKeys = Pair.Value.AsArray().Num();
765   Если (NumKeys == 0)
767     Объявляет — double LocalMin = 0.0, LocalMax = 1.0;
772     Если (bHasTimeBounds)
774       Записывает в InputMin значение TickResolution.AsSeconds(TimeBounds.GetLowerBoundValue())
775       Записывает в InputMax значение TickResolution.AsSeconds(TimeBounds.GetUpperBoundValue())
777     Иначе
777       Если (Curve->GetNumKeys())
779         Вызывает Curve->GetTimeRange(LocalMin, LocalMax)
780         Записывает в InputMin значение FMath::Min(InputMin, LocalMin)
781         Записывает в InputMax значение FMath::Max(InputMax, LocalMax)
785     Вызывает Curve->GetValueRange(LocalMin, LocalMax)
786     Записывает в OutputMin значение FMath::Min(OutputMin, LocalMin)
787     Записывает в OutputMax значение FMath::Max(OutputMax, LocalMax)
789   Иначе
792     Вызывает KeyPositionsScratch.SetNum(NumKeys, EAllowShrinking::No)
793     Вызывает Curve->GetKeyPositions(Pair.Value.AsArray(), KeyPositionsScratch)
794     Перебор — for (const FKeyPosition& Key : KeyPositionsScratch)
796       Записывает в InputMin значение FMath::Min(InputMin, Key.InputValue)
797       Записывает в InputMax значение FMath::Max(InputMax, Key.InputValue)
798       Записывает в OutputMin значение FMath::Min(OutputMin, Key.OutputValue)
799       Записывает в OutputMax значение FMath::Max(OutputMax, Key.OutputValue)
803   Записывает в AllInputMin значение FMath::Min(InputMin, AllInputMin)
804   Записывает в AllInputMax значение FMath::Max(InputMax, AllInputMax)
806   Если (Panel)
809     Цикл — for (auto ViewIt = Panel->FindViews(CurveID); ViewIt; ++ViewIt)
811       Вызывает TrackHorizontalBoundsForView(ViewIt.Value(), CurveID, InputMin, InputMax)
812       Вызывает TrackVerticalBoundsForView(ViewIt.Value(), CurveID, OutputMin, OutputMax)
815   Иначе
815     Если (View.IsValid())
817       Вызывает TrackHorizontalBoundsForView(View.ToSharedRef(), CurveID, InputMin, InputMax)
818       Вызывает TrackVerticalBoundsForView(View.ToSharedRef(), CurveID, OutputMin, OutputMax)
823 Если (AllInputMin == TNumericLimits<double>::Max() && AllInputMax == TNumericLimits<double>::Lowest() && bHasTimeBounds)
825   Записывает в AllInputMin значение TickResolution.AsSeconds(TimeBounds.GetLowerBoundValue())
826   Записывает в AllInputMax значение TickResolution.AsSeconds(TimeBounds.GetUpperBoundValue())
829 Объявляет — auto AdjustHorizontalBounds = [this, Panel, View](TSharedPtr<SCurveEditorView> InView, double CurrentInputMin, double CurrentInputMax, double& NewInputMin, double& NewInputMax) { // If zooming to the same (or invalid) min/max, keep the same zoom scale and center within the timeline if (NewInputMin >= NewInputMax) { const double HalfInputScale = (CurrentInputMax - CurrentInputMin) * 0.5; NewInputMin -= HalfInputScale; NewInputMax += HalfInputScale; } else { double PanelHeight = 0; if (Panel) { PanelHeight = Panel->GetViewContainerGeometry().GetLocalSize().Y; } else { PanelHeight = InView->GetViewSpace().GetPhysicalHeight(); } double InputPercentage = PanelHeight != 0 ? FMath::Min(Settings->GetFrameInputPadding() / PanelHeight, 0.5) : 0.1; // Cannot pad more than half the height constexpr double MinInputZoom = 0.00001; const double InputPadding = FMath::Max((NewInputMax - NewInputMin) * InputPercentage, MinInputZoom); NewInputMin -= InputPadding; NewInputMax = FMath::Max(NewInputMin + MinInputZoom, NewInputMax) + InputPadding; } };
861 Перебор — for (const TPair<TTuple<TSharedRef<SCurveEditorView>, FCurveEditorViewAxisID>, TTuple<double, double>>& ViewAndAxisToBounds : ViewAndAxisToInputBounds)
863   Объявляет — FCurveEditorViewAxisID AxisID = ViewAndAxisToBounds.Key.Value;
864   Объявляет — TSharedRef<SCurveEditorView> AxisView = ViewAndAxisToBounds.Key.Key;
866   Вызывает check(AxisID)
868   Объявляет — FCurveEditorScreenSpaceH AxisSpace = AxisView->GetHorizontalAxisSpace(AxisID);
870   Объявляет — double InputMin = ViewAndAxisToBounds.Value.Get<0>();
871   Объявляет — double InputMax = ViewAndAxisToBounds.Value.Get<1>();
873   Вызывает AdjustHorizontalBounds(AxisView, AxisSpace.GetInputMin(), AxisSpace.GetInputMax(), InputMin, InputMax)
875   Вызывает AxisView->FrameHorizontal(InputMin, InputMax, AxisID)
878 Если (Axes & EAxisList::X && AllInputMin != TNumericLimits<double>::Max() && AllInputMax != TNumericLimits<double>::Lowest())
880   Объявляет — double CurrentInputMin = 0.0, CurrentInputMax = 1.0;
881   Вызывает Bounds->GetInputBounds(CurrentInputMin, CurrentInputMax)
883   Вызывает AdjustHorizontalBounds(View, CurrentInputMin, CurrentInputMax, AllInputMin, AllInputMax)
885   Вызывает Bounds->SetInputBounds(AllInputMin, AllInputMax)
889 Перебор — for (const TPair<TTuple<TSharedRef<SCurveEditorView>, FCurveEditorViewAxisID>, TTuple<double, double>>& ViewAndAxisToBounds : ViewAndAxisToOutputBounds)
891   Объявляет — FCurveEditorViewAxisID AxisID = ViewAndAxisToBounds.Key.Value;
892   Объявляет — TSharedRef<SCurveEditorView> AxisView = ViewAndAxisToBounds.Key.Key;
894   Объявляет — double OutputMin = ViewAndAxisToBounds.Value.Get<0>();
895   Объявляет — double OutputMax = ViewAndAxisToBounds.Value.Get<1>();
898   Если (OutputMin >= OutputMax)
900     Объявляет — const double HalfOutputScale = (AxisView->GetOutputMax() - AxisView->GetOutputMin()) * 0.5;
901     Обновляет OutputMin операцией -= с HalfOutputScale
902     Обновляет OutputMax операцией += с HalfOutputScale
904   Иначе
906     Объявляет — double PanelHeight = 0;
907     Если (Panel)
909       Записывает в PanelHeight значение Panel->GetViewContainerGeometry().GetLocalSize().Y
911     Иначе
913       Записывает в PanelHeight значение AxisView->GetViewSpace().GetPhysicalHeight()
916     Объявляет — double OutputPercentage = PanelHeight != 0 ? FMath::Min(Settings->GetFrameOutputPadding() / PanelHeight, 0.5) : 0.1;
918     Объявляет — constexpr double MinOutputZoom = 0.00001;
919     Объявляет — const double OutputPadding = FMath::Max((OutputMax - OutputMin) * OutputPercentage, MinOutputZoom);
921     Обновляет OutputMin операцией -= с OutputPadding
922     Записывает в OutputMax значение FMath::Max(OutputMin + MinOutputZoom, OutputMax) + OutputPadding
925   Вызывает AxisView->FrameVertical(OutputMin, OutputMax, AxisID)
```

<a id="sym-1020580"></a>

## FCurveEditor::ZoomToFitInternal::__anon3199d29d1502

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 702 · function

```
FCurveEditor::ZoomToFitInternal::__anon3199d29d1502(const TSharedRef<SCurveEditorView>& View, FCurveModelID InCurveID, double InputMin, double InputMax)
```

Лямбда AST · строки 702–720

```
701 Захват лямбды — [&ViewAndAxisToInputBounds, Axes]
703 Если (Axes & EAxisList::X)
705   Объявляет — FCurveEditorViewAxisID HorizontalAxis = View->GetAxisForCurve(InCurveID, ECurveEditorAxisOrientation::Horizontal);
706   Если (HorizontalAxis)
708     Объявляет — TTuple<double, double>* ViewBounds = ViewAndAxisToInputBounds.Find(MakeTuple(View, HorizontalAxis));
709     Если (ViewBounds)
711       Записывает в ViewBounds->Get<0>() значение FMath::Min(ViewBounds->Get<0>(), InputMin)
712       Записывает в ViewBounds->Get<1>() значение FMath::Max(ViewBounds->Get<1>(), InputMax)
714     Иначе
716       Вызывает ViewAndAxisToInputBounds.Add(MakeTuple(View, HorizontalAxis), MakeTuple(InputMin, InputMax))
```

<a id="sym-1020581"></a>

## FCurveEditor::ZoomToFitInternal::__anon3199d29d1602

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 723 · function

```
FCurveEditor::ZoomToFitInternal::__anon3199d29d1602(const TSharedRef<SCurveEditorView>& View, FCurveModelID InCurveID, double OutputMin, double OutputMax)
```

Лямбда AST · строки 723–739

```
722 Захват лямбды — [&ViewAndAxisToOutputBounds, Axes]
724 Если (Axes & EAxisList::Y)
726   Объявляет — FCurveEditorViewAxisID VerticalAxis = View->GetAxisForCurve(InCurveID, ECurveEditorAxisOrientation::Vertical);
728   Объявляет — TTuple<double, double>* ViewBounds = ViewAndAxisToOutputBounds.Find(MakeTuple(View, VerticalAxis));
729   Если (ViewBounds)
731     Записывает в ViewBounds->Get<0>() значение FMath::Min(ViewBounds->Get<0>(), OutputMin)
732     Записывает в ViewBounds->Get<1>() значение FMath::Max(ViewBounds->Get<1>(), OutputMax)
734   Иначе
736     Вызывает ViewAndAxisToOutputBounds.Add(MakeTuple(View, VerticalAxis), MakeTuple(OutputMin, OutputMax))
```

<a id="sym-1020582"></a>

## FCurveEditor::ZoomToFitInternal::__anon3199d29d1702

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 830 · function

```
FCurveEditor::ZoomToFitInternal::__anon3199d29d1702(TSharedPtr<SCurveEditorView> InView, double CurrentInputMin, double CurrentInputMax, double& NewInputMin, double& NewInputMax)
```

Лямбда AST · строки 830–858

```
829 Захват лямбды — [this, Panel, View]
832 Если (NewInputMin >= NewInputMax)
834   Объявляет — const double HalfInputScale = (CurrentInputMax - CurrentInputMin) * 0.5;
835   Обновляет NewInputMin операцией -= с HalfInputScale
836   Обновляет NewInputMax операцией += с HalfInputScale
838 Иначе
840   Объявляет — double PanelHeight = 0;
841   Если (Panel)
843     Записывает в PanelHeight значение Panel->GetViewContainerGeometry().GetLocalSize().Y
845   Иначе
847     Записывает в PanelHeight значение InView->GetViewSpace().GetPhysicalHeight()
850   Объявляет — double InputPercentage = PanelHeight != 0 ? FMath::Min(Settings->GetFrameInputPadding() / PanelHeight, 0.5) : 0.1;
852   Объявляет — constexpr double MinInputZoom = 0.00001;
853   Объявляет — const double InputPadding = FMath::Max((NewInputMax - NewInputMin) * InputPercentage, MinInputZoom);
855   Обновляет NewInputMin операцией -= с InputPadding
856   Записывает в NewInputMax значение FMath::Max(NewInputMin + MinInputZoom, NewInputMax) + InputPadding
```

<a id="sym-1020583"></a>

## FCurveEditor::TranslateSelectedKeys

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 929 · function

```
void FCurveEditor::TranslateSelectedKeys(double SecondsToAdd)
```

AST · строки 929–962

```
931 Объявляет — using namespace UE::CurveEditor;
933 Объявляет — const TMap<FCurveModelID, FKeyHandleSet> CurvesToKeys = ResolveSelectedOrRelativeKeys(*this);
934 Если (CurvesToKeys.IsEmpty())
936   Завершает вызов без значения
939 Объявляет — const FScopedCurveChange CurveChange(FCurvesSnapshotBuilder(SharedThis(this), CurvesToKeys, ECurveChangeFlags::MoveKeys));
940 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurvesToKeys)
942   Если (FCurveModel* Curve = FindCurve(Pair.Key))
944     Объявляет — int32 NumKeys = Pair.Value.Num();
946     Если (NumKeys > 0)
948       Объявляет — TArrayView<const FKeyHandle> KeyHandles = Pair.Value.AsArray();
949       Объявляет — TArray<FKeyPosition> KeyPositions;
950       Вызывает KeyPositions.SetNum(KeyHandles.Num())
952       Вызывает Curve->GetKeyPositions(KeyHandles, KeyPositions)
954       Цикл — for (int KeyIndex = 0; KeyIndex < KeyPositions.Num(); ++KeyIndex)
956         Обновляет KeyPositions[KeyIndex].InputValue операцией += с SecondsToAdd
958       Вызывает Curve->SetKeyPositions(KeyHandles, KeyPositions)
```

<a id="sym-1020584"></a>

## FCurveEditor::TranslateSelectedKeysLeft

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 964 · function

```
void FCurveEditor::TranslateSelectedKeysLeft()
```

AST · строки 964–976

```
966 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
967 Если (!TimeSliderController.IsValid())
969   Завершает вызов без значения
972 Объявляет — FScopedTransaction Transaction(LOCTEXT("TranslateKeysLeft", "Translate Keys Left"));
973 Объявляет — FFrameRate FrameRate = TimeSliderController->GetDisplayRate();
974 Объявляет — double SecondsToAdd = -FrameRate.AsInterval();
975 Вызывает TranslateSelectedKeys(SecondsToAdd)
```

<a id="sym-1020585"></a>

## FCurveEditor::TranslateSelectedKeysRight

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 978 · function

```
void FCurveEditor::TranslateSelectedKeysRight()
```

AST · строки 978–991

```
980 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
981 Если (!TimeSliderController.IsValid())
983   Завершает вызов без значения
986 Объявляет — FScopedTransaction Transaction(LOCTEXT("TranslateKeyRight", "Translate Keys Right"));
987 Объявляет — FFrameRate FrameRate = TimeSliderController->GetDisplayRate();
988 Объявляет — double SecondsToAdd = FrameRate.AsInterval();
990 Вызывает TranslateSelectedKeys(SecondsToAdd)
```

<a id="sym-1020586"></a>

## FCurveEditor::SnapToSelectedKey

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 993 · function

```
void FCurveEditor::SnapToSelectedKey()
```

AST · строки 993–1038

```
995 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
996 Если (!TimeSliderController.IsValid())
998   Завершает вызов без значения
1001 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1003 Объявляет — TOptional<double> MinTime;
1005 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
1007   Если (FCurveModel* Curve = FindCurve(Pair.Key))
1009     Объявляет — int32 NumKeys = Pair.Value.Num();
1011     Если (NumKeys > 0)
1013       Объявляет — TArrayView<const FKeyHandle> KeyHandles = Pair.Value.AsArray();
1014       Объявляет — TArray<FKeyPosition> KeyPositions;
1015       Вызывает KeyPositions.SetNum(KeyHandles.Num())
1017       Вызывает Curve->GetKeyPositions(KeyHandles, KeyPositions)
1019       Перебор — for (const FKeyPosition& KeyPosition : KeyPositions)
1021         Если (MinTime.IsSet())
1023           Записывает в MinTime значение FMath::Min(KeyPosition.InputValue, MinTime.GetValue())
1025         Иначе
1027           Записывает в MinTime значение KeyPosition.InputValue
1034 Если (MinTime.IsSet())
1036   Вызывает TimeSliderController->SetScrubPosition(MinTime.GetValue() * TickResolution,/*bEvaluate*/ true)
```

<a id="sym-1020587"></a>

## FCurveEditor::SelectAllKeys

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1040 · function

```
void FCurveEditor::SelectAllKeys()
```

AST · строки 1040–1055

```
1042 Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(SharedThis(this), LOCTEXT("SelectAllKeys", "Select all keys"));
1044 Объявляет — TMap<FCurveModelID, TArray<FKeyHandle>> SelectedKeysByCurve;
1046 Перебор — for (FCurveModelID ID : GetEditedCurves())
1048   Если (FCurveModel* Curve = FindCurve(ID))
1050     Вызывает SelectedKeysByCurve.Add(ID, Curve->GetAllKeys())
1054 Вызывает Selection.Replace(SelectedKeysByCurve, ECurvePointType::Key)
```

<a id="sym-1020588"></a>

## FCurveEditor::SelectForward

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1057 · function

```
void FCurveEditor::SelectForward()
```

AST · строки 1057–1084

```
1059 Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(SharedThis(this), LOCTEXT("SelectForward", "Select forward"));
1061 Объявляет — TMap<FCurveModelID, TArray<FKeyHandle>> SelectedKeysByCurve;
1063 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1064 Если (!TimeSliderController.IsValid())
1066   Завершает вызов без значения
1069 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1071 Объявляет — double CurrentTime = TickResolution.AsSeconds(TimeSliderController->GetScrubPosition());
1073 Перебор — for (FCurveModelID ID : GetEditedCurves())
1075   Если (FCurveModel* Curve = FindCurve(ID))
1077     Объявляет — TArray<FKeyHandle> KeyHandles;
1078     Вызывает Curve->GetKeys(CurrentTime, TNumericLimits<double>::Max(), TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
1079     Вызывает SelectedKeysByCurve.Add(ID, MoveTemp(KeyHandles))
1083 Вызывает Selection.Replace(SelectedKeysByCurve, ECurvePointType::Key)
```

<a id="sym-1020589"></a>

## FCurveEditor::SelectBackward

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1086 · function

```
void FCurveEditor::SelectBackward()
```

AST · строки 1086–1113

```
1088 Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(SharedThis(this), LOCTEXT("SelectBackward", "Select backward"));
1090 Объявляет — TMap<FCurveModelID, TArray<FKeyHandle>> SelectedKeysByCurve;
1092 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1093 Если (!TimeSliderController.IsValid())
1095   Завершает вызов без значения
1098 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1100 Объявляет — double CurrentTime = TickResolution.AsSeconds(TimeSliderController->GetScrubPosition());
1102 Перебор — for (FCurveModelID ID : GetEditedCurves())
1104   Если (FCurveModel* Curve = FindCurve(ID))
1106     Объявляет — TArray<FKeyHandle> KeyHandles;
1107     Вызывает Curve->GetKeys(TNumericLimits<double>::Min(), CurrentTime, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
1108     Вызывает SelectedKeysByCurve.Add(ID, MoveTemp(KeyHandles))
1112 Вызывает Selection.Replace(SelectedKeysByCurve, ECurvePointType::Key)
```

<a id="sym-1020590"></a>

## FCurveEditor::SelectNone

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1115 · function

```
void FCurveEditor::SelectNone()
```

AST · строки 1115–1119

```
1117 Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(SharedThis(this));
1118 Вызывает Selection.Clear()
```

<a id="sym-1020591"></a>

## FCurveEditor::InvertSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1121 · function

```
void FCurveEditor::InvertSelection()
```

AST · строки 1121–1145

```
1123 Объявляет — const UE::CurveEditor::FScopedSelectionChange Transaction(SharedThis(this), LOCTEXT("InvertSelection", "Invert selection"));
1124 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
1126   Объявляет — FCurveModelID CurveModelID = Pair.Key;
1127   Если (FCurveModel* Curve = FindCurve(CurveModelID))
1129     Объявляет — TArray<FKeyHandle> KeyHandles = Curve->GetAllKeys();
1131     Объявляет — TArrayView<const FKeyHandle> SelectedKeyHandles = Pair.Value.AsArray();
1133     Если (SelectedKeyHandles.Num() > 0)
1135       Перебор — for (const FKeyHandle& SelectedKeyHandle : SelectedKeyHandles)
1137         Вызывает KeyHandles.Remove(SelectedKeyHandle)
1140       Вызывает Selection.Remove(CurveModelID)
1141       Вызывает Selection.Add(CurveModelID, ECurvePointType::Key, KeyHandles)
```

<a id="sym-1020592"></a>

## FCurveEditor::IsInputSnappingEnabled

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1147 · function

```
bool FCurveEditor::IsInputSnappingEnabled() const
```

Возвращает результат InputSnapEnabledAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1147–1150

```
1149 Возвращает InputSnapEnabledAttribute.Get()
```

<a id="sym-1020593"></a>

## FCurveEditor::ToggleInputSnapping

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1152 · function

```
void FCurveEditor::ToggleInputSnapping()
```

AST · строки 1152–1164

```
1154 Объявляет — bool NewValue = !InputSnapEnabledAttribute.Get();
1156 Если (!InputSnapEnabledAttribute.IsBound())
1158   Записывает в InputSnapEnabledAttribute значение NewValue
1160 Иначе
1162   Вызывает OnInputSnapEnabledChanged.ExecuteIfBound(NewValue)
```

<a id="sym-1020594"></a>

## FCurveEditor::IsOutputSnappingEnabled

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1166 · function

```
bool FCurveEditor::IsOutputSnappingEnabled() const
```

Возвращает результат OutputSnapEnabledAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1166–1169

```
1168 Возвращает OutputSnapEnabledAttribute.Get()
```

<a id="sym-1020595"></a>

## FCurveEditor::ToggleOutputSnapping

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1171 · function

```
void FCurveEditor::ToggleOutputSnapping()
```

AST · строки 1171–1183

```
1173 Объявляет — bool NewValue = !OutputSnapEnabledAttribute.Get();
1175 Если (!OutputSnapEnabledAttribute.IsBound())
1177   Записывает в OutputSnapEnabledAttribute значение NewValue
1179 Иначе
1181   Вызывает OnOutputSnapEnabledChanged.ExecuteIfBound(NewValue)
```

<a id="sym-1020596"></a>

## FCurveEditor::FlipCurveHorizontal

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1184 · function

```
void FCurveEditor::FlipCurveHorizontal(TArray<FKeyPosition> & AllKeyPositions,TArray<FKeyAttributes> & AllKeyAttributes,ECurveFlipRangeType RangeType,float InRangeMin,float InRangeMax,double CurveMinTime,double CurveMaxTime)
```

AST · строки 1184–1233

```
1187 Объявляет — float RangeMin = FLT_MAX;
1188 Объявляет — float RangeMax = -FLT_MAX;
1190 Если (RangeType == ECurveFlipRangeType::CurveRange)
1192   Записывает в RangeMin значение FMath::Min(CurveMinTime, RangeMin)
1193   Записывает в RangeMax значение FMath::Max(CurveMaxTime, RangeMax)
1195 Иначе
1197   Записывает в RangeMin значение InRangeMin
1198   Записывает в RangeMax значение InRangeMax
1202 Цикл — for (int32 Index = AllKeyPositions.Num() - 1; Index >= 0; --Index)
1204   Объявляет — FKeyPosition& Position = AllKeyPositions[Index];
1205   Объявляет — FKeyAttributes& Attributes = AllKeyAttributes[Index];
1208   Записывает в Position.InputValue значение RangeMax - Position.InputValue + RangeMin
1211   Если (Attributes.HasArriveTangent() && Attributes.HasLeaveTangent())
1213     Объявляет — float ArriveTemp = Attributes.GetArriveTangent();
1214     Объявляет — float LeaveTemp = Attributes.GetLeaveTangent();
1215     Вызывает Attributes.SetArriveTangent(-LeaveTemp)
1216     Вызывает Attributes.SetLeaveTangent(-ArriveTemp)
1219   Если (Attributes.HasTangentMode())
1222     Если (Attributes.HasArriveTangentWeight() && Attributes.HasLeaveTangentWeight())
1224       Объявляет — float ArriveWeightTemp = Attributes.GetArriveTangentWeight();
1225       Объявляет — float LeaveWeightTemp = Attributes.GetLeaveTangentWeight();
1226       Вызывает Attributes.SetArriveTangentWeight(LeaveWeightTemp)
1227       Вызывает Attributes.SetLeaveTangentWeight(ArriveWeightTemp)
1229     Объявляет — ERichCurveTangentMode TangentMode = Attributes.GetTangentMode();
1230     Вызывает Attributes.SetTangentMode(TangentMode)
```

<a id="sym-1020597"></a>

## FCurveEditor::FlipCurveVertical

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1235 · function

```
void FCurveEditor::FlipCurveVertical(TArray<FKeyPosition> & AllKeyPositions,TArray<FKeyAttributes> & AllKeyAttributes,ECurveFlipRangeType RangeType,float InRangeMin,float InRangeMax,double CurveMinVal,double CurveMaxVal)
```

AST · строки 1235–1288

```
1238 Объявляет — float RangeMin = FLT_MAX;
1239 Объявляет — float RangeMax = -FLT_MAX;
1241 Если (RangeType == ECurveFlipRangeType::CurveRange)
1243   Записывает в RangeMin значение FMath::Min(CurveMinVal, RangeMin)
1244   Записывает в RangeMax значение FMath::Max(CurveMaxVal, RangeMax)
1246 Иначе
1246   Если (RangeType == ECurveFlipRangeType::KeyRange)
1248     Цикл — for (int32 Index = AllKeyPositions.Num() - 1; Index >= 0; --Index)
1250       Объявляет — FKeyPosition& Position = AllKeyPositions[Index];
1252       Записывает в RangeMin значение FMath::Min(Position.OutputValue, RangeMin)
1253       Записывает в RangeMax значение FMath::Max(Position.OutputValue, RangeMax)
1256   Иначе
1258     Записывает в RangeMin значение InRangeMin
1259     Записывает в RangeMax значение InRangeMax
1263 Цикл — for (int32 Index = AllKeyPositions.Num() - 1; Index >= 0; --Index)
1265   Объявляет — FKeyPosition& Position = AllKeyPositions[Index];
1266   Объявляет — FKeyAttributes& Attributes = AllKeyAttributes[Index];
1269   Записывает в Position.OutputValue значение RangeMax - Position.OutputValue + RangeMin
1272   Если (Attributes.HasArriveTangent())
1274     Объявляет — float ArriveTemp = Attributes.GetArriveTangent();
1275     Вызывает Attributes.SetArriveTangent(-ArriveTemp)
1277   Если (Attributes.HasLeaveTangent())
1279     Объявляет — float LeaveTemp = Attributes.GetLeaveTangent();
1280     Вызывает Attributes.SetLeaveTangent(-LeaveTemp)
1282   Если (Attributes.HasTangentMode())
1284     Объявляет — ERichCurveTangentMode TangentMode = Attributes.GetTangentMode();
1285     Вызывает Attributes.SetTangentMode(TangentMode)
```

<a id="sym-1020598"></a>

## FCurveEditor::FlipCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1290 · function

```
void FCurveEditor::FlipCurve(ECurveFlipDirection Direction)
```

AST · строки 1290–1339

```
1292 Объявляет — using namespace UE::CurveEditor;
1293 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), CurveData, ECurveChangeFlags::MoveKeys | ECurveChangeFlags::KeyAttributes), LOCTEXT("FlipCurve", "Flip Curve") );
1297 Перебор — for (const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& Pair : CurveData)
1299   Если (FCurveModel* Curve = Pair.Value.Get())
1302     Объявляет — const TArray<FKeyHandle> KeyHandles = Curve->GetAllKeys();
1305     Объявляет — TArray<FKeyPosition> AllKeyPositions;
1306     Вызывает AllKeyPositions.SetNum(KeyHandles.Num())
1307     Вызывает Curve->GetKeyPositions(KeyHandles, AllKeyPositions)
1310     Объявляет — TArray<FKeyAttributes> AllKeyAttributes;
1311     Вызывает AllKeyAttributes.SetNum(KeyHandles.Num())
1312     Вызывает Curve->GetKeyAttributes(KeyHandles, AllKeyAttributes)
1315     Если (Direction == ECurveFlipDirection::Horizontal)
1317       Объявляет — double MinTime, MaxTime;
1318       Вызывает Curve->GetTimeRange(MinTime, MaxTime)
1319       Вызывает FlipCurveHorizontal(AllKeyPositions, AllKeyAttributes, HorizontalCurveFlipRangeSettings.RangeType, HorizontalCurveFlipRangeSettings.MinRange, HorizontalCurveFlipRangeSettings.MaxRange, MinTime, MaxTime)
1324     Если (Direction == ECurveFlipDirection::Vertical)
1326       Объявляет — double MinVal, MaxVal;
1327       Вызывает Curve->GetValueRange(MinVal, MaxVal)
1328       Вызывает FlipCurveVertical(AllKeyPositions, AllKeyAttributes, VerticalCurveFlipRangeSettings.RangeType, VerticalCurveFlipRangeSettings.MinRange, VerticalCurveFlipRangeSettings.MaxRange, MinVal, MaxVal)
1332     Если (AllKeyPositions.Num() > 0)
1334       Вызывает Curve->SetKeyPositions(KeyHandles, AllKeyPositions)
1335       Вызывает Curve->SetKeyAttributes(KeyHandles, AllKeyAttributes)
```

<a id="sym-1020599"></a>

## FCurveEditor::ToggleExpandCollapseNodes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1341 · function

```
void FCurveEditor::ToggleExpandCollapseNodes(bool bRecursive)
```

Передаёт управление Tree.ToggleExpansionState с аргументами bRecursive. Сам вызов записан как отдельная инструкция.

AST · строки 1341–1344

```
1343 Вызывает Tree.ToggleExpansionState(bRecursive)
```

<a id="sym-1020600"></a>

## FCurveEditor::ExpandAllNodes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1346 · function

```
void FCurveEditor::ExpandAllNodes()
```

Передаёт управление Tree.ExpandAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1346–1349

```
1348 Вызывает Tree.ExpandAllNodes()
```

<a id="sym-1020601"></a>

## FCurveEditor::CollapseAllNodes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1351 · function

```
void FCurveEditor::CollapseAllNodes()
```

Передаёт управление Tree.CollapseAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1354

```
1353 Вызывает Tree.CollapseAllNodes()
```

<a id="sym-1020602"></a>

## FCurveEditor::SortAllNodes

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1356 · function

```
void FCurveEditor::SortAllNodes()
```

Передаёт управление Tree.SortTreeItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1356–1359

```
1358 Вызывает Tree.SortTreeItems()
```

<a id="sym-1020603"></a>

## FCurveEditor::GetPanelInputSpace

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1361 · function

```
FCurveEditorScreenSpaceH FCurveEditor::GetPanelInputSpace() const
```

AST · строки 1361–1370

```
1363 Объявляет — const float PanelWidth = FMath::Max(1.f, WeakPanel.Pin()->GetViewContainerGeometry().GetLocalSize().X);
1365 Объявляет — double InputMin = 0.0, InputMax = 1.0;
1366 Вызывает Bounds->GetInputBounds(InputMin, InputMax)
1368 Записывает в InputMax значение FMath::Max(InputMax, InputMin + 1e-10)
1369 Возвращает FCurveEditorScreenSpaceH(PanelWidth, InputMin, InputMax)
```

<a id="sym-1020604"></a>

## FCurveEditor::ConstructXGridLines

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1372 · function

```
void FCurveEditor::ConstructXGridLines(TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

AST · строки 1372–1399

```
1374 Объявляет — FCurveEditorScreenSpaceH InputSpace = GetPanelInputSpace();
1376 Объявляет — double MajorGridStep = 0.0;
1377 Объявляет — int32 MinorDivisions = 0;
1378 Если (InputSnapRateAttribute.Get().ComputeGridSpacing(InputSpace.PixelsPerInput(), MajorGridStep, MinorDivisions))
1380   Объявляет — FText GridLineLabelFormatX = GridLineLabelFormatXAttribute.Get();
1381   Объявляет — const double FirstMajorLine = FMath::FloorToDouble(InputSpace.GetInputMin() / MajorGridStep) * MajorGridStep;
1382   Объявляет — const double LastMajorLine = FMath::CeilToDouble(InputSpace.GetInputMax() / MajorGridStep) * MajorGridStep;
1384   Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
1386     Вызывает MajorGridLines.Add( (CurrentMajorLine - InputSpace.GetInputMin()) * InputSpace.PixelsPerInput() )
1387     Если (MajorGridLabels)
1389       Вызывает MajorGridLabels->Add(FText::Format(GridLineLabelFormatX, FText::AsNumber(CurrentMajorLine)))
1392     Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
1394       Объявляет — float MinorLine = CurrentMajorLine + Step*MajorGridStep/MinorDivisions;
1395       Вызывает MinorGridLines.Add( (MinorLine - InputSpace.GetInputMin()) * InputSpace.PixelsPerInput() )
```

<a id="sym-1020605"></a>

## FCurveEditor::CutSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1401 · function

```
void FCurveEditor::CutSelection()
```

AST · строки 1401–1407

```
1403 Объявляет — FScopedTransaction Transaction(LOCTEXT("CutKeys", "Cut Keys"));
1405 Вызывает CopySelection()
1406 Вызывает DeleteSelection()
```

<a id="sym-1020606"></a>

## FCurveEditor::GetChildCurveModelIDs

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1409 · function

```
void FCurveEditor::GetChildCurveModelIDs(const FCurveEditorTreeItemID TreeItemID,TSet<FCurveModelID> & OutCurveModelIDs) const
```

AST · строки 1409–1421

```
1411 Объявляет — const FCurveEditorTreeItem& TreeItem = GetTreeItem(TreeItemID);
1412 Перебор — for (const FCurveModelID& CurveModelID : TreeItem.GetCurves())
1414   Вызывает OutCurveModelIDs.Add(CurveModelID)
1417 Перебор — for (const FCurveEditorTreeItemID& ChildTreeItem : TreeItem.GetChildren())
1419   Вызывает GetChildCurveModelIDs(ChildTreeItem, OutCurveModelIDs)
```

<a id="sym-1020607"></a>

## FCurveEditor::CopySelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1423 · function

```
void FCurveEditor::CopySelection() const
```

AST · строки 1423–1532

```
1425 Объявляет — FStringOutputDevice Archive;
1426 Объявляет — const FExportObjectInnerContext Context;
1428 Объявляет — TOptional<double> KeyOffset;
1430 Объявляет — UCurveEditorCopyBuffer* CopyableBuffer = NewObject<UCurveEditorCopyBuffer>(GetTransientPackage(), UCurveEditorCopyBuffer::StaticClass(), NAME_None, RF_Transient);
1432 Если (Selection.Count() > 0)
1434   Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
1436     Если (FCurveModel* Curve = FindCurve(Pair.Key))
1438       Объявляет — int32 NumKeys = Pair.Value.Num();
1440       Если (NumKeys > 0)
1442         Объявляет — UCurveEditorCopyableCurveKeys *CopyableCurveKeys = NewObject<UCurveEditorCopyableCurveKeys>(CopyableBuffer, UCurveEditorCopyableCurveKeys::StaticClass(), NAME_None, RF_Transient);
1444         Записывает в CopyableCurveKeys->ShortDisplayName значение Curve->GetShortDisplayName().ToString()
1445         Записывает в CopyableCurveKeys->LongDisplayName значение Curve->GetLongDisplayName().ToString()
1446         Записывает в CopyableCurveKeys->LongIntentionName значение Curve->GetLongIntentionName()
1447         Записывает в CopyableCurveKeys->IntentionName значение Curve->GetIntentionName()
1448         Вызывает CopyableCurveKeys->KeyPositions.SetNum(NumKeys, EAllowShrinking::No)
1449         Вызывает CopyableCurveKeys->KeyAttributes.SetNum(NumKeys, EAllowShrinking::No)
1451         Объявляет — TArrayView<const FKeyHandle> KeyHandles = Pair.Value.AsArray();
1453         Вызывает Curve->GetKeyPositions(KeyHandles, CopyableCurveKeys->KeyPositions)
1455         Вызывает Curve->GetKeyAttributesExcludingAutoComputed(KeyHandles, CopyableCurveKeys->KeyAttributes)
1457         Цикл — for (int KeyIndex = 0; KeyIndex < CopyableCurveKeys->KeyPositions.Num(); ++KeyIndex)
1459           Если (!KeyOffset.IsSet() || CopyableCurveKeys->KeyPositions[KeyIndex].InputValue < KeyOffset.GetValue())
1461             Записывает в KeyOffset значение CopyableCurveKeys->KeyPositions[KeyIndex].InputValue
1465         Вызывает CopyableBuffer->Curves.Add(CopyableCurveKeys)
1470 Иначе
1472   Объявляет — TSet<FCurveModelID> CurveModelIDs;
1474   Перебор — for (const TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Pair : GetTreeSelection())
1476     Если (Pair.Value == ECurveEditorTreeSelectionState::Explicit)
1478       Вызывает GetChildCurveModelIDs(Pair.Key, CurveModelIDs)
1482   Перебор — for(const FCurveModelID& CurveModelID : CurveModelIDs)
1484     Если (FCurveModel* Curve = FindCurve(CurveModelID))
1486       Объявляет — TUniquePtr<IBufferedCurveModel> CurveModelCopy = Curve->CreateBufferedCurveCopy();
1487       Если (CurveModelCopy)
1489         Объявляет — TArray<FKeyPosition> KeyPositions;
1490         Вызывает CurveModelCopy->GetKeyPositions(KeyPositions)
1491         Если (KeyPositions.Num() > 0)
1493           Объявляет — UCurveEditorCopyableCurveKeys *CopyableCurveKeys = NewObject<UCurveEditorCopyableCurveKeys>(CopyableBuffer, UCurveEditorCopyableCurveKeys::StaticClass(), NAME_None, RF_Transient);
1495           Записывает в CopyableCurveKeys->ShortDisplayName значение Curve->GetShortDisplayName().ToString()
1496           Записывает в CopyableCurveKeys->LongDisplayName значение Curve->GetLongDisplayName().ToString()
1497           Записывает в CopyableCurveKeys->IntentionName значение Curve->GetIntentionName()
1499           Записывает в CopyableCurveKeys->KeyPositions значение KeyPositions
1500           Вызывает CurveModelCopy->GetKeyAttributes(CopyableCurveKeys->KeyAttributes)
1502           Вызывает CopyableBuffer->Curves.Add(CopyableCurveKeys)
1509   Вызывает KeyOffset.Reset()
1512 Если (KeyOffset.IsSet())
1514   Перебор — for (UCurveEditorCopyableCurveKeys* Curve : CopyableBuffer->Curves)
1516     Цикл — for (int Index = 0; Index < Curve->KeyPositions.Num(); ++Index)
1518       Обновляет Curve->KeyPositions[Index].InputValue операцией -= с KeyOffset.GetValue()
1522   Записывает в CopyableBuffer->TimeOffset значение KeyOffset.GetValue()
1524 Иначе
1526   Записывает в CopyableBuffer->bAbsolutePosition значение true
1530 Вызывает UExporter::ExportToOutputDevice(&Context, CopyableBuffer, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, CopyableBuffer)
1531 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-1020608"></a>

## FCurveEditorCopyableCurveKeysObjectTextFactory::FCurveEditorCopyableCurveKeysObjectTextFactory

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1537 · function

```
FCurveEditorCopyableCurveKeysObjectTextFactory::FCurveEditorCopyableCurveKeysObjectTextFactory()
```

AST · строки 1537–1540

```
1538 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
1539 Пустое тело функции.
```

<a id="sym-1020609"></a>

## FCurveEditorCopyableCurveKeysObjectTextFactory::CanCreateClass

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1543 · function

```
bool FCurveEditorCopyableCurveKeysObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 1543–1550

```
1545 Если (InObjectClass->IsChildOf(UCurveEditorCopyBuffer::StaticClass()))
1547   Возвращает true
1549 Возвращает false
```

<a id="sym-1020610"></a>

## FCurveEditorCopyableCurveKeysObjectTextFactory::ProcessConstructedObject

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1553 · function

```
void FCurveEditorCopyableCurveKeysObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 1553–1558

```
1555 Вызывает check(NewObject)
1557 Вызывает NewCopyBuffers.Add(Cast<UCurveEditorCopyBuffer>(NewObject))
```

<a id="sym-1020611"></a>

## FCurveEditor::MatchLastTangentToFirst

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1564 · function

```
void FCurveEditor::MatchLastTangentToFirst(bool bMatchLastToFirst)
```

AST · строки 1564–1607

```
1566 Объявляет — using namespace UE::CurveEditor;
1568 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), CurveData, ECurveChangeFlags::KeyAttributes), LOCTEXT("MatchTangents", "Match Tangents") );
1573 Объявляет — TArray<FKeyHandle, TInlineAllocator<2>> KeyHandles;
1574 Вызывает KeyHandles.SetNum(2)
1575 Объявляет — TArray<FKeyAttributes, TInlineAllocator<2>> KeyAttributes;
1576 Вызывает KeyAttributes.SetNum(2)
1578 Объявляет — TArray<FKeyHandle> AllKeyHandles;
1579 Перебор — for (const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& Pair : CurveData)
1581   Объявляет — FCurveModel* CurveModel = Pair.Value.Get();
1583   Если (CurveModel)
1586     Вызывает CurveModel->GetAllKeys(AllKeyHandles)
1588     Если (AllKeyHandles.Num() < 2)
1590       Переходит к следующей итерации — continue;
1592     Записывает в KeyHandles[0] значение AllKeyHandles[0]
1593     Записывает в KeyHandles[1] значение AllKeyHandles[AllKeyHandles.Num() - 1]
1595     Вызывает CurveModel->GetKeyAttributes(KeyHandles, KeyAttributes)
1596     Если (bMatchLastToFirst)
1598       Записывает в KeyAttributes[1] значение KeyAttributes[0]
1600     Иначе
1602       Записывает в KeyAttributes[0] значение KeyAttributes[1]
1604     Вызывает CurveModel->SetKeyAttributes(KeyHandles, KeyAttributes)
```

<a id="sym-1020612"></a>

## FCurveEditor::CanPaste

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1609 · function

```
bool FCurveEditor::CanPaste(const FString & TextToImport) const
```

AST · строки 1609–1617

```
1611 Объявляет — FCurveEditorCopyableCurveKeysObjectTextFactory CopyableCurveKeysFactory;
1612 Если (CopyableCurveKeysFactory.CanCreateObjectsFromText(TextToImport))
1614   Возвращает true
1616 Возвращает false
```

<a id="sym-1020613"></a>

## FCurveEditor::ImportCopyBufferFromText

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1619 · function

```
void FCurveEditor::ImportCopyBufferFromText(const FString & TextToImport,TArray<UCurveEditorCopyBuffer * > & ImportedCopyBuffers) const
```

AST · строки 1619–1632

```
1621 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Editor/CurveEditor/Transient"), RF_Transient);
1622 Вызывает TempPackage->AddToRoot()
1625 Объявляет — FCurveEditorCopyableCurveKeysObjectTextFactory Factory;
1626 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
1628 Записывает в ImportedCopyBuffers значение Factory.NewCopyBuffers
1631 Вызывает TempPackage->RemoveFromRoot()
```

<a id="sym-1020614"></a>

## FCurveEditor::GetTargetCurvesForPaste

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1634 · function

```
TSet<FCurveModelID> FCurveEditor::GetTargetCurvesForPaste() const
```

AST · строки 1634–1665

```
1636 Объявляет — TSet<FCurveModelID> TargetCurves;
1638 Объявляет — TArray<FCurveEditorTreeItemID> NodesToSearch;
1641 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
1643   Вызывает TargetCurves.Add(Pair.Key)
1647 Если (TargetCurves.Num() == 0)
1649   Перебор — for (const TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Pair : GetTreeSelection())
1651     Вызывает NodesToSearch.Add(Pair.Key)
1655 Перебор — for (const FCurveEditorTreeItemID& TreeItemID : NodesToSearch)
1657   Объявляет — const FCurveEditorTreeItem& TreeItem = GetTreeItem(TreeItemID);
1658   Перебор — for (const FCurveModelID& CurveModelID : TreeItem.GetCurves())
1660     Вызывает TargetCurves.Add(CurveModelID)
1664 Возвращает TargetCurves
```

<a id="sym-1020615"></a>

## FCurveEditor::CopyBufferCurveToCurveID

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1667 · function

```
bool FCurveEditor::CopyBufferCurveToCurveID(const UCurveEditorCopyableCurveKeys * InSourceCurve,const FCurveModelID InTargetCurve,TOptional<double> InTimeOffset,const bool bInAddToSelection,const bool bInOverwriteRange)
```

AST · строки 1667–1674

```
1669 Объявляет — using namespace UE::CurveEditor;
1670 Возвращает CopyBufferCurveToCurveID(InSourceCurve, InTargetCurve, InTimeOffset, bInOverwriteRange ? ECurveEditorPasteMode::OverwriteRange : ECurveEditorPasteMode::Merge, bInAddToSelection ? ECurveEditorPasteFlags::Default | ECurveEditorPasteFlags::SetSelection : ECurveEditorPasteFlags::Default )
```

<a id="sym-1020616"></a>

## UE::CurveEditor::PasteDetail::RemovePastedKeysInRange

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1678 · function

```
void UE::CurveEditor::PasteDetail::RemovePastedKeysInRange(const UCurveEditorCopyableCurveKeys * InSourceCurve,FCurveModel * InTargetCurveModel,const TOptional<double> & InTimeOffset,double InCurrentTime)
```

AST · строки 1678–1710

```
1683 Объявляет — TArray<FKeyHandle> KeysToRemove;
1684 Объявляет — double MinKeyTime = TNumericLimits<double>::Max();
1685 Объявляет — double MaxKeyTime = TNumericLimits<double>::Lowest();
1686 Цикл — for (int32 Index = 0; Index < InSourceCurve->KeyPositions.Num(); ++Index)
1688   Объявляет — FKeyPosition KeyPosition = InSourceCurve->KeyPositions[Index];
1689   Если (InTimeOffset.IsSet())
1691     Обновляет KeyPosition.InputValue операцией += с InTimeOffset.GetValue()
1693   Если (KeyPosition.InputValue < MinKeyTime)
1695     Записывает в MinKeyTime значение KeyPosition.InputValue
1697   Если (KeyPosition.InputValue > MaxKeyTime)
1699     Записывает в MaxKeyTime значение KeyPosition.InputValue
1704 Если (InSourceCurve->KeyPositions.Num() > 0)
1706   Вызывает InTargetCurveModel->GetKeys(MinKeyTime, MaxKeyTime, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeysToRemove)
1709 Вызывает InTargetCurveModel->RemoveKeys(KeysToRemove, InCurrentTime)
```

<a id="sym-1020617"></a>

## UE::CurveEditor::PasteDetail::FindRelativeKeyPasteInset

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1712 · function

```
double UE::CurveEditor::PasteDetail::FindRelativeKeyPasteInset(const UCurveEditorCopyableCurveKeys * InSourceCurve,FCurveModel * InTargetCurveModel,double InCurrentTime)
```

AST · строки 1712–1745

```
1714 Объявляет — const FKeyPosition* MinElement = Algo::MinElementBy(InSourceCurve->KeyPositions, [](const FKeyPosition& Position) { return Position.InputValue; });
1718 Если (!MinElement)
1721   Возвращает 0.0
1724 Объявляет — TOptional<FKeyHandle> ClosestPrevious, ClosestNext;
1725 Вызывает InTargetCurveModel->GetClosestKeysTo(InCurrentTime, ClosestPrevious, ClosestNext)
1729 Объявляет — double KeyOutputValue;
1730 Если (ClosestPrevious)
1732   Объявляет — FKeyPosition Position{};
1733   Вызывает InTargetCurveModel->GetKeyPositions( TConstArrayView<FKeyHandle>(&ClosestPrevious.GetValue(), 1), TArrayView<FKeyPosition>(&Position, 1) )
1736   Записывает в KeyOutputValue значение Position.OutputValue
1738 Иначе
1740   Вызывает InTargetCurveModel->Evaluate(InCurrentTime, KeyOutputValue)
1744 Возвращает KeyOutputValue - MinElement->OutputValue
```

<a id="sym-1020618"></a>

## UE::CurveEditor::PasteDetail::FindRelativeKeyPasteInset::__anon3199d29d1802

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1715 · function

```
UE::CurveEditor::PasteDetail::FindRelativeKeyPasteInset::__anon3199d29d1802(const FKeyPosition& Position)
```

Лямбда AST · строки 1715–1717

```
1714 Захват лямбды — []
1716 Возвращает Position.InputValue
```

<a id="sym-1020619"></a>

## FCurveEditor::CopyBufferCurveToCurveID

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1748 · function

```
bool FCurveEditor::CopyBufferCurveToCurveID(const UCurveEditorCopyableCurveKeys * InSourceCurve,const FCurveModelID InTargetCurve,TOptional<double> InTimeOffset,UE::CurveEditor::ECurveEditorPasteMode InMode,UE::CurveEditor::ECurveEditorPasteFlags InFlags)
```

AST · строки 1748–1797

```
1753 Объявляет — using namespace UE::CurveEditor;
1755 Объявляет — FCurveModel* TargetCurveModel = FindCurve(InTargetCurve);
1756 Если (!InSourceCurve || !TargetCurveModel)
1758   Возвращает false
1761 Объявляет — double CurrentTime = 0.0;
1762 Если (TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin())
1764   Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1765   Записывает в CurrentTime значение TickResolution.AsSeconds(TimeSliderController->GetScrubPosition())
1769 Объявляет — const double ValueInset = EnumHasAnyFlags(InFlags, ECurveEditorPasteFlags::Relative) ? PasteDetail::FindRelativeKeyPasteInset(InSourceCurve, TargetCurveModel, CurrentTime) : 0.0;
1774 Если (InMode == ECurveEditorPasteMode::OverwriteRange)
1776   Вызывает PasteDetail::RemovePastedKeysInRange(InSourceCurve, TargetCurveModel, InTimeOffset, CurrentTime)
1779 Цикл — for (int32 Index = 0; Index < InSourceCurve->KeyPositions.Num(); ++Index)
1781   Объявляет — FKeyPosition KeyPosition = InSourceCurve->KeyPositions[Index];
1782   Если (InTimeOffset.IsSet())
1784     Обновляет KeyPosition.InputValue операцией += с InTimeOffset.GetValue()
1787   Обновляет KeyPosition.OutputValue операцией += с ValueInset
1789   Объявляет — TOptional<FKeyHandle> KeyHandle = TargetCurveModel->AddKey(KeyPosition, InSourceCurve->KeyAttributes[Index]);
1790   Если (KeyHandle.IsSet() && EnumHasAnyFlags(InFlags, ECurveEditorPasteFlags::SetSelection))
1792     Вызывает Selection.Add(FCurvePointHandle(InTargetCurve, ECurvePointType::Key, KeyHandle.GetValue()))
1796 Возвращает true
```

<a id="sym-1020620"></a>

## FCurveEditor::PasteKeys

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1799 · function

```
void FCurveEditor::PasteKeys(TSet<FCurveModelID> CurveModelIDs,const bool bInOverwriteRange)
```

AST · строки 1799–1807

```
1801 Объявляет — using namespace UE::CurveEditor;
1803 Объявляет — FKeyPasteArgs Args;
1804 Записывает в Args.CurveModelIds значение CurveModelIDs
1805 Записывает в Args.Mode значение bInOverwriteRange ? ECurveEditorPasteMode::OverwriteRange : ECurveEditorPasteMode::Merge
1806 Вызывает PasteKeys(Args)
```

<a id="sym-1020621"></a>

## FCurveEditor::PasteKeys

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 1809 · function

```
void FCurveEditor::PasteKeys(UE::CurveEditor::FKeyPasteArgs InArgs)
```

AST · строки 1809–2034

```
1811 Объявляет — using namespace UE::CurveEditor;
1814 Объявляет — FString TextToImport;
1815 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1817 Объявляет — TArray<UCurveEditorCopyBuffer*> ImportedCopyBuffers;
1818 Вызывает ImportCopyBufferFromText(TextToImport, ImportedCopyBuffers)
1820 Если (ImportedCopyBuffers.Num() == 0)
1822   Завершает вызов без значения
1845 Вызывает ensureMsgf(ImportedCopyBuffers.Num() == 1, TEXT("Multiple copy buffers pasted at one time, only the first one will be used!"))
1846 Объявляет — UCurveEditorCopyBuffer* SourceBuffer = ImportedCopyBuffers[0];
1850 Объявляет — TSet<FCurveModelID> TargetCurves = InArgs.CurveModelIds.Num() > 0 ? InArgs.CurveModelIds : GetTargetCurvesForPaste();
1852 Если (TargetCurves.Num() == 0)
1854   Завершает вызов без значения
1858 Объявляет — TOptional<double> TimeOffset;
1859 Объявляет — bool bApplyOffset = !SourceBuffer->bAbsolutePosition;
1861 Если (bApplyOffset)
1863   Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
1864   Если (TimeSliderController.IsValid())
1866     Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
1868     Записывает в TimeOffset значение TimeSliderController->GetScrubPosition() / TickResolution
1870   Иначе
1872     Записывает в TimeOffset значение SourceBuffer->TimeOffset
1876 Объявляет — const FScopedTransaction Transaction(InArgs.OverrideTransactionName);
1877 Объявляет — const FScopedSelectionChange SelectionChange(SharedThis(this));
1878 Объявляет — const FScopedCurveChange KeyChange(FCurvesSnapshotBuilder(SharedThis(this), TargetCurves, ECurveChangeFlags::KeyData));
1879 Вызывает Selection.Clear()
1882 Объявляет — TArray<TPair<UCurveEditorCopyableCurveKeys*, FCurveModelID>> CopyPairs;
1884 Если (SourceBuffer->Curves.Num() == 1)
1886   Перебор — for (FCurveModelID TargetCurveID : TargetCurves)
1888     Вызывает CopyPairs.Add(TPair<UCurveEditorCopyableCurveKeys*, FCurveModelID>(SourceBuffer->Curves[0], TargetCurveID))
1891 Иначе
1901   Объявляет — bool bUseLongNameForMatches = false;
1902   Перебор — for (const UCurveEditorCopyableCurveKeys* SourceCurveKeys : SourceBuffer->Curves)
1904     Перебор — for (const FCurveModelID& TargetCurveID : TargetCurves)
1906       Объявляет — FCurveModel* TargetCurve = FindCurve(TargetCurveID);
1907       Если (TargetCurve)
1909         Если (SourceCurveKeys->LongIntentionName == TargetCurve->GetLongIntentionName())
1911           Записывает в bUseLongNameForMatches значение true
1912           Выходит из ближайшего цикла или switch — break;
1918     Если (bUseLongNameForMatches)
1920       Выходит из ближайшего цикла или switch — break;
1928   Объявляет — bool bOnlyOneSetOfSourceIntentions = true;
1930   Объявляет — TMap<FString, int32> IntentionUseCounts;
1931   Перебор — for (UCurveEditorCopyableCurveKeys* SourceCurveKeys : SourceBuffer->Curves)
1933     Операция — IntentionUseCounts.FindOrAdd(SourceCurveKeys->IntentionName)++
1936   Перебор — for (TPair<FString, int32>& Pair : IntentionUseCounts)
1938     Если (Pair.Value > 1)
1940       Записывает в bOnlyOneSetOfSourceIntentions значение false
1941       Выходит из ближайшего цикла или switch — break;
1946   Объявляет — TSet<FCurveModelID> CurvesToMatchTo = TargetCurves;
1947   Перебор — for (UCurveEditorCopyableCurveKeys* SourceCurveKeys : SourceBuffer->Curves)
1949     Объявляет — TArray<FCurveModelID> CurvesToRemove;
1950     Перебор — for (const FCurveModelID& TargetCurveID : CurvesToMatchTo)
1952       Объявляет — FCurveModel* TargetCurve = FindCurve(TargetCurveID);
1953       Если (TargetCurve)
1955         Объявляет — const bool bNameMatches = bUseLongNameForMatches ? SourceCurveKeys->LongIntentionName == TargetCurve->GetLongIntentionName() : SourceCurveKeys->IntentionName == TargetCurve->GetIntentionName();
1959         Если (bNameMatches)
1961           Вызывает CopyPairs.Add(TPair<UCurveEditorCopyableCurveKeys*, FCurveModelID>(SourceCurveKeys, TargetCurveID))
1967           Вызывает CurvesToRemove.Add(TargetCurveID)
1977           Объявляет — bool bCopyToMultipleDestCurves = bOnlyOneSetOfSourceIntentions && !bUseLongNameForMatches;
1978           Если (!bCopyToMultipleDestCurves)
1980             Выходит из ближайшего цикла или switch — break;
1986     Перебор — for (FCurveModelID Curve : CurvesToRemove)
1988       Вызывает CurvesToMatchTo.Remove(Curve)
1996   Если (bUseLongNameForMatches && CurvesToMatchTo.Num() > 0)
1998     Перебор — for (UCurveEditorCopyableCurveKeys* SourceCurveKeys : SourceBuffer->Curves)
2000       Объявляет — TArray<FCurveModelID> CurvesToRemove;
2001       Перебор — for (const FCurveModelID& TargetCurveID : CurvesToMatchTo)
2003         Объявляет — FCurveModel* TargetCurve = FindCurve(TargetCurveID);
2004         Если (TargetCurve && SourceCurveKeys->IntentionName == TargetCurve->GetIntentionName())
2006           Вызывает CopyPairs.Add(TPair<UCurveEditorCopyableCurveKeys*, FCurveModelID>(SourceCurveKeys, TargetCurveID))
2007           Вызывает CurvesToRemove.Add(TargetCurveID)
2009           Если (!bOnlyOneSetOfSourceIntentions)
2011             Выходит из ближайшего цикла или switch — break;
2016       Перебор — for (const FCurveModelID& Curve : CurvesToRemove)
2018         Вызывает CurvesToMatchTo.Remove(Curve)
2025 Перебор — for (const TPair<UCurveEditorCopyableCurveKeys*, FCurveModelID>& Pair : CopyPairs)
2027   Вызывает CopyBufferCurveToCurveID(Pair.Key, Pair.Value, TimeOffset, InArgs.Mode, InArgs.Flags)
2030 Если (ShouldAutoFrame())
2032   Вызывает ZoomToFitSelection()
```

<a id="sym-1020622"></a>

## FCurveEditor::DeleteSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2036 · function

```
void FCurveEditor::DeleteSelection()
```

AST · строки 2036–2063

```
2039 Объявляет — using namespace UE::CurveEditor;
2041 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteKeys", "Delete Keys"));
2042 Объявляет — const FScopedSelectionChange SelectionChange(SharedThis(this));
2043 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), ECurveChangeFlags::RemoveKeys).TrackSelectedCurves() );
2047 Объявляет — double CurrentTime = 0.0;
2048 Если (TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin())
2050   Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
2051   Записывает в CurrentTime значение TickResolution.AsSeconds(TimeSliderController->GetScrubPosition())
2054 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
2056   Если (FCurveModel* Curve = FindCurve(Pair.Key))
2058     Вызывает Curve->RemoveKeys(Pair.Value.AsArray(), CurrentTime)
2062 Вызывает Selection.Clear()
```

<a id="sym-1020623"></a>

## FCurveEditor::FlattenSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2065 · function

```
void FCurveEditor::FlattenSelection()
```

AST · строки 2065–2146

```
2067 Объявляет — using namespace UE::CurveEditor;
2069 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), CurveData, ECurveChangeFlags::KeyAttributes), LOCTEXT("FlattenTangents", "Flatten Tangents") );
2074 Объявляет — TArray<FKeyHandle> KeyHandles;
2075 Объявляет — TArray<FKeyAttributes> AllKeyPositions;
2078 Объявляет — TArray<FKeyHandle> KeyHandlesWeighted;
2079 Объявляет — TArray<FKeyAttributes> KeyAttributesWeighted;
2080 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
2082   Если (FCurveModel* Curve = FindCurve(Pair.Key))
2084     Вызывает KeyHandles.Reset(Pair.Value.Num())
2085     Вызывает KeyHandles.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
2087     Вызывает AllKeyPositions.SetNum(KeyHandles.Num())
2088     Вызывает Curve->GetKeyAttributes(KeyHandles, AllKeyPositions)
2090     Вызывает KeyHandlesWeighted.Reset(Pair.Value.Num())
2091     Вызывает KeyHandlesWeighted.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
2093     Вызывает KeyAttributesWeighted.SetNum(KeyHandlesWeighted.Num())
2094     Вызывает Curve->GetKeyAttributes(KeyHandlesWeighted, KeyAttributesWeighted)
2098     Цикл — for (int32 Index = AllKeyPositions.Num()-1 ; Index >= 0; --Index)
2100       Объявляет — FKeyAttributes& Attributes = AllKeyPositions[Index];
2101       Если (Attributes.HasTangentMode() && (Attributes.HasArriveTangent() || Attributes.HasLeaveTangent()))
2103         Вызывает Attributes.SetArriveTangent(0.f).SetLeaveTangent(0.f)
2104         Если (Attributes.GetTangentMode() == RCTM_Auto || Attributes.GetTangentMode() == RCTM_SmartAuto)
2106           Вызывает Attributes.SetTangentMode(RCTM_User)
2109         Если (Attributes.GetTangentWeightMode() == RCTWM_WeightedBoth || Attributes.GetTangentWeightMode() == RCTWM_WeightedArrive || Attributes.GetTangentWeightMode() == RCTWM_WeightedLeave)
2112           Вызывает Attributes.SetTangentWeightMode(RCTWM_WeightedNone)
2113           Объявляет — FKeyAttributes& WeightedAttributes = KeyAttributesWeighted[Index];
2114           Вызывает WeightedAttributes.UnsetArriveTangent()
2115           Вызывает WeightedAttributes.UnsetLeaveTangent()
2116           Вызывает WeightedAttributes.UnsetArriveTangentWeight()
2117           Вызывает WeightedAttributes.UnsetLeaveTangentWeight()
2118           Вызывает WeightedAttributes.SetTangentWeightMode(RCTWM_WeightedBoth)
2121         Иначе
2123           Вызывает KeyAttributesWeighted.RemoveAtSwap(Index, EAllowShrinking::No)
2124           Вызывает KeyHandlesWeighted.RemoveAtSwap(Index, EAllowShrinking::No)
2127       Иначе
2129         Вызывает AllKeyPositions.RemoveAtSwap(Index, EAllowShrinking::No)
2130         Вызывает KeyHandles.RemoveAtSwap(Index, EAllowShrinking::No)
2131         Вызывает KeyAttributesWeighted.RemoveAtSwap(Index, EAllowShrinking::No)
2132         Вызывает KeyHandlesWeighted.RemoveAtSwap(Index, EAllowShrinking::No)
2136     Если (AllKeyPositions.Num() > 0)
2138       Вызывает Curve->SetKeyAttributes(KeyHandles, AllKeyPositions)
2139       Если (KeyAttributesWeighted.Num() > 0)
2141         Вызывает Curve->SetKeyAttributes(KeyHandlesWeighted, KeyAttributesWeighted)
```

<a id="sym-1020624"></a>

## FCurveEditor::StraightenSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2148 · function

```
void FCurveEditor::StraightenSelection()
```

AST · строки 2148–2195

```
2150 Объявляет — using namespace UE::CurveEditor;
2152 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), CurveData, ECurveChangeFlags::KeyAttributes), LOCTEXT("StraightenTangents", "Straighten Tangents") );
2157 Объявляет — TArray<FKeyHandle> KeyHandles;
2158 Объявляет — TArray<FKeyAttributes> AllKeyPositions;
2159 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
2161   Если (FCurveModel* Curve = FindCurve(Pair.Key))
2163     Вызывает KeyHandles.Reset(Pair.Value.Num())
2164     Вызывает KeyHandles.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
2166     Вызывает AllKeyPositions.SetNum(KeyHandles.Num())
2167     Вызывает Curve->GetKeyAttributes(KeyHandles, AllKeyPositions)
2170     Цикл — for (int32 Index = AllKeyPositions.Num()-1 ; Index >= 0; --Index)
2172       Объявляет — FKeyAttributes& Attributes = AllKeyPositions[Index];
2173       Если (Attributes.HasTangentMode() && Attributes.HasArriveTangent() && Attributes.HasLeaveTangent())
2175         Объявляет — float NewTangent = (Attributes.GetLeaveTangent() + Attributes.GetArriveTangent()) * 0.5f;
2176         Вызывает Attributes.SetArriveTangent(NewTangent).SetLeaveTangent(NewTangent)
2177         Если (Attributes.GetTangentMode() == RCTM_Auto || Attributes.GetTangentMode() == RCTM_SmartAuto)
2179           Вызывает Attributes.SetTangentMode(RCTM_User)
2182       Иначе
2184         Вызывает AllKeyPositions.RemoveAtSwap(Index, EAllowShrinking::No)
2185         Вызывает KeyHandles.RemoveAtSwap(Index, EAllowShrinking::No)
2189     Если (AllKeyPositions.Num() > 0)
2191       Вызывает Curve->SetKeyAttributes(KeyHandles, AllKeyPositions)
```

<a id="sym-1020625"></a>

## FCurveEditor::CanFlattenOrStraightenSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2197 · function

```
bool FCurveEditor::CanFlattenOrStraightenSelection() const
```

AST · строки 2197–2200

```
2199 Возвращает Selection.Count() > 0
```

<a id="sym-1020626"></a>

## FCurveEditor::SmartSnapSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2202 · function

```
void FCurveEditor::SmartSnapSelection()
```

AST · строки 2202–2220

```
2204 Объявляет — using namespace UE::CurveEditor;
2205 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SmartSnapKeys", "Smart Snap"));
2206 Объявляет — const FScopedSelectionChange SelectionChange(SharedThis(this));
2207 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), ECurveChangeFlags::MoveKeysAndRemoveStackedKeys).TrackSelectedCurves() );
2211 Объявляет — TMap<FCurveModelID, FKeyHandleSet> OutKeysToSelect;
2212 Вызывает EnumerateSmartSnappableKeys(*this, Selection.GetAll(), OutKeysToSelect, [](const FCurveModelID&, FCurveModel& CurveModel, const FSmartSnapResult& SnapResult) { ApplySmartSnap(CurveModel, SnapResult); })
2219 Вызывает Selection.Replace(OutKeysToSelect)
```

<a id="sym-1020627"></a>

## FCurveEditor::SmartSnapSelection::__anon3199d29d1902

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2214 · function

```
FCurveEditor::SmartSnapSelection::__anon3199d29d1902(const FCurveModelID&, FCurveModel& CurveModel, const FSmartSnapResult& SnapResult)
```

Лямбда AST · строки 2214–2216

```
2213 Захват лямбды — []
2215 Вызывает ApplySmartSnap(CurveModel, SnapResult)
```

<a id="sym-1020628"></a>

## FCurveEditor::CanSmartSnapSelection

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2222 · function

```
bool FCurveEditor::CanSmartSnapSelection() const
```

Возвращает результат UE::CurveEditor::CanSmartSnapSelection с аргументами Selection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2222–2225

```
2224 Возвращает UE::CurveEditor::CanSmartSnapSelection(Selection)
```

<a id="sym-1020629"></a>

## FCurveEditor::UpdateGeometry

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2227 · function

```
void FCurveEditor::UpdateGeometry(const FGeometry & CurrentGeometry)
```

AST · строки 2227–2229

```
2228 Пустое тело функции.
```

<a id="sym-1020630"></a>

## FCurveEditor::SetRandomCurveColorsForSelected

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2231 · function

```
void FCurveEditor::SetRandomCurveColorsForSelected()
```

AST с фрагментами · строки 2231–2262

```
2233 Объявляет — const TArray<FCurveModelID> CurveModelIDs = GetSelectionFromTreeAndKeys().Array();
2234 Если (CurveModelIDs.Num() == 0)
2236   Завершает вызов без значения
2241 Вызывает SuspendBroadcast()
2242 Операция — ON_SCOPE_EXIT{ ResumeBroadcast(); }
2244 Перебор — for (const FCurveModelID& CurveModelID : CurveModelIDs)
2246   Если (FCurveModel* Curve = FindCurve(CurveModelID))
2248     Объявляет — const FLinearColor Color = UCurveEditorSettings::GetNextRandomColor();
2249     Вызывает Curve->SetColor(Color)
2251     Объявляет — UObject* Object = nullptr;
2252     Объявляет — FString Name;
2253     Вызывает Curve->GetCurveColorObjectAndName(&Object, Name)
2254     Если (Object)
2256       Вызывает Settings->SetCustomColor(Object->GetClass(), Name, Color)
2261 Вызывает OnCurveColorsChangedDelegate.Broadcast(CurveModelIDs)
```

<a id="sym-1020631"></a>

## FCurveEditor::SetCurveColorsForSelected

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2264 · function

```
void FCurveEditor::SetCurveColorsForSelected()
```

AST с фрагментами · строки 2264–2306

```
2266 Объявляет — const TArray<FCurveModelID> CurveModelIDs = GetSelectionFromTreeAndKeys().Array();
2267 Если (CurveModelIDs.Num() == 0)
2269   Завершает вызов без значения
2272 Объявляет — FColorPickerArgs PickerArgs;
2273 Записывает в PickerArgs.bUseAlpha значение false
2274 Записывает в PickerArgs.InitialColor значение FindCurve(CurveModelIDs[0])->GetColor()
2275 Вызывает PickerArgs.OnColorCommitted.BindLambda([WeakSelf = AsShared().ToWeakPtr(), CurveModelIDs](FLinearColor NewColor) { if (const TSharedPtr<FCurveEditor> Self = WeakSelf.Pin()) { for (const FCurveModelID& CurveModelID : CurveModelIDs) { if (FCurveModel* Curve = Self->FindCurve(CurveModelID)) { Curve->SetColor(NewColor); UObject* Object = nullptr; FString Name; Curve->GetCurveColorObjectAndName(&Object, Name); if (Object) { Self->Settings->SetCustomColor(Object->GetClass(), Name, NewColor); } } // This causes a redraw Self->OnCurveColorsChangedDelegate.Broadcast(CurveModelIDs); } } })
2302 Вызывает SuspendBroadcast()
2303 Операция — ON_SCOPE_EXIT{ ResumeBroadcast(); }
2305 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1020632"></a>

## FCurveEditor::SetCurveColorsForSelected::__anon3199d29d1a02

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2276 · function

```
FCurveEditor::SetCurveColorsForSelected::__anon3199d29d1a02(FLinearColor NewColor)
```

Лямбда AST · строки 2276–2298

```
2275 Захват лямбды — [WeakSelf = AsShared().ToWeakPtr(), CurveModelIDs]
2277 Если (const TSharedPtr<FCurveEditor> Self = WeakSelf.Pin())
2279   Перебор — for (const FCurveModelID& CurveModelID : CurveModelIDs)
2281     Если (FCurveModel* Curve = Self->FindCurve(CurveModelID))
2283       Вызывает Curve->SetColor(NewColor)
2285       Объявляет — UObject* Object = nullptr;
2286       Объявляет — FString Name;
2287       Вызывает Curve->GetCurveColorObjectAndName(&Object, Name)
2288       Если (Object)
2290         Вызывает Self->Settings->SetCustomColor(Object->GetClass(), Name, NewColor)
2295     Вызывает Self->OnCurveColorsChangedDelegate.Broadcast(CurveModelIDs)
```

<a id="sym-1020633"></a>

## FCurveEditor::IsToolActive

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2308 · function

```
bool FCurveEditor::IsToolActive(const FCurveEditorToolID InToolID) const
```

AST · строки 2308–2316

```
2310 Если (ActiveTool.IsSet())
2312   Возвращает ActiveTool == InToolID
2315 Возвращает false
```

<a id="sym-1020634"></a>

## FCurveEditor::MakeToolActive

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2318 · function

```
void FCurveEditor::MakeToolActive(const FCurveEditorToolID InToolID)
```

AST · строки 2318–2343

```
2320 Если (ActiveTool.IsSet())
2324   Если (ActiveTool == InToolID)
2326     Завершает вызов без значения
2330   Вызывает ToolExtensions[ActiveTool.GetValue()]->OnToolDeactivated()
2333 Вызывает ActiveTool.Reset()
2336 Вызывает OnActiveToolChangedDelegate.Broadcast(InToolID)
2338 Если (InToolID != FCurveEditorToolID::Unset())
2340   Записывает в ActiveTool значение InToolID
2341   Вызывает ToolExtensions[ActiveTool.GetValue()]->OnToolActivated()
```

<a id="sym-1020635"></a>

## FCurveEditor::GetCurrentTool

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2345 · function

```
ICurveEditorToolExtension * FCurveEditor::GetCurrentTool() const
```

AST · строки 2345–2354

```
2347 Если (ActiveTool.IsSet())
2349   Возвращает ToolExtensions[ActiveTool.GetValue()].Get()
2353 Возвращает nullptr
```

<a id="sym-1020636"></a>

## FCurveEditor::GetEditedCurves

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2356 · function

```
TSet<FCurveModelID> FCurveEditor::GetEditedCurves() const
```

AST · строки 2356–2361

```
2358 Объявляет — TArray<FCurveModelID> AllCurves;
2359 Вызывает GetCurves().GenerateKeyArray(AllCurves)
2360 Возвращает TSet<FCurveModelID>(AllCurves)
```

<a id="sym-1020637"></a>

## FCurveEditor::AddBufferedCurves

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2363 · function

```
void FCurveEditor::AddBufferedCurves(const TSet<FCurveModelID> & InCurves)
```

AST с фрагментами · строки 2363–2395

```
2366 Перебор — for (FCurveModelID CurveID : InCurves)
2368   Объявляет — FCurveModel* CurveModel = FindCurve(CurveID);
2369   Вызывает check(CurveModel)
2372   Объявляет — TUniquePtr<IBufferedCurveModel> CurveModelCopy = CurveModel->CreateBufferedCurveCopy();
2373   Если (CurveModelCopy)
2376     Цикл — for (int32 BufferedCurveIndex = 0; BufferedCurveIndex < BufferedCurves.Num(); )
2378       Если (BufferedCurves[BufferedCurveIndex]->GetLongDisplayName() == CurveModel->GetLongDisplayName().ToString())
2380         Вызывает BufferedCurves.RemoveAt(BufferedCurveIndex)
2382       Иначе
2384         Операция — ++BufferedCurveIndex
2388     Вызывает BufferedCurves.Add(MoveTemp(CurveModelCopy))
2390   Иначе
2392     Вызывает UE_LOGF(LogCurveEditor, Warning, "Failed to buffer curve, curve model did not provide a copy.")
```

<a id="sym-1020638"></a>

## FCurveEditor::ApplyBufferedCurveToTarget

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2398 · function

```
void FCurveEditor::ApplyBufferedCurveToTarget(const IBufferedCurveModel * BufferedCurve,FCurveModel * TargetCurve)
```

AST · строки 2398–2423

```
2400 Вызывает check(TargetCurve)
2401 Вызывает check(BufferedCurve)
2403 Объявляет — TArray<FKeyPosition> KeyPositions;
2404 Объявляет — TArray<FKeyAttributes> KeyAttributes;
2405 Вызывает BufferedCurve->GetKeyPositions(KeyPositions)
2406 Вызывает BufferedCurve->GetKeyAttributes(KeyAttributes)
2410 Объявляет — const TArray<FKeyHandle> TargetKeyHandles = TargetCurve->GetAllKeys();
2412 Объявляет — double CurrentTime = 0.0;
2413 Если (TSharedPtr<ITimeSliderController> TimeSliderController = WeakTimeSliderController.Pin())
2415   Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
2416   Записывает в CurrentTime значение TickResolution.AsSeconds(TimeSliderController->GetScrubPosition())
2419 Вызывает TargetCurve->RemoveKeys(TargetKeyHandles, CurrentTime)
2422 Вызывает TargetCurve->AddKeys(KeyPositions, KeyAttributes)
```

<a id="sym-1020639"></a>

## FCurveEditor::ApplyBufferedCurves

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2425 · function

```
bool FCurveEditor::ApplyBufferedCurves(const TSet<FCurveModelID> & InCurvesToApplyTo,const bool bSwapBufferCurves)
```

AST · строки 2425–2613

```
2427 Объявляет — using namespace UE::CurveEditor;
2429 Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(SharedThis(this), InCurvesToApplyTo), bSwapBufferCurves ? LOCTEXT("SwapBufferedCurves", "Swap Buffered Curves") : LOCTEXT("ApplyBufferedCurves", "Apply Buffered Curves") );
2441 Объявляет — int32 NumCurvesMatchedByIntent = 0;
2442 Объявляет — int32 NumCurvesNoMatchedIntent = 0;
2443 Объявляет — bool bFoundAnyMatchedIntent = false;
2445 Объявляет — TMap<FString, int32> IntentMatchIndexes;
2446 Перебор — for (const FCurveModelID& CurveModelID : InCurvesToApplyTo)
2448   Объявляет — FCurveModel* TargetCurve = FindCurve(CurveModelID);
2449   Вызывает check(TargetCurve)
2452   Объявляет — FString TargetIntent = TargetCurve->GetLongDisplayName().ToString();
2453   Если (TargetIntent.IsEmpty())
2456     Операция — NumCurvesNoMatchedIntent++
2457     Переходит к следующей итерации — continue;
2465   Объявляет — int32 BufferedCurveSearchIndexStart = 0;
2466   Объявляет — const int32* PreviouslyFoundIntent = IntentMatchIndexes.Find(TargetIntent);
2467   Если (PreviouslyFoundIntent)
2470     Записывает в BufferedCurveSearchIndexStart значение IntentMatchIndexes[TargetIntent] + 1
2473   Объявляет — int32 MatchedBufferedCurveIndex = -1;
2474   Цикл — for (int32 BufferedCurveIndex = BufferedCurveSearchIndexStart; BufferedCurveIndex < BufferedCurves.Num(); BufferedCurveIndex++)
2476     Если (BufferedCurves[BufferedCurveIndex]->GetLongDisplayName() == TargetIntent)
2478       Записывает в MatchedBufferedCurveIndex значение BufferedCurveIndex
2481       Записывает в IntentMatchIndexes.FindOrAdd(TargetIntent) значение MatchedBufferedCurveIndex
2482       Выходит из ближайшего цикла или switch — break;
2489   Если (IntentMatchIndexes.Find(TargetIntent))
2491     Записывает в MatchedBufferedCurveIndex значение IntentMatchIndexes[TargetIntent]
2495   Если (MatchedBufferedCurveIndex >= 0)
2498     Операция — NumCurvesMatchedByIntent++
2499     Записывает в bFoundAnyMatchedIntent значение true
2501     Объявляет — const IBufferedCurveModel* BufferedCurve = BufferedCurves[MatchedBufferedCurveIndex].Get();
2503     Объявляет — TUniquePtr<IBufferedCurveModel> CurveModelCopy;
2504     Если (bSwapBufferCurves)
2506       Записывает в CurveModelCopy значение TargetCurve->CreateBufferedCurveCopy()
2509     Вызывает ApplyBufferedCurveToTarget(BufferedCurve, TargetCurve)
2511     Если (bSwapBufferCurves)
2513       Записывает в BufferedCurves[MatchedBufferedCurveIndex] значение MoveTemp(CurveModelCopy)
2516   Иначе
2519     Операция — NumCurvesNoMatchedIntent++
2524 Если (bFoundAnyMatchedIntent)
2526   Объявляет — const FText NotificationText = FText::Format(LOCTEXT("MatchedBufferedCurvesByIntent", "Applied {0}/{1} buffered curves to {2}/{3} target curves."), FText::AsNumber(IntentMatchIndexes.Num()), FText::AsNumber(BufferedCurves.Num()), // We used X of Y total buffered curves FText::AsNumber(NumCurvesMatchedByIntent), FText::AsNumber(InCurvesToApplyTo.Num()));
2530   Объявляет — FNotificationInfo Info(NotificationText);
2531   Записывает в Info.ExpireDuration значение 6.f
2532   Записывает в Info.bUseLargeFont значение false
2533   Записывает в Info.bUseSuccessFailIcons значение false
2534   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2536   Если (NumCurvesNoMatchedIntent > 0)
2538     Объявляет — const FText FailedNotificationText = FText::Format(LOCTEXT("NumCurvesNotMatchedByIntent", "Failed to find a buffered curve with the same intent for {0} target curves, skipping..."), FText::AsNumber(NumCurvesNoMatchedIntent));
2541     Объявляет — FNotificationInfo FailInfo(FailedNotificationText);
2542     Записывает в FailInfo.ExpireDuration значение 6.f
2543     Записывает в FailInfo.bUseLargeFont значение false
2544     Записывает в FailInfo.bUseSuccessFailIcons значение true
2545     Вызывает FSlateNotificationManager::Get().AddNotification(FailInfo)
2549   Возвращает true
2556 Если (InCurvesToApplyTo.Num() == BufferedCurves.Num())
2560   Объявляет — TArray<FCurveModelID> CurvesToApplyTo = InCurvesToApplyTo.Array();
2562   Цикл — for (int32 CurveIndex = 0; CurveIndex < InCurvesToApplyTo.Num(); CurveIndex++)
2564     Объявляет — FCurveModel* TargetCurve = FindCurve(CurvesToApplyTo[CurveIndex]);
2566     Объявляет — TUniquePtr<IBufferedCurveModel> CurveModelCopy;
2567     Если (bSwapBufferCurves)
2569       Записывает в CurveModelCopy значение TargetCurve->CreateBufferedCurveCopy()
2572     Вызывает ApplyBufferedCurveToTarget(BufferedCurves[CurveIndex].Get(), TargetCurve)
2574     Если (bSwapBufferCurves)
2576       Записывает в BufferedCurves[CurveIndex] значение MoveTemp(CurveModelCopy)
2580   Объявляет — FText NotificationText;
2581   Если (InCurvesToApplyTo.Num() == 1)
2583     Записывает в NotificationText значение LOCTEXT("MatchedBufferedCurvesBySolo", "Applied buffered curve to target curve with no intention matching.")
2585   Иначе
2587     Записывает в NotificationText значение LOCTEXT("MatchedBufferedCurvesByIndex", "Applied buffered curves with no intention matching. Order not guranteed.")
2590   Объявляет — FNotificationInfo Info(NotificationText);
2591   Записывает в Info.ExpireDuration значение 6.f
2592   Записывает в Info.bUseLargeFont значение false
2593   Записывает в Info.bUseSuccessFailIcons значение false
2594   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2597   Возвращает true
2603 Объявляет — const FText FailedNotificationText = LOCTEXT("NoBufferedCurvesMatched", "Failed to apply buffered curves, apply them one at a time instead.");
2605 Объявляет — FNotificationInfo FailInfo(FailedNotificationText);
2606 Записывает в FailInfo.ExpireDuration значение 6.f
2607 Записывает в FailInfo.bUseLargeFont значение false
2608 Записывает в FailInfo.bUseSuccessFailIcons значение true
2609 Вызывает FSlateNotificationManager::Get().AddNotification(FailInfo)
2612 Возвращает false
```

<a id="sym-1020640"></a>

## FCurveEditor::GetSelectionFromTreeAndKeys

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2615 · function

```
TSet<FCurveModelID> FCurveEditor::GetSelectionFromTreeAndKeys() const
```

AST · строки 2615–2638

```
2617 Объявляет — TSet<FCurveModelID> CurveModelIDs;
2620 Перебор — for (const TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Pair : GetTreeSelection())
2622   Если (Pair.Value == ECurveEditorTreeSelectionState::Explicit)
2624     Объявляет — const FCurveEditorTreeItem& TreeItem = GetTreeItem(Pair.Key);
2625     Перебор — for (const FCurveModelID& CurveModelID : TreeItem.GetCurves())
2627       Вызывает CurveModelIDs.Add(CurveModelID)
2632 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : Selection.GetAll())
2634   Вызывает CurveModelIDs.Add(Pair.Key)
2637 Возвращает CurveModelIDs
```

<a id="sym-1020641"></a>

## FCurveEditor::IsActiveBufferedCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2640 · function

```
bool FCurveEditor::IsActiveBufferedCurve(const TUniquePtr<IBufferedCurveModel> & BufferedCurve) const
```

AST · строки 2640–2655

```
2642 Объявляет — TSet<FCurveModelID> CurveModelIDs = GetSelectionFromTreeAndKeys();
2643 Перебор — for (const FCurveModelID& CurveModelID : CurveModelIDs)
2645   Если (FCurveModel* Curve = FindCurve(CurveModelID))
2647     Если (Curve->GetLongDisplayName().ToString() == BufferedCurve.Get()->GetLongDisplayName())
2649       Возвращает true
2654 Возвращает false
```

<a id="sym-1020642"></a>

## FCurveEditor::PostUndo

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2657 · function

```
void FCurveEditor::PostUndo(bool bSuccess)
```

AST · строки 2657–2663

```
2659 Если (WeakPanel.IsValid())
2661   Вызывает WeakPanel.Pin()->PostUndo()
```

<a id="sym-1020643"></a>

## FCurveEditor::PostRedo

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2665 · function

```
void FCurveEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 2665–2668

```
2667 Вызывает PostUndo(bSuccess)
```

<a id="sym-1020644"></a>

## FCurveEditor::OnCustomColorsChanged

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2670 · function

```
void FCurveEditor::OnCustomColorsChanged()
```

AST · строки 2670–2693

```
2672 Перебор — for (TPair<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : CurveData)
2674   Если (FCurveModel* Curve = CurvePair.Value.Get())
2676     Объявляет — UObject* Object = nullptr;
2677     Объявляет — FString Name;
2678     Вызывает Curve->GetCurveColorObjectAndName(&Object, Name)
2680     Объявляет — TOptional<FLinearColor> Color = Settings->GetCustomColor(Object->GetClass(), Name);
2681     Если (Color.IsSet())
2683       Вызывает Curve->SetColor(Color.GetValue())
2685     Иначе
```

<a id="sym-1020645"></a>

## FCurveEditor::OnAxisSnappingChanged

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2695 · function

```
void FCurveEditor::OnAxisSnappingChanged()
```

AST · строки 2695–2702

```
2697 Объявляет — TSharedPtr<SCurveEditorPanel> Panel = WeakPanel.Pin();
2698 Если (Panel.IsValid())
2700   Вызывает Panel->UpdateAxisSnapping()
```

<a id="sym-1020646"></a>

## FCurveEditor::ResolveCurve

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2704 · function

```
TUniquePtr<FCurveModel> FCurveEditor::ResolveCurve(const FCurveModelID & InCurveID) const
```

AST · строки 2704–2709

```
2706 Возвращает ResolveCurveModelDelegate.IsBound() ? ResolveCurveModelDelegate.Execute(UE::CurveEditor::FCurveModelLookUpArgs(*this, InCurveID)) : nullptr
```

<a id="sym-1020647"></a>

## FCurveEditor::HandleCurveColorChanged

Source/Editor/CurveEditor/Private/CurveEditor.cpp, строка 2711 · function

```
void FCurveEditor::HandleCurveColorChanged(FCurveModelID CurveId)
```

AST · строки 2711–2717

```
2713 Если (IsBroadcasting())
2715   Вызывает OnCurveColorsChangedDelegate.Broadcast(TConstArrayView<FCurveModelID>(&CurveId, 1))
```

<a id="sym-1020648"></a>

## FCurveEditorAxis::HasLabels

Source/Editor/CurveEditor/Private/CurveEditorAxis.cpp, строка 11 · function

```
bool FCurveEditorAxis::HasLabels() const
```

Возвращает результат NumericTypeInterface.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает NumericTypeInterface.IsValid()
```

<a id="sym-1020649"></a>

## FCurveEditorAxis::MakeLabel

Source/Editor/CurveEditor/Private/CurveEditorAxis.cpp, строка 16 · function

```
FText FCurveEditorAxis::MakeLabel(double Value) const
```

AST · строки 16–23

```
18 Если (NumericTypeInterface)
20   Возвращает FText::FromString(NumericTypeInterface->ToString(Value))
22 Возвращает FText()
```

<a id="sym-1020650"></a>

## FCurveEditorAxis::GetGridLines

Source/Editor/CurveEditor/Private/CurveEditorAxis.cpp, строка 25 · function

```
void FCurveEditorAxis::GetGridLines(const FCurveEditor & CurveEditor,const SCurveEditorView & View,FCurveEditorViewAxisID AxisID,TArray<double> & OutMajorGridLines,TArray<double> & OutMinorGridLines,ECurveEditorAxisOrientation Axis) const
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-1020651"></a>

## FLinearCurveEditorAxis::GetGridLines

Source/Editor/CurveEditor/Private/CurveEditorAxis.cpp, строка 30 · function

```
void FLinearCurveEditorAxis::GetGridLines(const FCurveEditor & CurveEditor,const SCurveEditorView & View,FCurveEditorViewAxisID AxisID,TArray<double> & OutMajorGridLines,TArray<double> & OutMinorGridLines,ECurveEditorAxisOrientation Axis) const
```

AST · строки 30–63

```
32 Объявляет — FCurveEditorScreenSpace ViewSpace = View.GetViewSpace();
34 Объявляет — float Size = 1.0;
35 Объявляет — float Min = 0.0;
36 Объявляет — float Max = 1.0;
38 Если (Axis == ECurveEditorAxisOrientation::Horizontal)
40   Объявляет — FCurveEditorScreenSpaceH AxisSpace = View.GetHorizontalAxisSpace(AxisID);
41   Записывает в Size значение AxisSpace.GetPhysicalWidth()
42   Записывает в Min значение AxisSpace.GetInputMin()
43   Записывает в Max значение AxisSpace.GetInputMax()
46   Вызывает CurveEditor::PopulateGridLineValues( ViewSpace.GetPhysicalWidth(), ViewSpace.GetInputMin(), ViewSpace.GetInputMax(), 4, OutMajorGridLines, OutMinorGridLines)
54 Иначе
56   Объявляет — FCurveEditorScreenSpaceV AxisSpace = View.GetVerticalAxisSpace(AxisID);
57   Записывает в Size значение ViewSpace.GetPhysicalHeight()
58   Записывает в Min значение ViewSpace.GetOutputMin()
59   Записывает в Max значение ViewSpace.GetOutputMax()
62 Вызывает CurveEditor::PopulateGridLineValues(Size, Min, Max, 4, OutMajorGridLines, OutMinorGridLines)
```

<a id="sym-1020652"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/CurveEditor/Private/CurveEditorCommands.cpp, строка 12 · function

```
UE_DEFINE_TCOMMANDS(FCurveEditorCommands)
```

Границы Ctags · строки 12–131

```
16 Вызывает UI_COMMAND(ZoomToFitHorizontal, "Fit Horizontal", "Zoom to Fit - Horizontal", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(ZoomToFitVertical, "Fit Vertical", "Zoom to Fit - Vertical", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ZoomToFit, "Fit", "Zoom to Fit", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
19 Вызывает UI_COMMAND(ZoomToFitAll, "FitAll", "Zoom to Fit All", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(ToggleInputSnapping, "Input Snapping", "Toggle Time Snapping", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает UI_COMMAND(ToggleOutputSnapping, "Output Snapping", "Toggle Value Snapping", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(FlipCurveHorizontal, "Flip Curve Horizontal", "Flip curve horizontally", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(FlipCurveVertical, "Flip Curve Vertical", "Flip curve vertically", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ToggleExpandCollapseNodes, "Expand/Collapse Nodes", "Toggle expand or collapse selected nodes", EUserInterfaceActionType::Button, FInputChord(EKeys::V) )
28 Вызывает UI_COMMAND(ToggleExpandCollapseNodesAndDescendants, "Expand/Collapse Nodes and Descendants", "Toggle expand or collapse selected nodes and descendants", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::V) )
29 Вызывает UI_COMMAND(ExpandAllNodes, "Expand All Nodes", "Expand all nodes in the curve editor", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(CollapseAllNodes, "Collapse All Nodes", "Collapse all nodes in the curve editor", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(SortAllNodes, "Sort Nodes", "Sort all nodes in the curve editor", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(InterpolationConstant, "Constant", "Constant interpolation", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Five))
34 Вызывает UI_COMMAND(InterpolationLinear, "Linear", "Linear interpolation", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Four))
35 Вызывает UI_COMMAND(InterpolationCubicSmartAuto, "Smart Auto", "Cubic interpolation - Smart Automatic tangents", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Zero))
36 Вызывает UI_COMMAND(InterpolationCubicAuto, "Auto", "Cubic interpolation - Automatic tangents", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::One))
37 Вызывает UI_COMMAND(InterpolationCubicUser, "User", "Cubic interpolation - User flat tangents", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Two))
38 Вызывает UI_COMMAND(InterpolationCubicBreak, "Break", "Cubic interpolation - User broken tangents", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Three))
39 Вызывает UI_COMMAND(InterpolationToggleWeighted, "Weighted Tangents", "Toggle weighted tangents for cubic interpolation modes. Only supported on some curve types", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::W))
41 Вызывает UI_COMMAND(FlattenTangents, "Flatten", "Flatten Tangents", EUserInterfaceActionType::Button, FInputChord(EKeys::Six))
42 Вызывает UI_COMMAND(StraightenTangents, "Straighten", "Straighten Tangents", EUserInterfaceActionType::Button, FInputChord())
44 Вызывает UI_COMMAND(SmartSnapKeys, "Smart Snap", "Snaps selected keys to the closest whole frame.\nThe key is placed where the curve intersects with the frame (imagine vertical line going down from the frame).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::H))
46 Вызывает UI_COMMAND(MatchLastTangentToFirst, "Match Last Tangent To First", "Match last keys tangents to the first keys tangents", EUserInterfaceActionType::Button, FInputChord())
47 Вызывает UI_COMMAND(MatchFirstTangentToLast, "Match First Tangent To Last", "Match first keys tangents to the last keys tangents", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(BakeCurve, "Bake", "Bake curve", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(ReduceCurve, "Reduce", "Reduce curve", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(SetPreInfinityExtrapCycle, "Cycle", "Cycle creates a repeating cycle from the first to last key, effectively modulating the input time. This can create jumps if the terminus values are not the same value.", EUserInterfaceActionType::RadioButton, FInputChord())
54 Вызывает UI_COMMAND(SetPreInfinityExtrapCycleWithOffset, "Cycle with Offset", "Creates a repeating cycle where the value is added to the last value of the previous Cycle. This will avoid jumps but will cause drift over time if there's a net change in value.", EUserInterfaceActionType::RadioButton, FInputChord())
55 Вызывает UI_COMMAND(SetPreInfinityExtrapOscillate, "Oscillate (Ping Pong)", "Creates a repeating cycle which ping pongs and will play from beginning to end, then end to beginning.", EUserInterfaceActionType::RadioButton, FInputChord())
56 Вызывает UI_COMMAND(SetPreInfinityExtrapLinear, "Linear", "Linearly interpolates based on the in tangent of the first key.", EUserInterfaceActionType::RadioButton, FInputChord())
57 Вызывает UI_COMMAND(SetPreInfinityExtrapConstant, "Constant", "Extrapolation will always return the value of the first key.", EUserInterfaceActionType::RadioButton, FInputChord())
59 Вызывает UI_COMMAND(SetPostInfinityExtrapCycle, "Cycle", "Cycle creates a repeating cycle from the first to last key, effectively modulating the input time. This can create jumps if the terminus values are not the same value", EUserInterfaceActionType::RadioButton, FInputChord())
60 Вызывает UI_COMMAND(SetPostInfinityExtrapCycleWithOffset, "Cycle with Offset", "Creates a repeating cycle where the value is added to the last value of the previous Cycle. This will avoid jumps but will cause drift over time if there's a net change in value.", EUserInterfaceActionType::RadioButton, FInputChord())
61 Вызывает UI_COMMAND(SetPostInfinityExtrapOscillate, "Oscillate (Ping Pong)", "Creates a repeating cycle which ping pongs and will play from beginning to end, then end to beginning.", EUserInterfaceActionType::RadioButton, FInputChord())
62 Вызывает UI_COMMAND(SetPostInfinityExtrapLinear, "Linear", "Linearly interpolates based on the in tangent of the last key.", EUserInterfaceActionType::RadioButton, FInputChord())
63 Вызывает UI_COMMAND(SetPostInfinityExtrapConstant, "Constant", "Extrapolation will always return the value of the last key.", EUserInterfaceActionType::RadioButton, FInputChord())
67 Вызывает UI_COMMAND(SetAllTangentsVisibility, "All Tangents", "Show all tangents in the curve editor.", EUserInterfaceActionType::RadioButton, FInputChord())
68 Вызывает UI_COMMAND(SetUserTangentsVisibility, "User Tangents", "Show tangents that are user edited, i.e. set to user or break should be visible.", EUserInterfaceActionType::RadioButton, FInputChord())
69 Вызывает UI_COMMAND(SetSelectedKeysTangentVisibility, "Selected Keys", "Show tangents for selected keys in the curve editor.", EUserInterfaceActionType::RadioButton, FInputChord())
70 Вызывает UI_COMMAND(SetNoTangentsVisibility, "No Tangents", "Show no tangents in the curve editor.", EUserInterfaceActionType::RadioButton, FInputChord())
72 Вызывает UI_COMMAND(ToggleAutoFrameCurveEditor, "Auto Frame Curves", "Auto frame curves when they are selected.", EUserInterfaceActionType::ToggleButton, FInputChord() )
73 Вызывает UI_COMMAND(ToggleSnapTimeToSelection, "Snap Time to Selection", "Snap the current time to the first selected key time.", EUserInterfaceActionType::ToggleButton, FInputChord() )
74 Вызывает UI_COMMAND(ToggleShowBufferedCurves, "Buffered Curves", "Show buffered curves for the selected curves.", EUserInterfaceActionType::ToggleButton, FInputChord() )
75 Вызывает UI_COMMAND(ToggleShowCurveEditorCurveToolTips, "Curve Tool Tips", "Show a tool tip with name and values when hovering over a curve.", EUserInterfaceActionType::ToggleButton, FInputChord() )
76 Вызывает UI_COMMAND(ToggleShowTransportControls, "Transport Controls", "Show transport controls (only used if the transport controls are not popped out)", EUserInterfaceActionType::ToggleButton, FInputChord())
77 Вызывает UI_COMMAND(ToggleShowBars, "Bars", "Show Bars like Constraints and Spaces", EUserInterfaceActionType::ToggleButton, FInputChord())
78 Вызывает UI_COMMAND(ToggleShowValueIndicatorLines, "Value Indicators", "Show horizontal, dotted lines on the selected min & max valued key handles", EUserInterfaceActionType::ToggleButton, FInputChord())
80 Вызывает UI_COMMAND(AddKeyHovered, "Add Key", "Add a new key to this curve at the current position.", EUserInterfaceActionType::Button, FInputChord() )
81 Вызывает UI_COMMAND(PasteKeysHovered, "Paste", "Pastes the keys from the clipboard overwriting any key in destination track between the first and last pasted keys (default)", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::V))
82 Вызывает UI_COMMAND(PasteAndMerge, "Paste & Merge", "Pastes the keys from the clipboard over the keys in the graph.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::V))
83 Вызывает UI_COMMAND(PasteRelative, "Paste Relative", "Pastes the keys from the clipboard and aligns them to the nearest key to the left of the scrubber.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::V))
85 Вызывает UI_COMMAND(AddKeyToAllCurves, "Add Key", "Add a new key to all curves at the current time.", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter) )
86 Вызывает UI_COMMAND(AddKeyToSelectedCurves, "Add Key to Selected Curves", "Add a new key to all curves that have selected keys at the current time.", EUserInterfaceActionType::Button, FInputChord())
87 Вызывает UI_COMMAND(ResetKeysToDefaultValues, "Reset to Default", "Reset selected keys to their default value", EUserInterfaceActionType::Button, FInputChord())
90 Вызывает UI_COMMAND(SetRandomCurveColorsForSelected, "Set Random Curve Colors", "Set random colors on the selected curves. Note they are stored in the Level Sequence Actor Editor Preferences.", EUserInterfaceActionType::Button, FInputChord())
91 Вызывает UI_COMMAND(SetCurveColorsForSelected, "Set Curve Color For Selected", "Set the chosen color on the selected curves. Note they are stored in the Level Sequence Actor Editor Preferences.", EUserInterfaceActionType::Button, FInputChord())
94 Вызывает UI_COMMAND(SetViewModeAbsolute, "Absolute View Mode", "Absolute view displays all curves overlapping with the Y axis proportionally scaled.", EUserInterfaceActionType::RadioButton, FInputChord())
95 Вызывает UI_COMMAND(SetViewModeStacked, "Stacked View Mode", "Stacked view displays each curve in its own graph with the Y axis normalized [-1, 1].", EUserInterfaceActionType::RadioButton, FInputChord())
96 Вызывает UI_COMMAND(SetViewModeNormalized, "Normalized View Mode", "Normalized view displays all curves overlapping with the Y axis normalized [-1, 1].", EUserInterfaceActionType::RadioButton, FInputChord())
99 Вызывает UI_COMMAND(DeactivateCurrentTool, "Selection", "Deactivates the current tool and returns to just supporting selection.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Q))
102 Вызывает UI_COMMAND(OpenUserImplementableFilterWindow, "Filter...", "Opens a window which lets you choose from user implementable filter classes with advanced settings.", EUserInterfaceActionType::Button, FInputChord())
104 Вызывает UI_COMMAND(SelectAllKeys, "Select All Keys", "Select all keys.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
106 Вызывает UI_COMMAND(DeselectAllKeys, "Deselect All Keys", "Clears your current key selection.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::D))
108 Вызывает UI_COMMAND(SelectForward, "Select All Keys Forward", "Select all keys forward from the current time", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::RightBracket))
109 Вызывает UI_COMMAND(SelectBackward, "Select All Keys Backward", "Select all keys backward from the current time", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::LeftBracket))
111 Вызывает UI_COMMAND(SelectNone, "Select None", "Select none", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
112 Вызывает UI_COMMAND(InvertSelection, "Invert Selection", "Invert the selection of keys on curves with selected keys.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::I))
116 Вызывает UI_COMMAND(BufferVisibleCurves, "Buffer Curves", "Stores a copy of the selected curves which can be applied back onto themselves.", EUserInterfaceActionType::Button, FInputChord())
117 Вызывает UI_COMMAND(SwapBufferedCurves, "Swap Buffered Curves", "Applies the buffered curves to the curves they were stored from and stores the current curves to the buffer.", EUserInterfaceActionType::Button, FInputChord())
118 Вызывает UI_COMMAND(ApplyBufferedCurves, "Apply Buffered Curves", "Applies the buffered curves to the curves they were stored from.", EUserInterfaceActionType::Button, FInputChord())
121 Вызывает UI_COMMAND(SetAxisSnappingNone, "Both", "Disable axis snapping and allow movement on both the X and Y directions.", EUserInterfaceActionType::Button, FInputChord())
122 Вызывает UI_COMMAND(SetAxisSnappingHorizontal, "X Only", "Snap transform tool axis movement to X direction.", EUserInterfaceActionType::Button, FInputChord())
123 Вызывает UI_COMMAND(SetAxisSnappingVertical, "Y Only", "Snap transform tool axis movement to Y direction.", EUserInterfaceActionType::Button, FInputChord())
126 Вызывает UI_COMMAND(TranslateSelectedKeysLeft, "Translate Selected Keys Left", "Translate selected keys one frame to the left", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Left))
127 Вызывает UI_COMMAND(TranslateSelectedKeysRight, "Translate Selected Keys Right", "Translate selected keys one frame to the right", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Right))
130 Вызывает UI_COMMAND(ScrubTime, "Scrub Time", "Scrub mouse left and right to change time", EUserInterfaceActionType::Button, FInputChord(EKeys::B))
```

<a id="sym-1020653"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::FContextMenuBuilder

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 49 · function

```
UE::CurveEditor::ContextDetail::FContextMenuBuilder::FContextMenuBuilder(TSharedRef<FCurveEditor> CurveEditor,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurveID)
```

AST · строки 49–69

```
50 Инициализирует — : CurveEditor(CurveEditor) , ClickedPoint(ClickedPoint) , HoveredCurveID(HoveredCurveID)
54 Перебор — for (const TUniquePtr<IBufferedCurveModel>& BufferedCurve : CurveEditor->GetBufferedCurves())
56   Если (CurveEditor->IsActiveBufferedCurve(BufferedCurve))
58     Операция — ++NumBufferedCurves
62 Записывает в BufferedCurvesText значение FText::Format(LOCTEXT("BufferCurvesContextMenu", "Buffer {0} Curves"), NumActiveCurves)
63 Записывает в SwapBufferedCurvesText значение FText::Format( LOCTEXT("SwapBufferedCurvesContextMenu", "Swap {0} Buffered Curves onto {1} Selected Curves"), NumBufferedCurves, NumActiveCurves )
66 Записывает в ApplyBufferedCurvesText значение FText::Format( LOCTEXT("ApplyBufferedCurvesContextMenu", "Apply {0} Buffered Curves onto {1} Selected Curves"), NumBufferedCurves, NumActiveCurves )
```

<a id="sym-1020654"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::Build

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 71 · function

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::Build(FMenuBuilder & MenuBuilder)
```

AST · строки 71–108

```
77 Объявляет — const bool bBuildKeyMenu = NumSelectedKeys > 0 && (!HoveredCurveID.IsSet() || ClickedPoint.IsSet());
78 Если (bBuildKeyMenu)
80   Вызывает BuildKeyMenu(MenuBuilder)
82 Иначе
85   Объявляет — bool bIsReadOnly = true;
86   Объявляет — TSet<FCurveModelID> CurvesToAddTo;
87   Перебор — for(const FCurveModelID& CurveModelID : CurveEditor->GetEditedCurves())
89     Если (const FCurveModel* CurveModel = CurveEditor->FindCurve(CurveModelID))
91       Если (!CurveModel->IsReadOnly())
93         Записывает в bIsReadOnly значение false
94         Выходит из ближайшего цикла или switch — break;
99   Если (HoveredCurve)
101     Вызывает BuildHoveredCurve(MenuBuilder, bIsReadOnly)
103   Иначе
105     Вызывает BuildBackgroundMenu(MenuBuilder, bIsReadOnly)
```

<a id="sym-1020655"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildKeyMenu

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 113 · prototype

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildKeyMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020660)

Комментарий исходника

```
Content when clicking a key
```

<a id="sym-1020656"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendTangentTypes

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 115 · prototype

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendTangentTypes(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020661)

Комментарий исходника

```
Adds commands for changing key types
```

<a id="sym-1020657"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 118 · prototype

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve(FMenuBuilder & MenuBuilder,bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020662)

Комментарий исходника

```
Content when clicking a curve
```

<a id="sym-1020658"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildBackgroundMenu

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 120 · prototype

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildBackgroundMenu(FMenuBuilder & MenuBuilder,bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020665)

Комментарий исходника

```
Content when clicking into the background
```

<a id="sym-1020659"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendSharedItems

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 123 · prototype

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendSharedItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020666)

Комментарий исходника

```
Appends items that are shared in all menu types (key, curve, and background).
```

<a id="sym-1020660"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildKeyMenu

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 126 · function

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildKeyMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 126–177

```
128 Вызывает MenuBuilder.BeginSection("CurveEditorKeySection", FText::Format(LOCTEXT("CurveEditorKeySection", "{0} Selected {0}|plural(one=Key,other=Keys)"), NumSelectedKeys))
130 Объявляет — bool bIsReadOnly = false;
131 Если (HoveredCurve)
133   Записывает в bIsReadOnly значение HoveredCurve->IsReadOnly()
135 Иначе
137   Если (ClickedPoint.IsSet())
139     Если (FCurveModel* ClickedPointCurve = CurveEditor->FindCurve(ClickedPoint->CurveID))
141       Записывает в bIsReadOnly значение ClickedPointCurve->IsReadOnly()
146 Если (!bIsReadOnly)
149   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
150   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
151   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().PasteAndMerge)
152   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().PasteRelative)
153   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
154   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
156   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().FlattenTangents)
157   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().StraightenTangents)
158   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SmartSnapKeys)
160   Вызывает MenuBuilder.AddMenuSeparator()
161   Вызывает AppendTangentTypes(MenuBuilder)
162   Вызывает MenuBuilder.AddMenuSeparator()
166 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().BufferVisibleCurves, NAME_None, BufferedCurvesText)
167 Если (!bIsReadOnly)
169   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SwapBufferedCurves, NAME_None, SwapBufferedCurvesText)
170   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ApplyBufferedCurves, NAME_None, ApplyBufferedCurvesText)
172 Вызывает MenuBuilder.AddSeparator()
174 Вызывает AppendSharedItems(MenuBuilder)
176 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1020661"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendTangentTypes

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 179 · function

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendTangentTypes(FMenuBuilder & MenuBuilder)
```

AST · строки 179–210

```
181 Объявляет — int32 SupportedTangentTypes = CurveEditor->GetSupportedTangentTypes();
182 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicSmartAuto)
184   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicSmartAuto)
185 Операция — ;
186 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicAuto)
188   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicAuto)
189 Операция — ;
190 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicUser)
192   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicUser)
194 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicBreak)
196   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicBreak)
198 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationLinear)
200   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationLinear)
202 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationConstant)
204   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationConstant)
206 Если (SupportedTangentTypes & (int32)ECurveEditorTangentTypes::InterpolationCubicWeighted)
208   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationToggleWeighted)
```

<a id="sym-1020662"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 212 · function

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve(FMenuBuilder & MenuBuilder,bool bIsReadOnly)
```

AST · строки 212–261

```
214 Вызывает MenuBuilder.BeginSection("CurveEditorCurveSection", FText::Format(LOCTEXT("CurveNameFormat", "Curve '{0}'"), HoveredCurve->GetLongDisplayName()))
217 Если (!HoveredCurve->IsReadOnly())
219   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().AddKeyHovered)
220   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().PasteKeysHovered)
222   Вызывает MenuBuilder.AddMenuSeparator()
224   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("PreInfinityText", "Pre-Infinity"), FText(), FNewMenuDelegate::CreateLambda( [](FMenuBuilder& SubMenu) { SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapCycle); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapLinear); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapConstant); }) )
235   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("PostInfinityText", "Post-Infinity"), FText(), FNewMenuDelegate::CreateLambda( [](FMenuBuilder& SubMenu) { SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapCycle); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapLinear); SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapConstant); }) )
246   Вызывает MenuBuilder.AddMenuSeparator()
249   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().BufferVisibleCurves, NAME_None, BufferedCurvesText)
250   Если (!bIsReadOnly)
252     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SwapBufferedCurves, NAME_None, SwapBufferedCurvesText)
253     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ApplyBufferedCurves, NAME_None, ApplyBufferedCurvesText)
255   Вызывает MenuBuilder.AddSeparator()
258 Вызывает AppendSharedItems(MenuBuilder)
260 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1020663"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve::__anon1b2a41570102

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 226 · function

```
UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve::__anon1b2a41570102(FMenuBuilder& SubMenu)
```

Лямбда AST · строки 226–232

```
225 Захват лямбды — []
227 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapCycle)
228 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset)
229 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate)
230 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapLinear)
231 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPreInfinityExtrapConstant)
```

<a id="sym-1020664"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve::__anon1b2a41570202

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 237 · function

```
UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildHoveredCurve::__anon1b2a41570202(FMenuBuilder& SubMenu)
```

Лямбда AST · строки 237–243

```
236 Захват лямбды — []
238 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapCycle)
239 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset)
240 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate)
241 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapLinear)
242 Вызывает SubMenu.AddMenuEntry(FCurveEditorCommands::Get().SetPostInfinityExtrapConstant)
```

<a id="sym-1020665"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildBackgroundMenu

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 263 · function

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::BuildBackgroundMenu(FMenuBuilder & MenuBuilder,bool bIsReadOnly)
```

AST · строки 263–287

```
265 Вызывает MenuBuilder.BeginSection("CurveEditorAllCurveSections", LOCTEXT("CurveEditorAllCurveSections", "All Curves"))
267 Если (!bIsReadOnly)
270   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().AddKeyToAllCurves)
272   Вызывает MenuBuilder.AddSeparator()
275   Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().BufferVisibleCurves, NAME_None, BufferedCurvesText)
276   Если (!bIsReadOnly)
278     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SwapBufferedCurves, NAME_None, SwapBufferedCurvesText)
279     Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ApplyBufferedCurves, NAME_None, ApplyBufferedCurvesText)
281   Вызывает MenuBuilder.AddSeparator()
284 Вызывает AppendSharedItems(MenuBuilder)
286 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1020666"></a>

## UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendSharedItems

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 289 · function

```
void UE::CurveEditor::ContextDetail::FContextMenuBuilder::AppendSharedItems(FMenuBuilder & MenuBuilder)
```

AST · строки 289–300

```
292 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().SelectAllKeys)
295 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().OpenUserImplementableFilterWindow)
296 Вызывает CurveEditor->GetToolbarPromotedFilters()->AppendToBuilder(MenuBuilder)
299 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().ZoomToFit)
```

<a id="sym-1020667"></a>

## FCurveEditorContextMenu::BuildMenu

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.cpp, строка 303 · function

```
void FCurveEditorContextMenu::BuildMenu(FMenuBuilder & MenuBuilder,TSharedRef<FCurveEditor> CurveEditor,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurveID)
```

AST · строки 303–307

```
305 Объявляет — UE::CurveEditor::ContextDetail::FContextMenuBuilder Builder(CurveEditor, ClickedPoint, HoveredCurveID);
306 Вызывает Builder.Build(MenuBuilder)
```

<a id="sym-1020668"></a>

## FCurveEditorContextMenu::BuildMenu

Source/Editor/CurveEditor/Private/CurveEditorContextMenu.h, строка 15 · prototype

```
void FCurveEditorContextMenu::BuildMenu(FMenuBuilder & MenuBuilder,TSharedRef<FCurveEditor> CurveEditor,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurve)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020667)

<a id="sym-1020669"></a>

## UE::CurveEditor::FCurveDrawParamsCache::Invalidate

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 22 · function

```
void UE::CurveEditor::FCurveDrawParamsCache::Invalidate(const TSharedRef<SCurveEditorView> & CurveEditorView,TConstArrayView<FCurveModelID> ModelIDs)
```

AST · строки 22–30

```
24 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCurveDrawParamsCache::Invalidate)
26 Записывает в WeakCurveEditor значение CurveEditorView->GetCurveEditor()
28 Вызывает UpdateCurveCacheFlags(CurveEditorView)
29 Вызывает DrawCurves(CurveEditorView, ModelIDs)
```

<a id="sym-1020670"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateAllCurveDrawParamSynchonous

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 32 · function

```
void UE::CurveEditor::FCurveDrawParamsCache::UpdateAllCurveDrawParamSynchonous(const TSharedRef<SCurveEditorView> & CurveEditorView,const TArray<FCurveModelID> & CurveModelIDs,TArray<FCurveDrawParams> & OutParams)
```

AST · строки 32–52

```
34 Если (!WeakCurveEditor.IsValid())
36   Завершает вызов без значения
38 Объявляет — const TSharedRef<FCurveEditor> CurveEditor = WeakCurveEditor.Pin().ToSharedRef();
40 Вызывает CachedDrawParams.Reset(CurveModelIDs.Num())
41 Перебор — for (const FCurveModelID& CurveModelID : CurveModelIDs)
43   Если (FCurveModel* CurveModel = CurveEditor->FindCurve(CurveModelID))
45     Объявляет — const FCurveEditorScreenSpace ScreenSpace = CurveEditorView->GetCurveSpace(CurveModelID);
47     Объявляет — FCurveDrawParams NewDrawParams(CurveModelID);
48     Вызывает UpdateCurveDrawParamsSynchonous(ScreenSpace, CurveModel, CurveModelID, NewDrawParams)
49     Вызывает OutParams.Add(NewDrawParams)
```

<a id="sym-1020671"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParamsSynchonous

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 54 · function

```
void UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParamsSynchonous(const FCurveEditorScreenSpace & CurveSpace,FCurveModel * CurveModel,const FCurveModelID & ModelID,FCurveDrawParams & OutParams)
```

AST · строки 54–205

```
56 Если (!WeakCurveEditor.IsValid())
58   Завершает вызов без значения
60 Объявляет — const TSharedRef<FCurveEditor> CurveEditor = WeakCurveEditor.Pin().ToSharedRef();
62 Объявляет — const double InputMin = CurveSpace.GetInputMin();
63 Объявляет — const double InputMax = CurveSpace.GetInputMax();
65 Объявляет — const double DisplayRatio = (CurveSpace.PixelsPerOutput() / CurveSpace.PixelsPerInput());
67 Объявляет — const FKeyHandleSet* SelectedKeys = CurveEditor->GetSelection().GetAll().Find(ModelID);
70 Записывает в OutParams.Color значение CurveModel->GetColor()
71 Записывает в OutParams.Thickness значение CurveModel->GetThickness()
72 Записывает в OutParams.DashLengthPx значение CurveModel->GetDashLength()
73 Записывает в OutParams.bKeyDrawEnabled значение CurveModel->IsKeyDrawEnabled()
78 Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::ArriveTangent, FKeyHandle::Invalid(), OutParams.ArriveTangentDrawInfo)
79 Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::LeaveTangent, FKeyHandle::Invalid(), OutParams.LeaveTangentDrawInfo)
82 Объявляет — TArray<TTuple<double, double>> InterpolatingPoints;
84 Вызывает CurveModel->DrawCurve(*CurveEditor, CurveSpace, InterpolatingPoints)
85 Вызывает OutParams.InterpolatingPoints.Reset(InterpolatingPoints.Num())
88 Объявляет — double InputOffset = CurveModel->GetInputDisplayOffset();
91 Перебор — for (const TTuple<double, double>& Point : InterpolatingPoints)
93   Вызывает OutParams.InterpolatingPoints.Add( FVector2D( CurveSpace.SecondsToScreen(Point.Get<0>() + InputOffset), CurveSpace.ValueToScreen(Point.Get<1>()) ) )
101 Объявляет — TArray<FKeyHandle> VisibleKeys;
102 Вызывает CurveModel->GetKeys(InputMin, InputMax, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), VisibleKeys)
105 Вызывает OutParams.Points.Reset(VisibleKeys.Num())
107 Если (VisibleKeys.Num())
109   Объявляет — const ECurveEditorTangentVisibility TangentVisibility = CurveEditor->GetSettings()->GetTangentVisibility();
111   Объявляет — TArray<FKeyPosition> AllKeyPositions;
112   Объявляет — TArray<FKeyAttributes> AllKeyAttributes;
114   Вызывает AllKeyPositions.SetNum(VisibleKeys.Num())
115   Вызывает AllKeyAttributes.SetNum(VisibleKeys.Num())
117   Вызывает CurveModel->GetKeyPositions(VisibleKeys, AllKeyPositions)
118   Вызывает CurveModel->GetKeyAttributes(VisibleKeys, AllKeyAttributes)
119   Цикл — for (int32 Index = 0; Index < VisibleKeys.Num(); ++Index)
121     Объявляет — const FKeyHandle KeyHandle = VisibleKeys[Index];
122     Объявляет — const FKeyPosition& KeyPosition = AllKeyPositions[Index];
123     Объявляет — const FKeyAttributes& Attributes = AllKeyAttributes[Index];
125     Операция — static_assert(static_cast<int32>(ECurveEditorTangentVisibility::Num) == 4, "Update drawing algorithm");
126     Объявляет — const bool bShowTangents = TangentVisibility == ECurveEditorTangentVisibility::AllTangents || (TangentVisibility == ECurveEditorTangentVisibility::SelectedKeys && SelectedKeys && (SelectedKeys->Contains(VisibleKeys[Index], ECurvePointType::Any))) || (TangentVisibility == ECurveEditorTangentVisibility::UserTangents && Attributes.HasTangentMode() && (Attributes.GetTangentMode() == RCTM_User || Attributes.GetTangentMode() == RCTM_Break)) ;
133     Объявляет — const double TimeScreenPos = CurveSpace.SecondsToScreen(KeyPosition.InputValue + InputOffset);
134     Объявляет — const double ValueScreenPos = CurveSpace.ValueToScreen(KeyPosition.OutputValue);
137     Объявляет — FCurvePointInfo Key(KeyHandle);
138     Записывает в Key.ScreenPosition значение FVector2D(TimeScreenPos, ValueScreenPos)
139     Записывает в Key.LayerBias значение 2
142     Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::Key, KeyHandle, /*Out*/ Key.DrawInfo)
143     Вызывает OutParams.Points.Add(Key)
145     Если (bShowTangents && Attributes.HasArriveTangent())
147       Объявляет — float ArriveTangent = Attributes.GetArriveTangent();
149       Объявляет — FCurvePointInfo ArriveTangentPoint(KeyHandle);
150       Записывает в ArriveTangentPoint.Type значение ECurvePointType::ArriveTangent
153       Если (Attributes.HasTangentWeightMode() && Attributes.HasArriveTangentWeight() && (Attributes.GetTangentWeightMode() == RCTWM_WeightedBoth || Attributes.GetTangentWeightMode() == RCTWM_WeightedArrive))
156         Объявляет — FVector2D TangentOffset = ::CurveEditor::ComputeScreenSpaceTangentOffset(CurveSpace, ArriveTangent, -Attributes.GetArriveTangentWeight());
157         Записывает в ArriveTangentPoint.ScreenPosition значение Key.ScreenPosition + TangentOffset
159       Иначе
161         Объявляет — float PixelLength = 60.0f;
162         Записывает в ArriveTangentPoint.ScreenPosition значение Key.ScreenPosition + ::CurveEditor::GetVectorFromSlopeAndLength(ArriveTangent * -DisplayRatio, -PixelLength)
164       Записывает в ArriveTangentPoint.LineDelta значение Key.ScreenPosition - ArriveTangentPoint.ScreenPosition
165       Записывает в ArriveTangentPoint.LayerBias значение 1
168       Объявляет — FKeyDrawInfo TangentDrawInfo;
169       Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::ArriveTangent, KeyHandle, /*Out*/ ArriveTangentPoint.DrawInfo)
171       Вызывает OutParams.Points.Add(ArriveTangentPoint)
174     Если (bShowTangents && Attributes.HasLeaveTangent())
176       Объявляет — float LeaveTangent = Attributes.GetLeaveTangent();
178       Объявляет — FCurvePointInfo LeaveTangentPoint(KeyHandle);
179       Записывает в LeaveTangentPoint.Type значение ECurvePointType::LeaveTangent
181       Если (Attributes.HasTangentWeightMode() && Attributes.HasLeaveTangentWeight() && (Attributes.GetTangentWeightMode() == RCTWM_WeightedBoth || Attributes.GetTangentWeightMode() == RCTWM_WeightedLeave))
184         Объявляет — FVector2D TangentOffset = ::CurveEditor::ComputeScreenSpaceTangentOffset(CurveSpace, LeaveTangent, Attributes.GetLeaveTangentWeight());
186         Записывает в LeaveTangentPoint.ScreenPosition значение Key.ScreenPosition + TangentOffset
188       Иначе
190         Объявляет — float PixelLength = 60.0f;
191         Записывает в LeaveTangentPoint.ScreenPosition значение Key.ScreenPosition + ::CurveEditor::GetVectorFromSlopeAndLength(LeaveTangent * -DisplayRatio, PixelLength)
194       Записывает в LeaveTangentPoint.LineDelta значение Key.ScreenPosition - LeaveTangentPoint.ScreenPosition
195       Записывает в LeaveTangentPoint.LayerBias значение 1
198       Объявляет — FKeyDrawInfo TangentDrawInfo;
199       Вызывает CurveModel->GetKeyDrawInfo(ECurvePointType::LeaveTangent, KeyHandle, /*Out*/ LeaveTangentPoint.DrawInfo)
201       Вызывает OutParams.Points.Add(LeaveTangentPoint)
```

<a id="sym-1020672"></a>

## UE::CurveEditor::FCurveDrawParamsCache::FCurveDrawParamsCache

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 207 · function

```
UE::CurveEditor::FCurveDrawParamsCache::FCurveDrawParamsCache()
```

AST · строки 207–214

```
209 Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
210 Записывает в CachedCurveEditorData.ActiveCurvesSerialNumber значение 0xFFFFFFFF
211 Записывает в CachedCurveEditorData.SelectionSerialNumber значение 0xFFFFFFFF
212 Записывает в CachedCurveEditorData.CachedGeometrySize.X значение -1
213 Записывает в CachedCurveEditorData.CachedGeometrySize.Y значение -1
```

<a id="sym-1020673"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParams

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 216 · function

```
void UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveDrawParams(const TSharedRef<SCurveEditorView> & CurveEditorView,const TArray<FCurveDrawParamsHandle> & CurveDrawParamsHandles)
```

AST · строки 216–252

```
218 Если (!WeakCurveEditor.IsValid() || IsEngineExitRequested())
220   Завершает вызов без значения
222 Объявляет — const TSharedRef<FCurveEditor> CurveEditor = WeakCurveEditor.Pin().ToSharedRef();
224 Объявляет — const bool bUseCurveCachePool = GCurveEditorUseCurveCachePool > 0;
226 Объявляет — TSet<ICurveEditorCurveCachePool*> CachePools;
227 Перебор — for (const FCurveDrawParamsHandle& CurveDrawParamsHandle : CurveDrawParamsHandles)
229   Если (FCurveModel* CurveModel = CurveEditor->FindCurve(CurveDrawParamsHandle.GetID()))
231     Объявляет — const FCurveEditorScreenSpace ScreenSpace = CurveEditorView->GetCurveSpace(CurveDrawParamsHandle.GetID());
233     Объявляет — ICurveEditorCurveCachePool* CachePool = bUseCurveCachePool ? CurveModel->DrawCurveToCachePool(CurveEditor, CurveDrawParamsHandle, ScreenSpace) : nullptr;
234     Если (CachePool)
236       Вызывает CachePools.Add(CachePool)
238     Иначе
240       Если (FCurveDrawParams* CurveDrawParams = CurveDrawParamsHandle.Get())
242         Вызывает UpdateCurveDrawParamsSynchonous(ScreenSpace, CurveModel, CurveDrawParamsHandle.GetID(), *CurveDrawParams)
248 Перебор — for (ICurveEditorCurveCachePool* CachePool : CachePools)
250   Вызывает CachePool->DrawCachedCurves(WeakCurveEditor)
```

<a id="sym-1020674"></a>

## UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveCacheFlags

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 254 · function

```
void UE::CurveEditor::FCurveDrawParamsCache::UpdateCurveCacheFlags(const TSharedRef<SCurveEditorView> & CurveEditorView)
```

AST · строки 254–306

```
256 Если (!WeakCurveEditor.IsValid())
258   Завершает вызов без значения
260 Объявляет — const TSharedRef<FCurveEditor> CurveEditor = WeakCurveEditor.Pin().ToSharedRef();
262 Если (CurveEditor->GetActiveCurvesSerialNumber() != CachedCurveEditorData.ActiveCurvesSerialNumber)
264   Записывает в CachedCurveEditorData.ActiveCurvesSerialNumber значение CurveEditor->GetActiveCurvesSerialNumber()
265   Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
268 Если (CachedCurveEditorData.TangentVisibility != CurveEditor->GetSettings()->GetTangentVisibility())
270   Записывает в CachedCurveEditorData.TangentVisibility значение CurveEditor->GetSettings()->GetTangentVisibility()
271   Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
274 Если (CachedCurveEditorData.SelectionSerialNumber != CurveEditor->GetSelection().GetSerialNumber())
276   Записывает в CachedCurveEditorData.SelectionSerialNumber значение CurveEditor->GetSelection().GetSerialNumber()
277   Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
281 Если (CurveCacheFlags != ECurveCacheFlags::UpdateAll)
283   Объявляет — const double OutputMin = CurveEditorView->GetOutputMin();
284   Объявляет — const double OutputMax = CurveEditorView->GetOutputMax();
286   Если (OutputMin != CachedCurveEditorData.OutputMin || OutputMax != CachedCurveEditorData.OutputMax)
288     Записывает в CachedCurveEditorData.OutputMin значение OutputMin
289     Записывает в CachedCurveEditorData.OutputMax значение OutputMax
290     Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
292   Иначе
292     Если (CachedCurveEditorData.CachedGeometrySize != CurveEditorView->GetCachedGeometry().GetLocalSize())
294       Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
296     Иначе
298       Объявляет — double InputMin = 0, InputMax = 1;
299       Вызывает CurveEditorView->GetInputBounds(InputMin, InputMax)
300       Если (InputMin != CachedCurveEditorData.InputMin || InputMax != CachedCurveEditorData.InputMax)
302         Записывает в CurveCacheFlags значение ECurveCacheFlags::UpdateAll
```

<a id="sym-1020675"></a>

## UE::CurveEditor::FCurveDrawParamsCache::DrawCurves

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsCache.cpp, строка 308 · function

```
void UE::CurveEditor::FCurveDrawParamsCache::DrawCurves(const TSharedRef<SCurveEditorView> & CurveEditorView,TConstArrayView<FCurveModelID> ModelIDs)
```

AST · строки 308–363

```
310 Если (!WeakCurveEditor.IsValid())
312   Завершает вызов без значения
314 Объявляет — const TSharedRef<FCurveEditor> CurveEditor = WeakCurveEditor.Pin().ToSharedRef();
316 Если (CurveCacheFlags == ECurveCacheFlags::UpdateAll)
318   Вызывает CurveEditorView->GetInputBounds(CachedCurveEditorData.InputMin, CachedCurveEditorData.InputMax)
319   Записывает в CachedCurveEditorData.CachedGeometrySize значение CurveEditorView->GetCachedGeometry().GetLocalSize()
321   Вызывает CachedDrawParams.Reset(ModelIDs.Num())
323   Объявляет — TArray<FCurveDrawParamsHandle> DrawParamHandles;
324   Перебор — for (const FCurveModelID& ModelID : ModelIDs)
326     Объявляет — const int32 DrawParamsIndex = CachedDrawParams.Emplace(ModelID);
327     Вызывает DrawParamHandles.Emplace(AsShared(), DrawParamsIndex)
329   Вызывает UpdateCurveDrawParams(CurveEditorView, DrawParamHandles)
331   Записывает в CurveCacheFlags значение ECurveCacheFlags::CheckCurves
333   Вызывает CurveEditorView->RefreshRetainer()
335 Иначе
335   Если (CurveCacheFlags == ECurveCacheFlags::CheckCurves)
337     Объявляет — TArray<FCurveDrawParamsHandle> ChangedDrawParamHandles;
338     Цикл — for (int32 DrawParamsIndex = 0; DrawParamsIndex < CachedDrawParams.Num(); DrawParamsIndex++)
340       Объявляет — const FCurveModelID& CurveModelID = CachedDrawParams[DrawParamsIndex].GetID();
342       Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(CurveModelID);
343       Если (CurveModel && CurveModel->HasChangedAndResetTest())
345         Вызывает ChangedDrawParamHandles.Emplace(AsShared(), DrawParamsIndex)
346         Если (CurveEditorView->bAllowModelViewTransforms)
348           Записывает в CurveEditorView->bUpdateModelViewTransforms значение true
349           Вызывает CurveEditorView->UpdateCustomAxes()
352         Вызывает OnCurveHasChangedExternallyDelegate.Broadcast(CurveModelID)
356     Если (!ChangedDrawParamHandles.IsEmpty())
358       Вызывает UpdateCurveDrawParams(CurveEditorView, ChangedDrawParamHandles)
360       Вызывает CurveEditorView->RefreshRetainer()
```

<a id="sym-1020676"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::FCurveDrawParamsHandle

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsHandle.cpp, строка 11 · function

```
UE::CurveEditor::FCurveDrawParamsHandle::FCurveDrawParamsHandle(const TSharedRef<FCurveDrawParamsCache> & InDrawParamsCache,const int32 InIndex)
```

AST · строки 11–16

```
12 Инициализирует — : Index(InIndex) , WeakDrawParamsCache(InDrawParamsCache)
15 Записывает в CurveModelID значение InDrawParamsCache->CachedDrawParams[InIndex].GetID()
```

<a id="sym-1020677"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::Get

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsHandle.cpp, строка 18 · function

```
FCurveDrawParams * UE::CurveEditor::FCurveDrawParamsHandle::Get() const
```

AST · строки 18–42

```
20 Если (!WeakDrawParamsCache.IsValid())
22   Возвращает nullptr
24 Объявляет — FCurveDrawParamsCache& Cache = *WeakDrawParamsCache.Pin();
26 Если (Cache.CachedDrawParams.IsValidIndex(Index) && Cache.CachedDrawParams[Index].GetID() == CurveModelID)
29   Возвращает &Cache.CachedDrawParams[Index]
31 Иначе
33   Объявляет — const TArray<FCurveDrawParams>& CurveDrawParams = Cache.CachedDrawParams;
34   Записывает в Index значение WeakDrawParamsCache.Pin()->CachedDrawParams.IndexOfByPredicate( [this](const FCurveDrawParams& CurveDrawParams) { return CurveDrawParams.GetID() == CurveModelID; })
40   Возвращает Index == INDEX_NONE ? nullptr : &Cache.CachedDrawParams[Index]
```

<a id="sym-1020678"></a>

## UE::CurveEditor::FCurveDrawParamsHandle::Get::__anon324e1d000102

Source/Editor/CurveEditor/Private/CurveEditorCurveDrawParamsHandle.cpp, строка 36 · function

```
UE::CurveEditor::FCurveDrawParamsHandle::Get::__anon324e1d000102(const FCurveDrawParams& CurveDrawParams)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Возвращает CurveDrawParams.GetID() == CurveModelID
```

<a id="sym-1020679"></a>

## FCurveEditorEditObjectContainer::FCurveEditorEditObjectContainer

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 11 · prototype

```
FCurveEditorEditObjectContainer::FCurveEditorEditObjectContainer()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1020680"></a>

## FCurveEditorEditObjectContainer::FCurveEditorEditObjectContainer

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 13 · prototype

```
FCurveEditorEditObjectContainer::FCurveEditorEditObjectContainer(const FCurveEditorEditObjectContainer &)
```

Явное объявление · строки 13–13

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1020681"></a>

## FCurveEditorEditObjectContainer::operator =

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 14 · prototype

```
FCurveEditorEditObjectContainer & FCurveEditorEditObjectContainer::operator =(const FCurveEditorEditObjectContainer &)
```

Явное объявление · строки 14–14

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1020682"></a>

## FCurveEditorEditObjectContainer::FCurveEditorEditObjectContainer

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 16 · prototype

```
FCurveEditorEditObjectContainer::FCurveEditorEditObjectContainer(FCurveEditorEditObjectContainer &&)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1020683"></a>

## FCurveEditorEditObjectContainer::operator =

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 17 · prototype

```
FCurveEditorEditObjectContainer & FCurveEditorEditObjectContainer::operator =(FCurveEditorEditObjectContainer &&)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1020684"></a>

## FCurveEditorEditObjectContainer::AddReferencedObjects

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 19 · function

```
void FCurveEditorEditObjectContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 19–25

```
21 Перебор — for (auto& Pair : CurveIDToKeyProxies)
23   Вызывает Collector.AddReferencedObjects(Pair.Value)
```

<a id="sym-1020685"></a>

## FCurveEditorEditObjectContainer::GetReferencerName

Source/Editor/CurveEditor/Private/CurveEditorEditObjectContainer.h, строка 26 · function

```
FString FCurveEditorEditObjectContainer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCurveEditorEditObjectContainer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("FCurveEditorEditObjectContainer")
```

<a id="sym-1020686"></a>

## CurveEditor::ComputeScreenSpaceTangentOffset

Source/Editor/CurveEditor/Private/CurveEditorHelpers.cpp, строка 22 · function

```
FVector2D CurveEditor::ComputeScreenSpaceTangentOffset(const FCurveEditorScreenSpace & CurveSpace,float Tangent,float Weight)
```

AST · строки 22–32

```
24 Объявляет — const float Angle = FMath::Atan(-Tangent);
25 Объявляет — FVector2D Offset;
26 Вызывает FMath::SinCos(&Offset.Y, &Offset.X, Angle)
27 Обновляет Offset операцией *= с Weight
29 Обновляет Offset.X операцией *= с CurveSpace.PixelsPerInput()
30 Обновляет Offset.Y операцией *= с CurveSpace.PixelsPerOutput()
31 Возвращает Offset
```

<a id="sym-1020687"></a>

## CurveEditor::TangentAndWeightFromOffset

Source/Editor/CurveEditor/Private/CurveEditorHelpers.cpp, строка 34 · function

```
void CurveEditor::TangentAndWeightFromOffset(const FCurveEditorScreenSpace & CurveSpace,const FVector2D & TangentOffset,float & OutTangent,float & OutWeight)
```

AST · строки 34–41

```
36 Объявляет — double X = CurveSpace.ScreenToSeconds(TangentOffset.X) - CurveSpace.ScreenToSeconds(0);
37 Объявляет — double Y = CurveSpace.ScreenToValue(TangentOffset.Y) - CurveSpace.ScreenToValue(0);
39 Записывает в OutTangent значение Y / X
40 Записывает в OutWeight значение FMath::Sqrt(X*X + Y*Y)
```

<a id="sym-1020688"></a>

## CurveEditor::GetVectorFromSlopeAndLength

Source/Editor/CurveEditor/Private/CurveEditorHelpers.cpp, строка 43 · function

```
FVector2D CurveEditor::GetVectorFromSlopeAndLength(float Slope,float Length)
```

AST · строки 43–48

```
45 Объявляет — float x = Length / FMath::Sqrt(Slope*Slope + 1.f);
46 Объявляет — float y = Slope * x;
47 Возвращает FVector2D(x, y)
```

<a id="sym-1020689"></a>

## CurveEditor::PopulateGridLineValues

Source/Editor/CurveEditor/Private/CurveEditorHelpers.cpp, строка 50 · function

```
void CurveEditor::PopulateGridLineValues(float PhysicalSize,double ViewMin,double ViewMax,uint8 InMinorDivisions,TArray<double> & OutMajorGridLines,TArray<double> & OutMinorGridLines)
```

AST · строки 50–83

```
52 Объявляет — const double PixelsPerValue = PhysicalSize / FMath::Max(ViewMax - ViewMin, 1e-10);
53 Объявляет — const double GridPixelSpacing = PhysicalSize / 5.0;
55 Объявляет — const double Order = FMath::Pow(10.0, FMath::FloorToInt(FMath::LogX(10.0, GridPixelSpacing / PixelsPerValue)));
57 Объявляет — static const int32 DesirableBases[] = { 2, 5 };
58 Объявляет — static const int32 NumDesirableBases = UE_ARRAY_COUNT(DesirableBases);
60 Объявляет — const int32 Scale = FMath::RoundToInt(GridPixelSpacing / PixelsPerValue / Order);
61 Объявляет — int32 Base = DesirableBases[0];
62 Цикл — for (int32 BaseIndex = 1; BaseIndex < NumDesirableBases; ++BaseIndex)
64   Если (FMath::Abs(Scale - DesirableBases[BaseIndex]) < FMath::Abs(Scale - Base))
66     Записывает в Base значение DesirableBases[BaseIndex]
70 Объявляет — double MajorGridStep = FMath::Pow(static_cast<float>(Base), FMath::FloorToFloat(FMath::LogX(static_cast<float>(Base), static_cast<float>(Scale)))) * Order;
72 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewMin / MajorGridStep) * MajorGridStep;
73 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewMax / MajorGridStep) * MajorGridStep;
75 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine <= LastMajorLine; CurrentMajorLine += MajorGridStep)
77   Вызывает OutMajorGridLines.Add(CurrentMajorLine)
78   Цикл — for (int32 Step = 1; Step < InMinorDivisions; ++Step)
80     Вызывает OutMinorGridLines.Add(CurrentMajorLine + Step * MajorGridStep / InMinorDivisions)
```

<a id="sym-1020690"></a>

## CurveEditor::ConstructYGridLines

Source/Editor/CurveEditor/Private/CurveEditorHelpers.cpp, строка 85 · function

```
void CurveEditor::ConstructYGridLines(const FCurveEditorScreenSpace & ViewSpace,uint8 InMinorDivisions,TArray<float> & OutMajorGridLines,TArray<float> & OutMinorGridLines,FText GridLineLabelFormatY,TArray<FText> * OutMajorGridLabels)
```

AST · строки 85–125

```
87 Объявляет — const double GridPixelSpacing = ViewSpace.GetPhysicalHeight() / 5.0;
89 Объявляет — const double Order = FMath::Pow(10.0, FMath::FloorToInt(FMath::LogX(10.0, GridPixelSpacing / ViewSpace.PixelsPerOutput())));
91 Объявляет — static const int32 DesirableBases[] = { 2, 5 };
92 Объявляет — static const int32 NumDesirableBases = UE_ARRAY_COUNT(DesirableBases);
94 Объявляет — const int32 Scale = FMath::RoundToInt(GridPixelSpacing / ViewSpace.PixelsPerOutput() / Order);
95 Объявляет — int32 Base = DesirableBases[0];
96 Цикл — for (int32 BaseIndex = 1; BaseIndex < NumDesirableBases; ++BaseIndex)
98   Если (FMath::Abs(Scale - DesirableBases[BaseIndex]) < FMath::Abs(Scale - Base))
100     Записывает в Base значение DesirableBases[BaseIndex]
104 Объявляет — double MajorGridStep = FMath::Pow(static_cast<float>(Base), FMath::FloorToFloat(FMath::LogX(static_cast<float>(Base), static_cast<float>(Scale)))) * Order;
106 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewSpace.GetOutputMin() / MajorGridStep) * MajorGridStep;
107 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewSpace.GetOutputMax() / MajorGridStep) * MajorGridStep;
109 Объявляет — FNumberFormattingOptions FormattingOptions;
110 Вызывает FormattingOptions.SetMaximumFractionalDigits(6)
112 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine <= LastMajorLine; CurrentMajorLine += MajorGridStep)
114   Вызывает OutMajorGridLines.Add(ViewSpace.ValueToScreen(CurrentMajorLine))
115   Если (OutMajorGridLabels)
117     Вызывает OutMajorGridLabels->Add(FText::Format(GridLineLabelFormatY, FText::AsNumber(CurrentMajorLine, &FormattingOptions)))
120   Цикл — for (int32 Step = 1; Step < InMinorDivisions; ++Step)
122     Вызывает OutMinorGridLines.Add(ViewSpace.ValueToScreen(CurrentMajorLine + Step * MajorGridStep / InMinorDivisions))
```

<a id="sym-1020691"></a>

## CurveEditor::ConstructFixedYGridLines

Source/Editor/CurveEditor/Private/CurveEditorHelpers.cpp, строка 127 · function

```
void CurveEditor::ConstructFixedYGridLines(const FCurveEditorScreenSpace & ViewSpace,uint8 InMinorDivisions,double InMinorGridStep,TArray<float> & OutMajorGridLines,TArray<float> & OutMinorGridLines,FText GridLineLabelFormatY,TArray<FText> * OutMajorGridLabels,TOptional<double> InOutputMin,TOptional<double> InOutputMax)
```

AST · строки 127–166

```
130 Объявляет — const double MajorGridStep = InMinorGridStep * InMinorDivisions;
131 Объявляет — const double FirstMinorLine = InOutputMin ? FMath::CeilToDouble(InOutputMin.GetValue() / InMinorGridStep) * InMinorGridStep : FMath::FloorToDouble(ViewSpace.GetOutputMin() / InMinorGridStep) * InMinorGridStep;
133 Объявляет — const double LastMinorLine = InOutputMax ? FMath::FloorToDouble(InOutputMax.GetValue() / InMinorGridStep) * InMinorGridStep : FMath::CeilToDouble(ViewSpace.GetOutputMax() / InMinorGridStep) * InMinorGridStep;
136 Объявляет — FNumberFormattingOptions FormattingOptions;
137 Вызывает FormattingOptions.SetMaximumFractionalDigits(6)
140 Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
141 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
142 Объявляет — uint16 FontHeight = FontMeasureService->GetMaxCharacterHeight(FontInfo);
144 Объявляет — const double LabelDist = (1 / ViewSpace.PixelsPerOutput()) * (FontHeight + 3.0);
145 Объявляет — double LineSkip = FMath::CeilToDouble(LabelDist / MajorGridStep) * MajorGridStep;
146 Записывает в LineSkip значение FMath::IsNearlyZero(LineSkip) ? KINDA_SMALL_NUMBER : LineSkip
148 Цикл — for (double CurrentMinorLine = FirstMinorLine; CurrentMinorLine <= LastMinorLine; CurrentMinorLine += InMinorGridStep)
151   Если (FMath::IsNearlyZero(FMath::Fmod(FMath::Abs(CurrentMinorLine), MajorGridStep)))
153     Вызывает OutMajorGridLines.Add(ViewSpace.ValueToScreen(CurrentMinorLine))
154     Если (OutMajorGridLabels)
156       Вызывает OutMajorGridLabels->Add(FMath::IsNearlyZero(FMath::Fmod(FMath::Abs(CurrentMinorLine), LineSkip)) ? FText::Format(GridLineLabelFormatY, FText::AsNumber(CurrentMinorLine, &FormattingOptions)) : FText())
161   Иначе
163     Вызывает OutMinorGridLines.Add(ViewSpace.ValueToScreen(CurrentMinorLine))
```

<a id="sym-1020692"></a>

## FCurveEditorModule::StartupModule

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 27 · function

```
void FCurveEditorModule::StartupModule()
```

AST · строки 27–42

```
29 Если (GIsEditor)
31   Если (UToolMenus::TryGet())
33     Вызывает RegisterCommands()
35   Иначе
37     Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCurveEditorModule::RegisterCommands)
41 Вызывает RegisterCustomizations()
```

<a id="sym-1020693"></a>

## FCurveEditorModule::ShutdownModule

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 44 · function

```
void FCurveEditorModule::ShutdownModule()
```

AST · строки 44–52

```
46 Вызывает UE::CurveEditor::InputState::Shutdown()
48 Вызывает FCurveEditorCommands::Unregister()
50 Вызывает UnregisterCustomizations()
51 Вызывает ToolbarPromotedFilters.Reset()
```

<a id="sym-1020694"></a>

## FCurveEditorModule::RegisterEditorExtension

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 54 · function

```
FDelegateHandle FCurveEditorModule::RegisterEditorExtension(FOnCreateCurveEditorExtension InOnCreateCurveEditorExtension)
```

AST · строки 54–60

```
56 Вызывает EditorExtensionDelegates.Add(InOnCreateCurveEditorExtension)
57 Объявляет — FDelegateHandle Handle = EditorExtensionDelegates.Last().GetHandle();
59 Возвращает Handle
```

<a id="sym-1020695"></a>

## FCurveEditorModule::UnregisterEditorExtension

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 62 · function

```
void FCurveEditorModule::UnregisterEditorExtension(FDelegateHandle InHandle)
```

AST · строки 62–65

```
64 Вызывает EditorExtensionDelegates.RemoveAll([=](const FOnCreateCurveEditorExtension& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1020696"></a>

## FCurveEditorModule::UnregisterEditorExtension::__anon1fbc64e30102

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 64 · function

```
FCurveEditorModule::UnregisterEditorExtension::__anon1fbc64e30102(const FOnCreateCurveEditorExtension& Delegate)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [=]
64 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1020697"></a>

## FCurveEditorModule::RegisterToolExtension

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 67 · function

```
FDelegateHandle FCurveEditorModule::RegisterToolExtension(FOnCreateCurveEditorToolExtension InOnCreateCurveEditorToolExtension)
```

AST · строки 67–73

```
69 Вызывает ToolExtensionDelegates.Add(InOnCreateCurveEditorToolExtension)
70 Объявляет — FDelegateHandle Handle = ToolExtensionDelegates.Last().GetHandle();
72 Возвращает Handle
```

<a id="sym-1020698"></a>

## FCurveEditorModule::UnregisterToolExtension

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 75 · function

```
void FCurveEditorModule::UnregisterToolExtension(FDelegateHandle InHandle)
```

AST · строки 75–78

```
77 Вызывает ToolExtensionDelegates.RemoveAll([=](const FOnCreateCurveEditorToolExtension& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1020699"></a>

## FCurveEditorModule::UnregisterToolExtension::__anon1fbc64e30202

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 77 · function

```
FCurveEditorModule::UnregisterToolExtension::__anon1fbc64e30202(const FOnCreateCurveEditorToolExtension& Delegate)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [=]
77 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1020700"></a>

## FCurveEditorModule::RegisterView

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 80 · function

```
ECurveEditorViewID FCurveEditorModule::RegisterView(FOnCreateCurveEditorView InCreateViewDelegate)
```

AST · строки 80–83

```
82 Возвращает FCurveEditorViewRegistry::Get().RegisterCustomView(InCreateViewDelegate)
```

<a id="sym-1020701"></a>

## FCurveEditorModule::UnregisterView

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 85 · function

```
void FCurveEditorModule::UnregisterView(ECurveEditorViewID InViewID)
```

AST · строки 85–88

```
87 Возвращает FCurveEditorViewRegistry::Get().UnregisterCustomView(InViewID)
```

<a id="sym-1020702"></a>

## FCurveEditorModule::GetAllToolBarMenuExtenders

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 90 · function

```
TArray<FCurveEditorMenuExtender> & FCurveEditorModule::GetAllToolBarMenuExtenders()
```

Границы Ctags · строки 90–93

```
92 Возвращает ToolBarMenuExtenders
```

<a id="sym-1020703"></a>

## FCurveEditorModule::GetEditorExtensions

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 95 · function

```
TArrayView<const FOnCreateCurveEditorExtension> FCurveEditorModule::GetEditorExtensions() const
```

AST · строки 95–98

```
97 Возвращает EditorExtensionDelegates
```

<a id="sym-1020704"></a>

## FCurveEditorModule::GetToolExtensions

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 100 · function

```
TArrayView<const FOnCreateCurveEditorToolExtension> FCurveEditorModule::GetToolExtensions() const
```

AST · строки 100–103

```
102 Возвращает ToolExtensionDelegates
```

<a id="sym-1020705"></a>

## FCurveEditorModule::GetGlobalToolbarPromotedFilters

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 105 · function

```
TSharedPtr<UE::CurveEditor::FPromotedFilterContainer> FCurveEditorModule::GetGlobalToolbarPromotedFilters() const
```

AST · строки 105–105

```
105 Возвращает ToolbarPromotedFilters
```

<a id="sym-1020706"></a>

## FCurveEditorModule::RegisterCustomizations

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 107 · function

```
void FCurveEditorModule::RegisterCustomizations()
```

AST · строки 107–112

```
109 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
110 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UCurveEditorBakeFilter::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCurveEditorBakeFilterCustomization::MakeInstance))
111 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1020707"></a>

## FCurveEditorModule::UnregisterCustomizations

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 114 · function

```
void FCurveEditorModule::UnregisterCustomizations()
```

AST · строки 114–124

```
116 Если (UObjectInitialized() && !IsEngineExitRequested())
118   Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
120     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UCurveEditorBakeFilter::StaticClass()->GetFName())
121     Вызывает PropertyEditorModule->NotifyCustomizationModuleChanged()
```

<a id="sym-1020708"></a>

## FCurveEditorModule::RegisterCommands

Source/Editor/CurveEditor/Private/CurveEditorModule.cpp, строка 147 · function

```
void FCurveEditorModule::RegisterCommands()
```

AST · строки 147–157

```
149 Вызывает FCurveEditorCommands::Register()
152 Записывает в ToolbarPromotedFilters значение MakeShared<UE::CurveEditor::FPromotedFilterContainer>(TEXT("ToolbarPromotedCurveEditorFilters"))
154 Вызывает ToolbarPromotedFilters->AddInstance(*GetMutableDefault<UCurveEditorEulerFilter>())
156 Вызывает UE::CurveEditor::InputState::Initialize()
```

<a id="sym-1020709"></a>

## UE::CurveEditorSelection::AreKeyHandleSetsEqual

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 17 · function

```
bool UE::CurveEditorSelection::AreKeyHandleSetsEqual(const FKeyHandleSet & InA,const FKeyHandleSet & InB)
```

AST · строки 17–35

```
19 Объявляет — const TArrayView<const FKeyHandle> AHandles = InA.AsArray();
20 Объявляет — const TArrayView<const FKeyHandle> BHandles = InB.AsArray();
21 Если (AHandles.Num() != BHandles.Num())
23   Возвращает false
26 Цикл — for (int32 Index = 0; Index < AHandles.Num(); ++Index)
28   Если (AHandles[Index] != BHandles[Index] || InA.PointType(AHandles[Index]) != InB.PointType(BHandles[Index]))
30     Возвращает false
34 Возвращает true
```

<a id="sym-1020710"></a>

## UE::CurveEditorSelection::AreSelectionsEqual

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 37 · function

```
bool UE::CurveEditorSelection::AreSelectionsEqual(const TMap<FCurveModelID,FKeyHandleSet> & InA,const TMap<FCurveModelID,FKeyHandleSet> & InB)
```

AST · строки 37–54

```
39 Если (InA.Num() != InB.Num())
41   Возвращает false
44 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InA)
46   Объявляет — const FKeyHandleSet* const OtherKeys = InB.Find(Pair.Key);
47   Если (!OtherKeys || !AreKeyHandleSetsEqual(Pair.Value, *OtherKeys))
49     Возвращает false
53 Возвращает true
```

<a id="sym-1020711"></a>

## FScopedSelectionChangedEventSuppressor::FScopedSelectionChangedEventSuppressor

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 58 · function

```
FScopedSelectionChangedEventSuppressor::FScopedSelectionChangedEventSuppressor(FCurveEditorSelection & InSelection)
```

AST · строки 58–62

```
59 Инициализирует — : Selection(InSelection)
61 Вызывает Selection.IncrementOnSelectionChangedSuppressionCount()
```

<a id="sym-1020712"></a>

## FScopedSelectionChangedEventSuppressor::~FScopedSelectionChangedEventSuppressor

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 64 · function

```
FScopedSelectionChangedEventSuppressor::~FScopedSelectionChangedEventSuppressor()
```

Передаёт управление Selection.DecrementOnSelectionChangedSuppressionCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Selection.DecrementOnSelectionChangedSuppressionCount()
```

<a id="sym-1020713"></a>

## FCurveEditorSelection::FCurveEditorSelection

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 69 · function

```
FCurveEditorSelection::FCurveEditorSelection()
```

Выполняет присваивание SerialNumber из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в SerialNumber значение 0
```

<a id="sym-1020714"></a>

## FCurveEditorSelection::FCurveEditorSelection

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 74 · function

```
FCurveEditorSelection::FCurveEditorSelection(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

AST · строки 74–78

```
76 Записывает в WeakCurveEditor значение InWeakCurveEditor
77 Записывает в SerialNumber значение 0
```

<a id="sym-1020715"></a>

## FCurveEditorSelection::Clear

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 80 · function

```
void FCurveEditorSelection::Clear()
```

AST · строки 80–89

```
82 Объявляет — const bool bIsAlreadyEmpty = CurveToSelectedKeys.IsEmpty() || Algo::AllOf(CurveToSelectedKeys, [](const TPair<FCurveModelID, FKeyHandleSet>& Pair){ return Pair.Value.Num() == 0; });
84 Если (!bIsAlreadyEmpty)
86   Вызывает CurveToSelectedKeys.Reset()
87   Вызывает PostChangesMade()
```

<a id="sym-1020716"></a>

## FCurveEditorSelection::Clear::__anon836243630102

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 83 · function

```
FCurveEditorSelection::Clear::__anon836243630102(const TPair<FCurveModelID, FKeyHandleSet>& Pair)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает Pair.Value.Num() == 0
```

<a id="sym-1020717"></a>

## FCurveEditorSelection::SerializeSelection

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 91 · function

```
void FCurveEditorSelection::SerializeSelection(FArchive & Ar)
```

AST · строки 91–95

```
93 Операция — Ar << SerialNumber
94 Операция — Ar << CurveToSelectedKeys
```

<a id="sym-1020718"></a>

## FCurveEditorSelection::AddInternal

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 97 · function

```
void FCurveEditorSelection::AddInternal(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys,bool bIncrementSerialNumber)
```

AST · строки 97–119

```
101 Объявляет — FKeyHandleSet& SelectedKeys = CurveToSelectedKeys.FindOrAdd(CurveID);
102 Перебор — for (const FKeyHandle& Key : Keys)
104   Вызывает SelectedKeys.Add(Key, PointType)
115 Если (bIncrementSerialNumber)
117   Вызывает PostChangesMade()
```

<a id="sym-1020719"></a>

## FCurveEditorSelection::PostChangesMade

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 121 · function

```
void FCurveEditorSelection::PostChangesMade()
```

AST · строки 121–125

```
123 Операция — ++SerialNumber
124 Вызывает OnSelectionChangedBroadcaster.Broadcast()
```

<a id="sym-1020720"></a>

## FCurveEditorSelection::FindForCurve

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 127 · function

```
const FKeyHandleSet * FCurveEditorSelection::FindForCurve(FCurveModelID InCurveID) const
```

Возвращает результат CurveToSelectedKeys.Find с аргументами InCurveID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает CurveToSelectedKeys.Find(InCurveID)
```

<a id="sym-1020721"></a>

## FCurveEditorSelection::Count

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 132 · function

```
int32 FCurveEditorSelection::Count() const
```

AST · строки 132–140

```
134 Объявляет — int32 Num = 0;
135 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveToSelectedKeys)
137   Обновляет Num операцией += с Pair.Value.Num()
139 Возвращает Num
```

<a id="sym-1020722"></a>

## FCurveEditorSelection::IsSelected

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 142 · function

```
bool FCurveEditorSelection::IsSelected(FCurvePointHandle InHandle) const
```

Возвращает результат Contains с аргументами InHandle.CurveID, InHandle.KeyHandle, InHandle.PointType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Contains(InHandle.CurveID, InHandle.KeyHandle, InHandle.PointType)
```

<a id="sym-1020723"></a>

## FCurveEditorSelection::Contains

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 147 · function

```
bool FCurveEditorSelection::Contains(FCurveModelID CurveID,FKeyHandle KeyHandle,ECurvePointType PointType) const
```

AST · строки 147–151

```
149 Объявляет — const FKeyHandleSet* SelectedKeys = CurveToSelectedKeys.Find(CurveID);
150 Возвращает SelectedKeys && SelectedKeys->Contains(KeyHandle, PointType)
```

<a id="sym-1020724"></a>

## FCurveEditorSelection::IncrementOnSelectionChangedSuppressionCount

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 153 · function

```
void FCurveEditorSelection::IncrementOnSelectionChangedSuppressionCount()
```

Передаёт управление OnSelectionChangedBroadcaster.IncrementSuppressionCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает OnSelectionChangedBroadcaster.IncrementSuppressionCount()
```

<a id="sym-1020725"></a>

## FCurveEditorSelection::DecrementOnSelectionChangedSuppressionCount

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 158 · function

```
void FCurveEditorSelection::DecrementOnSelectionChangedSuppressionCount()
```

Передаёт управление OnSelectionChangedBroadcaster.DecrementSuppressionCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает OnSelectionChangedBroadcaster.DecrementSuppressionCount()
```

<a id="sym-1020726"></a>

## FCurveEditorSelection::OnSelectionChanged

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 163 · function

```
FSimpleMulticastDelegate & FCurveEditorSelection::OnSelectionChanged()
```

Возвращает результат OnSelectionChangedBroadcaster.OnChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–166

```
165 Возвращает OnSelectionChangedBroadcaster.OnChanged()
```

<a id="sym-1020727"></a>

## FCurveEditorSelection::Add

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 168 · function

```
void FCurveEditorSelection::Add(FCurvePointHandle InHandle)
```

Передаёт управление Add с аргументами InHandle.CurveID, InHandle.PointType, InHandle.KeyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Add(InHandle.CurveID, InHandle.PointType, InHandle.KeyHandle)
```

<a id="sym-1020728"></a>

## FCurveEditorSelection::Add

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 173 · function

```
void FCurveEditorSelection::Add(FCurveModelID CurveID,ECurvePointType PointType,FKeyHandle KeyHandle)
```

AST · строки 173–176

```
175 Вызывает Add(CurveID, PointType, TArrayView<const FKeyHandle>(&KeyHandle, 1))
```

<a id="sym-1020729"></a>

## FCurveEditorSelection::Add

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 178 · function

```
void FCurveEditorSelection::Add(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

AST · строки 178–190

```
180 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
181 Если (Keys.Num() > 0 && CurveEditor)
183   Объявляет — const TUniquePtr<FCurveModel> *CurveModel = CurveEditor->GetCurves().Find(CurveID);
184   Если (CurveModel && CurveModel->IsValid() && !(*CurveModel)->IsReadOnly())
186     Объявляет — constexpr bool bIncrementSerialNumber = true;
187     Вызывает AddInternal(CurveID, PointType, Keys, bIncrementSerialNumber)
```

<a id="sym-1020730"></a>

## FCurveEditorSelection::Replace

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 192 · function

```
void FCurveEditorSelection::Replace(const TMap<FCurveModelID,FKeyHandleSet> & InCurveToSelectedKeys)
```

AST · строки 192–240

```
194 Объявляет — const bool bIsAlreadyEmpty = CurveToSelectedKeys.IsEmpty() || Algo::AllOf(CurveToSelectedKeys, [](const TPair<FCurveModelID, FKeyHandleSet>& InPair) { return InPair.Value.Num() == 0; });
200 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
201 Если (!CurveEditor)
203   Если (!bIsAlreadyEmpty)
205     Вызывает Clear()
207   Завершает вызов без значения
210 Объявляет — TMap<FCurveModelID, FKeyHandleSet> EffectiveCurveToSelectedKeys;
211 Вызывает EffectiveCurveToSelectedKeys.Reserve(InCurveToSelectedKeys.Num())
213 Если (InCurveToSelectedKeys.Num() > 0)
215   Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InCurveToSelectedKeys)
217     Если (Pair.Value.Num() == 0)
219       Переходит к следующей итерации — continue;
222     Объявляет — const TUniquePtr<FCurveModel>* CurveModel = CurveEditor->GetCurves().Find(Pair.Key);
223     Если (!CurveModel || !CurveModel->IsValid() || (*CurveModel)->IsReadOnly())
225       Переходит к следующей итерации — continue;
228     Вызывает EffectiveCurveToSelectedKeys.Add(Pair.Key, Pair.Value)
232 Если (UE::CurveEditorSelection::AreSelectionsEqual(CurveToSelectedKeys, EffectiveCurveToSelectedKeys))
234   Завершает вызов без значения
237 Объявляет — FScopedSelectionChangedEventSuppressor SuppressEvents(*this);
238 Записывает в CurveToSelectedKeys значение MoveTemp(EffectiveCurveToSelectedKeys)
239 Вызывает PostChangesMade()
```

<a id="sym-1020731"></a>

## FCurveEditorSelection::Replace::__anon836243630202

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 196 · function

```
FCurveEditorSelection::Replace::__anon836243630202(const TPair<FCurveModelID, FKeyHandleSet>& InPair)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Возвращает InPair.Value.Num() == 0
```

<a id="sym-1020732"></a>

## FCurveEditorSelection::Replace

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 242 · function

```
void FCurveEditorSelection::Replace(const TMap<FCurveModelID,TArray<FKeyHandle>> & InCurveToSelectedKeys,const ECurvePointType InPointType)
```

AST · строки 242–259

```
244 Объявляет — TMap<FCurveModelID, FKeyHandleSet> ConvertedCurveToSelectedKeys;
245 Вызывает ConvertedCurveToSelectedKeys.Reserve(InCurveToSelectedKeys.Num())
247 Перебор — for (const TPair<FCurveModelID, TArray<FKeyHandle>>& Pair : InCurveToSelectedKeys)
249   Если (Pair.Value.IsEmpty())
251     Переходит к следующей итерации — continue;
254   Объявляет — FKeyHandleSet& SelectedKeys = ConvertedCurveToSelectedKeys.Add(Pair.Key);
255   Вызывает SelectedKeys.Replace(Pair.Value, InPointType)
258 Вызывает Replace(ConvertedCurveToSelectedKeys)
```

<a id="sym-1020733"></a>

## FCurveEditorSelection::Toggle

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 261 · function

```
void FCurveEditorSelection::Toggle(FCurvePointHandle InHandle)
```

Передаёт управление Toggle с аргументами InHandle.CurveID, InHandle.PointType, InHandle.KeyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает Toggle(InHandle.CurveID, InHandle.PointType, InHandle.KeyHandle)
```

<a id="sym-1020734"></a>

## FCurveEditorSelection::Toggle

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 266 · function

```
void FCurveEditorSelection::Toggle(FCurveModelID CurveID,ECurvePointType PointType,FKeyHandle KeyHandle)
```

AST · строки 266–269

```
268 Вызывает Toggle(CurveID, PointType, TArrayView<const FKeyHandle>(&KeyHandle, 1))
```

<a id="sym-1020735"></a>

## FCurveEditorSelection::Toggle

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 271 · function

```
void FCurveEditorSelection::Toggle(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

AST · строки 271–288

```
273 Если (Keys.Num() > 0)
275   Объявляет — FKeyHandleSet& SelectedKeys = CurveToSelectedKeys.FindOrAdd(CurveID);
276   Перебор — for (FKeyHandle Key : Keys)
278     Вызывает SelectedKeys.Toggle(Key, PointType)
281   Если (SelectedKeys.Num() == 0)
283     Вызывает CurveToSelectedKeys.Remove(CurveID)
286   Вызывает PostChangesMade()
```

<a id="sym-1020736"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 290 · function

```
void FCurveEditorSelection::Remove(FCurvePointHandle InHandle)
```

Передаёт управление Remove с аргументами InHandle.CurveID, InHandle.PointType, InHandle.KeyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Remove(InHandle.CurveID, InHandle.PointType, InHandle.KeyHandle)
```

<a id="sym-1020737"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 295 · function

```
void FCurveEditorSelection::Remove(FCurveModelID CurveID,ECurvePointType PointType,FKeyHandle KeyHandle)
```

AST · строки 295–298

```
297 Вызывает Remove(CurveID, PointType, TArrayView<const FKeyHandle>(&KeyHandle, 1))
```

<a id="sym-1020738"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 300 · function

```
void FCurveEditorSelection::Remove(FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys)
```

AST · строки 300–312

```
302 Если (Keys.Num() > 0)
304   Объявляет — FKeyHandleSet& SelectedKeys = CurveToSelectedKeys.FindOrAdd(CurveID);
305   Перебор — for (FKeyHandle Key : Keys)
307     Вызывает SelectedKeys.Remove(Key, PointType)
310   Вызывает PostChangesMade()
```

<a id="sym-1020739"></a>

## FCurveEditorSelection::Remove

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 314 · function

```
void FCurveEditorSelection::Remove(FCurveModelID InCurveID)
```

AST · строки 314–318

```
316 Вызывает CurveToSelectedKeys.Remove(InCurveID)
317 Вызывает PostChangesMade()
```

<a id="sym-1020740"></a>

## FKeyHandleSet::Add

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 320 · function

```
void FKeyHandleSet::Add(FKeyHandle Handle,ECurvePointType PointType)
```

AST · строки 320–329

```
322 Объявляет — int32 ExistingIndex = Algo::LowerBound(SortedHandles, Handle);
323 Если (ExistingIndex >= SortedHandles.Num() || SortedHandles[ExistingIndex] != Handle)
325   Вызывает SortedHandles.Insert(Handle, ExistingIndex)
328 Вызывает EnumAddFlags(HandleToPointType.FindOrAdd(Handle), PointType)
```

<a id="sym-1020741"></a>

## FKeyHandleSet::Toggle

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 331 · function

```
void FKeyHandleSet::Toggle(FKeyHandle Handle,ECurvePointType PointType)
```

AST · строки 331–353

```
333 Объявляет — int32 ExistingIndex = Algo::LowerBound(SortedHandles, Handle);
334 Если (ExistingIndex < SortedHandles.Num() && SortedHandles[ExistingIndex] == Handle)
336   Если (HandleToPointType.Contains(Handle))
338     Вызывает EnumRemoveFlags(HandleToPointType.FindChecked(Handle), PointType)
340     Если (HandleToPointType.FindChecked(Handle) == ECurvePointType::None)
342       Вызывает HandleToPointType.FindAndRemoveChecked(Handle)
343       Вызывает SortedHandles.RemoveAt(ExistingIndex, EAllowShrinking::No)
347 Иначе
349   Вызывает SortedHandles.Insert(Handle, ExistingIndex)
351   Вызывает EnumAddFlags(HandleToPointType.FindOrAdd(Handle), PointType)
```

<a id="sym-1020742"></a>

## FKeyHandleSet::Remove

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 355 · function

```
void FKeyHandleSet::Remove(FKeyHandle Handle,ECurvePointType PointType)
```

AST · строки 355–371

```
357 Объявляет — int32 ExistingIndex = Algo::LowerBound(SortedHandles, Handle);
358 Если (ExistingIndex < SortedHandles.Num() && SortedHandles[ExistingIndex] == Handle)
360   Если (HandleToPointType.Contains(Handle))
362     Вызывает EnumRemoveFlags(HandleToPointType.FindChecked(Handle), PointType)
364     Если (HandleToPointType.FindChecked(Handle) == ECurvePointType::None)
366       Вызывает HandleToPointType.FindAndRemoveChecked(Handle)
367       Вызывает SortedHandles.RemoveAt(ExistingIndex, EAllowShrinking::No)
```

<a id="sym-1020743"></a>

## FKeyHandleSet::Replace

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 373 · function

```
void FKeyHandleSet::Replace(const TArrayView<const FKeyHandle> & InKeys,const ECurvePointType InPointType)
```

AST · строки 373–390

```
375 Вызывает SortedHandles.Reset(InKeys.Num())
376 Вызывает HandleToPointType.Empty(InKeys.Num())
378 Перебор — for (const FKeyHandle Key : InKeys)
380   Вызывает HandleToPointType.FindOrAdd(Key, InPointType)
383 Вызывает SortedHandles.Reserve(HandleToPointType.Num())
384 Перебор — for (const TPair<FKeyHandle, ECurvePointType>& Pair : HandleToPointType)
386   Вызывает SortedHandles.Add(Pair.Key)
389 Вызывает SortedHandles.Sort()
```

<a id="sym-1020744"></a>

## FKeyHandleSet::Contains

Source/Editor/CurveEditor/Private/CurveEditorSelection.cpp, строка 392 · function

```
bool FKeyHandleSet::Contains(FKeyHandle Handle,ECurvePointType PointType) const
```

AST · строки 392–400

```
394 Если (Algo::BinarySearch(SortedHandles, Handle) != INDEX_NONE && HandleToPointType.Contains(Handle))
396   Возвращает EnumHasAnyFlags(HandleToPointType.FindChecked(Handle), PointType)
399 Возвращает false
```

<a id="sym-1020745"></a>

## UE::CurveEditor::KeySelection::FAddInternal::FAddInternal

Source/Editor/CurveEditor/Private/CurveEditorSelectionPrivate.h, строка 17 · function

```
UE::CurveEditor::KeySelection::FAddInternal::FAddInternal(FCurveEditorSelection & Selection,FCurveModelID CurveID,ECurvePointType PointType,TArrayView<const FKeyHandle> Keys,bool bIncrementSerialNumber=true)
```

Передаёт управление Selection.AddInternal с аргументами CurveID, PointType, Keys, bIncrementSerialNumber. Сам вызов записан как отдельная инструкция.

AST · строки 17–23

```
22 Вызывает Selection.AddInternal(CurveID, PointType, Keys, bIncrementSerialNumber)
```

<a id="sym-1020746"></a>

## UE::CurveEditor::KeySelection::FSetSerialNumber::FSetSerialNumber

Source/Editor/CurveEditor/Private/CurveEditorSelectionPrivate.h, строка 31 · function

```
UE::CurveEditor::KeySelection::FSetSerialNumber::FSetSerialNumber(FCurveEditorSelection & Selection,int32 NewSerialNumber)
```

Выполняет присваивание Selection.SerialNumber из NewSerialNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–36

```
35 Записывает в Selection.SerialNumber значение NewSerialNumber
```

<a id="sym-1020747"></a>

## UE::CurveEditor::KeySelection::FIncrementOnSelectionChangedSuppressionCount::FIncrementOnSelectionChangedSuppressionCount

Source/Editor/CurveEditor/Private/CurveEditorSelectionPrivate.h, строка 44 · function

```
UE::CurveEditor::KeySelection::FIncrementOnSelectionChangedSuppressionCount::FIncrementOnSelectionChangedSuppressionCount(FCurveEditorSelection & Selection)
```

Передаёт управление Selection.IncrementOnSelectionChangedSuppressionCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–49

```
48 Вызывает Selection.IncrementOnSelectionChangedSuppressionCount()
```

<a id="sym-1020748"></a>

## UE::CurveEditor::KeySelection::FDecrementOnSelectionChangedSuppressionCount::FDecrementOnSelectionChangedSuppressionCount

Source/Editor/CurveEditor/Private/CurveEditorSelectionPrivate.h, строка 57 · function

```
UE::CurveEditor::KeySelection::FDecrementOnSelectionChangedSuppressionCount::FDecrementOnSelectionChangedSuppressionCount(FCurveEditorSelection & Selection)
```

Передаёт управление Selection.DecrementOnSelectionChangedSuppressionCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–62

```
61 Вызывает Selection.DecrementOnSelectionChangedSuppressionCount()
```

<a id="sym-1020749"></a>

## UCurveEditorSettings::UCurveEditorSettings

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 9 · function

```
UCurveEditorSettings::UCurveEditorSettings()
```

AST · строки 9–32

```
11 Записывает в PanningMouseButton значение ECurveEditorPanningMouseButton::RightOrAltMiddle
12 Записывает в bAutoFrameCurveEditor значение true
13 Записывает в bShowTransportControls значение true
14 Записывает в bShowBars значение true
15 Записывает в FrameInputPadding значение 50
16 Записывает в FrameOutputPadding значение 50
17 Записывает в bShowBufferedCurves значение true
18 Записывает в bShowCurveEditorCurveToolTips значение true
19 Записывает в TangentVisibility значение ECurveEditorTangentVisibility::SelectedKeys
20 Записывает в ZoomPosition значение ECurveEditorZoomPosition::CurrentTime
21 Записывает в SnapAxis значение ECurveEditorSnapAxis::CESA_None
22 Записывает в bSnapTimeToSelection значение false
23 Записывает в bScrubTimeStartFromCursor значение true
24 Записывает в bCubicAddKeyPrefersUserTangent значение false
25 Записывает в bMiddleMouseButtonAddsKey значение true
27 Записывает в SelectionColor значение FLinearColor::White
28 Записывает в ParentSpaceCustomColor значение FLinearColor(.93f, .31f, .19f)
29 Записывает в WorldSpaceCustomColor значение FLinearColor(.198f, .610f, .558f)
31 Записывает в TreeViewWidth значение 0.3f
```

<a id="sym-1020750"></a>

## UCurveEditorSettings::AllowMousePan

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 34 · function

```
bool UCurveEditorSettings::AllowMousePan(const FPointerEvent & MouseEvent) const
```

AST · строки 34–56

```
36 Если (PanningMouseButton == ECurveEditorPanningMouseButton::AltMiddle)
38   Возвращает MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) && MouseEvent.IsAltDown()
40 Иначе
40   Если (PanningMouseButton == ECurveEditorPanningMouseButton::Right)
42     Возвращает MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton)
44   Иначе
44     Если (PanningMouseButton == ECurveEditorPanningMouseButton::RightOrAltMiddle)
46       Если ((MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) && MouseEvent.IsAltDown()) || (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton)))
49         Возвращает true
51       Возвращает false
55 Возвращает MouseEvent.GetEffectingButton() == EKeys::RightMouseButton
```

<a id="sym-1020751"></a>

## UCurveEditorSettings::AllowMouseEdit

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 58 · function

```
bool UCurveEditorSettings::AllowMouseEdit(const FPointerEvent & MouseEvent) const
```

AST · строки 58–81

```
61 Если (PanningMouseButton == ECurveEditorPanningMouseButton::AltMiddle)
63   Возвращает MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) && !MouseEvent.IsAltDown()
66 Иначе
66   Если (PanningMouseButton == ECurveEditorPanningMouseButton::Right)
68     Возвращает MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton)
70   Иначе
70     Если (PanningMouseButton == ECurveEditorPanningMouseButton::RightOrAltMiddle)
72       Если (MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) && !MouseEvent.IsAltDown())
74         Возвращает true
76       Возвращает false
80 Возвращает MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton
```

<a id="sym-1020752"></a>

## UCurveEditorSettings::GetAutoFrameCurveEditor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 83 · function

```
bool UCurveEditorSettings::GetAutoFrameCurveEditor() const
```

AST · строки 83–86

```
85 Возвращает bAutoFrameCurveEditor
```

<a id="sym-1020753"></a>

## UCurveEditorSettings::SetAutoFrameCurveEditor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 88 · function

```
void UCurveEditorSettings::SetAutoFrameCurveEditor(bool InbAutoFrameCurveEditor)
```

AST · строки 88–95

```
90 Если (bAutoFrameCurveEditor != InbAutoFrameCurveEditor)
92   Записывает в bAutoFrameCurveEditor значение InbAutoFrameCurveEditor
93   Вызывает SaveConfig()
```

<a id="sym-1020754"></a>

## UCurveEditorSettings::GetShowTransportControls

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 97 · function

```
bool UCurveEditorSettings::GetShowTransportControls() const
```

AST · строки 97–100

```
99 Возвращает bShowTransportControls
```

<a id="sym-1020755"></a>

## UCurveEditorSettings::SetShowTransportControls

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 102 · function

```
void UCurveEditorSettings::SetShowTransportControls(const bool bInShow)
```

AST · строки 102–109

```
104 Если (bShowTransportControls != bInShow)
106   Записывает в bShowTransportControls значение bInShow
107   Вызывает SaveConfig()
```

<a id="sym-1020756"></a>

## UCurveEditorSettings::GetShowBars

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 111 · function

```
bool UCurveEditorSettings::GetShowBars() const
```

AST · строки 111–114

```
113 Возвращает bShowBars
```

<a id="sym-1020757"></a>

## UCurveEditorSettings::SetShowBars

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 116 · function

```
void UCurveEditorSettings::SetShowBars(bool InValue)
```

AST · строки 116–123

```
118 Если (bShowBars != InValue)
120   Записывает в bShowBars значение InValue
121   Вызывает SaveConfig()
```

<a id="sym-1020758"></a>

## UCurveEditorSettings::GetFrameInputPadding

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 125 · function

```
int32 UCurveEditorSettings::GetFrameInputPadding() const
```

AST · строки 125–128

```
127 Возвращает FrameInputPadding
```

<a id="sym-1020759"></a>

## UCurveEditorSettings::SetFrameInputPadding

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 130 · function

```
void UCurveEditorSettings::SetFrameInputPadding(int32 InFrameInputPadding)
```

AST · строки 130–137

```
132 Если (FrameInputPadding != InFrameInputPadding)
134   Записывает в FrameInputPadding значение InFrameInputPadding
135   Вызывает SaveConfig()
```

<a id="sym-1020760"></a>

## UCurveEditorSettings::GetFrameOutputPadding

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 139 · function

```
int32 UCurveEditorSettings::GetFrameOutputPadding() const
```

AST · строки 139–142

```
141 Возвращает FrameOutputPadding
```

<a id="sym-1020761"></a>

## UCurveEditorSettings::SetFrameOutputPadding

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 144 · function

```
void UCurveEditorSettings::SetFrameOutputPadding(int32 InFrameOutputPadding)
```

AST · строки 144–151

```
146 Если (FrameOutputPadding != InFrameOutputPadding)
148   Записывает в FrameOutputPadding значение InFrameOutputPadding
149   Вызывает SaveConfig()
```

<a id="sym-1020762"></a>

## UCurveEditorSettings::GetShowBufferedCurves

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 153 · function

```
bool UCurveEditorSettings::GetShowBufferedCurves() const
```

AST · строки 153–156

```
155 Возвращает bShowBufferedCurves
```

<a id="sym-1020763"></a>

## UCurveEditorSettings::SetShowBufferedCurves

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 158 · function

```
void UCurveEditorSettings::SetShowBufferedCurves(bool InbShowBufferedCurves)
```

AST · строки 158–165

```
160 Если (bShowBufferedCurves != InbShowBufferedCurves)
162   Записывает в bShowBufferedCurves значение InbShowBufferedCurves
163   Вызывает SaveConfig()
```

<a id="sym-1020764"></a>

## UCurveEditorSettings::GetCubicAddKeyPrefersUserTangent

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 167 · function

```
bool UCurveEditorSettings::GetCubicAddKeyPrefersUserTangent() const
```

AST · строки 167–170

```
169 Возвращает bCubicAddKeyPrefersUserTangent
```

<a id="sym-1020765"></a>

## UCurveEditorSettings::SetCubicAddKeyPrefersUserTangent

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 172 · function

```
void UCurveEditorSettings::SetCubicAddKeyPrefersUserTangent(bool bInCubicAddKeyPrefersUserTangent)
```

AST · строки 172–179

```
174 Если (bCubicAddKeyPrefersUserTangent != bInCubicAddKeyPrefersUserTangent)
176   Записывает в bCubicAddKeyPrefersUserTangent значение bInCubicAddKeyPrefersUserTangent
177   Вызывает SaveConfig()
```

<a id="sym-1020766"></a>

## UCurveEditorSettings::GetShowCurveEditorCurveToolTips

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 181 · function

```
bool UCurveEditorSettings::GetShowCurveEditorCurveToolTips() const
```

AST · строки 181–184

```
183 Возвращает bShowCurveEditorCurveToolTips
```

<a id="sym-1020767"></a>

## UCurveEditorSettings::SetShowCurveEditorCurveToolTips

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 186 · function

```
void UCurveEditorSettings::SetShowCurveEditorCurveToolTips(bool InbShowCurveEditorCurveToolTips)
```

AST · строки 186–193

```
188 Если (bShowCurveEditorCurveToolTips != InbShowCurveEditorCurveToolTips)
190   Записывает в bShowCurveEditorCurveToolTips значение InbShowCurveEditorCurveToolTips
191   Вызывает SaveConfig()
```

<a id="sym-1020768"></a>

## UCurveEditorSettings::GetTangentVisibility

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 195 · function

```
ECurveEditorTangentVisibility UCurveEditorSettings::GetTangentVisibility() const
```

AST · строки 195–198

```
197 Возвращает TangentVisibility
```

<a id="sym-1020769"></a>

## UCurveEditorSettings::SetTangentVisibility

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 200 · function

```
void UCurveEditorSettings::SetTangentVisibility(ECurveEditorTangentVisibility InTangentVisibility)
```

AST · строки 200–207

```
202 Если (TangentVisibility != InTangentVisibility)
204   Записывает в TangentVisibility значение InTangentVisibility
205   Вызывает SaveConfig()
```

<a id="sym-1020770"></a>

## UCurveEditorSettings::GetZoomPosition

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 209 · function

```
ECurveEditorZoomPosition UCurveEditorSettings::GetZoomPosition() const
```

AST · строки 209–212

```
211 Возвращает ZoomPosition
```

<a id="sym-1020771"></a>

## UCurveEditorSettings::SetZoomPosition

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 214 · function

```
void UCurveEditorSettings::SetZoomPosition(ECurveEditorZoomPosition InZoomPosition)
```

AST · строки 214–221

```
216 Если (ZoomPosition != InZoomPosition)
218   Записывает в ZoomPosition значение InZoomPosition
219   Вызывает SaveConfig()
```

<a id="sym-1020772"></a>

## UCurveEditorSettings::GetSnapAxis

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 223 · function

```
ECurveEditorSnapAxis UCurveEditorSettings::GetSnapAxis() const
```

AST · строки 223–226

```
225 Возвращает SnapAxis
```

<a id="sym-1020773"></a>

## UCurveEditorSettings::SetSnapAxis

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 228 · function

```
void UCurveEditorSettings::SetSnapAxis(ECurveEditorSnapAxis InSnapAxis)
```

AST · строки 228–235

```
230 Если (SnapAxis != InSnapAxis)
232   Записывает в SnapAxis значение InSnapAxis
233   Вызывает SaveConfig()
```

<a id="sym-1020774"></a>

## UCurveEditorSettings::GetSnapTimeToSelection

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 237 · function

```
bool UCurveEditorSettings::GetSnapTimeToSelection() const
```

AST · строки 237–240

```
239 Возвращает bSnapTimeToSelection
```

<a id="sym-1020775"></a>

## UCurveEditorSettings::SetSnapTimeToSelection

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 242 · function

```
void UCurveEditorSettings::SetSnapTimeToSelection(bool bInSnapTimeToSelection)
```

AST · строки 242–249

```
244 Если (bSnapTimeToSelection != bInSnapTimeToSelection)
246   Записывает в bSnapTimeToSelection значение bInSnapTimeToSelection
247   Вызывает SaveConfig()
```

<a id="sym-1020776"></a>

## UCurveEditorSettings::GetSelectionColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 251 · function

```
FLinearColor UCurveEditorSettings::GetSelectionColor() const
```

AST · строки 251–254

```
253 Возвращает SelectionColor
```

<a id="sym-1020777"></a>

## UCurveEditorSettings::SetSelectionColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 256 · function

```
void UCurveEditorSettings::SetSelectionColor(const FLinearColor & InColor)
```

AST · строки 256–263

```
258 Если (SelectionColor != InColor)
260   Записывает в SelectionColor значение InColor
261   Вызывает SaveConfig()
```

<a id="sym-1020778"></a>

## UCurveEditorSettings::GetCustomColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 265 · function

```
TOptional<FLinearColor> UCurveEditorSettings::GetCustomColor(UClass * InClass,const FString & InPropertyName) const
```

AST · строки 265–278

```
267 Объявляет — TOptional<FLinearColor> Color;
268 Перебор — for (const FCustomColorForChannel& CustomColor : CustomColors)
270   Объявляет — UClass* Class = CustomColor.Object.LoadSynchronous();
271   Если (Class == InClass && CustomColor.PropertyName == InPropertyName)
273     Записывает в Color значение CustomColor.Color
274     Выходит из ближайшего цикла или switch — break;
277 Возвращает Color
```

<a id="sym-1020779"></a>

## UCurveEditorSettings::SetCustomColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 279 · function

```
void UCurveEditorSettings::SetCustomColor(UClass * InClass,const FString & InPropertyName,FLinearColor InColor)
```

AST · строки 279–298

```
281 Объявляет — TOptional<FLinearColor> Color;
282 Перебор — for (FCustomColorForChannel& CustomColor : CustomColors)
284   Объявляет — UClass* Class = CustomColor.Object.LoadSynchronous();
285   Если (Class == InClass && CustomColor.PropertyName == InPropertyName)
287     Записывает в CustomColor.Color значение InColor
288     Вызывает SaveConfig()
289     Завершает вызов без значения
292 Объявляет — FCustomColorForChannel NewColor;
293 Записывает в NewColor.Object значение InClass
294 Записывает в NewColor.PropertyName значение InPropertyName
295 Записывает в NewColor.Color значение InColor
296 Вызывает CustomColors.Add(NewColor)
297 Вызывает SaveConfig()
```

<a id="sym-1020780"></a>

## UCurveEditorSettings::DeleteCustomColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 300 · function

```
void UCurveEditorSettings::DeleteCustomColor(UClass * InClass,const FString & InPropertyName)
```

AST · строки 300–314

```
302 Объявляет — TOptional<FLinearColor> Color;
303 Цикл — for (int32 Index = 0;Index < CustomColors.Num(); ++Index)
305   Объявляет — FCustomColorForChannel& CustomColor = CustomColors[Index];
306   Объявляет — UClass* Class = CustomColor.Object.LoadSynchronous();
307   Если (Class == InClass && CustomColor.PropertyName == InPropertyName)
309     Вызывает CustomColors.RemoveAt(Index)
310     Вызывает SaveConfig()
311     Завершает вызов без значения
```

<a id="sym-1020781"></a>

## UCurveEditorSettings::GetSpaceSwitchColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 316 · function

```
TOptional<FLinearColor> UCurveEditorSettings::GetSpaceSwitchColor(const FString & InControlName) const
```

AST · строки 316–340

```
318 Объявляет — TOptional<FLinearColor> Color;
320 Если (InControlName == FString(TEXT("Parent")))
322   Записывает в Color значение ParentSpaceCustomColor
324 Иначе
324   Если (InControlName == FString(TEXT("World")))
326     Записывает в Color значение WorldSpaceCustomColor
328   Иначе
330     Перебор — for (const FCustomColorForSpaceSwitch& CustomColor : ControlSpaceCustomColors)
332       Если (CustomColor.ControlName == InControlName)
334         Записывает в Color значение CustomColor.Color
335         Выходит из ближайшего цикла или switch — break;
339 Возвращает Color
```

<a id="sym-1020782"></a>

## UCurveEditorSettings::SetSpaceSwitchColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 342 · function

```
void UCurveEditorSettings::SetSpaceSwitchColor(const FString & InControlName,FLinearColor InColor)
```

AST · строки 342–372

```
344 Если (InControlName == FString(TEXT("Parent")))
346   Записывает в ParentSpaceCustomColor значение InColor
347   Вызывает SaveConfig()
349 Иначе
349   Если (InControlName == FString(TEXT("World")))
351     Записывает в WorldSpaceCustomColor значение InColor
352     Вызывает SaveConfig()
354   Иначе
356     Объявляет — TOptional<FLinearColor> Color;
357     Перебор — for (FCustomColorForSpaceSwitch& CustomColor : ControlSpaceCustomColors)
359       Если (CustomColor.ControlName == InControlName)
361         Записывает в CustomColor.Color значение InColor
362         Вызывает SaveConfig()
363         Завершает вызов без значения
366     Объявляет — FCustomColorForSpaceSwitch NewColor;
367     Записывает в NewColor.ControlName значение InControlName
368     Записывает в NewColor.Color значение InColor
369     Вызывает ControlSpaceCustomColors.Add(NewColor)
370     Вызывает SaveConfig()
```

<a id="sym-1020783"></a>

## UCurveEditorSettings::DeleteSpaceSwitchColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 374 · function

```
void UCurveEditorSettings::DeleteSpaceSwitchColor(const FString & InControlName)
```

AST · строки 374–387

```
376 Объявляет — TOptional<FLinearColor> Color;
377 Цикл — for (int32 Index = 0; Index < ControlSpaceCustomColors.Num(); ++Index)
379   Объявляет — FCustomColorForSpaceSwitch& CustomColor = ControlSpaceCustomColors[Index];
380   Если (CustomColor.ControlName == InControlName)
382     Вызывает ControlSpaceCustomColors.RemoveAt(Index)
383     Вызывает SaveConfig()
384     Завершает вызов без значения
```

<a id="sym-1020784"></a>

## UCurveEditorSettings::GetScrubTimeStartFromCursor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 389 · function

```
bool UCurveEditorSettings::GetScrubTimeStartFromCursor() const
```

AST · строки 389–392

```
391 Возвращает bScrubTimeStartFromCursor
```

<a id="sym-1020785"></a>

## UCurveEditorSettings::SetScrubTimeStartFromCursor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 394 · function

```
void UCurveEditorSettings::SetScrubTimeStartFromCursor(bool bInValue)
```

AST · строки 394–401

```
396 Если (bScrubTimeStartFromCursor != bInValue)
398   Записывает в bScrubTimeStartFromCursor значение bInValue
399   Вызывает SaveConfig()
```

<a id="sym-1020786"></a>

## UCurveEditorSettings::GetMiddleMouseButtonAddsKey

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 403 · function

```
bool UCurveEditorSettings::GetMiddleMouseButtonAddsKey() const
```

AST · строки 403–406

```
405 Возвращает bMiddleMouseButtonAddsKey
```

<a id="sym-1020787"></a>

## UCurveEditorSettings::SetMiddleMouseButtonAddsKey

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 408 · function

```
void UCurveEditorSettings::SetMiddleMouseButtonAddsKey(bool bInValue)
```

AST · строки 408–415

```
410 Если (bMiddleMouseButtonAddsKey != bInValue)
412   Записывает в bMiddleMouseButtonAddsKey значение bInValue
413   Вызывает SaveConfig()
```

<a id="sym-1020788"></a>

## UCurveEditorSettings::GetNextRandomColor

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 417 · function

```
FLinearColor UCurveEditorSettings::GetNextRandomColor()
```

AST · строки 417–440

```
419 Объявляет — static TArray<FLinearColor> IndexedColor;
420 Объявляет — static int32 NextIndex = 0;
421 Если (IndexedColor.Num() == 0)
423   Вызывает IndexedColor.Add(FLinearColor(.904f, .323f, .539f))
424   Вызывает IndexedColor.Add(FLinearColor(.552f, .737f, .328f))
425   Вызывает IndexedColor.Add(FLinearColor(.947f, .418f, .219f))
426   Вызывает IndexedColor.Add(FLinearColor(.156f, .624f, .921f))
427   Вызывает IndexedColor.Add(FLinearColor(.921f, .314f, .337f))
428   Вызывает IndexedColor.Add(FLinearColor(.361f, .651f, .332f))
429   Вызывает IndexedColor.Add(FLinearColor(.982f, .565f, .254f))
430   Вызывает IndexedColor.Add(FLinearColor(.246f, .223f, .514f))
431   Вызывает IndexedColor.Add(FLinearColor(.208f, .386f, .687f))
432   Вызывает IndexedColor.Add(FLinearColor(.223f, .590f, .337f))
433   Вызывает IndexedColor.Add(FLinearColor(.230f, .291f, .591f))
435 Объявляет — FLinearColor Color = IndexedColor[NextIndex];
436 Операция — ++NextIndex
437 Объявляет — int32 NewIndex = (NextIndex % IndexedColor.Num());
438 Записывает в NextIndex значение NewIndex
439 Возвращает Color
```

<a id="sym-1020789"></a>

## UCurveEditorSettings::SetTreeViewWidth

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 442 · function

```
void UCurveEditorSettings::SetTreeViewWidth(const float InTreeViewWidth)
```

AST · строки 442–449

```
444 Если (InTreeViewWidth != TreeViewWidth)
446   Записывает в TreeViewWidth значение InTreeViewWidth
447   Вызывает SaveConfig()
```

<a id="sym-1020790"></a>

## UCurveEditorSettings::SetMarqueePointSensitivity

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 451 · function

```
void UCurveEditorSettings::SetMarqueePointSensitivity(const float InMarqueePointSensitivity)
```

AST · строки 451–458

```
453 Если (InMarqueePointSensitivity != MarqueePointSensitivity)
455   Записывает в MarqueePointSensitivity значение InMarqueePointSensitivity
456   Вызывает SaveConfig()
```

<a id="sym-1020791"></a>

## UCurveEditorSettings::SetShowValueIndicators

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 460 · function

```
void UCurveEditorSettings::SetShowValueIndicators(bool bValue)
```

AST · строки 460–468

```
462 Если (bValue != bShowValueIndicators)
464   Записывает в bShowValueIndicators значение bValue
465   Вызывает OnShowValueIndicatorsChangedEvent.Broadcast()
466   Вызывает SaveConfig()
```

<a id="sym-1020792"></a>

## UCurveEditorSettings::PostEditChangeProperty

Source/Editor/CurveEditor/Private/CurveEditorSettings.cpp, строка 470 · function

```
void UCurveEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 470–486

```
472 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
473 Объявляет — FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
474 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCurveEditorSettings, CustomColors) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UCurveEditorSettings, CustomColors))
477   Вызывает OnCustomColorsChangedEvent.Broadcast()
479 Иначе
479   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCurveEditorSettings, SnapAxis) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UCurveEditorSettings, SnapAxis))
482     Вызывает OnAxisSnappingChangedEvent.Broadcast()
485 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1020793"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Editor/CurveEditor/Private/CurveEditorTrace.h, строка 7 · prototype

```
UE_TRACE_CHANNEL_EXTERN(CurveEditorChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

<a id="sym-1020794"></a>

## FCurveEditorViewRegistry::FCurveEditorViewRegistry

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.cpp, строка 16 · function

```
FCurveEditorViewRegistry::FCurveEditorViewRegistry()
```

Выполняет присваивание NextViewID из ECurveEditorViewID::CUSTOM_START. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в NextViewID значение ECurveEditorViewID::CUSTOM_START
```

<a id="sym-1020795"></a>

## FCurveEditorViewRegistry::Get

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.cpp, строка 21 · function

```
FCurveEditorViewRegistry & FCurveEditorViewRegistry::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FCurveEditorViewRegistry Singleton;
24 Возвращает Singleton
```

<a id="sym-1020796"></a>

## FCurveEditorViewRegistry::RegisterCustomView

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.cpp, строка 27 · function

```
ECurveEditorViewID FCurveEditorViewRegistry::RegisterCustomView(const FOnCreateCurveEditorView & InCreateViewDelegate)
```

AST · строки 27–43

```
29 Вызывает ensureMsgf(NextViewID != ECurveEditorViewID::Invalid, TEXT("Maximum limit for registered curve editor views (64) reached."))
30 Если (NextViewID == ECurveEditorViewID::Invalid)
32   Возвращает NextViewID
35 Вызывает CustomViews.Add(NextViewID, InCreateViewDelegate)
37 Объявляет — ECurveEditorViewID ThisViewID = NextViewID;
40 Записывает в NextViewID значение ECurveEditorViewID( ((__underlying_type(ECurveEditorViewID))NextViewID) << 1 )
42 Возвращает ThisViewID
```

<a id="sym-1020797"></a>

## FCurveEditorViewRegistry::UnregisterCustomView

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.cpp, строка 45 · function

```
void FCurveEditorViewRegistry::UnregisterCustomView(ECurveEditorViewID ViewID)
```

Передаёт управление CustomViews.Remove с аргументами ViewID. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает CustomViews.Remove(ViewID)
```

<a id="sym-1020798"></a>

## FCurveEditorViewRegistry::ConstructView

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.cpp, строка 50 · function

```
TSharedPtr<SCurveEditorView> FCurveEditorViewRegistry::ConstructView(ECurveEditorViewID ViewID,TWeakPtr<FCurveEditor> WeakCurveEditor)
```

AST · строки 50–77

```
52 Вызывает checkf(ViewID != ECurveEditorViewID::Invalid, TEXT("Invalid view ID specified"))
54 Выбор ветви — switch (ViewID)
56   Ветка ECurveEditorViewID::Absolute
57     Возвращает SNew(SCurveEditorViewAbsolute, WeakCurveEditor) .AutoSize(false)
60   Ветка ECurveEditorViewID::Normalized
61     Возвращает SNew(SCurveEditorViewNormalized, WeakCurveEditor) .AutoSize(false)
65   Ветка ECurveEditorViewID::Stacked
66     Возвращает SNew(SCurveEditorViewStacked, WeakCurveEditor)
70 Объявляет — FOnCreateCurveEditorView* Handler = CustomViews.Find(ViewID);
71 Если (Handler && Handler->IsBound())
73   Возвращает Handler->Execute(WeakCurveEditor)
76 Возвращает nullptr
```

<a id="sym-1020799"></a>

## FCurveEditorViewRegistry::Get

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.h, строка 24 · prototype

```
FCurveEditorViewRegistry & FCurveEditorViewRegistry::Get()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020795)

Комментарий исходника

```
Singleton access to the view registry
```

<a id="sym-1020800"></a>

## FCurveEditorViewRegistry::RegisterCustomView

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.h, строка 34 · prototype

```
ECurveEditorViewID FCurveEditorViewRegistry::RegisterCustomView(const FOnCreateCurveEditorView & InCreateViewDelegate)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020796)

Комментарий исходника

```
Register a new view type
@note: A maximum of 64 registered view types are supported. View type IDs are not recycled.

@param InCreateViewDelegate    (required) A bound delegate that creates a new instance of the view widget. Delegate signature is TSharedRef<SCurveEditorView> Function(TWeakPtr<FCurveEditor>);
@return A new custom view ID that identifies the registered view type. Any curve models that wish to support this view must |= this enum to its FCurveModel::SupportedViews;
```

<a id="sym-1020801"></a>

## FCurveEditorViewRegistry::UnregisterCustomView

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.h, строка 42 · prototype

```
void FCurveEditorViewRegistry::UnregisterCustomView(ECurveEditorViewID ViewID)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020797)

Комментарий исходника

```
Unregister a previously registered view type

@param ViewID                  The view ID obtained from calling RegisterCustomView. Must be >= ECurveEditorViewID::CUSTOM_START
```

<a id="sym-1020802"></a>

## FCurveEditorViewRegistry::ConstructView

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.h, строка 52 · prototype

```
TSharedPtr<SCurveEditorView> FCurveEditorViewRegistry::ConstructView(ECurveEditorViewID ViewID,TWeakPtr<FCurveEditor> WeakCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020798)

Комментарий исходника

```
Construct an instance of a view widget from its identifier

@param ViewID                  The Identifier of the view to create. Must be a single ID, not a bitwise combination of IDs.
@param WeakCurveEditor         A weak pointer to the curve editor on which the view is to be added.
@return A new curve editor view widget, or nullptr if the ViewID does not correspond to a registered view type.
```

<a id="sym-1020803"></a>

## FCurveEditorViewRegistry::FCurveEditorViewRegistry

Source/Editor/CurveEditor/Private/CurveEditorViewRegistry.h, строка 56 · prototype

```
FCurveEditorViewRegistry::FCurveEditorViewRegistry()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020794)

<a id="sym-1020804"></a>

## FCurveModel::GetOwningObjectOrOuter

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 13 · function

```
UObject * FCurveModel::GetOwningObjectOrOuter(UClass * Class) const
```

AST · строки 13–21

```
15 Объявляет — UObject* Obj = GetOwningObject();
16 Если (Obj && Class && Obj->IsA(Class))
18   Возвращает Obj
20 Возвращает Obj ? Obj->GetTypedOuter(Class) : nullptr
```

<a id="sym-1020805"></a>

## FCurveModel::GetAllKeys

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 23 · function

```
void FCurveModel::GetAllKeys(TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 23–29

```
25 Вызывает GetKeys( TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), OutKeyHandles )
```

<a id="sym-1020806"></a>

## FCurveModel::PutKeys

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 31 · function

```
void FCurveModel::PutKeys(TConstArrayView<FKeyHandle> InKeys,TConstArrayView<FKeyPosition> InKeyPositions,TConstArrayView<FKeyAttributes> InAttributes)
```

AST с фрагментами · строки 31–58

```
35 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FCurveModel::PutKeys) const
37 Объявляет — int32 Num = InKeys.Num();
38 Если (ensure(InKeyPositions.Num() == Num && InAttributes.Num() == Num))
40   Вызывает RemoveKeys(InKeys, 0.0)
42   Объявляет — TArray<TOptional<FKeyHandle>> OptionalAddedHandles;
43   Вызывает OptionalAddedHandles.SetNum(InKeys.Num())
44   Объявляет — TArrayView<TOptional<FKeyHandle>> NewKeyHandlesView = MakeArrayView(OptionalAddedHandles);
45   Вызывает AddKeys(InKeyPositions, InAttributes, &NewKeyHandlesView)
47   Объявляет — TArray<FKeyHandle> AddedKeyHandles;
48   Вызывает Algo::TransformIf(OptionalAddedHandles, AddedKeyHandles, [](const TOptional<FKeyHandle>& Handle){ return Handle.IsSet(); }, [](const TOptional<FKeyHandle>& Handle){ return *Handle; } )
53   Если (ensure(AddedKeyHandles.Num() == Num))
55     Вызывает ReplaceKeyHandles(AddedKeyHandles, InKeys)
```

<a id="sym-1020807"></a>

## FCurveModel::PutKeys::__anonabde2ce70102

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 49 · function

```
FCurveModel::PutKeys::__anonabde2ce70102(const TOptional<FKeyHandle>& Handle)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает Handle.IsSet()
```

<a id="sym-1020808"></a>

## FCurveModel::PutKeys::__anonabde2ce70202

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 50 · function

```
FCurveModel::PutKeys::__anonabde2ce70202(const TOptional<FKeyHandle>& Handle)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает *Handle
```

<a id="sym-1020809"></a>

## FCurveModel::GetClosestKeysTo

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 60 · function

```
void FCurveModel::GetClosestKeysTo(double InTime,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 60–101

```
63 Объявляет — double MinTime, MaxTime;
64 Вызывает GetTimeRange(MinTime, MaxTime)
65 Объявляет — double MinValue, MaxValue;
66 Вызывает GetValueRange(MinValue, MaxValue)
68 Объявляет — TArray<FKeyHandle> AllHandles;
69 Вызывает GetKeys(MinTime, MaxTime, MinValue, MaxValue, AllHandles)
70 Если (AllHandles.IsEmpty())
72   Завершает вызов без значения
75 Объявляет — TArray<FKeyPosition> AllPositions;
76 Вызывает AllPositions.SetNumUninitialized(AllHandles.Num())
77 Вызывает GetKeyPositions(AllHandles, AllPositions)
82 Объявляет — double CurrentClosestLeftTime = MinTime - 1.0;
83 Объявляет — double CurrentClosestRightTime = MaxTime + 1.0;
84 Цикл — for (int32 Index = 0; Index < AllPositions.Num(); ++Index)
86   Объявляет — const FKeyHandle& KeyHandle = AllHandles[Index];
87   Объявляет — const double CurrentTime = AllPositions[Index].InputValue;
89   Если (CurrentTime <= InTime && CurrentClosestLeftTime < CurrentTime)
91     Записывает в CurrentClosestLeftTime значение CurrentTime
92     Записывает в OutPreviousKeyHandle значение KeyHandle
95   Если (CurrentTime >= InTime && CurrentClosestRightTime > CurrentTime)
97     Записывает в CurrentClosestRightTime значение CurrentTime
98     Записывает в OutNextKeyHandle значение KeyHandle
```

<a id="sym-1020810"></a>

## FCurveModel::SetKeyAttributes

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 103 · function

```
void FCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,const FKeyAttributes & InKeyAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 103–114

```
105 Объявляет — TArray<FKeyAttributes> ExpandedAttributes;
106 Вызывает ExpandedAttributes.Reserve(InKeys.Num())
108 Перебор — for (FKeyHandle Handle : InKeys)
110   Вызывает ExpandedAttributes.Add(InKeyAttributes)
113 Вызывает SetKeyAttributes(InKeys, ExpandedAttributes)
```

<a id="sym-1020811"></a>

## FCurveModel::AddKey

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 116 · function

```
TOptional<FKeyHandle> FCurveModel::AddKey(const FKeyPosition & NewKeyPosition,const FKeyAttributes & InAttributes)
```

AST · строки 116–122

```
118 Объявляет — TOptional<FKeyHandle> Handle;
119 Объявляет — TArrayView<TOptional<FKeyHandle>> Handles = MakeArrayView(&Handle, 1);
120 Вызывает AddKeys(TArrayView<const FKeyPosition>(&NewKeyPosition, 1), TArrayView<const FKeyAttributes>(&InAttributes, 1), &Handles)
121 Возвращает Handle
```

<a id="sym-1020812"></a>

## FCurveModel::OpenChangeScope

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 124 · function

```
void FCurveModel::OpenChangeScope()
```

AST · строки 124–131

```
126 Операция — ++ChangeScopeCounter
127 Если (ChangeScopeCounter == 1)
129   Вызывает OnOpenRootChangeScope()
```

<a id="sym-1020813"></a>

## FCurveModel::CloseChangeScope

Source/Editor/CurveEditor/Private/CurveModel.cpp, строка 133 · function

```
void FCurveModel::CloseChangeScope()
```

AST · строки 133–145

```
135 Если (!ensure(ChangeScopeCounter > 0))
137   Завершает вызов без значения
140 Операция — --ChangeScopeCounter
141 Если (ChangeScopeCounter == 0)
143   Вызывает OnCloseRootChangeScope()
```

<a id="sym-1020814"></a>

## UE::CurveEditor::MarqueeDetail::FindOverlappingPoints

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 27 · function

```
TArray<FCurvePointHandle> UE::CurveEditor::MarqueeDetail::FindOverlappingPoints(const FSlateRect & Marquee,const FCurveEditor * CurveEditor,const SCurveEditorView * LockedToView)
```

AST · строки 27–66

```
31 Объявляет — TArray<FCurvePointHandle> AllPoints;
33 Если (LockedToView)
35   Вызывает LockedToView->GetPointsThenCurveWithinWidgetRange(Marquee, &AllPoints)
37 Иначе
39   Объявляет — const TSharedPtr<SCurveEditorPanel> CurveEditorPanel = CurveEditor->GetPanel();
41   Объявляет — const FGeometry ViewContainerGeometry = CurveEditorPanel->GetViewContainerGeometry();
42   Объявляет — const FSlateLayoutTransform InverseContainerTransform = ViewContainerGeometry.GetAccumulatedLayoutTransform().Inverse();
43   Перебор — for (TSharedPtr<SCurveEditorView> View : CurveEditorPanel->GetViews())
45     Объявляет — const FGeometry& LocalGeometry = View->GetCachedGeometry();
46     Объявляет — const FSlateLayoutTransform ContainerToView = InverseContainerTransform.Concatenate( LocalGeometry.GetAccumulatedLayoutTransform() ).Inverse();
50     Объявляет — const FSlateRect UnclippedLocalMarquee = FSlateRect( ContainerToView.TransformPoint(Marquee.GetTopLeft2f()), ContainerToView.TransformPoint(Marquee.GetBottomRight2f()) );
54     Объявляет — const FSlateRect ClippedLocalMarquee = UnclippedLocalMarquee.IntersectionWith( FSlateRect(FVector2D(0.f,0.f), LocalGeometry.GetLocalSize()) );
58     Если (ClippedLocalMarquee.IsValid() && !ClippedLocalMarquee.IsEmpty())
60       Вызывает View->GetPointsThenCurveWithinWidgetRange(ClippedLocalMarquee, &AllPoints)
65 Возвращает AllPoints
```

<a id="sym-1020815"></a>

## UE::CurveEditor::MarqueeDetail::RestrictSelectionToEitherPointsOrTangents

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 68 · function

```
void UE::CurveEditor::MarqueeDetail::RestrictSelectionToEitherPointsOrTangents(bool bPreferPointSelection,FCurveEditor * CurveEditor)
```

AST · строки 68–100

```
70 Объявляет — TArray<FCurvePointHandle> CurvePointsToRemove;
71 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
73   Перебор — for (FKeyHandle Handle : Pair.Value.AsArray())
75     Объявляет — ECurvePointType PointType = Pair.Value.PointType(Handle);
77     Если (bPreferPointSelection)
80       Если (PointType != ECurvePointType::Key)
82         Вызывает CurvePointsToRemove.Add(FCurvePointHandle(Pair.Key, PointType, Handle))
85     Иначе
88       Если (PointType == ECurvePointType::Key)
90         Вызывает CurvePointsToRemove.Add(FCurvePointHandle(Pair.Key, PointType, Handle))
96 Перебор — for (const FCurvePointHandle& Point : CurvePointsToRemove)
98   Вызывает CurveEditor->Selection.Remove(Point)
```

<a id="sym-1020816"></a>

## UE::CurveEditor::MarqueeDetail::GetSelectionPreferences

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 107 · function

```
FSelectionPreferences UE::CurveEditor::MarqueeDetail::GetSelectionPreferences(const TArray<FCurvePointHandle> & AllPoints,const FCurveEditor * CurveEditor,const bool bAnyModifiersKeysDown)
```

AST · строки 107–150

```
111 Объявляет — const bool bSelectionContainsKeys = Algo::AnyOf(CurveEditor->Selection.GetAll(), [](const TPair<FCurveModelID, FKeyHandleSet>& Pair) { const FKeyHandleSet& HandleSet = Pair.Value; return Algo::AnyOf(Pair.Value.AsArray(), [&HandleSet](const FKeyHandle& Handle) { return HandleSet.PointType(Handle) == ECurvePointType::Key; } ); });
118 Объявляет — const bool bSelectionContainsTangents = Algo::AnyOf(CurveEditor->Selection.GetAll(), [](const TPair<FCurveModelID, FKeyHandleSet>& Pair) { const FKeyHandleSet& HandleSet = Pair.Value; return Algo::AnyOf(Pair.Value.AsArray(), [&HandleSet](const FKeyHandle& Handle) { const ECurvePointType PointType = HandleSet.PointType(Handle); return PointType == ECurvePointType::ArriveTangent || PointType == ECurvePointType::LeaveTangent; }); });
128 Если (bSelectionContainsKeys && bSelectionContainsTangents)
130   Возвращает { false, false }
133 Объявляет — const bool bMarqueeHasAnyKeys = Algo::AnyOf(AllPoints, [](const FCurvePointHandle& Point) { return Point.PointType == ECurvePointType::Key; } );
138 Объявляет — const bool bPreferPointSelection = (bMarqueeHasAnyKeys && !bAnyModifiersKeysDown) // If the selection already contains keys, also prefer selecting keys, i.e. don't add tangents to the pre-existing key selection... [1] || (bAnyModifiersKeysDown && bSelectionContainsKeys) // If modifying the selection, prefer keys only if the selection does not contain tangents. || (bMarqueeHasAnyKeys && bAnyModifiersKeysDown && !bSelectionContainsTangents);
145 Объявляет — const bool bPreferTangentSelection = !bPreferPointSelection // [1] ... likewise if modifying the selection, prefer selecting tangents && bAnyModifiersKeysDown && bSelectionContainsTangents;
149 Возвращает { bPreferPointSelection, bPreferTangentSelection }
```

<a id="sym-1020817"></a>

## UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0102

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 112 · function

```
UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0102(const TPair<FCurveModelID, FKeyHandleSet>& Pair)
```

Лямбда AST · строки 112–117

```
111 Захват лямбды — []
113 Объявляет — const FKeyHandleSet& HandleSet = Pair.Value;
114 Возвращает Algo::AnyOf(Pair.Value.AsArray(), [&HandleSet](const FKeyHandle& Handle) { return HandleSet.PointType(Handle) == ECurvePointType::Key; } )
```

<a id="sym-1020818"></a>

## UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0102::__anon5e5a9bac0202

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 115 · function

```
UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0102::__anon5e5a9bac0202(const FKeyHandle& Handle)
```

Лямбда AST · строки 115–115

```
114 Захват лямбды — [&HandleSet]
115 Возвращает HandleSet.PointType(Handle) == ECurvePointType::Key
```

<a id="sym-1020819"></a>

## UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0302

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 119 · function

```
UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0302(const TPair<FCurveModelID, FKeyHandleSet>& Pair)
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — []
120 Объявляет — const FKeyHandleSet& HandleSet = Pair.Value;
121 Возвращает Algo::AnyOf(Pair.Value.AsArray(), [&HandleSet](const FKeyHandle& Handle) { const ECurvePointType PointType = HandleSet.PointType(Handle); return PointType == ECurvePointType::ArriveTangent || PointType == ECurvePointType::LeaveTangent; })
```

<a id="sym-1020820"></a>

## UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0302::__anon5e5a9bac0402

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 122 · function

```
UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0302::__anon5e5a9bac0402(const FKeyHandle& Handle)
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [&HandleSet]
123 Объявляет — const ECurvePointType PointType = HandleSet.PointType(Handle);
124 Возвращает PointType == ECurvePointType::ArriveTangent || PointType == ECurvePointType::LeaveTangent
```

<a id="sym-1020821"></a>

## UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0502

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 134 · function

```
UE::CurveEditor::MarqueeDetail::GetSelectionPreferences::__anon5e5a9bac0502(const FCurvePointHandle& Point)
```

Лямбда AST · строки 134–134

```
133 Захват лямбды — []
134 Возвращает Point.PointType == ECurvePointType::Key
```

<a id="sym-1020822"></a>

## FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 153 · function

```
FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee(FCurveEditor * InCurveEditor)
```

AST · строки 153–155

```
154 Инициализирует — : FCurveEditorDragOperation_Marquee(InCurveEditor, nullptr)
155 Пустое тело функции.
```

<a id="sym-1020823"></a>

## FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 157 · function

```
FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee(FCurveEditor * InCurveEditor,SCurveEditorView * InLockedToView)
```

AST · строки 157–160

```
158 Инициализирует — : CurveEditor(InCurveEditor) , LockedToView(InLockedToView)
160 Пустое тело функции.
```

<a id="sym-1020824"></a>

## FCurveEditorDragOperation_Marquee::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 162 · function

```
void FCurveEditorDragOperation_Marquee::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 162–173

```
164 Вызывает SelectionChange.Emplace(CurveEditor->AsShared())
165 Записывает в RealInitialPosition значение CurrentPosition
167 Записывает в Marquee значение FSlateRect( FMath::Min(RealInitialPosition.X, CurrentPosition.X), FMath::Min(RealInitialPosition.Y, CurrentPosition.Y), FMath::Max(RealInitialPosition.X, CurrentPosition.X), FMath::Max(RealInitialPosition.Y, CurrentPosition.Y) )
```

<a id="sym-1020825"></a>

## FCurveEditorDragOperation_Marquee::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 175 · function

```
void FCurveEditorDragOperation_Marquee::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 175–183

```
177 Записывает в Marquee значение FSlateRect( FMath::Min(RealInitialPosition.X, CurrentPosition.X), FMath::Min(RealInitialPosition.Y, CurrentPosition.Y), FMath::Max(RealInitialPosition.X, CurrentPosition.X), FMath::Max(RealInitialPosition.Y, CurrentPosition.Y) )
```

<a id="sym-1020826"></a>

## FCurveEditorDragOperation_Marquee::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 185 · function

```
void FCurveEditorDragOperation_Marquee::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 185–251

```
187 Объявляет — const TArray<FCurvePointHandle> AllPoints = UE::CurveEditor::MarqueeDetail::FindOverlappingPoints(Marquee, CurveEditor, LockedToView);
189 Объявляет — const bool bIsShiftDown = MouseEvent.IsShiftDown();
190 Объявляет — const bool bIsAltDown = MouseEvent.IsAltDown();
191 Объявляет — const bool bIsControlDown = MouseEvent.IsControlDown();
192 Объявляет — const bool bAnyModifiersKeysDown = bIsShiftDown || bIsAltDown || bIsControlDown;
194 Если (!bAnyModifiersKeysDown)
196   Вызывает CurveEditor->Selection.Clear()
199 Объявляет — const auto[bPreferPointSelection, bPreferTangentSelection] = UE::CurveEditor::MarqueeDetail::GetSelectionPreferences( AllPoints, CurveEditor, bAnyModifiersKeysDown );
204 Если (bIsShiftDown)
206   Вызывает UE::CurveEditor::MarqueeDetail::RestrictSelectionToEitherPointsOrTangents(bPreferPointSelection, CurveEditor)
210 Перебор — for (const FCurvePointHandle& Point : AllPoints)
212   Если (bIsAltDown)
214     Вызывает CurveEditor->Selection.Remove(Point)
216   Иначе
216     Если (bIsControlDown)
218       Если (bPreferPointSelection)
220         Если (Point.PointType == ECurvePointType::Key)
222           Вызывает CurveEditor->Selection.Toggle(Point)
225       Иначе
227         Вызывает CurveEditor->Selection.Toggle(Point)
230     Иначе
230       Если (bPreferPointSelection)
232         Если (Point.PointType == ECurvePointType::Key)
234           Вызывает CurveEditor->Selection.Add(Point)
237       Иначе
237         Если (bPreferTangentSelection)
239           Если (Point.PointType == ECurvePointType::ArriveTangent || Point.PointType == ECurvePointType::LeaveTangent)
241             Вызывает CurveEditor->Selection.Add(Point)
244         Иначе
246           Вызывает CurveEditor->Selection.Add(Point)
250 Вызывает SelectionChange.Reset()
```

<a id="sym-1020827"></a>

## FCurveEditorDragOperation_Marquee::OnPaint

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.cpp, строка 253 · function

```
void FCurveEditorDragOperation_Marquee::OnPaint(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId)
```

AST · строки 253–261

```
255 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, PaintOnLayerId, AllottedGeometry.ToPaintGeometry(Marquee.GetBottomRight() - Marquee.GetTopLeft(), FSlateLayoutTransform(Marquee.GetTopLeft())), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
```

<a id="sym-1020828"></a>

## FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.h, строка 22 · prototype

```
FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee(FCurveEditor * InCurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020822)

<a id="sym-1020829"></a>

## FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.h, строка 23 · prototype

```
FCurveEditorDragOperation_Marquee::FCurveEditorDragOperation_Marquee(FCurveEditor * InCurveEditor,SCurveEditorView * InLockedToView)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020823)

<a id="sym-1020830"></a>

## FCurveEditorDragOperation_Marquee::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.h, строка 25 · prototype

```
void FCurveEditorDragOperation_Marquee::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020824)

<a id="sym-1020831"></a>

## FCurveEditorDragOperation_Marquee::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.h, строка 26 · prototype

```
void FCurveEditorDragOperation_Marquee::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020825)

<a id="sym-1020832"></a>

## FCurveEditorDragOperation_Marquee::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.h, строка 27 · prototype

```
void FCurveEditorDragOperation_Marquee::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020826)

<a id="sym-1020833"></a>

## FCurveEditorDragOperation_Marquee::OnPaint

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Marquee.h, строка 28 · prototype

```
void FCurveEditorDragOperation_Marquee::OnPaint(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020827)

<a id="sym-1020834"></a>

## FCurveEditorDragOperation_MoveKeys::OnInitialize

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 28 · function

```
void FCurveEditorDragOperation_MoveKeys::OnInitialize(FCurveEditor * InCurveEditor,const TOptional<FCurvePointHandle> & InCardinalPoint)
```

AST · строки 28–32

```
30 Записывает в CurveEditor значение InCurveEditor
31 Записывает в CardinalPoint значение InCardinalPoint
```

<a id="sym-1020835"></a>

## FCurveEditorDragOperation_MoveKeys::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 34 · function

```
void FCurveEditorDragOperation_MoveKeys::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 34–68

```
36 Объявляет — using namespace UE::CurveEditor;
38 Вызывает ScopedKeyChange.Emplace( FCurvesSnapshotBuilder(CurveEditor->AsShared(), ECurveChangeFlags::MoveKeysAndRemoveStackedKeys) .TrackSelectedCurves() )
43 Вызывает KeysByCurve.Reset()
44 Вызывает CurveEditor->SuppressBoundTransformUpdates(true)
46 Записывает в LastMousePosition значение CurrentPosition
47 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
49   Объявляет — FCurveModelID CurveID = Pair.Key;
50   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(CurveID);
52   Если (ensureAlways(Curve))
54     Объявляет — TArrayView<const FKeyHandle> Handles = Pair.Value.AsArray();
56     Объявляет — FKeyData& KeyData = KeysByCurve.Emplace_GetRef(CurveID);
57     Записывает в KeyData.Handles значение TArray<FKeyHandle>(Handles.GetData(), Handles.Num())
59     Вызывает KeyData.StartKeyPositions.SetNumZeroed(KeyData.Handles.Num())
60     Вызывает Curve->GetKeyPositions(KeyData.Handles, KeyData.StartKeyPositions)
62     Записывает в KeyData.InitialDragTransform значение Curve->GetCurveTransform()
63     Записывает в KeyData.LastDraggedKeyPositions значение KeyData.StartKeyPositions
67 Вызывает SnappingState.Reset()
```

<a id="sym-1020836"></a>

## FCurveEditorDragOperation_MoveKeys::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 70 · function

```
void FCurveEditorDragOperation_MoveKeys::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 70–77

```
73 Записывает в GetOrAddAccumulatedMouseMovement(InitialPosition).EndMousePosition значение CurveEditor->GetAxisSnap().GetSnappedPosition( InitialPosition, LastMousePosition, CurrentPosition, MouseEvent, SnappingState )
76 Записывает в LastMousePosition значение CurrentPosition
```

<a id="sym-1020837"></a>

## FCurveEditorDragOperation_MoveKeys::OnFinishedPointerInput

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 79 · function

```
void FCurveEditorDragOperation_MoveKeys::OnFinishedPointerInput()
```

AST · строки 79–87

```
82 Если (AccumulatedMouseMovement)
84   Вызывает UpdateFromDrag(AccumulatedMouseMovement->InitialPosition, AccumulatedMouseMovement->EndMousePosition)
85   Вызывает AccumulatedMouseMovement.Reset()
```

<a id="sym-1020838"></a>

## FCurveEditorDragOperation_MoveKeys::OnCancelDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 89 · function

```
void FCurveEditorDragOperation_MoveKeys::OnCancelDrag()
```

AST · строки 89–111

```
91 Вызывает ICurveEditorKeyDragOperation::OnCancelDrag()
93 Перебор — for (FKeyData& KeyData : KeysByCurve)
95   Если (FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID))
97     Объявляет — FTransform2d InverseInitialDragTransform = KeyData.InitialDragTransform.Inverse();
98     Перебор — for (FKeyPosition& Position : KeyData.StartKeyPositions)
100       Записывает в Position значение Position.Transform(InverseInitialDragTransform)
103     Вызывает Curve->SetKeyPositions(KeyData.Handles, KeyData.StartKeyPositions, EPropertyChangeType::ValueSet)
107 Вызывает CurveEditor->SuppressBoundTransformUpdates(false)
109 Вызывает ScopedKeyChange->Cancel()
110 Вызывает ScopedKeyChange.Reset()
```

<a id="sym-1020839"></a>

## FCurveEditorDragOperation_MoveKeys::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 113 · function

```
void FCurveEditorDragOperation_MoveKeys::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 113–128

```
115 Вызывает ICurveEditorKeyDragOperation::OnEndDrag(InitialPosition, CurrentPosition, MouseEvent)
117 Перебор — for (const FKeyData& KeyData : KeysByCurve)
119   Если (FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID))
121     Вызывает Curve->SetKeyPositions(KeyData.Handles, KeyData.LastDraggedKeyPositions, EPropertyChangeType::ValueSet)
125 Вызывает CurveEditor->SuppressBoundTransformUpdates(false)
127 Вызывает ScopedKeyChange.Reset()
```

<a id="sym-1020840"></a>

## FCurveEditorDragOperation_MoveKeys::GetOrAddAccumulatedMouseMovement

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 130 · function

```
FCurveEditorDragOperation_MoveKeys::FAccumulatedMouseMovement & FCurveEditorDragOperation_MoveKeys::GetOrAddAccumulatedMouseMovement(const FVector2D & InitialPosition)
```

Границы Ctags · строки 130–139

```
134 Если (!AccumulatedMouseMovement)
136   Вызывает AccumulatedMouseMovement.Emplace(InitialPosition)
138 Возвращает *AccumulatedMouseMovement
```

<a id="sym-1020841"></a>

## FCurveEditorDragOperation_MoveKeys::UpdateFromDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.cpp, строка 141 · function

```
void FCurveEditorDragOperation_MoveKeys::UpdateFromDrag(const FVector2D & InitialPosition,const FVector2D & MousePosition)
```

AST · строки 141–219

```
143 Объявляет — TArray<FKeyPosition> NewKeyPositionScratch;
144 Перебор — for (FKeyData& KeyData : KeysByCurve)
146   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(KeyData.CurveID);
147   Если (!View)
149     Переходит к следующей итерации — continue;
152   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID);
153   Если (!ensureAlways(Curve))
155     Переходит к следующей итерации — continue;
158   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(KeyData.CurveID);
160   Объявляет — double DeltaInput = (MousePosition.X - InitialPosition.X) / CurveSpace.PixelsPerInput();
161   Объявляет — double DeltaOutput = -(MousePosition.Y - InitialPosition.Y) / CurveSpace.PixelsPerOutput();
163   Вызывает NewKeyPositionScratch.Reset()
164   Вызывает NewKeyPositionScratch.Reserve(KeyData.StartKeyPositions.Num())
166   Объявляет — FCurveSnapMetrics SnapMetrics = CurveEditor->GetCurveSnapMetrics(KeyData.CurveID);
169   Объявляет — FTransform2d CurveTransform = Curve->GetCurveTransform();
170   Объявляет — FTransform2d InverseInitialCurveTransform = KeyData.InitialDragTransform.Inverse();
172   Если (CardinalPoint.IsSet())
174     Цикл — for (int KeyIndex = 0; KeyIndex < KeyData.StartKeyPositions.Num(); ++KeyIndex)
176       Объявляет — FKeyHandle KeyHandle = KeyData.Handles[KeyIndex];
177       Если (CardinalPoint->KeyHandle == KeyHandle)
179         Объявляет — FKeyPosition StartPosition = KeyData.StartKeyPositions[KeyIndex].Transform(InverseInitialCurveTransform);
181         Если (View->IsTimeSnapEnabled())
183           Записывает в DeltaInput значение SnapMetrics.SnapInputSeconds(StartPosition.InputValue + DeltaInput) - StartPosition.InputValue
187         Если (View->IsValueSnapEnabled() && View->ViewTypeID != ECurveEditorViewID::Absolute)
189           Записывает в DeltaOutput значение SnapMetrics.SnapOutput(StartPosition.OutputValue + DeltaOutput) - StartPosition.OutputValue
192         Выходит из ближайшего цикла или switch — break;
196   Перебор — for (FKeyPosition StartPosition : KeyData.StartKeyPositions)
198     Записывает в StartPosition значение StartPosition.Transform(InverseInitialCurveTransform)
200     Обновляет StartPosition.InputValue операцией += с DeltaInput
201     Обновляет StartPosition.OutputValue операцией += с DeltaOutput
203     Записывает в StartPosition.InputValue значение View->IsTimeSnapEnabled() ? SnapMetrics.SnapInputSeconds(StartPosition.InputValue) : StartPosition.InputValue
206     Если (View->ViewTypeID == ECurveEditorViewID::Absolute)
208       Записывает в StartPosition.OutputValue значение View->IsValueSnapEnabled() ? SnapMetrics.SnapOutput(StartPosition.OutputValue) : StartPosition.OutputValue
211     Вызывает NewKeyPositionScratch.Add(StartPosition.Transform(CurveTransform))
214   Вызывает Curve->SetKeyPositions(KeyData.Handles, NewKeyPositionScratch, EPropertyChangeType::Interactive)
217   Вызывает Curve->GetKeyPositions(KeyData.Handles, KeyData.LastDraggedKeyPositions)
```

<a id="sym-1020842"></a>

## FCurveEditorDragOperation_MoveKeys::OnInitialize

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 23 · prototype

```
void FCurveEditorDragOperation_MoveKeys::OnInitialize(FCurveEditor * CurveEditor,const TOptional<FCurvePointHandle> & CardinalPoint)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020834)

Комментарий исходника

```
~ Begin ICurveEditorDragOperation Interface
```

<a id="sym-1020843"></a>

## FCurveEditorDragOperation_MoveKeys::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 24 · prototype

```
void FCurveEditorDragOperation_MoveKeys::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020835)

<a id="sym-1020844"></a>

## FCurveEditorDragOperation_MoveKeys::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 25 · prototype

```
void FCurveEditorDragOperation_MoveKeys::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020836)

<a id="sym-1020845"></a>

## FCurveEditorDragOperation_MoveKeys::OnFinishedPointerInput

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 26 · prototype

```
void FCurveEditorDragOperation_MoveKeys::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020837)

<a id="sym-1020846"></a>

## FCurveEditorDragOperation_MoveKeys::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 27 · prototype

```
void FCurveEditorDragOperation_MoveKeys::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020839)

<a id="sym-1020847"></a>

## FCurveEditorDragOperation_MoveKeys::OnCancelDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 28 · prototype

```
void FCurveEditorDragOperation_MoveKeys::OnCancelDrag()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020838)

<a id="sym-1020848"></a>

## FCurveEditorDragOperation_MoveKeys::FKeyData::FKeyData

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 44 · function

```
FCurveEditorDragOperation_MoveKeys::FKeyData::FKeyData(FCurveModelID InCurveID)
```

AST · строки 44–46

```
45 Инициализирует — : CurveID(InCurveID)
46 Пустое тело функции.
```

<a id="sym-1020849"></a>

## FCurveEditorDragOperation_MoveKeys::FAccumulatedMouseMovement::FAccumulatedMouseMovement

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 70 · function

```
FCurveEditorDragOperation_MoveKeys::FAccumulatedMouseMovement::FAccumulatedMouseMovement(const FVector2D & InitialPosition)
```

AST · строки 70–72

```
71 Инициализирует — : InitialPosition(InitialPosition)
72 Пустое тело функции.
```

<a id="sym-1020850"></a>

## FCurveEditorDragOperation_MoveKeys::GetOrAddAccumulatedMouseMovement

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 76 · prototype

```
FAccumulatedMouseMovement & FCurveEditorDragOperation_MoveKeys::GetOrAddAccumulatedMouseMovement(const FVector2D & InitialPosition)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020840)

<a id="sym-1020851"></a>

## FCurveEditorDragOperation_MoveKeys::UpdateFromDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_MoveKeys.h, строка 78 · prototype

```
void FCurveEditorDragOperation_MoveKeys::UpdateFromDrag(const FVector2D & InitialPosition,const FVector2D & MousePosition)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020841)

<a id="sym-1020852"></a>

## FCurveEditorDragOperation_PanView::FCurveEditorDragOperation_PanView

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 14 · function

```
FCurveEditorDragOperation_PanView::FCurveEditorDragOperation_PanView(FCurveEditor * InCurveEditor,TSharedPtr<SCurveEditorView> InView)
```

AST · строки 14–18

```
15 Инициализирует — : CurveEditor(InCurveEditor) , View(InView) , bIsDragging(false)
18 Пустое тело функции.
```

<a id="sym-1020853"></a>

## FCurveEditorDragOperation_PanView::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 20 · function

```
void FCurveEditorDragOperation_PanView::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 20–30

```
22 Объявляет — FCurveEditorScreenSpace ViewSpace = View->GetViewSpace();
24 Записывает в InitialInputMin значение ViewSpace.GetInputMin()
25 Записывает в InitialInputMax значение ViewSpace.GetInputMax()
26 Записывает в InitialOutputMin значение ViewSpace.GetOutputMin()
27 Записывает в InitialOutputMax значение ViewSpace.GetOutputMax()
29 Записывает в bIsDragging значение true
```

<a id="sym-1020854"></a>

## FCurveEditorDragOperation_PanView::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 32 · function

```
void FCurveEditorDragOperation_PanView::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 32–46

```
34 Объявляет — const FVector2D PixelDelta = CurrentPosition - InitialPosition;
36 Объявляет — FCurveEditorScreenSpace ViewSpace = View->GetViewSpace();
38 Объявляет — double InputMin = InitialInputMin - PixelDelta.X / ViewSpace.PixelsPerInput();
39 Объявляет — double InputMax = InitialInputMax - PixelDelta.X / ViewSpace.PixelsPerInput();
41 Объявляет — double OutputMin = InitialOutputMin + PixelDelta.Y / ViewSpace.PixelsPerOutput();
42 Объявляет — double OutputMax = InitialOutputMax + PixelDelta.Y / ViewSpace.PixelsPerOutput();
44 Вызывает View->SetInputBounds(InputMin, InputMax)
45 Вызывает View->SetOutputBounds(OutputMin, OutputMax)
```

<a id="sym-1020855"></a>

## FCurveEditorDragOperation_PanView::OnMouseWheel

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 48 · function

```
FReply FCurveEditorDragOperation_PanView::OnMouseWheel(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 48–71

```
50 Если (bIsDragging)
52   Объявляет — FCurveEditorScreenSpace ViewSpace = View->GetViewSpace();
54   Объявляет — double CurrentTime = ViewSpace.ScreenToSeconds(CurrentPosition.X);
55   Объявляет — double CurrentValue = ViewSpace.ScreenToValue(CurrentPosition.Y);
58   Объявляет — const double WheelMultiplier = CurveEditor->GetZoomScaleConfig().GetMouseWheelZoomMultiplierClamped();
59   Объявляет — const double ZoomDelta = 1.0 - FMath::Clamp(0.1 * WheelMultiplier * MouseEvent.GetWheelDelta(), -0.9, 0.9);
60   Вызывает View->ZoomAround(FVector2D(ZoomDelta, ZoomDelta), CurrentTime, CurrentValue)
63   Записывает в InitialInputMin значение CurrentTime - (CurrentTime - InitialInputMin) * ZoomDelta
64   Записывает в InitialInputMax значение CurrentTime + (InitialInputMax - CurrentTime) * ZoomDelta
65   Записывает в InitialOutputMin значение CurrentValue - (CurrentValue - InitialOutputMin) * ZoomDelta
66   Записывает в InitialOutputMax значение CurrentValue + (InitialOutputMax - CurrentValue) * ZoomDelta
68   Возвращает FReply::Handled()
70 Возвращает FReply::Unhandled()
```

<a id="sym-1020856"></a>

## FCurveEditorDragOperation_PanInput::FCurveEditorDragOperation_PanInput

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 74 · function

```
FCurveEditorDragOperation_PanInput::FCurveEditorDragOperation_PanInput(FCurveEditor * InCurveEditor)
```

AST · строки 74–76

```
75 Инициализирует — : CurveEditor(InCurveEditor)
76 Пустое тело функции.
```

<a id="sym-1020857"></a>

## FCurveEditorDragOperation_PanInput::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 78 · function

```
void FCurveEditorDragOperation_PanInput::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 78–84

```
80 Объявляет — FCurveEditorScreenSpaceH InputSpace = CurveEditor->GetPanelInputSpace();
81 Записывает в InitialInputMin значение InputSpace.GetInputMin()
82 Записывает в InitialInputMax значение InputSpace.GetInputMax()
```

<a id="sym-1020858"></a>

## FCurveEditorDragOperation_PanInput::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.cpp, строка 86 · function

```
void FCurveEditorDragOperation_PanInput::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 86–97

```
88 Объявляет — const FVector2D PixelDelta = CurrentPosition - InitialPosition;
90 Объявляет — FCurveEditorScreenSpaceH InputSpace = CurveEditor->GetPanelInputSpace();
92 Объявляет — double InputMin = InitialInputMin - PixelDelta.X / InputSpace.PixelsPerInput();
93 Объявляет — double InputMax = InitialInputMax - PixelDelta.X / InputSpace.PixelsPerInput();
94 Вызывает CurveEditor->GetBounds().SetInputBounds(InputMin, InputMax)
96 Вызывает CurveEditor->GetPanel()->ScrollBy(-MouseEvent.GetCursorDelta().Y)
```

<a id="sym-1020859"></a>

## FCurveEditorDragOperation_PanView::FCurveEditorDragOperation_PanView

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 18 · prototype

```
FCurveEditorDragOperation_PanView::FCurveEditorDragOperation_PanView(FCurveEditor * CurveEditor,TSharedPtr<SCurveEditorView> InView)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020852)

<a id="sym-1020860"></a>

## FCurveEditorDragOperation_PanView::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 20 · prototype

```
void FCurveEditorDragOperation_PanView::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020853)

<a id="sym-1020861"></a>

## FCurveEditorDragOperation_PanView::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 21 · prototype

```
void FCurveEditorDragOperation_PanView::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020854)

<a id="sym-1020862"></a>

## FCurveEditorDragOperation_PanView::OnMouseWheel

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 22 · prototype

```
FReply FCurveEditorDragOperation_PanView::OnMouseWheel(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020855)

<a id="sym-1020863"></a>

## FCurveEditorDragOperation_PanInput::FCurveEditorDragOperation_PanInput

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 41 · prototype

```
FCurveEditorDragOperation_PanInput::FCurveEditorDragOperation_PanInput(FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020856)

<a id="sym-1020864"></a>

## FCurveEditorDragOperation_PanInput::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 43 · prototype

```
void FCurveEditorDragOperation_PanInput::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020857)

<a id="sym-1020865"></a>

## FCurveEditorDragOperation_PanInput::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Pan.h, строка 44 · prototype

```
void FCurveEditorDragOperation_PanInput::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020858)

<a id="sym-1020866"></a>

## FCurveEditorDragOperation_ScrubTime::FCurveEditorDragOperation_ScrubTime

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 15 · function

```
FCurveEditorDragOperation_ScrubTime::FCurveEditorDragOperation_ScrubTime(FCurveEditor * InCurveEditor)
```

AST · строки 15–17

```
16 Инициализирует — : CurveEditor(InCurveEditor) , NextPlayerStatus(ETimeSliderPlaybackStatus::Stopped)
17 Пустое тело функции.
```

<a id="sym-1020867"></a>

## FCurveEditorDragOperation_ScrubTime::OnMouseButtonDown

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 19 · function

```
void FCurveEditorDragOperation_ScrubTime::OnMouseButtonDown(FVector2D InitialPosition,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 19–45

```
21 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
22 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
23 Если (TimeSliderController)
25   Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
26   Если (Settings && Settings->GetScrubTimeStartFromCursor())
28     Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
29     Объявляет — FCurveEditorScreenSpaceH InputSpace = CurveEditor->GetPanelInputSpace();
30     Объявляет — const double InitialMouseTime = InputSpace.ScreenToSeconds(InitialPosition.X);
32     Если (TimeSliderController->GetPlaybackStatus() == ETimeSliderPlaybackStatus::Playing)
34       Вызывает TimeSliderController->SetPlaybackStatus(ETimeSliderPlaybackStatus::Paused)
35       Вызывает TimeSliderController->SetStoppedPosition((InitialMouseTime)*TickResolution)
36       Вызывает TimeSliderController->SetPlaybackStatus(ETimeSliderPlaybackStatus::Playing)
38     Иначе
40       Вызывает TimeSliderController->SetScrubPosition((InitialMouseTime)*TickResolution, /*bEvaluate*/ true)
```

<a id="sym-1020868"></a>

## FCurveEditorDragOperation_ScrubTime::OnMouseButtonUp

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 47 · function

```
void FCurveEditorDragOperation_ScrubTime::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 47–50

```
49 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-1020869"></a>

## FCurveEditorDragOperation_ScrubTime::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 52 · function

```
void FCurveEditorDragOperation_ScrubTime::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 52–74

```
54 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
55 Записывает в NextPlayerStatus значение ETimeSliderPlaybackStatus::Stopped
56 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
57 Если (TimeSliderController)
59   Вызывает SnappingState.Reset()
60   Записывает в LastMousePosition значение CurrentPosition
61   Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
62   Если (TimeSliderController->GetPlaybackStatus() == ETimeSliderPlaybackStatus::Playing)
64     Записывает в NextPlayerStatus значение ETimeSliderPlaybackStatus::Playing
66   Иначе
68     Записывает в NextPlayerStatus значение ETimeSliderPlaybackStatus::Stopped
70   Вызывает TimeSliderController->SetPlaybackStatus(ETimeSliderPlaybackStatus::Scrubbing)
72   Записывает в InitialTime значение TickResolution.AsSeconds(TimeSliderController->GetScrubPosition())
```

<a id="sym-1020870"></a>

## FCurveEditorDragOperation_ScrubTime::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 76 · function

```
void FCurveEditorDragOperation_ScrubTime::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 76–100

```
78 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
79 Если (TimeSliderController)
82   Объявляет — FVector2D PixelDelta = CurveEditor->GetAxisSnap().GetSnappedPosition(InitialPosition, LastMousePosition, CurrentPosition, MouseEvent, SnappingState, true) - InitialPosition;
83   Записывает в LastMousePosition значение CurrentPosition
85   Объявляет — FCurveEditorScreenSpaceH InputSpace = CurveEditor->GetPanelInputSpace();
86   Объявляет — const double InitialMouseTime = InputSpace.ScreenToSeconds(InitialPosition.X);
87   Объявляет — const double CurrentMouseTime = InputSpace.ScreenToSeconds(LastMousePosition.X);
88   Объявляет — const double DiffSeconds = CurrentMouseTime - InitialMouseTime;
89   Объявляет — const FFrameRate TickResolution = TimeSliderController->GetTickResolution();
90   Объявляет — double TimeToSet = (InitialTime + DiffSeconds);
91   Если (CurveEditor->InputSnapEnabledAttribute.Get())
93     Объявляет — FCurveSnapMetrics SnapMetrics;
94     Записывает в SnapMetrics.bSnapInputValues значение true
95     Записывает в SnapMetrics.InputSnapRate значение CurveEditor->InputSnapRateAttribute.Get()
96     Записывает в TimeToSet значение SnapMetrics.SnapInputSeconds(TimeToSet)
98   Вызывает TimeSliderController->SetScrubPosition((TimeToSet)*TickResolution, /*bEvaluate*/ true)
```

<a id="sym-1020871"></a>

## FCurveEditorDragOperation_ScrubTime::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 102 · function

```
void FCurveEditorDragOperation_ScrubTime::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 102–110

```
104 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
105 Если (TimeSliderController)
107   Вызывает TimeSliderController->SetPlaybackStatus(NextPlayerStatus)
109 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-1020872"></a>

## FCurveEditorDragOperation_ScrubTime::OnCancelDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.cpp, строка 112 · function

```
void FCurveEditorDragOperation_ScrubTime::OnCancelDrag()
```

AST · строки 112–119

```
114 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
115 Если (TimeSliderController)
117   Вызывает TimeSliderController->SetPlaybackStatus(NextPlayerStatus)
```

<a id="sym-1020873"></a>

## FCurveEditorDragOperation_ScrubTime::FCurveEditorDragOperation_ScrubTime

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 19 · prototype

```
FCurveEditorDragOperation_ScrubTime::FCurveEditorDragOperation_ScrubTime(FCurveEditor * CurveEditor)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020866)

<a id="sym-1020874"></a>

## FCurveEditorDragOperation_ScrubTime::OnMouseButtonDown

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 21 · prototype

```
void FCurveEditorDragOperation_ScrubTime::OnMouseButtonDown(FVector2D InitialPosition,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020867)

<a id="sym-1020875"></a>

## FCurveEditorDragOperation_ScrubTime::OnMouseButtonUp

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 22 · prototype

```
void FCurveEditorDragOperation_ScrubTime::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020868)

<a id="sym-1020876"></a>

## FCurveEditorDragOperation_ScrubTime::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 23 · prototype

```
void FCurveEditorDragOperation_ScrubTime::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020869)

<a id="sym-1020877"></a>

## FCurveEditorDragOperation_ScrubTime::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 24 · prototype

```
void FCurveEditorDragOperation_ScrubTime::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020870)

<a id="sym-1020878"></a>

## FCurveEditorDragOperation_ScrubTime::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 25 · prototype

```
void FCurveEditorDragOperation_ScrubTime::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020871)

<a id="sym-1020879"></a>

## FCurveEditorDragOperation_ScrubTime::OnCancelDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_ScrubTime.h, строка 27 · prototype

```
void FCurveEditorDragOperation_ScrubTime::OnCancelDrag()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020872)

<a id="sym-1020880"></a>

## CurveEditorDragOperation::FTangentSolver::FTangentSolver

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 31 · function

```
CurveEditorDragOperation::FTangentSolver::FTangentSolver(ECurvePointType InPointType,FKeyAttributes InInitialKeyAttributes)
```

AST · строки 31–34

```
32 Инициализирует — : InitialKeyAttributes(InInitialKeyAttributes) , PointType(InPointType)
34 Пустое тело функции.
```

<a id="sym-1020881"></a>

## CurveEditorDragOperation::FTangentSolver::Process

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 36 · function

```
void CurveEditorDragOperation::FTangentSolver::Process(FCurveEditor * CurveEditor,const FPointerEvent & MouseEvent,const FCurveEditorScreenSpace & CurveSpace,const FVector2D & PixelDelta)
```

AST · строки 36–93

```
42 Объявляет — const float DisplayRatio = (CurveSpace.PixelsPerOutput() / CurveSpace.PixelsPerInput());
44 Если (InitialKeyAttributes.HasArriveTangent() && EnumHasAnyFlags(PointType, ECurvePointType::ArriveTangent))
46   Объявляет — const bool bArriveTangent = true;
47   Объявляет — const float ArriveTangent = InitialKeyAttributes.GetArriveTangent();
49   Объявляет — const FSolverParams SolverParams( CurveEditor, MouseEvent, CurveSpace, PixelDelta, DisplayRatio, bArriveTangent, ArriveTangent);
58   Если (InitialKeyAttributes.HasTangentWeightMode() && InitialKeyAttributes.HasArriveTangentWeight() && (InitialKeyAttributes.GetTangentWeightMode() == RCTWM_WeightedBoth || InitialKeyAttributes.GetTangentWeightMode() == RCTWM_WeightedArrive))
61     Вызывает SolveTangentMutableWeight(SolverParams, InitialKeyAttributes.GetArriveTangentWeight())
63   Иначе
65     Вызывает SolveTangentConstantWeight(SolverParams)
69 Если (InitialKeyAttributes.HasLeaveTangent() && EnumHasAnyFlags(PointType, ECurvePointType::LeaveTangent))
71   Объявляет — const bool bArriveTangent = false;
72   Объявляет — const float LeaveTangent = InitialKeyAttributes.GetLeaveTangent();
74   Объявляет — const FSolverParams SolverParams( CurveEditor, MouseEvent, CurveSpace, PixelDelta, DisplayRatio, bArriveTangent, LeaveTangent);
83   Если (InitialKeyAttributes.HasTangentWeightMode() && InitialKeyAttributes.HasLeaveTangentWeight() && (InitialKeyAttributes.GetTangentWeightMode() == RCTWM_WeightedBoth || InitialKeyAttributes.GetTangentWeightMode() == RCTWM_WeightedLeave))
86     Вызывает SolveTangentMutableWeight(SolverParams, InitialKeyAttributes.GetLeaveTangentWeight())
88   Иначе
90     Вызывает SolveTangentConstantWeight(SolverParams)
```

<a id="sym-1020882"></a>

## CurveEditorDragOperation::FTangentSolver::FSolverParams::FSolverParams

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 95 · function

```
CurveEditorDragOperation::FTangentSolver::FSolverParams::FSolverParams(FCurveEditor * InCurveEditor,const FPointerEvent & InMouseEvent,const FCurveEditorScreenSpace & InCurveSpace,const FVector2D & InPixelDelta,const float InDisplayRatio,const bool bInArriveTangent,const float InInitialTangent)
```

Границы Ctags · строки 95–110

```
110 Пустое тело функции.
```

<a id="sym-1020883"></a>

## CurveEditorDragOperation::FTangentSolver::SolveTangentConstantWeight

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 112 · function

```
void CurveEditorDragOperation::FTangentSolver::SolveTangentConstantWeight(const FSolverParams & Params)
```

AST · строки 112–138

```
114 Если (Params.MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || Params.CurveEditor->GetSettings()->AllowMouseEdit(Params.MouseEvent))
117   Объявляет — const float PixelLength = Params.bArriveTangent ? -60.0f : 60.f;
118   Объявляет — const float Slope = Params.InitialTangent * -Params.DisplayRatio;
120   Объявляет — const FVector2D InitialTangentOffset = CurveEditor::GetVectorFromSlopeAndLength(Slope, PixelLength);
121   Объявляет — FVector2D NewTangentOffset = InitialTangentOffset + Params.PixelDelta;
123   Вызывает MendNearlyZeroXTangentOffset(Params.bArriveTangent, NewTangentOffset)
125   Объявляет — const float Tangent = (-NewTangentOffset.Y / NewTangentOffset.X) / Params.DisplayRatio;
127   Если (Params.bArriveTangent)
129     Вызывает KeyAttributes.SetArriveTangent(Tangent)
131   Иначе
133     Вызывает KeyAttributes.SetLeaveTangent(Tangent)
136   Записывает в LastTangentOffset значение NewTangentOffset
```

<a id="sym-1020884"></a>

## CurveEditorDragOperation::FTangentSolver::SolveTangentMutableWeight

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 140 · function

```
void CurveEditorDragOperation::FTangentSolver::SolveTangentMutableWeight(const FSolverParams & Params,float InitialWeight)
```

AST · строки 140–209

```
142 Записывает в InitialWeight значение Params.bArriveTangent ? -InitialWeight : InitialWeight
144 Объявляет — FVector2D InitialTangentOffset = CurveEditor::ComputeScreenSpaceTangentOffset( Params.CurveSpace, Params.InitialTangent, InitialWeight);
149 Объявляет — FVector2D NewTangentOffset;
151 Если (Params.MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || Params.CurveEditor->GetSettings()->AllowMouseEdit(Params.MouseEvent))
154   Объявляет — const FVector2D PreviousTangentOffset = LastTangentOffset.IsSet() ? LastTangentOffset.GetValue() : InitialTangentOffset;
155   Объявляет — const FVector2D PointAtOffset = InitialTangentOffset + Params.PixelDelta;
157   Если (Params.MouseEvent.IsShiftDown() && Params.MouseEvent.IsControlDown())
161     Объявляет — const double Weigth = PreviousTangentOffset.Size();
162     Записывает в NewTangentOffset значение PointAtOffset.GetSafeNormal() * Weigth
164     Если ((Params.bArriveTangent && NewTangentOffset.X >= 0.0) || (!Params.bArriveTangent && NewTangentOffset.X <= 0.0))
167       Записывает в NewTangentOffset значение { 0.0, Weigth * FMath::Sign(NewTangentOffset.Y) }
170   Иначе
170     Если (Params.MouseEvent.IsShiftDown())
173       Объявляет — const double Scalar = FVector2D::DotProduct(PointAtOffset, PreviousTangentOffset.GetSafeNormal());
175       Если (Scalar >= 1.0)
177         Записывает в NewTangentOffset значение PreviousTangentOffset.GetSafeNormal() * Scalar
179       Иначе
181         Записывает в NewTangentOffset значение PreviousTangentOffset.GetSafeNormal()
184     Иначе
187       Записывает в NewTangentOffset значение InitialTangentOffset + Params.PixelDelta
190   Записывает в LastTangentOffset значение NewTangentOffset
192   Вызывает MendNearlyZeroXTangentOffset(Params.bArriveTangent, NewTangentOffset)
194   Объявляет — float Tangent;
195   Объявляет — float Weight;
196   Вызывает CurveEditor::TangentAndWeightFromOffset(Params.CurveSpace, NewTangentOffset, Tangent, Weight)
198   Если (Params.bArriveTangent)
200     Вызывает KeyAttributes.SetArriveTangent(Tangent)
201     Вызывает KeyAttributes.SetArriveTangentWeight(Weight)
203   Иначе
205     Вызывает KeyAttributes.SetLeaveTangent(Tangent)
206     Вызывает KeyAttributes.SetLeaveTangentWeight(Weight)
```

<a id="sym-1020885"></a>

## CurveEditorDragOperation::FTangentSolver::MendNearlyZeroXTangentOffset

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 211 · function

```
void CurveEditorDragOperation::FTangentSolver::MendNearlyZeroXTangentOffset(const bool bArriveTangent,FVector2D & InOutTangentOffset) const
```

AST · строки 211–222

```
213 Объявляет — constexpr float TangentCrossoverThresholdPx = 1.f;
214 Если (bArriveTangent)
216   Записывает в InOutTangentOffset.X значение FMath::Min(InOutTangentOffset.X, -TangentCrossoverThresholdPx)
218 Иначе
220   Записывает в InOutTangentOffset.X значение FMath::Max(InOutTangentOffset.X, TangentCrossoverThresholdPx)
```

<a id="sym-1020886"></a>

## FCurveEditorDragOperation_Tangent::OnInitialize

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 225 · function

```
void FCurveEditorDragOperation_Tangent::OnInitialize(FCurveEditor * InCurveEditor,const TOptional<FCurvePointHandle> & InCardinalPoint)
```

Выполняет присваивание CurveEditor из InCurveEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в CurveEditor значение InCurveEditor
```

<a id="sym-1020887"></a>

## FCurveEditorDragOperation_Tangent::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 230 · function

```
void FCurveEditorDragOperation_Tangent::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 230–265

```
232 Объявляет — using namespace UE::CurveEditor;
234 Вызывает ScopedKeyChange.Emplace(FCurvesSnapshotBuilder(CurveEditor->AsShared(), ECurveChangeFlags::KeyAttributes).TrackSelectedCurves())
235 Вызывает CurveEditor->SuppressBoundTransformUpdates(true)
237 Вызывает KeysByCurve.Reset()
238 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
240   Объявляет — FCurveModelID CurveID = Pair.Key;
241   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(CurveID);
243   Если (ensureAlways(Curve))
245     Объявляет — TArrayView<const FKeyHandle> Handles = Pair.Value.AsArray();
247     Объявляет — FKeyData& KeyData = KeysByCurve.Emplace_GetRef(CurveID);
248     Записывает в KeyData.Handles значение TArray<FKeyHandle>(Handles.GetData(), Handles.Num())
250     Объявляет — TArray<FKeyAttributes> KeyAttributesArray;
251     Вызывает KeyAttributesArray.SetNum(KeyData.Handles.Num())
252     Вызывает Curve->GetKeyAttributes(KeyData.Handles, KeyAttributesArray)
254     Вызывает KeyData.TangentSolvers.Reserve(Handles.Num())
255     Цикл — for (int32 HandleIndex = 0; HandleIndex < Handles.Num(); ++HandleIndex)
257       Объявляет — const FKeyHandle& Handle = Handles[HandleIndex];
258       Объявляет — const ECurvePointType PointType = Pair.Value.PointType(Handle);
259       Объявляет — const FKeyAttributes& KeyAttributes = KeyAttributesArray[HandleIndex];
261       Вызывает KeyData.TangentSolvers.Add(CurveEditorDragOperation::FTangentSolver(PointType, KeyAttributes))
```

<a id="sym-1020888"></a>

## FCurveEditorDragOperation_Tangent::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 267 · function

```
void FCurveEditorDragOperation_Tangent::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 267–301

```
269 Объявляет — FVector2D PixelDelta = CurrentPosition - InitialPosition;
271 Объявляет — TArray<FKeyAttributes> NewKeyAttributesScratch;
273 Перебор — for (FKeyData& KeyData : KeysByCurve)
275   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(KeyData.CurveID);
276   Если (!View)
278     Переходит к следующей итерации — continue;
281   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID);
282   Если (!ensureAlways(Curve))
284     Переходит к следующей итерации — continue;
287   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(KeyData.CurveID);
289   Вызывает NewKeyAttributesScratch.Reset()
290   Вызывает NewKeyAttributesScratch.Reserve(KeyData.TangentSolvers.Num())
292   Перебор — for (CurveEditorDragOperation::FTangentSolver& Solver : KeyData.TangentSolvers)
294     Вызывает Solver.Process(CurveEditor, MouseEvent, CurveSpace, PixelDelta)
296     Вызывает NewKeyAttributesScratch.Add(Solver.GetKeyAttributes())
299   Вызывает Curve->SetKeyAttributes(KeyData.Handles, NewKeyAttributesScratch, EPropertyChangeType::Interactive)
```

<a id="sym-1020889"></a>

## FCurveEditorDragOperation_Tangent::OnCancelDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 303 · function

```
void FCurveEditorDragOperation_Tangent::OnCancelDrag()
```

AST · строки 303–323

```
305 Вызывает ICurveEditorKeyDragOperation::OnCancelDrag()
307 Перебор — for (const FKeyData& KeyData : KeysByCurve)
309   Если (FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID))
311     Объявляет — TArray<FKeyAttributes> InitialAttributes;
312     Вызывает InitialAttributes.Reserve(KeyData.TangentSolvers.Num())
313     Вызывает Algo::Transform(KeyData.TangentSolvers, InitialAttributes, &CurveEditorDragOperation::FTangentSolver::GetInitialKeyAttributes)
315     Вызывает Curve->SetKeyAttributes(KeyData.Handles, InitialAttributes, EPropertyChangeType::ValueSet)
319 Вызывает CurveEditor->SuppressBoundTransformUpdates(false)
321 Вызывает ScopedKeyChange->Cancel()
322 Вызывает ScopedKeyChange.Reset()
```

<a id="sym-1020890"></a>

## FCurveEditorDragOperation_Tangent::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.cpp, строка 325 · function

```
void FCurveEditorDragOperation_Tangent::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 325–343

```
327 Вызывает ICurveEditorKeyDragOperation::OnEndDrag(InitialPosition, CurrentPosition, MouseEvent)
329 Перебор — for (const FKeyData& KeyData : KeysByCurve)
331   Если (FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID))
333     Объявляет — TArray<FKeyAttributes> FinalAttributes;
334     Вызывает FinalAttributes.Reserve(KeyData.TangentSolvers.Num())
335     Вызывает Algo::Transform(KeyData.TangentSolvers, FinalAttributes, &CurveEditorDragOperation::FTangentSolver::GetKeyAttributes)
337     Вызывает Curve->SetKeyAttributes(KeyData.Handles, FinalAttributes, EPropertyChangeType::ValueSet)
341 Вызывает CurveEditor->SuppressBoundTransformUpdates(false)
342 Вызывает ScopedKeyChange.Reset()
```

<a id="sym-1020891"></a>

## CurveEditorDragOperation::FTangentSolver::FTangentSolver

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 25 · prototype

```
CurveEditorDragOperation::FTangentSolver::FTangentSolver(ECurvePointType InPointType,FKeyAttributes InInitialKeyAttributes)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020880)

<a id="sym-1020892"></a>

## CurveEditorDragOperation::FTangentSolver::Process

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 34 · prototype

```
void CurveEditorDragOperation::FTangentSolver::Process(FCurveEditor * CurveEditor,const FPointerEvent & MouseEvent,const FCurveEditorScreenSpace & CurveSpace,const FVector2D & PixelDelta)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020881)

Комментарий исходника

```
Solves the tangent considering the current mouse position, the mouse buttons and modifier keys

@param MouseEvent			The mouse event to Process
@param CurveSpace			The screen space of the curve editor
@param PixelDelta			The mouse position delta from the initial mouse position in pixels
```

<a id="sym-1020893"></a>

## CurveEditorDragOperation::FTangentSolver::GetKeyAttributes

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 37 · function

```
const FKeyAttributes & CurveEditorDragOperation::FTangentSolver::GetKeyAttributes() const
```

Границы Ctags · строки 37–37

```
37 Возвращает KeyAttributes
```

<a id="sym-1020894"></a>

## CurveEditorDragOperation::FTangentSolver::GetInitialKeyAttributes

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 40 · function

```
const FKeyAttributes & CurveEditorDragOperation::FTangentSolver::GetInitialKeyAttributes() const
```

Границы Ctags · строки 40–40

```
40 Возвращает InitialKeyAttributes
```

<a id="sym-1020895"></a>

## CurveEditorDragOperation::FTangentSolver::FSolverParams::FSolverParams

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 46 · prototype

```
CurveEditorDragOperation::FTangentSolver::FSolverParams::FSolverParams(FCurveEditor * InCurveEditor,const FPointerEvent & InMouseEvent,const FCurveEditorScreenSpace & InCurveSpace,const FVector2D & InPixelDelta,const float InDisplayRatio,const bool bInArriveTangent,const float InInitialTangent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020882)

<a id="sym-1020896"></a>

## CurveEditorDragOperation::FTangentSolver::FSolverParams::FSolverParams

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 77 · prototype

```
CurveEditorDragOperation::FTangentSolver::FSolverParams::FSolverParams(const FSolverParams &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1020897"></a>

## CurveEditorDragOperation::FTangentSolver::FSolverParams::operator =

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 78 · prototype

```
FSolverParams & CurveEditorDragOperation::FTangentSolver::FSolverParams::operator =(const FSolverParams &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1020898"></a>

## CurveEditorDragOperation::FTangentSolver::SolveTangentConstantWeight

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 82 · prototype

```
void CurveEditorDragOperation::FTangentSolver::SolveTangentConstantWeight(const FSolverParams & Params)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020883)

Комментарий исходника

```
Solves tangent leaving the weight untouched. Useful when tangent weight mode is disabled.
```

<a id="sym-1020899"></a>

## CurveEditorDragOperation::FTangentSolver::SolveTangentMutableWeight

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 85 · prototype

```
void CurveEditorDragOperation::FTangentSolver::SolveTangentMutableWeight(const FSolverParams & Params,float InitialWeight)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020884)

Комментарий исходника

```
Solves tangent and weight. Useful when tangent weight mode is enabled.
```

<a id="sym-1020900"></a>

## CurveEditorDragOperation::FTangentSolver::MendNearlyZeroXTangentOffset

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 91 · prototype

```
void CurveEditorDragOperation::FTangentSolver::MendNearlyZeroXTangentOffset(const bool bArriveTangent,FVector2D & InOutTangentOffset) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020885)

Комментарий исходника

```
Prevents the handle from crossing over the 0 point. Curve editor would handle it but it creates 
an ugly pop in the curve and it lets the Arrive tangents become Leave tangents which defeats the point.
```

<a id="sym-1020901"></a>

## FCurveEditorDragOperation_Tangent::OnInitialize

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 111 · prototype

```
void FCurveEditorDragOperation_Tangent::OnInitialize(FCurveEditor * InCurveEditor,const TOptional<FCurvePointHandle> & InCardinalPoint)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020886)

<a id="sym-1020902"></a>

## FCurveEditorDragOperation_Tangent::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 112 · prototype

```
void FCurveEditorDragOperation_Tangent::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020887)

<a id="sym-1020903"></a>

## FCurveEditorDragOperation_Tangent::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 113 · prototype

```
void FCurveEditorDragOperation_Tangent::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020888)

<a id="sym-1020904"></a>

## FCurveEditorDragOperation_Tangent::OnEndDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 114 · prototype

```
void FCurveEditorDragOperation_Tangent::OnEndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020890)

<a id="sym-1020905"></a>

## FCurveEditorDragOperation_Tangent::OnCancelDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 115 · prototype

```
void FCurveEditorDragOperation_Tangent::OnCancelDrag()
```

[Разбор связанной реализации](symbols-1021.md#sym-1020889)

<a id="sym-1020906"></a>

## FCurveEditorDragOperation_Tangent::FKeyData::FKeyData

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Tangent.h, строка 125 · function

```
FCurveEditorDragOperation_Tangent::FKeyData::FKeyData(FCurveModelID InCurveID)
```

AST · строки 125–127

```
126 Инициализирует — : CurveID(InCurveID)
127 Пустое тело функции.
```

<a id="sym-1020907"></a>

## FCurveEditorDragOperation_Zoom::FCurveEditorDragOperation_Zoom

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.cpp, строка 25 · function

```
FCurveEditorDragOperation_Zoom::FCurveEditorDragOperation_Zoom(FCurveEditor * InCurveEditor,TSharedPtr<SCurveEditorView> InOptionalView)
```

AST · строки 25–28

```
26 Инициализирует — : CurveEditor(InCurveEditor) , OptionalView(MoveTemp(InOptionalView))
28 Пустое тело функции.
```

<a id="sym-1020908"></a>

## FCurveEditorDragOperation_Zoom::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.cpp, строка 30 · function

```
void FCurveEditorDragOperation_Zoom::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 30–46

```
32 Объявляет — FCurveEditorScreenSpaceH InputSpace = OptionalView ? OptionalView->GetViewSpace() : CurveEditor->GetPanelInputSpace();
34 Записывает в ZoomFactor.X значение InitialPosition.X / InputSpace.GetPhysicalWidth()
35 Записывает в OriginalInputRange значение (InputSpace.GetInputMax() - InputSpace.GetInputMin())
36 Записывает в ZoomOriginX значение InputSpace.GetInputMin() + OriginalInputRange * ZoomFactor.X
38 Если (OptionalView)
40   Объявляет — FCurveEditorScreenSpaceV OutputSpace = OptionalView->GetViewSpace();
42   Записывает в ZoomFactor.Y значение InitialPosition.Y / OutputSpace.GetPhysicalHeight()
43   Записывает в OriginalOutputRange значение (OutputSpace.GetOutputMax() - OutputSpace.GetOutputMin())
44   Записывает в ZoomOriginY значение OutputSpace.GetOutputMin() + OriginalOutputRange * (1.f - ZoomFactor.Y)
```

<a id="sym-1020909"></a>

## FCurveEditorDragOperation_Zoom::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.cpp, строка 48 · function

```
void FCurveEditorDragOperation_Zoom::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

AST · строки 48–98

```
50 Объявляет — constexpr double ClampRange = 1e9f;
52 Объявляет — const FVector2D PixelDelta = CurrentPosition - InitialPosition;
54 Объявляет — const FCurveEditorZoomScaleConfig& ZoomConfig = CurveEditor->GetZoomScaleConfig();
57 Объявляет — const FCurveEditorScreenSpaceH InputSpace = OptionalView ? static_cast<FCurveEditorScreenSpaceH>(OptionalView->GetViewSpace()) : CurveEditor->GetPanelInputSpace();
60 Объявляет — const double InputZoomMultiplier = GetZoomMultiplier_InputAxis(-PixelDelta.X);
61 Объявляет — const double DiffX = InputZoomMultiplier * PixelDelta.X / (InputSpace.GetPhysicalWidth() / OriginalInputRange);
64 Объявляет — const double NewInputRange = OriginalInputRange - DiffX;
65 Объявляет — const double InputMin = FMath::Clamp<double>(ZoomOriginX - NewInputRange * ZoomFactor.X, -ClampRange, ClampRange);
66 Объявляет — const double InputMax = FMath::Clamp<double>(ZoomOriginX + NewInputRange * (1.f - ZoomFactor.X), InputMin, ClampRange);
67 Объявляет — const bool bExceedsHorizontalLimit = ZoomConfig.bLimitHorizontalZoomOut && ZoomConfig.MaxHorizontalZoomOut <= InputMax - InputMin;
68 Если (!bExceedsHorizontalLimit)
70   Вызывает CurveEditor->GetBounds().SetInputBounds(InputMin, InputMax)
74 Если (OptionalView.IsValid())
76   Объявляет — FCurveEditorScreenSpaceV ViewSpace = OptionalView->GetViewSpace();
78   Объявляет — const double OutputZoomMultiplier = GetZoomMultiplier_OutputAxis(PixelDelta.Y);
79   Объявляет — const double DiffY = OutputZoomMultiplier * PixelDelta.Y / (ViewSpace.GetPhysicalHeight() / OriginalOutputRange);
80   Объявляет — double NewOutputRange = OriginalOutputRange + DiffY;
83   Если (!MouseEvent.IsShiftDown())
86     Записывает в NewOutputRange значение (NewInputRange / OriginalInputRange) * OriginalOutputRange
89   Объявляет — const double OutputMin = FMath::Clamp<double>(ZoomOriginY - NewOutputRange * (1.f - ZoomFactor.Y), -ClampRange, ClampRange);
90   Объявляет — const double OutputMax = FMath::Clamp<double>(ZoomOriginY + NewOutputRange * (ZoomFactor.Y), OutputMin, ClampRange);
92   Объявляет — const bool bExceedsVerticalLimit = ZoomConfig.bLimitVerticalZoomOut && ZoomConfig.MaxVerticalZoomOut <= OutputMax - OutputMin;
93   Если (!bExceedsVerticalLimit)
95     Вызывает OptionalView->SetOutputBounds(OutputMin, OutputMax)
```

<a id="sym-1020910"></a>

## FCurveEditorDragOperation_Zoom::GetZoomMultiplier_InputAxis

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.cpp, строка 100 · function

```
double FCurveEditorDragOperation_Zoom::GetZoomMultiplier_InputAxis(double InMovedMouseX) const
```

AST · строки 100–106

```
102 Объявляет — const FCurveEditorZoomScaleConfig& ZoomConfig = CurveEditor->GetZoomScaleConfig();
103 Объявляет — const double Factor = ZoomConfig.EvalHorizontalZoom(InMovedMouseX);
104 Вызывает UE_CLOGF(CVarLogHorizontalZoomMultipliers.GetValueOnAnyThread(), LogCurveEditor, Log, "Horizontal Zoom: X: %f, Factor: %f", InMovedMouseX, Factor)
105 Возвращает Factor
```

<a id="sym-1020911"></a>

## FCurveEditorDragOperation_Zoom::GetZoomMultiplier_OutputAxis

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.cpp, строка 108 · function

```
double FCurveEditorDragOperation_Zoom::GetZoomMultiplier_OutputAxis(double InMovedMouseY) const
```

AST · строки 108–114

```
110 Объявляет — const FCurveEditorZoomScaleConfig& ZoomConfig = CurveEditor->GetZoomScaleConfig();
111 Объявляет — const double Factor = ZoomConfig.EvalVerticalZoom(InMovedMouseY);
112 Вызывает UE_CLOGF(CVarLogVerticalZoomMultipliers.GetValueOnAnyThread(), LogCurveEditor, Log, "Vertical Zoom: X: %f, Factor: %f", InMovedMouseY, Factor)
113 Возвращает Factor
```

<a id="sym-1020912"></a>

## FCurveEditorDragOperation_Zoom::FCurveEditorDragOperation_Zoom

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.h, строка 18 · prototype

```
FCurveEditorDragOperation_Zoom::FCurveEditorDragOperation_Zoom(FCurveEditor * InCurveEditor,TSharedPtr<SCurveEditorView> InOptionalView=nullptr)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020907)

<a id="sym-1020913"></a>

## FCurveEditorDragOperation_Zoom::OnBeginDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.h, строка 20 · prototype

```
void FCurveEditorDragOperation_Zoom::OnBeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020908)

<a id="sym-1020914"></a>

## FCurveEditorDragOperation_Zoom::OnDrag

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.h, строка 21 · prototype

```
void FCurveEditorDragOperation_Zoom::OnDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020909)

<a id="sym-1020915"></a>

## FCurveEditorDragOperation_Zoom::GetZoomMultiplier_InputAxis

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.h, строка 32 · prototype

```
double FCurveEditorDragOperation_Zoom::GetZoomMultiplier_InputAxis(double InMovedMouseX) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020910)

<a id="sym-1020916"></a>

## FCurveEditorDragOperation_Zoom::GetZoomMultiplier_OutputAxis

Source/Editor/CurveEditor/Private/DragOperations/CurveEditorDragOperation_Zoom.h, строка 33 · prototype

```
double FCurveEditorDragOperation_Zoom::GetZoomMultiplier_OutputAxis(double InMovedMouseY) const
```

[Разбор связанной реализации](symbols-1021.md#sym-1020911)

<a id="sym-1020917"></a>

## ICurveEditorDragOperation::MouseButtonDown

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 10 · function

```
void ICurveEditorDragOperation::MouseButtonDown(FVector2D InitialPosition,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление OnMouseButtonDown с аргументами InitialPosition, MyGeometry, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает OnMouseButtonDown(InitialPosition, MyGeometry, MouseEvent)
```

<a id="sym-1020918"></a>

## ICurveEditorDragOperation::MouseButtonUp

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 15 · function

```
void ICurveEditorDragOperation::MouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление OnMouseButtonUp с аргументами MyGeometry, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1020919"></a>

## ICurveEditorDragOperation::BeginDrag

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 20 · function

```
void ICurveEditorDragOperation::BeginDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

Передаёт управление OnBeginDrag с аргументами InitialPosition, CurrentPosition, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает OnBeginDrag(InitialPosition, CurrentPosition, MouseEvent)
```

<a id="sym-1020920"></a>

## ICurveEditorDragOperation::Drag

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 25 · function

```
void ICurveEditorDragOperation::Drag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

Передаёт управление OnDrag с аргументами InitialPosition, CurrentPosition, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает OnDrag(InitialPosition, CurrentPosition, MouseEvent)
```

<a id="sym-1020921"></a>

## ICurveEditorDragOperation::FinishedPointerInput

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 30 · function

```
void ICurveEditorDragOperation::FinishedPointerInput()
```

Передаёт управление OnFinishedPointerInput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает OnFinishedPointerInput()
```

<a id="sym-1020922"></a>

## ICurveEditorDragOperation::MouseWheel

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 35 · function

```
FReply ICurveEditorDragOperation::MouseWheel(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseWheel с аргументами InitialPosition, CurrentPosition, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает OnMouseWheel(InitialPosition, CurrentPosition, MouseEvent)
```

<a id="sym-1020923"></a>

## ICurveEditorDragOperation::EndDrag

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 40 · function

```
void ICurveEditorDragOperation::EndDrag(FVector2D InitialPosition,FVector2D CurrentPosition,const FPointerEvent & MouseEvent)
```

Передаёт управление OnEndDrag с аргументами InitialPosition, CurrentPosition, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает OnEndDrag(InitialPosition, CurrentPosition, MouseEvent)
```

<a id="sym-1020924"></a>

## ICurveEditorDragOperation::Paint

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 45 · function

```
void ICurveEditorDragOperation::Paint(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId)
```

Передаёт управление OnPaint с аргументами AllottedGeometry, OutDrawElements, PaintOnLayerId. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает OnPaint(AllottedGeometry, OutDrawElements, PaintOnLayerId)
```

<a id="sym-1020925"></a>

## ICurveEditorDragOperation::CancelDrag

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 50 · function

```
void ICurveEditorDragOperation::CancelDrag()
```

Передаёт управление OnCancelDrag без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает OnCancelDrag()
```

<a id="sym-1020926"></a>

## ICurveEditorKeyDragOperation::Initialize

Source/Editor/CurveEditor/Private/DragOperations/ICurveEditorDragOperation.cpp, строка 55 · function

```
void ICurveEditorKeyDragOperation::Initialize(FCurveEditor * InCurveEditor,const TOptional<FCurvePointHandle> & CardinalPoint)
```

Передаёт управление OnInitialize с аргументами InCurveEditor, CardinalPoint. Сам вызов записан как отдельная инструкция.

AST · строки 55–59

```
58 Вызывает OnInitialize(InCurveEditor, CardinalPoint)
```

<a id="sym-1020927"></a>

## UE::CurveEditor::CreateAndInitializeKeyDrag

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.cpp, строка 12 · function

```
TUniquePtr<ICurveEditorKeyDragOperation> UE::CurveEditor::CreateAndInitializeKeyDrag(FCurveEditor & InCurveEditor,ECurvePointType InKeyType,const TOptional<FCurvePointHandle> & InCardinalPoint)
```

AST · строки 12–34

```
16 Объявляет — TUniquePtr<ICurveEditorKeyDragOperation> Result;
17 Выбор ветви — switch (InKeyType)
19   Ветка ECurvePointType::ArriveTangent
20   Ветка ECurvePointType::LeaveTangent
21     Записывает в Result значение MakeUnique<FCurveEditorDragOperation_Tangent>()
22     Выходит из ближайшего цикла или switch — break;
24   Ветка default
25     Записывает в Result значение MakeUnique<FCurveEditorDragOperation_MoveKeys>()
28 Если (Result)
30   Вызывает Result->Initialize(&InCurveEditor, InCardinalPoint)
33 Возвращает Result
```

<a id="sym-1020928"></a>

## UE::CurveEditor::Private::CreateTransactionTitle

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.cpp, строка 38 · function

```
FText UE::CurveEditor::Private::CreateTransactionTitle(ECurvePointType InKeyType,const int32 InNumKeys)
```

AST · строки 38–49

```
40 Выбор ветви — switch (InKeyType)
42   Ветка ECurvePointType::ArriveTangent
43   Ветка ECurvePointType::LeaveTangent
44     Возвращает FText::Format(NSLOCTEXT("CurveEditor", "DragTangentsFormat", "Drag {0}|plural(one=Tangent, other=Tangents)"), InNumKeys)
46   Ветка default
47     Возвращает FText::Format(NSLOCTEXT("CurveEditor", "MoveKeysFormat", "Move {0}|plural(one=Key, other=Keys)"), InNumKeys)
```

<a id="sym-1020929"></a>

## UE::CurveEditor::CreateKeyOperationTransaction

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.cpp, строка 52 · function

```
TUniquePtr<FScopedTransaction> UE::CurveEditor::CreateKeyOperationTransaction(ECurvePointType InKeyType,const int32 InNumKeys)
```

AST · строки 52–57

```
56 Возвращает MakeUnique<FScopedTransaction>(Private::CreateTransactionTitle(InKeyType, InNumKeys))
```

<a id="sym-1020930"></a>

## UE::CurveEditor::CreateKeyOperationTransaction

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.cpp, строка 59 · function

```
TUniquePtr<FScopedTransaction> UE::CurveEditor::CreateKeyOperationTransaction(const FCurveEditor & InCurveEditor,ECurvePointType InKeyType)
```

AST · строки 59–67

```
61 Объявляет — int32 NumKeys = 0;
62 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InCurveEditor.GetSelection().GetAll())
64   Обновляет NumKeys операцией += с Pair.Value.Num()
66 Возвращает CreateKeyOperationTransaction(InKeyType, NumKeys)
```

<a id="sym-1020931"></a>

## UE::CurveEditor::CreateAndInitializeKeyDrag

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.h, строка 18 · prototype

```
TUniquePtr<ICurveEditorKeyDragOperation> UE::CurveEditor::CreateAndInitializeKeyDrag(FCurveEditor & InCurveEditor,ECurvePointType InKeyType,const TOptional<FCurvePointHandle> & InCardinalPoint)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020927)

Комментарий исходника

```
Creates the drag operation based on InKeyType.
```

<a id="sym-1020932"></a>

## UE::CurveEditor::CreateKeyOperationTransaction

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.h, строка 23 · prototype

```
TUniquePtr<FScopedTransaction> UE::CurveEditor::CreateKeyOperationTransaction(ECurvePointType InKeyType,const int32 InNumKeys)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020929)

Комментарий исходника

```
Creates the transaction that the ICurveEditorKeyDragOperation created by CreateKeyDrag would use.
```

<a id="sym-1020933"></a>

## UE::CurveEditor::CreateKeyOperationTransaction

Source/Editor/CurveEditor/Private/DragOperations/KeyDragOperationUtils.h, строка 25 · prototype

```
TUniquePtr<FScopedTransaction> UE::CurveEditor::CreateKeyOperationTransaction(const FCurveEditor & InCurveEditor,ECurvePointType InKeyType)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020930)

Комментарий исходника

```
Version that determines the number of selected keys.
```

<a id="sym-1020934"></a>

## UCurveEditorBakeFilter::InitializeFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorBakeFilter.cpp, строка 26 · function

```
void UCurveEditorBakeFilter::InitializeFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 26–53

```
28 Если (!InCurveEditor->GetTimeSliderController())
30   Завершает вызов без значения
34 Записывает в bUseSeconds значение false
37 Объявляет — const FFrameRate DisplayRate = InCurveEditor->GetTimeSliderController()->GetDisplayRate();
38 Объявляет — const FFrameRate TickResolution = InCurveEditor->GetTimeSliderController()->GetTickResolution();
40 Если (DisplayRate == InitialDisplayRate && TickResolution == InitialTickResolution)
42   Завершает вызов без значения
45 Записывает в InitialDisplayRate значение DisplayRate
46 Записывает в InitialTickResolution значение TickResolution
48 Объявляет — TRange<FFrameNumber> PlayRange = InCurveEditor->GetTimeSliderController()->GetPlayRange();
50 Записывает в BakeInterval значение FFrameRate::TransformTime(FFrameTime(1), DisplayRate, TickResolution).FrameNumber
51 Записывает в CustomRange.Min значение PlayRange.GetLowerBoundValue()
52 Записывает в CustomRange.Max значение PlayRange.GetUpperBoundValue()
```

<a id="sym-1020935"></a>

## UCurveEditorBakeFilter::CanApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorBakeFilter.cpp, строка 55 · function

```
bool UCurveEditorBakeFilter::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 55–58

```
57 Возвращает bCustomRangeOverride || InCurveEditor->GetSelection().Count() > 0 || InCurveEditor->GetCurves().Num() > 0
```

<a id="sym-1020936"></a>

## UCurveEditorBakeFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorBakeFilter.cpp, строка 60 · function

```
void UCurveEditorBakeFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 60–257

```
62 Объявляет — TArray<FKeyHandle> KeyHandles;
63 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
65 Объявляет — TArray<FKeyPosition> NewKeyPositions;
66 Объявляет — TArray<FKeyAttributes> NewKeyAttributes;
68 Объявляет — const FFrameRate DisplayRate = InCurveEditor->GetTimeSliderController() ? InCurveEditor->GetTimeSliderController()->GetDisplayRate() : FFrameRate();
69 Объявляет — const FFrameRate TickResolution = InCurveEditor->GetTimeSliderController() ? InCurveEditor->GetTimeSliderController()->GetTickResolution() : FFrameRate();
73 Объявляет — TMap<FCurveModelID, FKeyHandleSet> LocalKeysToOperateOn;
74 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>* KeysToOperateOn = &InKeysToOperateOn;
76 Если (InKeysToOperateOn.Num() == 0 && bCustomRangeOverride)
78   Записывает в KeysToOperateOn значение &LocalKeysToOperateOn
79   Перебор — for (const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : InCurveEditor->GetCurves())
81     Вызывает LocalKeysToOperateOn.Add(CurvePair.Key)
85 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : *KeysToOperateOn)
87   Объявляет — FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key);
89   Если (!Curve)
91     Переходит к следующей итерации — continue;
95   Объявляет — FFrameRate BakeRate = InCurveEditor->GetCurveSnapMetrics(Pair.Key).InputSnapRate;
97   Вызывает KeyHandles.Reset(Pair.Value.Num())
98   Вызывает KeyHandles.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
101   Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
102   Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
105   Объявляет — double MinKey = TNumericLimits<double>::Max(), MaxKey = TNumericLimits<double>::Lowest();
108   Объявляет — double SampleMinKey = MinKey, SampleMaxKey = MaxKey;
111   Объявляет — bool bDeleteFirstKey = false;
113   Объявляет — bool bDeleteLastKey = false;
114   Объявляет — FFrameTime MinInDisplayFrames(0, 0.0);
115   Объявляет — FFrameTime MaxInDisplayFrames(0, 0.0);
117   Если (bCustomRangeOverride)
120     Записывает в bDeleteFirstKey значение true
121     Записывает в bDeleteLastKey значение true
122     Если (bUseSeconds)
124       Записывает в MinKey значение CustomRangeMinInSeconds
125       Записывает в MaxKey значение CustomRangeMaxInSeconds
127     Иначе
129       Записывает в MinInDisplayFrames значение FFrameRate::TransformTime(CustomRange.Min, TickResolution, DisplayRate)
130       Записывает в MaxInDisplayFrames значение FFrameRate::TransformTime(CustomRange.Max, TickResolution, DisplayRate)
131       Записывает в MinKey значение DisplayRate.AsSeconds(MinInDisplayFrames)
132       Записывает в MaxKey значение DisplayRate.AsSeconds(MaxInDisplayFrames)
135     Если (MaxKey < MinKey)
137       Объявляет — const double TempMinKey = MinKey;
138       Записывает в MinKey значение MaxKey
139       Записывает в MaxKey значение TempMinKey
141     Записывает в SampleMinKey значение MinKey
142     Записывает в SampleMaxKey значение MaxKey
144   Иначе
146     Перебор — for (FKeyPosition Key : SelectedKeyPositions)
148       Записывает в SampleMinKey значение MinKey = FMath::Min(Key.InputValue, MinKey)
149       Записывает в SampleMaxKey значение MaxKey = FMath::Max(Key.InputValue, MaxKey)
151     Записывает в MinInDisplayFrames значение DisplayRate.AsFrameTime(SampleMinKey)
152     Если (MinInDisplayFrames.GetSubFrame() > 0.0)
154       Записывает в bDeleteFirstKey значение true
155       Записывает в MinInDisplayFrames значение FFrameTime(MinInDisplayFrames.RoundToFrame(), 0.0)
156       Записывает в SampleMinKey значение DisplayRate.AsSeconds(MinInDisplayFrames)
158     Записывает в MaxInDisplayFrames значение DisplayRate.AsFrameTime(SampleMaxKey)
159     Если (MaxInDisplayFrames.GetSubFrame() > 0.0)
161       Записывает в bDeleteLastKey значение true
162       Записывает в MaxInDisplayFrames значение FFrameTime(MaxInDisplayFrames.RoundToFrame(), 0.0)
163       Записывает в SampleMaxKey значение DisplayRate.AsSeconds(MaxInDisplayFrames)
168   Вызывает KeyHandles.Reset()
169   Вызывает Curve->GetKeys(MinKey, MaxKey, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
173   Объявляет — double Interval = bUseSeconds ? BakeIntervalInSeconds : DisplayRate.AsSeconds(FFrameRate::TransformTime(BakeInterval, TickResolution, DisplayRate));
175   Объявляет — int32 KeyIndex = 0;
176   Если (bDeleteFirstKey == false)
178     Операция — ++KeyIndex
181   Объявляет — int32 NumKeysToAdd = FMath::RoundToInt((SampleMaxKey - SampleMinKey) / Interval) + 1;
183   Вызывает NewKeyPositions.Reset(NumKeysToAdd)
184   Вызывает NewKeyAttributes.Reset(NumKeysToAdd)
187   Объявляет — TPair<ERichCurveInterpMode, ERichCurveTangentMode> Modes = Curve->GetInterpolationMode(MinKey, ERichCurveInterpMode::RCIM_Cubic, ERichCurveTangentMode::RCTM_SmartAuto);
188   Объявляет — FKeyAttributes DefaultKeyAttribute;
189   Вызывает DefaultKeyAttribute.SetInterpMode(Modes.Key)
190   Вызывает DefaultKeyAttribute.SetTangentMode(Modes.Value)
192   Цикл — for (; KeyIndex < NumKeysToAdd; ++KeyIndex)
194     Объявляет — double NewTime = SampleMinKey + KeyIndex * Interval;
195     Если (NewTime <= SampleMaxKey)
197       Объявляет — FKeyPosition CurrentKey(NewTime, 0.0);
198       Если (Curve->Evaluate(CurrentKey.InputValue, CurrentKey.OutputValue))
200         Вызывает NewKeyPositions.Add(CurrentKey)
201         Вызывает NewKeyAttributes.Add(DefaultKeyAttribute)
204     Иначе
206       Выходит из ближайшего цикла или switch — break;
212   Объявляет — TArray<TOptional<FKeyHandle>> NewKeyHandles;
213   Вызывает NewKeyHandles.SetNumUninitialized(NewKeyPositions.Num())
215   Объявляет — TArrayView<TOptional<FKeyHandle>> NewKeyHandlesView = MakeArrayView(NewKeyHandles);
216   Объявляет — FKeyHandleSet& OutHandleSet = OutKeysToSelect.Add(Pair.Key);
219   Если (bDeleteFirstKey == false && KeyHandles.Num() > 0)
221     Вызывает OutHandleSet.Add(KeyHandles[0], ECurvePointType::Key)
223   Если (bDeleteLastKey == false && KeyHandles.Num() > 1)
225     Вызывает OutHandleSet.Add(KeyHandles.Last(0), ECurvePointType::Key)
235   Если (bDeleteFirstKey == false && KeyHandles.Num() > 0)
237     Вызывает KeyHandles.RemoveAt(0)
239   Если (bDeleteLastKey == false && KeyHandles.Num() > 1)
241     Вызывает KeyHandles.RemoveAt(KeyHandles.Num() - 1)
246   Вызывает Curve->RemoveKeys(KeyHandles,0.0)
247   Вызывает Curve->AddKeys(NewKeyPositions, NewKeyAttributes, &NewKeyHandlesView)
249   Перебор — for (const TOptional<FKeyHandle>& Handle : NewKeyHandlesView)
251     Если (Handle.IsSet())
253       Вызывает OutHandleSet.Add(Handle.GetValue(), ECurvePointType::Key)
```

<a id="sym-1020937"></a>

## FCurveEditorBakeFilterCustomization::CustomizeDetails

Source/Editor/CurveEditor/Private/Filters/CurveEditorBakeFilterCustomization.cpp, строка 9 · function

```
void FCurveEditorBakeFilterCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 9–47

```
11 Объявляет — TArray<TWeakObjectPtr<UObject>> DetailObjects;
12 Вызывает DetailBuilder.GetObjectsBeingCustomized(DetailObjects)
13 Если (DetailObjects.Num() == 0)
15   Завершает вызов без значения
18 Объявляет — bool bUseSeconds = true;
19 Перебор — for (TWeakObjectPtr<UObject> DetailObject : DetailObjects)
21   Объявляет — UCurveEditorBakeFilter* BakeFilter = CastChecked<UCurveEditorBakeFilter>(DetailObject.Get());
22   Если (BakeFilter)
24     Записывает в bUseSeconds значение BakeFilter->bUseSeconds
28 Если (bUseSeconds)
30   Объявляет — TSharedPtr<IPropertyHandle> BakeIntervalPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCurveEditorBakeFilter, BakeInterval));
31   Вызывает DetailBuilder.HideProperty(BakeIntervalPropertyHandle)
33   Объявляет — TSharedPtr<IPropertyHandle> CustomRangePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCurveEditorBakeFilter, CustomRange));
34   Вызывает DetailBuilder.HideProperty(CustomRangePropertyHandle)
36 Иначе
38   Объявляет — TSharedPtr<IPropertyHandle> BakeIntervalInSecondsPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCurveEditorBakeFilter, BakeIntervalInSeconds));
39   Вызывает DetailBuilder.HideProperty(BakeIntervalInSecondsPropertyHandle)
41   Объявляет — TSharedPtr<IPropertyHandle> CustomRangeMinInSecondsPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCurveEditorBakeFilter, CustomRangeMinInSeconds));
42   Вызывает DetailBuilder.HideProperty(CustomRangeMinInSecondsPropertyHandle)
44   Объявляет — TSharedPtr<IPropertyHandle> CustomRangeMaxInSecondsPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCurveEditorBakeFilter, CustomRangeMaxInSeconds));
45   Вызывает DetailBuilder.HideProperty(CustomRangeMaxInSecondsPropertyHandle)
```

<a id="sym-1020938"></a>

## FCurveEditorBakeFilterCustomization::MakeInstance

Source/Editor/CurveEditor/Private/Filters/CurveEditorBakeFilterCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FCurveEditorBakeFilterCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FCurveEditorBakeFilterCustomization>()
```

<a id="sym-1020939"></a>

## FCurveEditorBakeFilterCustomization::CustomizeDetails

Source/Editor/CurveEditor/Private/Filters/CurveEditorBakeFilterCustomization.h, строка 24 · prototype

```
void FCurveEditorBakeFilterCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020937)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1020940"></a>

## UCurveEditorEulerFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorEulerFilter.cpp, строка 23 · function

```
void UCurveEditorEulerFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 23–92

```
25 Объявляет — TArray<FKeyHandle> KeyHandles;
26 Объявляет — TArray<FKeyHandle> KeyHandlesToModify;
27 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
29 Объявляет — TArray<FKeyPosition> NewKeyPositions;
31 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : InKeysToOperateOn)
34   Объявляет — FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key);
35   Если (!Curve)
37     Переходит к следующей итерации — continue;
41   Если (!Curve->GetIntentionName().Contains("Rotation"))
43     Переходит к следующей итерации — continue;
46   Вызывает KeyHandles.Reset(Pair.Value.Num())
47   Вызывает KeyHandles.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
50   Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
51   Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
54   Объявляет — double MinKey = TNumericLimits<double>::Max(), MaxKey = TNumericLimits<double>::Lowest();
55   Перебор — for (FKeyPosition Key : SelectedKeyPositions)
57     Записывает в MinKey значение FMath::Min(Key.InputValue, MinKey)
58     Записывает в MaxKey значение FMath::Max(Key.InputValue, MaxKey)
62   Вызывает KeyHandles.Reset()
63   Вызывает Curve->GetKeys(MinKey, MaxKey, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
65   Если (KeyHandles.Num() >= 2)
68     Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
69     Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
72     Вызывает NewKeyPositions.Reset()
73     Вызывает KeyHandlesToModify.Reset()
75     Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyHandles.Num() - 1; ++KeyIndex)
78       Объявляет — float NextKeyVal = SelectedKeyPositions[KeyIndex + 1].OutputValue;
79       Вызывает FMath::WindRelativeAnglesDegrees(SelectedKeyPositions[KeyIndex].OutputValue, NextKeyVal)
80       Записывает в SelectedKeyPositions[KeyIndex + 1].OutputValue значение NextKeyVal
83       Объявляет — FKeyPosition FilteredKey(SelectedKeyPositions[KeyIndex + 1].InputValue, NextKeyVal);
84       Вызывает NewKeyPositions.Add(FilteredKey)
85       Вызывает KeyHandlesToModify.Add(KeyHandles[KeyIndex + 1])
88     Вызывает Curve->SetKeyPositions(KeyHandlesToModify, NewKeyPositions)
91 Записывает в OutKeysToSelect значение InKeysToOperateOn
```

<a id="sym-1020941"></a>

## UCurveEditorEulerFilter::CanApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorEulerFilter.cpp, строка 94 · function

```
bool UCurveEditorEulerFilter::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 94–112

```
96 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& Selection = InCurveEditor->GetSelection().GetAll();
97 Если (!Selection.IsEmpty())
99   Возвращает Algo::AnyOf(Selection, [&InCurveEditor](const TPair<FCurveModelID, FKeyHandleSet>& Pair) { const FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key); return Curve && Curve->GetIntentionName().Contains("Rotation"); })
107 Возвращает Algo::AnyOf(InCurveEditor->GetCurves(), [](const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair) { return CurvePair.Value && CurvePair.Value->GetIntentionName().Contains("Rotation"); })
```

<a id="sym-1020942"></a>

## UCurveEditorEulerFilter::CanApplyFilter_Impl::__anon9aca0a680102

Source/Editor/CurveEditor/Private/Filters/CurveEditorEulerFilter.cpp, строка 101 · function

```
UCurveEditorEulerFilter::CanApplyFilter_Impl::__anon9aca0a680102(const TPair<FCurveModelID, FKeyHandleSet>& Pair)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [&InCurveEditor]
102 Объявляет — const FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key);
103 Возвращает Curve && Curve->GetIntentionName().Contains("Rotation")
```

<a id="sym-1020943"></a>

## UCurveEditorEulerFilter::CanApplyFilter_Impl::__anon9aca0a680202

Source/Editor/CurveEditor/Private/Filters/CurveEditorEulerFilter.cpp, строка 109 · function

```
UCurveEditorEulerFilter::CanApplyFilter_Impl::__anon9aca0a680202(const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Возвращает CurvePair.Value && CurvePair.Value->GetIntentionName().Contains("Rotation")
```

<a id="sym-1020944"></a>

## UCurveEditorFilterBase::GetLabel

Source/Editor/CurveEditor/Private/Filters/CurveEditorFilterBase.cpp, строка 14 · function

```
FText UCurveEditorFilterBase::GetLabel(const TSubclassOf<UCurveEditorFilterBase> & InClass)
```

AST · строки 14–27

```
16 Объявляет — const FString* Label = InClass ? InClass->FindMetaData(TEXT("CurveEditorLabel")) : nullptr;
17 Если (!Label || !ensure(!InClass->GetName().IsEmpty()))
19   Возвращает LOCTEXT("Filter.LabelEmpty", "Filter")
22 Возвращает FText::AsLocalizable_Advanced( TEXT("CurveEditorFilterBase"), *FString::Printf(TEXT("Filter.%s.Label"), *InClass->GetName()), *Label )
```

<a id="sym-1020945"></a>

## UCurveEditorFilterBase::GetDescription

Source/Editor/CurveEditor/Private/Filters/CurveEditorFilterBase.cpp, строка 29 · function

```
FText UCurveEditorFilterBase::GetDescription(const TSubclassOf<UCurveEditorFilterBase> & InClass)
```

AST · строки 29–42

```
31 Объявляет — const FString* Description = InClass ? InClass->FindMetaData(TEXT("CurveEditorDescription")) : nullptr;
32 Если (!Description || !ensure(!InClass->GetName().IsEmpty()))
34   Возвращает FText::GetEmpty()
37 Возвращает FText::AsLocalizable_Advanced( TEXT("CurveEditorFilterBase"), *FString::Printf(TEXT("Filter.%s.Description"), *InClass->GetName()), *Description )
```

<a id="sym-1020946"></a>

## UCurveEditorFilterBase::GetIcon

Source/Editor/CurveEditor/Private/Filters/CurveEditorFilterBase.cpp, строка 44 · function

```
FSlateIcon UCurveEditorFilterBase::GetIcon(const TSubclassOf<UCurveEditorFilterBase> & InClass)
```

AST · строки 44–47

```
46 Возвращает FSlateIconFinder::FindIconForClass(InClass.Get())
```

<a id="sym-1020947"></a>

## UCurveEditorFilterBase::CanApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorFilterBase.cpp, строка 49 · function

```
bool UCurveEditorFilterBase::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 49–52

```
51 Возвращает InCurveEditor->GetSelection().Count() > 0 || InCurveEditor->GetCurves().Num() > 0
```

<a id="sym-1020948"></a>

## UCurveEditorGaussianFilter::CalculateKernel

Source/Editor/CurveEditor/Private/Filters/CurveEditorGaussianFilter.cpp, строка 30 · function

```
TArray<double> UCurveEditorGaussianFilter::CalculateKernel(int32 InKernelWidth)
```

AST · строки 30–44

```
32 Объявляет — const int32 KernelWidth = ((InKernelWidth / 2) * 2) + 1;
33 Объявляет — double Sigma = ((double)(KernelWidth) - 1.0) / 6.0;
34 Объявляет — TArray<double> Kernel;
35 Вызывает Kernel.SetNum(KernelWidth)
36 Объявляет — int32 Mid = (KernelWidth / 2);
37 Объявляет — int32 Index = 0;
38 Цикл — for (int32 KernelIndex = -Mid; KernelIndex < Mid + 1; ++KernelIndex)
40   Записывает в Kernel[Index] значение (1.0 / (Sigma * FMath::Sqrt(2.0 * PI))) * (1.0 / (FMath::Exp((KernelIndex * KernelIndex) / (2.0 * Sigma * Sigma))))
41   Операция — ++Index
43 Возвращает Kernel
```

<a id="sym-1020949"></a>

## UCurveEditorGaussianFilter::ApplyKernel

Source/Editor/CurveEditor/Private/Filters/CurveEditorGaussianFilter.cpp, строка 46 · function

```
double UCurveEditorGaussianFilter::ApplyKernel(int32 PositionIndex,const TArray<double> Kernel,const TArray<FKeyPosition> & KeyPositions)
```

AST · строки 46–74

```
48 Объявляет — const int32 StartKernel = - Kernel.Num() / 2;
49 Объявляет — const int32 EndKernel = StartKernel + Kernel.Num();
50 Объявляет — double TotalWeight = 0.0;
51 Объявляет — double Sum = 0.0;
52 Объявляет — int32 KernelIndex = 0;
53 Цикл — for (int32 KernelLocation = StartKernel; KernelLocation < EndKernel; ++KernelLocation)
55   Объявляет — int32 Index = KernelLocation + PositionIndex;
56   Если (Index < 0)
58     Записывает в Index значение 0
60   Иначе
60     Если (Index >= KeyPositions.Num())
62       Записывает в Index значение KeyPositions.Num() - 1
64   Обновляет TotalWeight операцией += с Kernel[KernelIndex]
65   Обновляет Sum операцией += с (Kernel[KernelIndex] * KeyPositions[Index].OutputValue)
67   Операция — ++KernelIndex
69 Если (TotalWeight < 0.9999 && TotalWeight > 0.0)
71   Обновляет Sum операцией *= с (1.0 / TotalWeight)
73 Возвращает Sum
```

<a id="sym-1020950"></a>

## UCurveEditorGaussianFilter::Gaussian

Source/Editor/CurveEditor/Private/Filters/CurveEditorGaussianFilter.cpp, строка 76 · function

```
void UCurveEditorGaussianFilter::Gaussian(FCurveModel * Curve,const FGaussianParams & InParams,const TOptional<FKeyHandleSet> & KeyHandleSet,FKeyHandleSet & OutHandleSet)
```

AST · строки 76–125

```
79 Объявляет — TArray<FKeyHandle> KeyHandles;
80 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
81 Объявляет — double MinKey = TNumericLimits<double>::Max(), MaxKey = TNumericLimits<double>::Lowest();
84 Если (KeyHandleSet.IsSet())
86   Вызывает KeyHandles.Reset(KeyHandleSet.GetValue().Num())
87   Вызывает KeyHandles.Append(KeyHandleSet.GetValue().AsArray().GetData(), KeyHandleSet.GetValue().Num())
89   Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
90   Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
92   Перебор — for (FKeyPosition Key : SelectedKeyPositions)
94     Записывает в MinKey значение FMath::Min(Key.InputValue, MinKey)
95     Записывает в MaxKey значение FMath::Max(Key.InputValue, MaxKey)
98 Иначе
100   Вызывает Curve->GetTimeRange(MinKey, MaxKey)
104 Вызывает KeyHandles.Reset()
105 Вызывает Curve->GetKeys(MinKey, MaxKey, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
106 Если (KeyHandles.Num() <= 2)
108   Завершает вызов без значения
111 Объявляет — TArray<FKeyPosition> KeyPositions, NewKeyPositions;
112 Вызывает KeyPositions.SetNum(KeyHandles.Num())
113 Вызывает Curve->GetKeyPositions(KeyHandles, KeyPositions)
114 Записывает в NewKeyPositions значение KeyPositions
115 Объявляет — TArray<double> Kernel = CalculateKernel(InParams.KernelWidth);
116 Цикл — for (int32 Index = 0; Index < KeyPositions.Num(); ++Index)
118   Записывает в NewKeyPositions[Index].OutputValue значение ApplyKernel(Index, Kernel, KeyPositions)
120 Вызывает Curve->SetKeyPositions(KeyHandles, NewKeyPositions)
121 Перебор — for (const FKeyHandle& NewHandle : KeyHandles)
123   Вызывает OutHandleSet.Add(NewHandle, ECurvePointType::Key)
```

<a id="sym-1020951"></a>

## UCurveEditorGaussianFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorGaussianFilter.cpp, строка 127 · function

```
void UCurveEditorGaussianFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 127–142

```
129 Вызывает OutKeysToSelect.Reset()
130 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : InKeysToOperateOn)
132   Объявляет — FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key);
133   Если (!Curve)
135     Переходит к следующей итерации — continue;
137   Объявляет — FKeyHandleSet& OutHandleSet = OutKeysToSelect.Add(Pair.Key);
139   Объявляет — TOptional<FKeyHandleSet> KeyHandleSet = Pair.Value;
140   Вызывает Gaussian(Curve, GaussianParams, KeyHandleSet, OutHandleSet)
```

<a id="sym-1020952"></a>

## EvalForTwoKeys

Source/Editor/CurveEditor/Private/Filters/CurveEditorReduceFilter.cpp, строка 29 · function

```
float EvalForTwoKeys(const FKeyPosition & Key1Pos,const FKeyAttributes & Key1Attrib,const FKeyPosition & Key2Pos,const FKeyAttributes & Key2Attrib,const float InTime)
```

AST · строки 29–58

```
33 Объявляет — const float Diff = Key2Pos.InputValue - Key1Pos.InputValue;
35 Если (Diff > 0.f && Key1Attrib.HasInterpMode() && Key1Attrib.GetInterpMode() != RCIM_Constant)
37   Объявляет — const float Alpha = (InTime - Key1Pos.InputValue) / Diff;
38   Объявляет — const float P0 = Key1Pos.OutputValue;
39   Объявляет — const float P3 = Key2Pos.OutputValue;
41   Если (Key1Attrib.GetInterpMode() == RCIM_Linear)
43     Возвращает FMath::Lerp(P0, P3, Alpha)
45   Иначе
47     Объявляет — const float OneThird = 1.0f / 3.0f;
48     Объявляет — const float P1 = Key1Attrib.HasLeaveTangent() ? P0 + (Key1Attrib.GetLeaveTangent() * Diff*OneThird) : P0;
49     Объявляет — const float P2 = Key2Attrib.HasArriveTangent() ? P3 - (Key2Attrib.GetArriveTangent() * Diff*OneThird) : P3;
51     Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, Alpha)
54 Иначе
56   Возвращает Key1Pos.OutputValue
```

<a id="sym-1020953"></a>

## UCurveEditorReduceFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorReduceFilter.cpp, строка 60 · function

```
void UCurveEditorReduceFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 60–186

```
62 Объявляет — TArray<FKeyHandle> KeyHandles;
63 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
64 Объявляет — TArray<FKeyAttributes> SelectedKeyAttributes;
66 Объявляет — FFrameRate BakeRate;
69 Записывает в OutKeysToSelect значение InKeysToOperateOn
71 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : InKeysToOperateOn)
73   Объявляет — FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key);
74   Если (!Curve)
76     Переходит к следующей итерации — continue;
79   Записывает в BakeRate значение InCurveEditor->GetCurveSnapMetrics(Pair.Key).InputSnapRate
81   Вызывает KeyHandles.Reset(Pair.Value.Num())
82   Вызывает KeyHandles.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
85   Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
86   Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
89   Объявляет — double MinKey = TNumericLimits<double>::Max(), MaxKey = TNumericLimits<double>::Lowest();
90   Перебор — for (FKeyPosition Key : SelectedKeyPositions)
92     Записывает в MinKey значение FMath::Min(Key.InputValue, MinKey)
93     Записывает в MaxKey значение FMath::Max(Key.InputValue, MaxKey)
97   Вызывает KeyHandles.Reset()
98   Вызывает Curve->GetKeys( MinKey, MaxKey, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
99   Если (KeyHandles.Num() > 2)
101     Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
102     Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
103     Вызывает SelectedKeyAttributes.SetNum(KeyHandles.Num())
104     Вызывает Curve->GetKeyAttributes(KeyHandles, SelectedKeyAttributes)
106     Объявляет — FKeyHandleSet& OutHandleSet = OutKeysToSelect.FindOrAdd(Pair.Key);
107     Объявляет — int32 MostRecentKeepKeyIndex = 0;
108     Объявляет — TArray<FKeyHandle> KeysToRemove;
109     Цикл — for (int32 TestIndex = 1; TestIndex < KeyHandles.Num() - 1; ++TestIndex)
111       Объявляет — bool bKeepKey = false;
112       Если (bTryRemoveUserSetTangentKeys && SampleRate.IsValid())
114         Объявляет — const FFrameTime KeyOneFrameTime = SampleRate.AsFrameTime(SelectedKeyPositions[MostRecentKeepKeyIndex].InputValue);
115         Объявляет — const FFrameTime KeyTwoFrameTime = SampleRate.AsFrameTime(SelectedKeyPositions[TestIndex + 1].InputValue);
117         Объявляет — FFrameTime SampleFrameTime = KeyOneFrameTime;
118         Объявляет — const double ToRemoveKeyTime = SelectedKeyPositions[TestIndex].InputValue;
122         Цикл с условием — while (SampleFrameTime <= KeyTwoFrameTime)
124           Объявляет — const double SampleSeconds = SampleRate.AsSeconds(SampleFrameTime);
125           Объявляет — const float ValueWithoutKey = EvalForTwoKeys(SelectedKeyPositions[MostRecentKeepKeyIndex], SelectedKeyAttributes[MostRecentKeepKeyIndex], SelectedKeyPositions[TestIndex + 1], SelectedKeyAttributes[TestIndex + 1], SampleSeconds);
129           Объявляет — const FKeyPosition& KeyOne = SampleSeconds <= ToRemoveKeyTime ? SelectedKeyPositions[MostRecentKeepKeyIndex] : SelectedKeyPositions[TestIndex];
130           Объявляет — const FKeyPosition& KeyTwo = SampleSeconds <= ToRemoveKeyTime ? SelectedKeyPositions[TestIndex] : SelectedKeyPositions[TestIndex + 1];
132           Объявляет — const FKeyAttributes& AttributesOne = SampleSeconds <= ToRemoveKeyTime ? SelectedKeyAttributes[MostRecentKeepKeyIndex] : SelectedKeyAttributes[TestIndex];
133           Объявляет — const FKeyAttributes& AttributesTwo = SampleSeconds <= ToRemoveKeyTime ? SelectedKeyAttributes[TestIndex] : SelectedKeyAttributes[TestIndex + 1];
135           Объявляет — const float ValueWithKey = EvalForTwoKeys(KeyOne, AttributesOne,KeyTwo, AttributesTwo, SampleSeconds);
137           Если (FMath::Abs(ValueWithoutKey - ValueWithKey) > Tolerance)
139             Записывает в bKeepKey значение true
140             Выходит из ближайшего цикла или switch — break;
144           Обновляет SampleFrameTime.FrameNumber операцией += с 1
148       Иначе
150         Объявляет — auto IsNonUserTangentKey = [](const FKeyAttributes& KeyAttributes) { return !KeyAttributes.HasTangentMode() || (KeyAttributes.GetTangentMode() != RCTM_User && KeyAttributes.GetTangentMode() != RCTM_Break); };
156         Записывает в bKeepKey значение true
159         Если (IsNonUserTangentKey(SelectedKeyAttributes[MostRecentKeepKeyIndex]) && IsNonUserTangentKey(SelectedKeyAttributes[TestIndex]) && IsNonUserTangentKey(SelectedKeyAttributes[TestIndex + 1]))
163           Объявляет — const float KeyValue = SelectedKeyPositions[TestIndex].OutputValue;
164           Объявляет — const float ValueWithoutKey = EvalForTwoKeys(SelectedKeyPositions[MostRecentKeepKeyIndex], SelectedKeyAttributes[MostRecentKeepKeyIndex], SelectedKeyPositions[TestIndex + 1], SelectedKeyAttributes[TestIndex + 1], SelectedKeyPositions[TestIndex].InputValue);
169           Записывает в bKeepKey значение FMath::Abs(ValueWithoutKey - KeyValue) > Tolerance
173       Если (bKeepKey)
175         Записывает в MostRecentKeepKeyIndex значение TestIndex
177       Иначе
179         Вызывает KeysToRemove.Add(KeyHandles[TestIndex])
180         Вызывает OutHandleSet.Remove(KeyHandles[TestIndex], ECurvePointType::Key)
183     Вызывает Curve->RemoveKeys(KeysToRemove,0.0)
```

<a id="sym-1020954"></a>

## UCurveEditorReduceFilter::ApplyFilter_Impl::__anonde3f95e30102

Source/Editor/CurveEditor/Private/Filters/CurveEditorReduceFilter.cpp, строка 151 · function

```
UCurveEditorReduceFilter::ApplyFilter_Impl::__anonde3f95e30102(const FKeyAttributes& KeyAttributes)
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — []
152 Возвращает !KeyAttributes.HasTangentMode() || (KeyAttributes.GetTangentMode() != RCTM_User && KeyAttributes.GetTangentMode() != RCTM_Break)
```

<a id="sym-1020955"></a>

## FCurveCache::Evaluate

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 40 · function

```
double FCurveCache::Evaluate(double Time)
```

AST · строки 40–48

```
42 Если (Positions.Num() <= 0)
44   Возвращает 0.0
46 Объявляет — int32 Index = GetIndex(Time);
47 Возвращает Positions[Index]
```

<a id="sym-1020956"></a>

## FCurveCache::GetIndex

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 49 · function

```
int32 FCurveCache::GetIndex(double Time)
```

AST · строки 49–61

```
51 Объявляет — int32 Index = (int32)(((Time - Times[0]) / Step) + 0.5);
52 Если (Index < 0)
54   Записывает в Index значение 0
56 Иначе
56   Если (Index >= Positions.Num())
58     Записывает в Index значение Positions.Num()
60 Возвращает Index
```

<a id="sym-1020957"></a>

## Bisect

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 66 · function

```
void Bisect(FCurveModel * Curve,FCurveCache & Cache,double Tolerance,const FKeyAttributes & NewDefaultAttribute,int32 StartCacheIndex,int32 EndCacheIndex,TArray<FKeyHandle> & HandlesAdded)
```

AST · строки 66–91

```
69 Если (EndCacheIndex > (StartCacheIndex +1))
71   Объявляет — double CurveValue = 0.0, CacheValue = 0.0;
72   Объявляет — const int32 EvalIndex = (int32)((double(EndCacheIndex + StartCacheIndex)) * 0.5);
73   Объявляет — const double EvalTime = Cache.Times[EvalIndex];
74   Если (Curve->Evaluate(EvalTime, CurveValue))
76     Записывает в CacheValue значение Cache.Evaluate(EvalTime)
77     Объявляет — const double Diff = FMath::Abs(CurveValue - CacheValue);
78     Если (Diff > Tolerance)
80       Объявляет — FKeyPosition KeyPosition(EvalTime, CacheValue);
81       Объявляет — TOptional<FKeyHandle> NewHandle = Curve->AddKey(KeyPosition, NewDefaultAttribute);
82       Если (NewHandle.IsSet())
84         Вызывает HandlesAdded.Add(NewHandle.GetValue())
87     Вызывает Bisect(Curve, Cache, Tolerance, NewDefaultAttribute, StartCacheIndex, EvalIndex, HandlesAdded)
88     Вызывает Bisect(Curve, Cache, Tolerance, NewDefaultAttribute, EvalIndex, EndCacheIndex, HandlesAdded)
```

<a id="sym-1020958"></a>

## IsUserSpecifiedTangentKey

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 93 · function

```
bool IsUserSpecifiedTangentKey(const FKeyAttributes & KeyAttributes)
```

AST · строки 93–98

```
95 Возвращает KeyAttributes.HasTangentMode() && (KeyAttributes.GetInterpMode() == RCIM_Cubic && (KeyAttributes.GetTangentMode() != RCTM_Auto && KeyAttributes.GetTangentMode() != RCTM_SmartAuto))
```

<a id="sym-1020959"></a>

## Difference

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 100 · function

```
void Difference(const TArray<double> & Input,TArray<double> & Output)
```

AST · строки 100–112

```
102 Если (Input.Num() > 1)
104   Вызывает Output.SetNum(Input.Num())
105   Цикл — for (int32 Index = 0; Index < Input.Num() - 1; ++Index)
107     Записывает в Output[Index] значение Input[Index + 1] - Input[Index]
109   Записывает в Output[Output.Num() - 1] значение Output[Output.Num() - 2]
```

<a id="sym-1020960"></a>

## UCurveEditorSmartReduceFilter::SmartReduce

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 118 · function

```
void UCurveEditorSmartReduceFilter::SmartReduce(FCurveModel * Curve,const FSmartReduceParams & InParams,const TOptional<FKeyHandleSet> & KeyHandleSet,const bool bNeedToTestExisting,FKeyHandleSet & OutHandleSet)
```

AST · строки 118–345

```
123 Если (InParams.bOnlyReduceStaticChannels)
125   Объявляет — double MinValue, MaxValue;
126   Вызывает Curve->GetValueRange(MinValue, MaxValue)
127   Если (!FMath::IsNearlyEqual(MinValue, MaxValue, UE_KINDA_SMALL_NUMBER))
129     Завершает вызов без значения
133 Объявляет — TArray<FKeyHandle> KeyHandles;
134 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
135 Объявляет — double MinKey = TNumericLimits<double>::Max(), MaxKey = TNumericLimits<double>::Lowest();
138 Если (KeyHandleSet.IsSet())
140   Вызывает KeyHandles.Reset(KeyHandleSet.GetValue().Num())
141   Вызывает KeyHandles.Append(KeyHandleSet.GetValue().AsArray().GetData(), KeyHandleSet.GetValue().Num())
143   Вызывает SelectedKeyPositions.SetNum(KeyHandles.Num())
144   Вызывает Curve->GetKeyPositions(KeyHandles, SelectedKeyPositions)
146   Перебор — for (FKeyPosition Key : SelectedKeyPositions)
148     Записывает в MinKey значение FMath::Min(Key.InputValue, MinKey)
149     Записывает в MaxKey значение FMath::Max(Key.InputValue, MaxKey)
152 Иначе
154   Вызывает Curve->GetTimeRange(MinKey, MaxKey)
158 Вызывает KeyHandles.Reset()
159 Вызывает Curve->GetKeys(MinKey, MaxKey, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
160 Если (KeyHandles.Num() <= 2)
162   Завершает вызов без значения
165 Объявляет — TMap<FFrameNumber, TPair<FKeyPosition, FKeyAttributes>> KeysToSet;
166 Объявляет — TArray<FKeyPosition> NewPositions;
167 Объявляет — TArray<FKeyAttributes> NewAttributes;
168 Объявляет — FKeyPosition KeyPosition;
169 Объявляет — bool bKeptFirstKey = false, bKeptLastKey = false;
170 Объявляет — TArray<double> KeyTimes;
171 Объявляет — TArray<TPair<FKeyPosition, FKeyAttributes>> KeyPosAttrs;
172 Если (bNeedToTestExisting)
174   Объявляет — TSortedMap<double, TPair<FKeyPosition, FKeyAttributes>> KeysToKeep;
175   Объявляет — TArray<FKeyPosition> KeyPositions;
176   Вызывает KeyPositions.SetNum(KeyHandles.Num())
177   Вызывает Curve->GetKeyPositions(KeyHandles, KeyPositions)
178   Объявляет — TArray<FKeyAttributes> KeyAttributes;
179   Вызывает KeyAttributes.SetNum(KeyHandles.Num())
180   Вызывает Curve->GetKeyAttributes(KeyHandles, KeyAttributes)
182   Цикл — for (int32 Index = 0; Index < KeyAttributes.Num(); ++Index)
184     Если (IsUserSpecifiedTangentKey(KeyAttributes[Index]))
186       Если (Index == 0)
188         Записывает в bKeptFirstKey значение true
190       Иначе
190         Если (Index == KeyAttributes.Num() - 1)
192           Записывает в bKeptLastKey значение true
194       Объявляет — TPair<FKeyPosition, FKeyAttributes> PosAttribute(KeyPositions[Index], KeyAttributes[Index]);
195       Вызывает KeysToKeep.Add(KeyPositions[Index].InputValue, PosAttribute)
198   Вызывает KeysToKeep.GenerateKeyArray(KeyTimes)
199   Вызывает KeysToKeep.GenerateValueArray(KeyPosAttrs)
202 Объявляет — FCurveCache Cache;
203 Записывает в Cache.Step значение InParams.SampleRate.AsInterval()
204 Записывает в Cache.Min значение TNumericLimits<double>::Max()
205 Записывает в Cache.Max значение TNumericLimits<double>::Lowest()
206 Объявляет — double Value = 0.0;
208 Цикл — for (double Time = MinKey; Time <= MaxKey; Time += Cache.Step)
210   Вызывает Cache.Times.Add(Time)
211   Вызывает Curve->Evaluate(Time, Value)
212   Вызывает Cache.Positions.Add(Value)
213   Если (Value < Cache.Min)
215     Записывает в Cache.Min значение Value
217   Если (Value > Cache.Max)
219     Записывает в Cache.Max значение Value
223 Объявляет — TArray<double> Velocities;
224 Вызывает Difference(Cache.Positions, Velocities)
225 Вызывает Curve->RemoveKeys(KeyHandles, 0.0)
226 Объявляет — FKeyAttributes NewDefaultAttribute;
227 Вызывает NewDefaultAttribute.SetInterpMode(ERichCurveInterpMode::RCIM_Cubic)
228 Вызывает NewDefaultAttribute.SetTangentMode(ERichCurveTangentMode::RCTM_SmartAuto)
230 Если (bKeptFirstKey == false)
232   Записывает в KeyPosition.InputValue значение Cache.Times[0]
233   Записывает в KeyPosition.OutputValue значение Cache.Positions[0]
234   Вызывает NewPositions.Add(KeyPosition)
235   Вызывает NewAttributes.Add(NewDefaultAttribute)
237 Объявляет — int32 KeyIndex = 0;
238 Объявляет — double PrevVelocitySign = FMath::Sign(Velocities[0]);
239 Объявляет — double PrevPosition = Cache.Positions[0];
242 Цикл — for (int32 Index = 1; Index < Cache.Positions.Num()-1; ++Index)
244   Объявляет — bool bKeyWasAdded = false;
245   Если (KeyIndex < KeyPosAttrs.Num())
247     Цикл с условием — while (KeyIndex < KeyTimes.Num() && (KeyTimes[KeyIndex] <= (Cache.Times[Index] + UE_DOUBLE_SMALL_NUMBER)))
249       Записывает в KeyPosition.InputValue значение KeyPosAttrs[KeyIndex].Key.InputValue
250       Записывает в KeyPosition.OutputValue значение KeyPosAttrs[KeyIndex].Key.OutputValue
251       Вызывает NewPositions.Add(KeyPosition)
252       Вызывает NewAttributes.Add(KeyPosAttrs[KeyIndex].Value)
253       Если (FMath::IsNearlyEqual(KeyTimes[KeyIndex], Cache.Times[Index]))
255         Записывает в bKeyWasAdded значение true
257       Операция — ++KeyIndex
261   Объявляет — const double VelocitySign = FMath::Sign(Velocities[Index]);
262   Если (bKeyWasAdded == false && (VelocitySign != PrevVelocitySign && FMath::IsNearlyEqual(Cache.Positions[Index],PrevPosition) == false))
264     Записывает в KeyPosition.InputValue значение Cache.Times[Index]
265     Записывает в KeyPosition.OutputValue значение Cache.Positions[Index]
266     Вызывает NewPositions.Add(KeyPosition)
267     Вызывает NewAttributes.Add(NewDefaultAttribute)
269   Записывает в PrevVelocitySign значение VelocitySign
270   Записывает в PrevPosition значение Cache.Positions[Index]
273 Если (bKeptLastKey == false)
275   Записывает в KeyPosition.InputValue значение Cache.Times[Cache.Positions.Num() - 1]
276   Записывает в KeyPosition.OutputValue значение Cache.Positions[Cache.Positions.Num() - 1]
277   Вызывает NewPositions.Add(KeyPosition)
278   Вызывает NewAttributes.Add(NewDefaultAttribute)
280 Иначе
282   Записывает в KeyIndex значение KeyPosAttrs.Num() - 1
283   Записывает в KeyPosition.InputValue значение KeyPosAttrs[KeyIndex].Key.InputValue
284   Записывает в KeyPosition.OutputValue значение KeyPosAttrs[KeyIndex].Key.OutputValue
285   Вызывает NewPositions.Add(KeyPosition)
286   Вызывает NewAttributes.Add(KeyPosAttrs[KeyIndex].Value)
289 Объявляет — TArray<TOptional<FKeyHandle>> NewKeyHandles;
290 Вызывает NewKeyHandles.SetNumUninitialized(NewPositions.Num())
292 Объявляет — TArrayView<TOptional<FKeyHandle>> NewKeyHandlesView = MakeArrayView(NewKeyHandles);
294 Вызывает Curve->AddKeys(NewPositions, NewAttributes, &NewKeyHandlesView)
296 Перебор — for (const TOptional<FKeyHandle>& Handle : NewKeyHandlesView)
298   Если (Handle.IsSet())
300     Вызывает OutHandleSet.Add(Handle.GetValue(), ECurvePointType::Key)
303 Объявляет — const float Tolerance = (InParams.TolerancePercentage / 100.0) * (Cache.Max - Cache.Min);
304 Объявляет — TArray<FKeyHandle> HandlesAdded;
305 Цикл — for (int32 Index = 0; Index < (NewPositions.Num() -1); ++Index)
307   Объявляет — const int32 StartIndex = Cache.GetIndex(NewPositions[Index].InputValue);
308   Объявляет — const int32 EndIndex = Cache.GetIndex(NewPositions[Index + 1].InputValue);
309   Вызывает Bisect(Curve, Cache, Tolerance, NewDefaultAttribute, StartIndex, EndIndex,HandlesAdded)
311 Перебор — for (const FKeyHandle& NewHandle : HandlesAdded)
313   Вызывает OutHandleSet.Add(NewHandle, ECurvePointType::Key)
319 Если (InParams.bDeleteStaticChannels)
321   Объявляет — TArray<FKeyHandle> AllRemainingKeys;
322   Вызывает Curve->GetAllKeys(AllRemainingKeys)
324   Если (AllRemainingKeys.Num() == 2)
326     Объявляет — TArray<FKeyPosition> KeyPositions;
327     Вызывает KeyPositions.SetNum(2)
328     Вызывает Curve->GetKeyPositions(AllRemainingKeys, KeyPositions)
330     Если (FMath::IsNearlyEqual( KeyPositions[0].OutputValue, KeyPositions[1].OutputValue, UE_KINDA_SMALL_NUMBER))
337       Вызывает Curve->RemoveKeys(AllRemainingKeys, KeyPositions[0].InputValue)
338       Перебор — for (const FKeyHandle& RemainingHandle : AllRemainingKeys)
340         Вызывает OutHandleSet.Remove(RemainingHandle, ECurvePointType::Key)
```

<a id="sym-1020961"></a>

## UCurveEditorSmartReduceFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartReduceFilter.cpp, строка 347 · function

```
void UCurveEditorSmartReduceFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 347–365

```
349 Вызывает OutKeysToSelect.Reset()
350 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : InKeysToOperateOn)
352   Объявляет — FCurveModel* Curve = InCurveEditor->FindCurve(Pair.Key);
353   Если (!Curve)
355     Переходит к следующей итерации — continue;
358   Объявляет — const bool bNeedToTestExisting = true;
359   Объявляет — FKeyHandleSet& OutHandleSet = OutKeysToSelect.Add(Pair.Key);
361   Объявляет — TOptional<FKeyHandleSet> KeyHandleSet = Pair.Value;
362   Вызывает SmartReduce(Curve, SmartReduceParams, KeyHandleSet, bNeedToTestExisting, OutHandleSet)
```

<a id="sym-1020962"></a>

## UCurveEditorSmartSnapFilter::ApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartSnapFilter.cpp, строка 9 · function

```
void UCurveEditorSmartSnapFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 9–19

```
14 Вызывает UE::CurveEditor::EnumerateSmartSnappableKeys(*InCurveEditor, InKeysToOperateOn, OutKeysToSelect, [&OutKeysToSelect](const FCurveModelID& CurveModelId, FCurveModel& CurveModel, const UE::CurveEditor::FSmartSnapResult& SnapResult) { ApplySmartSnap(CurveModel, SnapResult); })
```

<a id="sym-1020963"></a>

## UCurveEditorSmartSnapFilter::ApplyFilter_Impl::__anon81f346240102

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartSnapFilter.cpp, строка 16 · function

```
UCurveEditorSmartSnapFilter::ApplyFilter_Impl::__anon81f346240102(const FCurveModelID& CurveModelId, FCurveModel& CurveModel, const UE::CurveEditor::FSmartSnapResult& SnapResult)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [&OutKeysToSelect]
17 Вызывает ApplySmartSnap(CurveModel, SnapResult)
```

<a id="sym-1020964"></a>

## UCurveEditorSmartSnapFilter::CanApplyFilter_Impl

Source/Editor/CurveEditor/Private/Filters/CurveEditorSmartSnapFilter.cpp, строка 21 · function

```
bool UCurveEditorSmartSnapFilter::CanApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 21–24

```
23 Возвращает UE::CurveEditor::CanSmartSnapSelection(InCurveEditor->GetSelection()) || InCurveEditor->GetCurves().Num() > 0
```

<a id="sym-1020965"></a>

## UE::CurveEditor::FilterUtils::ApplyFilter

Source/Editor/CurveEditor/Private/Filters/FilterUtils.cpp, строка 16 · function

```
void UE::CurveEditor::FilterUtils::ApplyFilter(const TSharedRef<FCurveEditor> & InCurveEditor,UCurveEditorFilterBase & InFilter)
```

AST · строки 16–57

```
18 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectedKeys = InCurveEditor->Selection.GetAll();
19 Объявляет — auto HasSelectedKeys = [&SelectedKeys]() { if (SelectedKeys.IsEmpty()) { return false; } else { for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : SelectedKeys) { if (Pair.Value.Num() > 0) { return true; } } } return false; };
38 Объявляет — const bool bHasSelectedKeys = HasSelectedKeys();
39 Если (bHasSelectedKeys == false)
42   Объявляет — TMap<FCurveModelID, FKeyHandleSet> AllCurveKeys;
43   Перебор — for (const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : InCurveEditor->GetCurves())
45     Объявляет — FKeyHandleSet& HandleSet = AllCurveKeys.Add(CurvePair.Key);
46     Перебор — for (const FKeyHandle& Handle : CurvePair.Value->GetAllKeys())
48       Вызывает HandleSet.Add(Handle, ECurvePointType::Key)
51   Вызывает ApplyFilter(InCurveEditor, InFilter, AllCurveKeys, bHasSelectedKeys)
53 Иначе
55   Вызывает ApplyFilter(InCurveEditor, InFilter, SelectedKeys, bHasSelectedKeys)
```

<a id="sym-1020966"></a>

## UE::CurveEditor::FilterUtils::ApplyFilter::__anona4753c900102

Source/Editor/CurveEditor/Private/Filters/FilterUtils.cpp, строка 20 · function

```
UE::CurveEditor::FilterUtils::ApplyFilter::__anona4753c900102()
```

Лямбда AST · строки 20–37

```
19 Захват лямбды — [&SelectedKeys]
21 Если (SelectedKeys.IsEmpty())
23   Возвращает false
25 Иначе
27   Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : SelectedKeys)
29     Если (Pair.Value.Num() > 0)
31       Возвращает true
35 Возвращает false
```

<a id="sym-1020967"></a>

## UE::CurveEditor::FilterUtils::ApplyFilter

Source/Editor/CurveEditor/Private/Filters/FilterUtils.cpp, строка 59 · function

```
void UE::CurveEditor::FilterUtils::ApplyFilter(const TSharedRef<FCurveEditor> & InCurveEditor,UCurveEditorFilterBase & InFilter,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToFilter,bool bResetSelection)
```

AST · строки 59–84

```
66 Объявляет — using namespace UE::CurveEditor;
68 Объявляет — TMap<FCurveModelID, FKeyHandleSet> OutKeysToSelect;
70 Объявляет — const FScopedCurveChange KeyChange(FCurvesSnapshotBuilder(InCurveEditor, InKeysToFilter));
71 Вызывает InFilter.ApplyFilter(InCurveEditor, InKeysToFilter, OutKeysToSelect)
73 Если (bResetSelection)
75   Объявляет — const FScopedSelectionChange Transaction(InCurveEditor);
77   Вызывает InCurveEditor->GetSelection().Clear()
79   Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& OutSet : OutKeysToSelect)
81     Вызывает InCurveEditor->GetSelection().Add(OutSet.Key, ECurvePointType::Key, OutSet.Value.AsArray())
```

<a id="sym-1020968"></a>

## UE::CurveEditor::FilterUtils::ApplyFilter

Source/Editor/CurveEditor/Private/Filters/FilterUtils.h, строка 17 · prototype

```
void UE::CurveEditor::FilterUtils::ApplyFilter(const TSharedRef<FCurveEditor> & InCurveEditor,UCurveEditorFilterBase & InFilter)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020965)

Комментарий исходника

```
Applies the filter to the entire user selection.
```

<a id="sym-1020969"></a>

## UE::CurveEditor::FilterUtils::ApplyFilter

Source/Editor/CurveEditor/Private/Filters/FilterUtils.h, строка 20 · prototype

```
void UE::CurveEditor::FilterUtils::ApplyFilter(const TSharedRef<FCurveEditor> & InCurveEditor,UCurveEditorFilterBase & InFilter,const TMap<FCurveModelID,FKeyHandleSet> & InSelectedKeys,bool bResetSelection)
```

[Разбор связанной реализации](symbols-1021.md#sym-1020967)

Комментарий исходника

```
Applies the filter to the supplied keys.
```

<a id="sym-1020970"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::FPromotedFilterCommandBinder

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 15 · function

```
UE::CurveEditor::FPromotedFilterCommandBinder::FPromotedFilterCommandBinder(const TSharedRef<FPromotedFilterContainer> & InContainer,const TSharedRef<FUICommandList> & InCommandList,const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 15–31

```
20 Инициализирует — : Container(InContainer) , CommandList(InCommandList) , CurveEditor(InCurveEditor)
24 Вызывает InContainer->OnFilterAdded().AddRaw(this, &FPromotedFilterCommandBinder::OnFilterAdded)
25 Вызывает InContainer->OnFilterRemoved().AddRaw(this, &FPromotedFilterCommandBinder::OnFilterRemoved)
27 Вызывает InContainer->ForEachFilter([this, &InCommandList](UCurveEditorFilterBase& InFilter, const TSharedRef<FUICommandInfo>& Command) { MapAction(InFilter, Command, *InCommandList); })
```

<a id="sym-1020971"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::FPromotedFilterCommandBinder::__anoncfce305c0102

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 28 · function

```
UE::CurveEditor::FPromotedFilterCommandBinder::FPromotedFilterCommandBinder::__anoncfce305c0102(UCurveEditorFilterBase& InFilter, const TSharedRef<FUICommandInfo>& Command)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this, &InCommandList]
29 Вызывает MapAction(InFilter, Command, *InCommandList)
```

<a id="sym-1020972"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::~FPromotedFilterCommandBinder

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 33 · function

```
UE::CurveEditor::FPromotedFilterCommandBinder::~FPromotedFilterCommandBinder()
```

AST · строки 33–50

```
35 Объявляет — const TSharedPtr<FPromotedFilterContainer> ContainerPin = Container.Pin();
36 Если (ContainerPin)
38   Вызывает ContainerPin->OnFilterAdded().RemoveAll(this)
39   Вызывает ContainerPin->OnFilterRemoved().RemoveAll(this)
42 Объявляет — const TSharedPtr<FUICommandList> CommandListPin = CommandList.Pin();
43 Если (ContainerPin && CommandListPin)
45   Вызывает ContainerPin->ForEachFilter([&CommandListPin](UCurveEditorFilterBase&, const TSharedRef<FUICommandInfo>& Command) { CommandListPin->UnmapAction(Command); })
```

<a id="sym-1020973"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::~FPromotedFilterCommandBinder::__anoncfce305c0202

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 46 · function

```
UE::CurveEditor::FPromotedFilterCommandBinder::~FPromotedFilterCommandBinder::__anoncfce305c0202(UCurveEditorFilterBase&, const TSharedRef<FUICommandInfo>& Command)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&CommandListPin]
47 Вызывает CommandListPin->UnmapAction(Command)
```

<a id="sym-1020974"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterAdded

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 52 · function

```
void UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterAdded(UCurveEditorFilterBase & InFilter,const TSharedRef<FUICommandInfo> & InCommand) const
```

AST · строки 52–59

```
54 Объявляет — const TSharedPtr<FUICommandList> CommandListPin = CommandList.Pin();
55 Если (ensure(CommandListPin))
57   Вызывает MapAction(InFilter, InCommand, *CommandListPin)
```

<a id="sym-1020975"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterRemoved

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 61 · function

```
void UE::CurveEditor::FPromotedFilterCommandBinder::OnFilterRemoved(UCurveEditorFilterBase & InFilter,const TSharedRef<FUICommandInfo> & InCommand) const
```

AST · строки 61–68

```
63 Объявляет — const TSharedPtr<FUICommandList> CommandListPin = CommandList.Pin();
64 Если (ensure(CommandListPin))
66   Вызывает CommandListPin->UnmapAction(InCommand)
```

<a id="sym-1020976"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::MapAction

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 70 · function

```
void UE::CurveEditor::FPromotedFilterCommandBinder::MapAction(UCurveEditorFilterBase & InFilter,const TSharedRef<FUICommandInfo> & InCommand,FUICommandList & CommandListPin) const
```

AST · строки 70–78

```
74 Вызывает CommandListPin.MapAction(InCommand, FUIAction( FExecuteAction::CreateRaw(this, &FPromotedFilterCommandBinder::ApplyFilter, &InFilter, InCommand.ToWeakPtr()), FCanExecuteAction::CreateRaw(this, &FPromotedFilterCommandBinder::CanApplyFilter, &InFilter, InCommand.ToWeakPtr()) ))
```

<a id="sym-1020977"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::ApplyFilter

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 80 · function

```
void UE::CurveEditor::FPromotedFilterCommandBinder::ApplyFilter(UCurveEditorFilterBase * InFilter,TWeakPtr<FUICommandInfo> Command) const
```

AST · строки 80–92

```
82 Вызывает check(InFilter)
85 Объявляет — const TSharedPtr<FUICommandInfo> CommandPin = Command.Pin();
86 Объявляет — const TSharedPtr<FCurveEditor> Editor = CurveEditor.Pin();
87 Если (CommandPin && Editor && ensure(InFilter))
89   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("ApplyFmt", "Apply {0}"), CommandPin->GetLabel()));
90   Вызывает FilterUtils::ApplyFilter(Editor.ToSharedRef(), *InFilter)
```

<a id="sym-1020978"></a>

## UE::CurveEditor::FPromotedFilterCommandBinder::CanApplyFilter

Source/Editor/CurveEditor/Private/Filters/PromotedFilterCommandBinder.cpp, строка 94 · function

```
bool UE::CurveEditor::FPromotedFilterCommandBinder::CanApplyFilter(UCurveEditorFilterBase * InFilter,TWeakPtr<FUICommandInfo> Command) const
```

AST · строки 94–105

```
96 Вызывает check(InFilter)
99 Если (const TSharedPtr<FUICommandInfo> CommandPin = Command.Pin())
101   Объявляет — TSharedPtr<FCurveEditor> Editor = CurveEditor.Pin();
102   Возвращает ensure(Editor && InFilter) && InFilter->CanApplyFilter(Editor.ToSharedRef())
104 Возвращает false
```

<a id="sym-1020979"></a>

## UE::CurveEditor::FPromotedFilterContainer::FPromotedFilterContainer

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 17 · function

```
UE::CurveEditor::FPromotedFilterContainer::FPromotedFilterContainer(const FName InContextName)
```

AST · строки 17–26

```
18 Инициализирует — : CommandContext(MakeShared<FBindingContext>( InContextName, // This is what it will show up in Editor Preferences LOCTEXT("CurveEditorFilters.Description", "Curve Editor Filters"), // Bindings are not allowed to be the same between parent and child contexts FCurveEditorCommands::Get().GetContextName(), FAppStyle::GetAppStyleSetName()) )
26 Пустое тело функции.
```

<a id="sym-1020980"></a>

## UE::CurveEditor::FPromotedFilterContainer::~FPromotedFilterContainer

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 28 · function

```
UE::CurveEditor::FPromotedFilterContainer::~FPromotedFilterContainer()
```

AST · строки 28–31

```
30 Вызывает FInputBindingManager::Get().RemoveContextByName(CommandContext->GetContextName())
```

<a id="sym-1020981"></a>

## UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 33 · function

```
void UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder(FToolBarBuilder & InToolBarBuilder,const FMenuEntryResizeParams & InResizeParams) const
```

AST · строки 33–39

```
35 Перебор — for (const FFilterData& FilterData : PromotedFilters)
37   Вызывает InToolBarBuilder.AddToolBarButton(FilterData.Command, NAME_None, {}, {}, {}, NAME_None, {}, {}, {}, InResizeParams)
```

<a id="sym-1020982"></a>

## UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 41 · function

```
void UE::CurveEditor::FPromotedFilterContainer::AppendToBuilder(FMenuBuilder & InMenuBuilder) const
```

AST · строки 41–47

```
43 Перебор — for (const FFilterData& FilterData : PromotedFilters)
45   Вызывает InMenuBuilder.AddMenuEntry(FilterData.Command)
```

<a id="sym-1020983"></a>

## UE::CurveEditor::FPromotedFilterContainer::AddInstance

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 49 · function

```
void UE::CurveEditor::FPromotedFilterContainer::AddInstance(UCurveEditorFilterBase & InFilter)
```

AST · строки 49–82

```
51 Объявляет — const int32 Index = IndexOf(InFilter.GetClass());
52 Объявляет — const bool bIsAlreadyContained = PromotedFilters.IsValidIndex(Index);
53 Если (bIsAlreadyContained)
55   Завершает вызов без значения
59 Объявляет — const FName CommandName = InFilter.GetFName();
60 Объявляет — const bool bIsUniqueName = Algo::NoneOf(PromotedFilters, [CommandName](const FFilterData& FilterData) { return FilterData.FilterInstance.GetFName() == CommandName; });
64 Если (!ensure(bIsUniqueName))
66   Завершает вызов без значения
69 Объявляет — UClass* FilterClass = InFilter.GetClass();
70 Объявляет — TSharedPtr<FUICommandInfo> Command;
71 Вызывает FUICommandInfo::MakeCommandInfo(CommandContext, Command, CommandName, UCurveEditorFilterBase::GetLabel(FilterClass), UCurveEditorFilterBase::GetDescription(FilterClass), UCurveEditorFilterBase::GetIcon(FilterClass), EUserInterfaceActionType::Button, FInputChord() )
79 Вызывает PromotedFilters.Emplace(InFilter, Command.ToSharedRef())
81 Вызывает OnFilterAddedDelegate.Broadcast(InFilter, Command.ToSharedRef())
```

<a id="sym-1020984"></a>

## UE::CurveEditor::FPromotedFilterContainer::AddInstance::__anon45b0b92c0102

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 61 · function

```
UE::CurveEditor::FPromotedFilterContainer::AddInstance::__anon45b0b92c0102(const FFilterData& FilterData)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [CommandName]
62 Возвращает FilterData.FilterInstance.GetFName() == CommandName
```

<a id="sym-1020985"></a>

## UE::CurveEditor::FPromotedFilterContainer::RemoveInstance

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 84 · function

```
void UE::CurveEditor::FPromotedFilterContainer::RemoveInstance(UCurveEditorFilterBase & InFilter)
```

AST · строки 84–91

```
86 Объявляет — const int32 Index = IndexOf(InFilter.GetClass());
87 Если (PromotedFilters.IsValidIndex(Index))
89   Вызывает RemoveAtInternal(Index)
```

<a id="sym-1020986"></a>

## UE::CurveEditor::FPromotedFilterContainer::AddReferencedObjects

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 93 · function

```
void UE::CurveEditor::FPromotedFilterContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 93–108

```
95 Цикл — for (int32 Index = 0; Index < PromotedFilters.Num(); ++Index)
97   Объявляет — TObjectPtr<UCurveEditorFilterBase> Filter = &PromotedFilters[Index].FilterInstance;
98   Вызывает Collector.AddReferencedObject(Filter)
101   Если (!Filter)
104     Вызывает RemoveAtInternal(Index)
105     Операция — --Index
```

<a id="sym-1020987"></a>

## UE::CurveEditor::FPromotedFilterContainer::IndexOf

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 110 · function

```
int32 UE::CurveEditor::FPromotedFilterContainer::IndexOf(const UClass * InFilterClass) const
```

AST · строки 110–115

```
112 Возвращает InFilterClass ? PromotedFilters.IndexOfByPredicate([InFilterClass](const FFilterData& FilterData){ return FilterData.FilterInstance.GetClass() == InFilterClass; }) : INDEX_NONE
```

<a id="sym-1020988"></a>

## UE::CurveEditor::FPromotedFilterContainer::IndexOf::__anon45b0b92c0202

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 113 · function

```
UE::CurveEditor::FPromotedFilterContainer::IndexOf::__anon45b0b92c0202(const FFilterData& FilterData)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [InFilterClass]
113 Возвращает FilterData.FilterInstance.GetClass() == InFilterClass
```

<a id="sym-1020989"></a>

## UE::CurveEditor::FPromotedFilterContainer::RemoveAtInternal

Source/Editor/CurveEditor/Private/Filters/PromotedFilterContainer.cpp, строка 117 · function

```
void UE::CurveEditor::FPromotedFilterContainer::RemoveAtInternal(const int32 InIndex)
```

AST · строки 117–127

```
119 Вызывает checkSlow(PromotedFilters.IsValidIndex(InIndex))
121 Объявляет — UCurveEditorFilterBase* Filter = &PromotedFilters[InIndex].FilterInstance;
122 Объявляет — const TSharedRef<FUICommandInfo> Command = PromotedFilters[InIndex].Command;
123 Вызывает FUICommandInfo::UnregisterCommandInfo(CommandContext, Command)
124 Вызывает PromotedFilters.RemoveAt(InIndex)
126 Вызывает OnFilterRemovedDelegate.Broadcast(*Filter, Command)
```

<a id="sym-1020990"></a>

## FCurveFilterClassFilter::IsClassAllowed

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 49 · function

```
bool FCurveFilterClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 49–52

```
51 Возвращает InClass->IsChildOf(UCurveEditorFilterBase::StaticClass()) && InClass != UCurveEditorFilterBase::StaticClass()
```

<a id="sym-1020991"></a>

## FCurveFilterClassFilter::IsUnloadedClassAllowed

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 54 · function

```
bool FCurveFilterClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 54–57

```
56 Возвращает InClass->IsChildOf(UCurveEditorFilterBase::StaticClass())
```

<a id="sym-1020992"></a>

## SCurveEditorFilterPanel::Construct

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 60 · function

```
void SCurveEditorFilterPanel::Construct(const FArguments & InArgs,TSharedRef<FCurveEditor> InCurveEditor,UClass * DefaultFilterClass)
```

AST · строки 60–141

```
62 Записывает в WeakCurveEditor значение InCurveEditor
64 Объявляет — FClassViewerInitializationOptions Options;
65 Записывает в Options.bShowUnloadedBlueprints значение true
66 Записывает в Options.bShowNoneOption значение false
68 Записывает в Options.bAllowViewOptions значение false
69 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
70 Записывает в Options.InitiallySelectedClass значение DefaultFilterClass
72 Объявляет — TSharedPtr<FCurveFilterClassFilter> ClassFilter = MakeShared<FCurveFilterClassFilter>();
73 Вызывает Options.ClassFilters.Add(ClassFilter.ToSharedRef())
75 Объявляет — FOnClassPicked OnPicked(FOnClassPicked::CreateSP(this, &SCurveEditorFilterPanel::SetFilterClass));
77 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
78 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
81 Объявляет — FDetailsViewArgs DetailsViewArgs;
82 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
83 Записывает в DetailsViewArgs.bLockable значение false
84 Записывает в DetailsViewArgs.ViewIdentifier значение "CurveEditorFilterPanel"
85 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
86 Записывает в DetailsViewArgs.bAllowSearch значение false
87 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
88 Записывает в DetailsViewArgs.bShowOptions значение false
91 Записывает в DetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
92 Объявляет — TSharedRef<SWidget> ClassFilterWidget = ClassViewerModule.CreateClassViewer(Options, OnPicked);
94 Операция — ChildSlot [ SNew(SVerticalBox) // Class Picker to choose which class shows up in the Details Panel + SVerticalBox::Slot() .AutoHeight() [ ClassFilterWidget ] // Details Panel + SVerticalBox::Slot() .FillHeight(1.f) [ DetailsView.ToSharedRef() ] // Footer Row + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4, 0, 0, 0) .FillWidth(1.0f) [ // Unfortunately the Class Filter can't have a class selected by default so 
				// when the panel is opened you don't know what filter has been pre-selected. // We're solving this for now by putting a textbox that shows your current filter // by name. SNew(STextBlock) .Text(this, &SCurveEditorFilterPanel::GetCurrentFilterText) .TextStyle(FAppStyle::Get(), "LargeText") ] + SHorizontalBox::Slot() .AutoWidth() [ // Apply Button SNew(SButton) .Text(NSLOCTEXT("CurveEditorFilterPanel", "ApplyFilter", "Apply")) .OnClicked(this, &SCurveEditorFilterPanel::OnApplyClicked) .IsEnabled(this, &SCurveEditorFilterPanel::CanApplyFilter) ] ] ]
```

<a id="sym-1020993"></a>

## SCurveEditorFilterPanel::SetFilterClass

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 143 · function

```
void SCurveEditorFilterPanel::SetFilterClass(UClass * InClass)
```

AST · строки 143–159

```
145 Объявляет — UObject* ClassCDO = InClass->GetDefaultObject<UObject>();
147 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
148 Если (CurveEditor)
150   Если (UCurveEditorFilterBase* Filter = Cast<UCurveEditorFilterBase>(ClassCDO))
152     Вызывает Filter->InitializeFilter(CurveEditor.ToSharedRef())
156 Вызывает DetailsView->SetObject(ClassCDO)
158 Вызывает OnFilterClassChanged.ExecuteIfBound()
```

<a id="sym-1020994"></a>

## SCurveEditorFilterPanel::OnApplyClicked

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 161 · function

```
FReply SCurveEditorFilterPanel::OnApplyClicked()
```

AST · строки 161–185

```
163 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
164 Если (CurveEditor && DetailsView->GetSelectedObjects().Num() > 0)
166   Объявляет — const int32 SelectionCount = CurveEditor->GetSelection().Count();
167   Объявляет — FText TransactionText;
168   Если (SelectionCount > 0)
170     Записывает в TransactionText значение FText::Format( NSLOCTEXT("CurveEditorFilterApply", "Filter Curves", "Filtered {0}|plural(one=Curve, other=Curves)"), SelectionCount)
174   Иначе
176     Записывает в TransactionText значение NSLOCTEXT("CurveEditorFilterApply", "Filter All Visible Curves", "Filtered All Visible Curves")
178   Объявляет — const FScopedTransaction Transaction(TransactionText);
180   Объявляет — UCurveEditorFilterBase* Filter = Cast<UCurveEditorFilterBase>(DetailsView->GetSelectedObjects()[0]);
181   Вызывает UE::CurveEditor::FilterUtils::ApplyFilter(CurveEditor.ToSharedRef(), *Filter)
184 Возвращает FReply::Handled()
```

<a id="sym-1020995"></a>

## SCurveEditorFilterPanel::CanApplyFilter

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 187 · function

```
bool SCurveEditorFilterPanel::CanApplyFilter() const
```

AST · строки 187–203

```
189 Если (DetailsView->GetSelectedObjects().Num() == 0)
191   Возвращает false
194 Объявляет — UCurveEditorFilterBase* CurrentFilter = Cast<UCurveEditorFilterBase>(DetailsView->GetSelectedObjects()[0].Get());
196 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
197 Если (CurveEditor.IsValid() && CurrentFilter)
199   Возвращает CurrentFilter->CanApplyFilter(CurveEditor.ToSharedRef())
202 Возвращает false
```

<a id="sym-1020996"></a>

## SCurveEditorFilterPanel::OpenDialog

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 206 · function

```
TSharedPtr<SCurveEditorFilterPanel> SCurveEditorFilterPanel::OpenDialog(TSharedPtr<SWindow> RootWindow,TSharedRef<FCurveEditor> InHostCurveEditor,TSubclassOf<UCurveEditorFilterBase> DefaultFilterClass)
```

AST · строки 206–240

```
208 Объявляет — TSharedPtr<SWindow> ExistingWindow = ExistingFilterWindow.Pin();
209 Если (ExistingWindow.IsValid())
211   Вызывает ExistingWindow->BringToFront()
213 Иначе
215   Записывает в ExistingWindow значение SNew(SWindow) .Title(NSLOCTEXT("CurveEditorFilterPanel", "WindowTitle", "Curve Editor Filters")) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(480, 360))
222   Если (RootWindow.IsValid())
224     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExistingWindow.ToSharedRef(), RootWindow.ToSharedRef())
226   Иначе
228     Вызывает FSlateApplication::Get().AddWindow(ExistingWindow.ToSharedRef())
232 Объявляет — TSharedPtr<SCurveEditorFilterPanel> FilterPanel;
233 Вызывает ExistingWindow->SetContent( SAssignNew(FilterPanel, SCurveEditorFilterPanel, InHostCurveEditor, DefaultFilterClass) )
237 Записывает в ExistingFilterWindow значение ExistingWindow
239 Возвращает FilterPanel
```

<a id="sym-1020997"></a>

## SCurveEditorFilterPanel::CloseDialog

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 242 · function

```
void SCurveEditorFilterPanel::CloseDialog()
```

AST · строки 242–250

```
244 Объявляет — TSharedPtr<SWindow> ExistingWindow = ExistingFilterWindow.Pin();
245 Если (ExistingWindow.IsValid())
247   Вызывает ExistingWindow->RequestDestroyWindow()
248   Записывает в ExistingWindow значение nullptr
```

<a id="sym-1020998"></a>

## SCurveEditorFilterPanel::GetCurrentFilterText

Source/Editor/CurveEditor/Private/Filters/SCurveEditorFilterPanel.cpp, строка 252 · function

```
FText SCurveEditorFilterPanel::GetCurrentFilterText() const
```

AST · строки 252–286

```
254 Объявляет — FText CurrentFilterName = NSLOCTEXT("SCurveEditorFilterPanel", "NoFilterSelectedName", "None");
255 Если (DetailsView->GetSelectedObjects().Num() > 0)
257   Объявляет — UCurveEditorFilterBase* CurrentFilter = Cast<UCurveEditorFilterBase>(DetailsView->GetSelectedObjects()[0].Get());
258   Если (CurrentFilter)
260     Записывает в CurrentFilterName значение CurrentFilter->GetClass()->GetDisplayNameText()
264 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
265 Если (CurveEditor.IsValid())
267   Объявляет — const int32 SelectedKeysCount = CurveEditor->GetSelection().Count();
268   Если (SelectedKeysCount > 0)
270     Объявляет — const FText FormatString = NSLOCTEXT("SCurveEditorFilterPanel", "CurrentFilterWithKeysFormat", "Current Filter: {0} ({1} Keys)");
271     Возвращает FText::Format(FormatString, CurrentFilterName, SelectedKeysCount)
273   Иначе
273     Если (CurveEditor->GetCurves().Num() > 0)
275       Объявляет — const FText FormatString = NSLOCTEXT("SCurveEditorFilterPanel", "CurrentFilterAllCurvesFormat", "Current Filter: {0} (All Visible Curves)");
276       Возвращает FText::Format(FormatString, CurrentFilterName)
278     Иначе
280       Объявляет — const FText FormatString = NSLOCTEXT("SCurveEditorFilterPanel", "CurrentFilterNoKeysFormat", "Current Filter: {0} (No Keys Selected)");
281       Возвращает FText::Format(FormatString, CurrentFilterName)
285 Возвращает FText()
```

<a id="sym-1020999"></a>

## FKeyBarCurveModel::FKeyBarCurveModel

Source/Editor/CurveEditor/Private/KeyBarCurveModel.cpp, строка 6 · function

```
FKeyBarCurveModel::FKeyBarCurveModel()
```

AST · строки 6–9

```
7 Пустое тело функции.
```

<a id="sym-1021000"></a>

## FKeyBarCurveModel::~FKeyBarCurveModel

Source/Editor/CurveEditor/Private/KeyBarCurveModel.cpp, строка 11 · function

```
FKeyBarCurveModel::~FKeyBarCurveModel()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

