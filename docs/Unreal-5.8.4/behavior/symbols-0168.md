# Записи 167001–168000

[По модулям](README.md) · [Предыдущий том](symbols-0167.md) · [Следующий том](symbols-0169.md)

<a id="sym-167001"></a>

## UContentBrowserAssetDataSource::CreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 264 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166598)

<a id="sym-167002"></a>

## UContentBrowserAssetDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 266 · prototype

```
UE_API bool UContentBrowserAssetDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166602)

<a id="sym-167003"></a>

## UContentBrowserAssetDataSource::ConvertItemForFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 268 · prototype

```
UE_API bool UContentBrowserAssetDataSource::ConvertItemForFilter(FContentBrowserItemData & Item,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166604)

<a id="sym-167004"></a>

## UContentBrowserAssetDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 270 · prototype

```
UE_API bool UContentBrowserAssetDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166605)

<a id="sym-167005"></a>

## UContentBrowserAssetDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 272 · prototype

```
UE_API bool UContentBrowserAssetDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0167.md#sym-166606)

<a id="sym-167006"></a>

## UContentBrowserAssetDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 274 · prototype

```
UE_API bool UContentBrowserAssetDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166607)

<a id="sym-167007"></a>

## UContentBrowserAssetDataSource::GetItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 276 · prototype

```
UE_API bool UContentBrowserAssetDataSource::GetItemAssetAccessSpecifier(const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-0167.md#sym-166608)

<a id="sym-167008"></a>

## UContentBrowserAssetDataSource::CanModifyItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 278 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanModifyItemAssetAccessSpecifier(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166609)

<a id="sym-167009"></a>

## UContentBrowserAssetDataSource::IsItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 280 · prototype

```
UE_API bool UContentBrowserAssetDataSource::IsItemDirty(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166610)

<a id="sym-167010"></a>

## UContentBrowserAssetDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 282 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166611)

<a id="sym-167011"></a>

## UContentBrowserAssetDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 284 · prototype

```
UE_API bool UContentBrowserAssetDataSource::EditItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166612)

<a id="sym-167012"></a>

## UContentBrowserAssetDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 286 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166613)

<a id="sym-167013"></a>

## UContentBrowserAssetDataSource::CanViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 288 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanViewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166614)

<a id="sym-167014"></a>

## UContentBrowserAssetDataSource::ViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 290 · prototype

```
UE_API bool UContentBrowserAssetDataSource::ViewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166615)

<a id="sym-167015"></a>

## UContentBrowserAssetDataSource::BulkViewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 292 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkViewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166616)

<a id="sym-167016"></a>

## UContentBrowserAssetDataSource::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 294 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166617)

<a id="sym-167017"></a>

## UContentBrowserAssetDataSource::PreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 296 · prototype

```
UE_API bool UContentBrowserAssetDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166618)

<a id="sym-167018"></a>

## UContentBrowserAssetDataSource::BulkPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 298 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166619)

<a id="sym-167019"></a>

## UContentBrowserAssetDataSource::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 300 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanDuplicateItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166620)

<a id="sym-167020"></a>

## UContentBrowserAssetDataSource::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 302 · prototype

```
UE_API bool UContentBrowserAssetDataSource::DuplicateItem(const FContentBrowserItemData & InItem,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166621)

<a id="sym-167021"></a>

## UContentBrowserAssetDataSource::BulkDuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 304 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkDuplicateItems(TArrayView<const FContentBrowserItemData> InItems,TArray<FContentBrowserItemData> & OutNewItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166622)

<a id="sym-167022"></a>

## UContentBrowserAssetDataSource::CanSaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 306 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanSaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166623)

<a id="sym-167023"></a>

## UContentBrowserAssetDataSource::SaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 308 · prototype

```
UE_API bool UContentBrowserAssetDataSource::SaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-0167.md#sym-166624)

<a id="sym-167024"></a>

## UContentBrowserAssetDataSource::BulkSaveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 310 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkSaveItems(TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-0167.md#sym-166625)

<a id="sym-167025"></a>

## UContentBrowserAssetDataSource::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 312 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanDeleteItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166626)

<a id="sym-167026"></a>

## UContentBrowserAssetDataSource::DeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 314 · prototype

```
UE_API bool UContentBrowserAssetDataSource::DeleteItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166627)

<a id="sym-167027"></a>

## UContentBrowserAssetDataSource::BulkDeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 316 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkDeleteItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166628)

<a id="sym-167028"></a>

## UContentBrowserAssetDataSource::CanPrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 318 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanPrivatizeItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166629)

<a id="sym-167029"></a>

## UContentBrowserAssetDataSource::PrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 320 · prototype

```
UE_API bool UContentBrowserAssetDataSource::PrivatizeItem(const FContentBrowserItemData & InItem,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-0167.md#sym-166630)

<a id="sym-167030"></a>

## UContentBrowserAssetDataSource::BulkPrivatizeItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 322 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkPrivatizeItems(TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-0167.md#sym-166631)

<a id="sym-167031"></a>

## UContentBrowserAssetDataSource::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 324 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanRenameItem(const FContentBrowserItemData & InItem,const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166632)

<a id="sym-167032"></a>

## UContentBrowserAssetDataSource::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 326 · prototype

```
UE_API bool UContentBrowserAssetDataSource::RenameItem(const FContentBrowserItemData & InItem,const FString & InNewName,FContentBrowserItemData & OutNewItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166633)

<a id="sym-167033"></a>

## UContentBrowserAssetDataSource::CanCopyItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 328 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanCopyItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166634)

<a id="sym-167034"></a>

## UContentBrowserAssetDataSource::CopyItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 330 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CopyItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166635)

<a id="sym-167035"></a>

## UContentBrowserAssetDataSource::BulkCopyItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 332 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkCopyItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166636)

<a id="sym-167036"></a>

## UContentBrowserAssetDataSource::CanMoveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 334 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanMoveItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166637)

<a id="sym-167037"></a>

## UContentBrowserAssetDataSource::MoveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 336 · prototype

```
UE_API bool UContentBrowserAssetDataSource::MoveItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166638)

<a id="sym-167038"></a>

## UContentBrowserAssetDataSource::BulkMoveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 338 · prototype

```
UE_API bool UContentBrowserAssetDataSource::BulkMoveItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166639)

<a id="sym-167039"></a>

## UContentBrowserAssetDataSource::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 340 · prototype

```
UE_API bool UContentBrowserAssetDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166640)

<a id="sym-167040"></a>

## UContentBrowserAssetDataSource::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 342 · prototype

```
UE_API bool UContentBrowserAssetDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166641)

<a id="sym-167041"></a>

## UContentBrowserAssetDataSource::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 344 · prototype

```
UE_API bool UContentBrowserAssetDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166642)

<a id="sym-167042"></a>

## UContentBrowserAssetDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 346 · prototype

```
UE_API bool UContentBrowserAssetDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0167.md#sym-166643)

<a id="sym-167043"></a>

## UContentBrowserAssetDataSource::HandleDragEnterItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 348 · prototype

```
UE_API bool UContentBrowserAssetDataSource::HandleDragEnterItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166645)

<a id="sym-167044"></a>

## UContentBrowserAssetDataSource::HandleDragOverItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 350 · prototype

```
UE_API bool UContentBrowserAssetDataSource::HandleDragOverItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166646)

<a id="sym-167045"></a>

## UContentBrowserAssetDataSource::HandleDragLeaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 352 · prototype

```
UE_API bool UContentBrowserAssetDataSource::HandleDragLeaveItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166647)

<a id="sym-167046"></a>

## UContentBrowserAssetDataSource::HandleDragDropOnItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 354 · prototype

```
UE_API bool UContentBrowserAssetDataSource::HandleDragDropOnItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166648)

<a id="sym-167047"></a>

## UContentBrowserAssetDataSource::TryGetCollectionId

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 356 · prototype

```
UE_API bool UContentBrowserAssetDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

[Разбор связанной реализации](symbols-0167.md#sym-166649)

<a id="sym-167048"></a>

## UContentBrowserAssetDataSource::Legacy_TryGetPackagePath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 358 · prototype

```
UE_API bool UContentBrowserAssetDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166650)

<a id="sym-167049"></a>

## UContentBrowserAssetDataSource::Legacy_TryGetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 360 · prototype

```
UE_API bool UContentBrowserAssetDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166651)

<a id="sym-167050"></a>

## UContentBrowserAssetDataSource::Legacy_TryConvertPackagePathToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 362 · prototype

```
UE_API bool UContentBrowserAssetDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166652)

<a id="sym-167051"></a>

## UContentBrowserAssetDataSource::Legacy_TryConvertAssetDataToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 364 · prototype

```
UE_API bool UContentBrowserAssetDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166653)

<a id="sym-167052"></a>

## UContentBrowserAssetDataSource::PathPassesCompiledDataFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 366 · prototype

```
UE_API bool UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(const FContentBrowserCompiledAssetDataFilter & InFilter,const FName InPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166711)

<a id="sym-167053"></a>

## UContentBrowserAssetDataSource::RemoveUnusedCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 368 · prototype

```
UE_API void UContentBrowserAssetDataSource::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166654)

<a id="sym-167054"></a>

## UContentBrowserAssetDataSource::ClearCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 370 · prototype

```
UE_API void UContentBrowserAssetDataSource::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-0167.md#sym-166655)

<a id="sym-167055"></a>

## UContentBrowserAssetDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 373 · prototype

```
UE_API void UContentBrowserAssetDataSource::BuildRootPathVirtualTree()
```

[Разбор связанной реализации](symbols-0167.md#sym-166680)

<a id="sym-167056"></a>

## UContentBrowserAssetDataSource::IsKnownContentPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 376 · prototype

```
UE_API bool UContentBrowserAssetDataSource::IsKnownContentPath(const FName InPackagePath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166656)

<a id="sym-167057"></a>

## UContentBrowserAssetDataSource::GetObjectPathsForCollections

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 378 · prototype

```
UE_API bool UContentBrowserAssetDataSource::GetObjectPathsForCollections(TArrayView<const FCollectionRef> InCollections,const bool bIncludeChildCollections,FCollectionEnumerationFunc * GetCollectionObjectPathsFunc,TArray<FSoftObjectPath> & OutObjectPaths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166657)

<a id="sym-167058"></a>

## UContentBrowserAssetDataSource::CreateAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 380 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAssetDataSource::CreateAssetFolderItem(const FName InInternalFolderPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166659)

<a id="sym-167059"></a>

## UContentBrowserAssetDataSource::CreateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 382 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAssetDataSource::CreateAssetFileItem(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166660)

<a id="sym-167060"></a>

## UContentBrowserAssetDataSource::CreateUnsupportedAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 384 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAssetDataSource::CreateUnsupportedAssetFileItem(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166661)

<a id="sym-167061"></a>

## UContentBrowserAssetDataSource::GetAssetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 386 · prototype

```
UE_API TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> UContentBrowserAssetDataSource::GetAssetFolderItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166662)

<a id="sym-167062"></a>

## UContentBrowserAssetDataSource::GetAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 388 · prototype

```
UE_API TSharedPtr<const FContentBrowserAssetFileItemDataPayload> UContentBrowserAssetDataSource::GetAssetFileItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166663)

<a id="sym-167063"></a>

## UContentBrowserAssetDataSource::GetUnsupportedAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 390 · prototype

```
UE_API TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UContentBrowserAssetDataSource::GetUnsupportedAssetFileItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166664)

<a id="sym-167064"></a>

## UContentBrowserAssetDataSource::CanHandleDragDropEvent

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 392 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanHandleDragDropEvent(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166644)

<a id="sym-167065"></a>

## UContentBrowserAssetDataSource::OnAssetRegistryFileLoadProgress

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 394 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAssetRegistryFileLoadProgress(const IAssetRegistry::FFileLoadProgressUpdateData & InProgressUpdateData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166665)

<a id="sym-167066"></a>

## UContentBrowserAssetDataSource::OnAssetsAdded

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 396 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAssetsAdded(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166666)

<a id="sym-167067"></a>

## UContentBrowserAssetDataSource::OnAssetRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 398 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166669)

<a id="sym-167068"></a>

## UContentBrowserAssetDataSource::OnAssetRenamed

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 400 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166670)

<a id="sym-167069"></a>

## UContentBrowserAssetDataSource::OnAssetUpdated

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 402 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAssetUpdated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166671)

<a id="sym-167070"></a>

## UContentBrowserAssetDataSource::OnAssetUpdatedOnDisk

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 404 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAssetUpdatedOnDisk(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166672)

<a id="sym-167071"></a>

## UContentBrowserAssetDataSource::OnObjectPropertyChanged

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 406 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166673)

<a id="sym-167072"></a>

## UContentBrowserAssetDataSource::OnObjectPreSave

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 408 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnObjectPreSave(UObject * InObject,class FObjectPreSaveContext InObjectPreSaveContext)
```

[Разбор связанной реализации](symbols-0167.md#sym-166674)

<a id="sym-167073"></a>

## UContentBrowserAssetDataSource::OnPathsAdded

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 410 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnPathsAdded(TConstArrayView<FStringView> Paths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166675)

<a id="sym-167074"></a>

## UContentBrowserAssetDataSource::OnPathsRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 412 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnPathsRemoved(TConstArrayView<FStringView> Paths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166676)

<a id="sym-167075"></a>

## UContentBrowserAssetDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 414 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnPathPopulated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166677)

<a id="sym-167076"></a>

## UContentBrowserAssetDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 416 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnPathPopulated(const FStringView InPath,const EContentBrowserFolderAttributes InAttributesToSet)
```

[Разбор связанной реализации](symbols-0167.md#sym-166678)

<a id="sym-167077"></a>

## UContentBrowserAssetDataSource::OnAlwaysShowPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 418 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAlwaysShowPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166679)

<a id="sym-167078"></a>

## UContentBrowserAssetDataSource::OnContentPathMounted

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 420 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnContentPathMounted(const FString & InAssetPath,const FString & InFileSystemPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166681)

<a id="sym-167079"></a>

## UContentBrowserAssetDataSource::OnContentPathDismounted

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 422 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnContentPathDismounted(const FString & InAssetPath,const FString & InFileSystemPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166682)

<a id="sym-167080"></a>

## UContentBrowserAssetDataSource::GetAssetFolderAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 424 · prototype

```
UE_API EContentBrowserFolderAttributes UContentBrowserAssetDataSource::GetAssetFolderAttributes(const FName InPath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166683)

<a id="sym-167081"></a>

## UContentBrowserAssetDataSource::SetAssetFolderAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 426 · prototype

```
UE_API bool UContentBrowserAssetDataSource::SetAssetFolderAttributes(const FName InPath,const EContentBrowserFolderAttributes InAttributesToSet)
```

[Разбор связанной реализации](symbols-0167.md#sym-166684)

<a id="sym-167082"></a>

## UContentBrowserAssetDataSource::ClearAssetFolderAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 428 · prototype

```
UE_API bool UContentBrowserAssetDataSource::ClearAssetFolderAttributes(const FName InPath,const EContentBrowserFolderAttributes InAttributesToClear)
```

[Разбор связанной реализации](symbols-0167.md#sym-166685)

<a id="sym-167083"></a>

## UContentBrowserAssetDataSource::HideFolderIfEmpty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 430 · prototype

```
UE_API bool UContentBrowserAssetDataSource::HideFolderIfEmpty(const IContentBrowserHideFolderIfEmptyFilter & HideFolderIfEmptyFilter,FName Path,FStringView PathString) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166686)

<a id="sym-167084"></a>

## UContentBrowserAssetDataSource::PopulateAddNewContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 432 · prototype

```
UE_API void UContentBrowserAssetDataSource::PopulateAddNewContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166688)

<a id="sym-167085"></a>

## UContentBrowserAssetDataSource::PopulateContentBrowserToolBar

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 434 · prototype

```
UE_API void UContentBrowserAssetDataSource::PopulateContentBrowserToolBar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166689)

<a id="sym-167086"></a>

## UContentBrowserAssetDataSource::PopulateAssetFolderContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 436 · prototype

```
UE_API void UContentBrowserAssetDataSource::PopulateAssetFolderContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166690)

<a id="sym-167087"></a>

## UContentBrowserAssetDataSource::PopulateAssetFileContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 438 · prototype

```
UE_API void UContentBrowserAssetDataSource::PopulateAssetFileContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166691)

<a id="sym-167088"></a>

## UContentBrowserAssetDataSource::PopulateDragDropContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 440 · prototype

```
UE_API void UContentBrowserAssetDataSource::PopulateDragDropContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166692)

<a id="sym-167089"></a>

## UContentBrowserAssetDataSource::OnAdvancedCopyRequested

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 442 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnAdvancedCopyRequested(const TArray<FName> & InAdvancedCopyInputs,const FString & InDestinationPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166694)

<a id="sym-167090"></a>

## UContentBrowserAssetDataSource::OnImportAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 444 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnImportAsset(const FName InPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166695)

<a id="sym-167091"></a>

## UContentBrowserAssetDataSource::OnNewAssetRequested

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 446 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnNewAssetRequested(const FName InPath,TWeakObjectPtr<UClass> InFactoryClass,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation InOnBeginItemCreation)
```

[Разбор связанной реализации](symbols-0167.md#sym-166696)

<a id="sym-167092"></a>

## UContentBrowserAssetDataSource::OnBeginCreateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 448 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnBeginCreateAsset(const FName InDefaultAssetName,const FName InPackagePath,UClass * InAssetClass,UFactory * InFactory,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation InOnBeginItemCreation)
```

[Разбор связанной реализации](symbols-0167.md#sym-166697)

<a id="sym-167093"></a>

## UContentBrowserAssetDataSource::OnValidateItemName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 450 · prototype

```
UE_API bool UContentBrowserAssetDataSource::OnValidateItemName(const FContentBrowserItemData & InItem,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166700)

<a id="sym-167094"></a>

## UContentBrowserAssetDataSource::OnImportClicked

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 452 · prototype

```
UE_API FReply UContentBrowserAssetDataSource::OnImportClicked(const UContentBrowserToolbarMenuContext * ContextObject)
```

[Разбор связанной реализации](symbols-0167.md#sym-166701)

<a id="sym-167095"></a>

## UContentBrowserAssetDataSource::IsImportEnabled

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 454 · prototype

```
UE_API bool UContentBrowserAssetDataSource::IsImportEnabled(const UContentBrowserToolbarMenuContext * ContextObject) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166702)

<a id="sym-167096"></a>

## UContentBrowserAssetDataSource::OnFinalizeCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 456 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAssetDataSource::OnFinalizeCreateFolder(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166703)

<a id="sym-167097"></a>

## UContentBrowserAssetDataSource::OnFinalizeCreateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 458 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAssetDataSource::OnFinalizeCreateAsset(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166704)

<a id="sym-167098"></a>

## UContentBrowserAssetDataSource::OnFinalizeDuplicateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 460 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAssetDataSource::OnFinalizeDuplicateAsset(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166705)

<a id="sym-167099"></a>

## UContentBrowserAssetDataSource::AddRootContentPathToStateMachine

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 462 · prototype

```
UE_API void UContentBrowserAssetDataSource::AddRootContentPathToStateMachine(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166706)

<a id="sym-167100"></a>

## UContentBrowserAssetDataSource::RemoveRootContentPathFromStateMachine

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 464 · prototype

```
UE_API void UContentBrowserAssetDataSource::RemoveRootContentPathFromStateMachine(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166707)

<a id="sym-167101"></a>

## UContentBrowserAssetDataSource::OnExtendContentBrowserCommands

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 466 · prototype

```
UE_API void UContentBrowserAssetDataSource::OnExtendContentBrowserCommands(TSharedRef<FUICommandList> InCommandList,FOnContentBrowserGetSelection InGetSelectionDelegate)
```

[Разбор связанной реализации](symbols-0167.md#sym-166708)

<a id="sym-167102"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::FCharacterNodePtr

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 492 · function

```
UContentBrowserAssetDataSource::FCharacterNodePtr::FCharacterNodePtr()
```

AST · строки 492–495

```
493 Инициализирует — : Node(MakeUnique<FCharacterNode>())
494 Пустое тело функции.
```

<a id="sym-167103"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::FCharacterNodePtr

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 497 · prototype

```
UContentBrowserAssetDataSource::FCharacterNodePtr::FCharacterNodePtr(FCharacterNodePtr &&)
```

Явное объявление · строки 497–497

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-167104"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::operator =

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 498 · prototype

```
FCharacterNodePtr & UContentBrowserAssetDataSource::FCharacterNodePtr::operator =(FCharacterNodePtr &&)
```

Явное объявление · строки 498–498

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-167105"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::FCharacterNodePtr

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 500 · prototype

```
UContentBrowserAssetDataSource::FCharacterNodePtr::FCharacterNodePtr(const FCharacterNodePtr &)
```

Явное объявление · строки 500–500

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-167106"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::operator =

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 501 · prototype

```
FCharacterNodePtr & UContentBrowserAssetDataSource::FCharacterNodePtr::operator =(const FCharacterNodePtr &)
```

Явное объявление · строки 501–501

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-167107"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::operator *

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 503 · function

```
const FCharacterNode & UContentBrowserAssetDataSource::FCharacterNodePtr::operator *() const
```

Границы Ctags с фрагментами · строки 503–506

```
505 Возвращает Node.operator*()
```

<a id="sym-167108"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::operator ->

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 508 · function

```
const FCharacterNode * UContentBrowserAssetDataSource::FCharacterNodePtr::operator ->() const
```

AST с фрагментами · строки 508–511

```
510 Возвращает Node.operator->()
```

<a id="sym-167109"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::operator *

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 513 · function

```
FCharacterNode & UContentBrowserAssetDataSource::FCharacterNodePtr::operator *()
```

Границы Ctags с фрагментами · строки 513–516

```
515 Возвращает Node.operator*()
```

<a id="sym-167110"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::operator ->

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 518 · function

```
FCharacterNode * UContentBrowserAssetDataSource::FCharacterNodePtr::operator ->()
```

AST с фрагментами · строки 518–521

```
520 Возвращает Node.operator->()
```

<a id="sym-167111"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::Get

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 523 · function

```
const FCharacterNode * UContentBrowserAssetDataSource::FCharacterNodePtr::Get() const
```

Возвращает результат Node.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает Node.Get()
```

<a id="sym-167112"></a>

## UContentBrowserAssetDataSource::FCharacterNodePtr::Get

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 528 · function

```
FCharacterNode * UContentBrowserAssetDataSource::FCharacterNodePtr::Get()
```

Возвращает результат Node.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает Node.Get()
```

<a id="sym-167113"></a>

## UContentBrowserAssetDataSource::DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 559 · prototype

```
UContentBrowserAssetDataSource::DECLARE_MULTICAST_DELEGATE_SixParams(FOnAssetDataSourcePathAdded,FName,FStringView,uint32,FName,uint32,int32)
```

Явное объявление · строки 559–559

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetDataSourcePathAdded,FName,FStringView,uint32,FName,uint32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-167114"></a>

## UContentBrowserAssetDataSource::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 562 · prototype

```
UContentBrowserAssetDataSource::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetDataSourcePathRemoved,FName,uint32)
```

Явное объявление · строки 562–562

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetDataSourcePathRemoved,FName,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-167115"></a>

## UE::Editor::ContentBrowserAssetDataSource::CaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSourceUtils.h, строка 12 · prototype

```
UE_API int32 UE::Editor::ContentBrowserAssetDataSource::CaptureThumbnail(const TArray<FAssetData> & InAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166729)

<a id="sym-167116"></a>

## UE::Editor::ContentBrowserAssetDataSource::CanCaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSourceUtils.h, строка 13 · prototype

```
UE_API bool UE::Editor::ContentBrowserAssetDataSource::CanCaptureThumbnail(const TArray<FAssetData> & InAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166730)

<a id="sym-167117"></a>

## FNewAssetContextMenu::DECLARE_DELEGATE_OneParam

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 16 · prototype

```
FNewAssetContextMenu::DECLARE_DELEGATE_OneParam(FOnImportAssetRequested,const FName)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImportAssetRequested,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-167118"></a>

## FNewAssetContextMenu::DECLARE_DELEGATE_TwoParams

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 17 · prototype

```
FNewAssetContextMenu::DECLARE_DELEGATE_TwoParams(FOnNewAssetRequested,const FName,TWeakObjectPtr<UClass>)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewAssetRequested,const FName,TWeakObjectPtr<UClass>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-167119"></a>

## FNewAssetContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 20 · prototype

```
UE_API void FNewAssetContextMenu::MakeContextMenu(UToolMenu * Menu,const TArray<FName> & InSelectedAssetPaths,const FOnImportAssetRequested & InOnImportAssetRequested,const FOnNewAssetRequested & InOnNewAssetRequested)
```

[Разбор связанной реализации](symbols-0167.md#sym-166746)

Комментарий исходника

```
Makes the context menu widget
```

<a id="sym-167120"></a>

## FNewAssetContextMenu::CreateNewAssetMenuCategory

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 29 · prototype

```
UE_API void FNewAssetContextMenu::CreateNewAssetMenuCategory(UToolMenu * Menu,FName SectionName,EAssetTypeCategories::Type AssetTypeCategory,FName InPath,FOnNewAssetRequested InOnNewAssetRequested,FCanExecuteAction InCanExecuteAction)
```

[Разбор связанной реализации](symbols-0167.md#sym-166749)

Комментарий исходника

```
Handle creating a new asset from an asset category
```

<a id="sym-167121"></a>

## FNewAssetContextMenu::CreateNewAssetMenus

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 30 · prototype

```
UE_API void FNewAssetContextMenu::CreateNewAssetMenus(UToolMenu * Menu,FName SectionName,TSharedPtr<FCategorySubMenuItem> SubMenuData,FName InPath,FOnNewAssetRequested InOnNewAssetRequested,FCanExecuteAction InCanExecuteAction)
```

[Разбор связанной реализации](symbols-0167.md#sym-166753)

<a id="sym-167122"></a>

## FNewAssetContextMenu::ExecuteImportAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 33 · prototype

```
UE_API void FNewAssetContextMenu::ExecuteImportAsset(FOnImportAssetRequested InOnImportAssetRequested,FName InPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166756)

Комментарий исходника

```
Handle when the "Import" button is clicked
```

<a id="sym-167123"></a>

## FNewAssetContextMenu::ExecuteNewAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/NewAssetContextMenu.h, строка 36 · prototype

```
UE_API void FNewAssetContextMenu::ExecuteNewAsset(FOnNewAssetRequested InOnNewAssetRequested,FName InPath,TWeakObjectPtr<UClass> FactoryClass)
```

[Разбор связанной реализации](symbols-0167.md#sym-166757)

Комментарий исходника

```
Create a new asset using the specified factory at the specified path
```

<a id="sym-167124"></a>

## ContentBrowserClassData::GetUnrealContentRootFromInternalClassPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 18 · function

```
bool ContentBrowserClassData::GetUnrealContentRootFromInternalClassPath(const FName InPath,FString & OutUnrealContentRoot)
```

AST · строки 18–43

```
20 Объявляет — const FStringView ClassesRootPath = TEXT("/Classes_");
24 Объявляет — FNameBuilder PathStr(InPath);
25 Объявляет — const FStringView PathStrView = PathStr;
26 Если (!PathStrView.StartsWith(ClassesRootPath))
28   Возвращает false
32 Объявляет — FStringView UnrealContentRootStr = PathStrView.Mid(ClassesRootPath.Len());
34 Объявляет — int32 LastSlashIndex = INDEX_NONE;
35 Если (UnrealContentRootStr.FindChar(TEXT('/'), LastSlashIndex))
37   Записывает в UnrealContentRootStr значение UnrealContentRootStr.Left(LastSlashIndex)
41 Записывает в OutUnrealContentRoot значение UnrealContentRootStr
42 Возвращает true
```

<a id="sym-167125"></a>

## ContentBrowserClassData::IsEngineClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 45 · function

```
bool ContentBrowserClassData::IsEngineClass(const FName InPath)
```

AST · строки 45–66

```
47 Объявляет — FString PathStr;
48 Если (!GetUnrealContentRootFromInternalClassPath(InPath, PathStr))
50   Возвращает false
52 Вызывает PathStr.InsertAt(0, TEXT('/'))
54 Если (AssetViewUtils::IsEngineFolder(PathStr))
56   Возвращает true
59 Объявляет — EPluginLoadedFrom PluginSource = EPluginLoadedFrom::Engine;
60 Если (AssetViewUtils::IsPluginFolder(PathStr, &PluginSource))
62   Возвращает PluginSource == EPluginLoadedFrom::Engine
65 Возвращает false
```

<a id="sym-167126"></a>

## ContentBrowserClassData::IsProjectClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 68 · function

```
bool ContentBrowserClassData::IsProjectClass(const FName InPath)
```

AST · строки 68–89

```
70 Объявляет — FString PathStr;
71 Если (!GetUnrealContentRootFromInternalClassPath(InPath, PathStr))
73   Возвращает false
75 Вызывает PathStr.InsertAt(0, TEXT('/'))
77 Если (AssetViewUtils::IsProjectFolder(PathStr))
79   Возвращает true
82 Объявляет — EPluginLoadedFrom PluginSource = EPluginLoadedFrom::Engine;
83 Если (AssetViewUtils::IsPluginFolder(PathStr, &PluginSource))
85   Возвращает PluginSource == EPluginLoadedFrom::Project
88 Возвращает false
```

<a id="sym-167127"></a>

## ContentBrowserClassData::IsPluginClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 91 · function

```
bool ContentBrowserClassData::IsPluginClass(const FName InPath)
```

AST · строки 91–101

```
93 Объявляет — FString PathStr;
94 Если (!GetUnrealContentRootFromInternalClassPath(InPath, PathStr))
96   Возвращает false
98 Вызывает PathStr.InsertAt(0, TEXT('/'))
100 Возвращает AssetViewUtils::IsPluginFolder(PathStr)
```

<a id="sym-167128"></a>

## ContentBrowserClassData::CreateClassFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 103 · function

```
FContentBrowserItemData ContentBrowserClassData::CreateClassFolderItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,FName InFolderPath,const bool bIsFromPlugin)
```

AST · строки 103–132

```
106 Объявляет — static const FName GameRootPath = "/Classes_Game";
107 Объявляет — static const FName EngineRootPath = "/Classes_Engine";
109 Объявляет — const FString FolderItemName = FPackageName::GetShortName(InFolderPath);
111 Объявляет — FText FolderDisplayNameOverride;
112 Если (InFolderPath == GameRootPath)
114   Записывает в FolderDisplayNameOverride значение LOCTEXT("GameFolderDisplayName", "C++ Classes")
116 Иначе
116   Если (InFolderPath == EngineRootPath)
118     Записывает в FolderDisplayNameOverride значение LOCTEXT("EngineFolderDisplayName", "Engine C++ Classes")
120   Иначе
122     Записывает в FolderDisplayNameOverride значение ContentBrowserDataUtils::GetFolderItemDisplayNameOverride(InFolderPath, FolderItemName, /*bIsClassesFolder*/ true)
125 Возвращает FContentBrowserItemData(InOwnerDataSource, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Class | (bIsFromPlugin ? EContentBrowserItemFlags::Category_Plugin : EContentBrowserItemFlags::None), InVirtualPath, *FolderItemName, MoveTemp(FolderDisplayNameOverride), MakeShared<FContentBrowserClassFolderItemDataPayload>(InFolderPath), { InFolderPath })
```

<a id="sym-167129"></a>

## ContentBrowserClassData::CreateClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 134 · function

```
FContentBrowserItemData ContentBrowserClassData::CreateClassFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,FName InClassPath,UClass * InClass,const bool bIsFromPlugin)
```

AST · строки 134–148

```
141 Возвращает FContentBrowserItemData(InOwnerDataSource, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Class | (bIsFromPlugin ? EContentBrowserItemFlags::Category_Plugin : EContentBrowserItemFlags::None), InVirtualPath, InClass->GetFName(), FText(), MakeShared<FContentBrowserClassFileItemDataPayload>(InClassPath, InClass), { InClassPath })
```

<a id="sym-167130"></a>

## ContentBrowserClassData::GetClassFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 150 · function

```
TSharedPtr<const FContentBrowserClassFolderItemDataPayload> ContentBrowserClassData::GetClassFolderItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 150–158

```
153 Если (InItem.GetOwnerDataSource() == InOwnerDataSource && InItem.IsFolder())
155   Возвращает StaticCastSharedPtr<const FContentBrowserClassFolderItemDataPayload>(InItem.GetPayload())
157 Возвращает nullptr
```

<a id="sym-167131"></a>

## ContentBrowserClassData::GetClassFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 160 · function

```
TSharedPtr<const FContentBrowserClassFileItemDataPayload> ContentBrowserClassData::GetClassFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 160–167

```
162 Если (InItem.GetOwnerDataSource() == InOwnerDataSource && InItem.IsFile())
164   Возвращает StaticCastSharedPtr<const FContentBrowserClassFileItemDataPayload>(InItem.GetPayload())
166 Возвращает nullptr
```

<a id="sym-167132"></a>

## ContentBrowserClassData::EnumerateClassFolderItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 169 · function

```
void ContentBrowserClassData::EnumerateClassFolderItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFolderItemDataPayload> &)> InFolderPayloadCallback)
```

AST · строки 169–181

```
171 Перебор — for (const FContentBrowserItemData& Item : InItems)
173   Если (TSharedPtr<const FContentBrowserClassFolderItemDataPayload> FolderPayload = GetClassFolderItemPayload(InOwnerDataSource, Item))
175     Если (!InFolderPayloadCallback(FolderPayload.ToSharedRef()))
177       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167133"></a>

## ContentBrowserClassData::EnumerateClassFileItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 183 · function

```
void ContentBrowserClassData::EnumerateClassFileItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFileItemDataPayload> &)> InClassPayloadCallback)
```

AST · строки 183–195

```
185 Перебор — for (const FContentBrowserItemData& Item : InItems)
187   Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, Item))
189     Если (!InClassPayloadCallback(ClassPayload.ToSharedRef()))
191       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167134"></a>

## ContentBrowserClassData::EnumerateClassItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 197 · function

```
void ContentBrowserClassData::EnumerateClassItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFileItemDataPayload> &)> InClassPayloadCallback)
```

AST · строки 197–217

```
199 Перебор — for (const FContentBrowserItemData& Item : InItems)
201   Если (TSharedPtr<const FContentBrowserClassFolderItemDataPayload> FolderPayload = GetClassFolderItemPayload(InOwnerDataSource, Item))
203     Если (!InFolderPayloadCallback(FolderPayload.ToSharedRef()))
205       Выходит из ближайшего цикла или switch — break;
209   Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, Item))
211     Если (!InClassPayloadCallback(ClassPayload.ToSharedRef()))
213       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167135"></a>

## ContentBrowserClassData::SetOptionalErrorMessage

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 219 · function

```
void ContentBrowserClassData::SetOptionalErrorMessage(FText * OutErrorMsg,FText InErrorMsg)
```

AST · строки 219–225

```
221 Если (OutErrorMsg)
223   Записывает в *OutErrorMsg значение MoveTemp(InErrorMsg)
```

<a id="sym-167136"></a>

## ContentBrowserClassData::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 227 · function

```
bool ContentBrowserClassData::CanEditItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 227–235

```
229 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
231   Возвращает CanEditClassFileItem(*ClassPayload, OutErrorMsg)
234 Возвращает false
```

<a id="sym-167137"></a>

## ContentBrowserClassData::CanEditClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 237 · function

```
bool ContentBrowserClassData::CanEditClassFileItem(const FContentBrowserClassFileItemDataPayload & InClassPayload,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–240

```
239 Возвращает true
```

<a id="sym-167138"></a>

## ContentBrowserClassData::EditItems

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 242 · function

```
bool ContentBrowserClassData::EditItems(IAssetTypeActions * InClassTypeActions,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 242–253

```
244 Объявляет — TArray<TSharedRef<const FContentBrowserClassFileItemDataPayload>, TInlineAllocator<16>> ClassPayloads;
246 Вызывает EnumerateClassFileItemPayloads(InOwnerDataSource, InItems, [&ClassPayloads](const TSharedRef<const FContentBrowserClassFileItemDataPayload>& InClassPayload) { ClassPayloads.Add(InClassPayload); return true; })
252 Возвращает EditClassFileItems(InClassTypeActions, ClassPayloads)
```

<a id="sym-167139"></a>

## ContentBrowserClassData::EditItems::__anondf0586ab0102

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 247 · function

```
ContentBrowserClassData::EditItems::__anondf0586ab0102(const TSharedRef<const FContentBrowserClassFileItemDataPayload>& InClassPayload)
```

Лямбда AST · строки 247–250

```
246 Захват лямбды — [&ClassPayloads]
248 Вызывает ClassPayloads.Add(InClassPayload)
249 Возвращает true
```

<a id="sym-167140"></a>

## ContentBrowserClassData::EditClassFileItems

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 255 · function

```
bool ContentBrowserClassData::EditClassFileItems(IAssetTypeActions * InClassTypeActions,TArrayView<const TSharedRef<const FContentBrowserClassFileItemDataPayload>> InClassPayloads)
```

AST · строки 255–273

```
257 Объявляет — TArray<UObject*> ClassList;
258 Перебор — for (const TSharedRef<const FContentBrowserClassFileItemDataPayload>& ClassPayload : InClassPayloads)
260   Если (UClass* ClassPtr = ClassPayload->GetClass())
262     Вызывает ClassList.Add(ClassPtr)
266 Если (ClassList.Num() > 0)
268   Вызывает InClassTypeActions->OpenAssetEditor(ClassList)
269   Возвращает true
272 Возвращает false
```

<a id="sym-167141"></a>

## ContentBrowserClassData::UpdateItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 275 · function

```
bool ContentBrowserClassData::UpdateItemThumbnail(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

AST · строки 275–283

```
277 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
279   Возвращает UpdateClassFileItemThumbnail(*ClassPayload, InThumbnail)
282 Возвращает false
```

<a id="sym-167142"></a>

## ContentBrowserClassData::UpdateClassFileItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 285 · function

```
bool ContentBrowserClassData::UpdateClassFileItemThumbnail(const FContentBrowserClassFileItemDataPayload & InClassPayload,FAssetThumbnail & InThumbnail)
```

AST · строки 285–289

```
287 Вызывает InClassPayload.UpdateThumbnail(InThumbnail)
288 Возвращает true
```

<a id="sym-167143"></a>

## ContentBrowserClassData::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 291 · function

```
bool ContentBrowserClassData::AppendItemReference(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 291–299

```
293 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
295   Возвращает AppendClassFileItemReference(*ClassPayload, InOutStr)
298 Возвращает false
```

<a id="sym-167144"></a>

## ContentBrowserClassData::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 301 · function

```
bool ContentBrowserClassData::AppendItemObjectPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 301–309

```
303 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
305   Возвращает AppendObjectPathFileItemReference(*ClassPayload, InOutStr)
308 Возвращает false
```

<a id="sym-167145"></a>

## ContentBrowserClassData::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 311 · function

```
bool ContentBrowserClassData::AppendItemPackageName(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 311–319

```
313 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
315   Возвращает AppendPackageNameItemReference(*ClassPayload, InOutStr)
318 Возвращает false
```

<a id="sym-167146"></a>

## ContentBrowserClassData::AppendClassFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 321 · function

```
bool ContentBrowserClassData::AppendClassFileItemReference(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & InOutStr)
```

AST · строки 321–329

```
323 Если (InOutStr.Len() > 0)
325   Обновляет InOutStr операцией += с LINE_TERMINATOR
327 Обновляет InOutStr операцией += с InClassPayload.GetAssetData().GetExportTextName()
328 Возвращает true
```

<a id="sym-167147"></a>

## ContentBrowserClassData::AppendObjectPathFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 331 · function

```
bool ContentBrowserClassData::AppendObjectPathFileItemReference(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & InOutStr)
```

AST · строки 331–339

```
333 Если (InOutStr.Len() > 0)
335   Обновляет InOutStr операцией += с LINE_TERMINATOR
337 Вызывает InClassPayload.GetAssetData().AppendObjectPath(InOutStr)
338 Возвращает true
```

<a id="sym-167148"></a>

## ContentBrowserClassData::AppendPackageNameItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 341 · function

```
bool ContentBrowserClassData::AppendPackageNameItemReference(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & InOutStr)
```

AST · строки 341–349

```
343 Если (InOutStr.Len() > 0)
345   Обновляет InOutStr операцией += с LINE_TERMINATOR
347 Вызывает InClassPayload.GetAssetData().PackageName.AppendString(InOutStr)
348 Возвращает true
```

<a id="sym-167149"></a>

## ContentBrowserClassData::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 351 · function

```
bool ContentBrowserClassData::GetItemPhysicalPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

AST · строки 351–364

```
353 Если (TSharedPtr<const FContentBrowserClassFolderItemDataPayload> FolderPayload = GetClassFolderItemPayload(InOwnerDataSource, InItem))
355   Возвращает GetClassFolderItemPhysicalPath(*FolderPayload, OutDiskPath)
358 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
360   Возвращает GetClassFileItemPhysicalPath(*ClassPayload, OutDiskPath)
363 Возвращает false
```

<a id="sym-167150"></a>

## ContentBrowserClassData::GetClassFolderItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 366 · function

```
bool ContentBrowserClassData::GetClassFolderItemPhysicalPath(const FContentBrowserClassFolderItemDataPayload & InFolderPayload,FString & OutDiskPath)
```

AST · строки 366–376

```
368 Объявляет — const FString& FolderFilename = InFolderPayload.GetFilename();
369 Если (!FolderFilename.IsEmpty())
371   Записывает в OutDiskPath значение FolderFilename
372   Возвращает true
375 Возвращает false
```

<a id="sym-167151"></a>

## ContentBrowserClassData::GetClassFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 378 · function

```
bool ContentBrowserClassData::GetClassFileItemPhysicalPath(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & OutDiskPath)
```

AST · строки 378–388

```
380 Объявляет — const FString& ClassFilename = InClassPayload.GetFilename();
381 Если (!ClassFilename.IsEmpty())
383   Записывает в OutDiskPath значение ClassFilename
384   Возвращает true
387 Возвращает false
```

<a id="sym-167152"></a>

## ContentBrowserClassData::GetAvailableClassTags

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 404 · function

```
const FClassTagDefinitionMap & ContentBrowserClassData::GetAvailableClassTags()
```

Границы Ctags · строки 404–426

```
406 Объявляет — static const FClassTagDefinitionMap ClassTags = []() { FClassTagDefinitionMap ClassTagsTmp; const UObject* ClassDefault = GetDefault<UClass>(); FAssetRegistryTagsContextData TagsContext(ClassDefault, EAssetRegistryTagsCaller::Uncategorized); ClassDefault->GetAssetRegistryTags(TagsContext); for (const TPair<FName,UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags) { FClassTagDefinition& ClassTag = ClassTagsTmp.Add(TagPair.Key); ClassTag.TagType = TagPair.Value.Type; ClassTag.DisplayFlags = TagPair.Value.DisplayFlags; ClassTag.DisplayName = FText::AsCultureInvariant(FName::NameToDisplayString(TagPair.Key.ToString(), /*bIsBool*/false)); } return ClassTagsTmp; }();
425 Возвращает ClassTags
```

<a id="sym-167153"></a>

## ContentBrowserClassData::GetAvailableClassTags::__anondf0586ab0202

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 407 · function

```
ContentBrowserClassData::GetAvailableClassTags::__anondf0586ab0202()
```

Лямбда AST · строки 407–423

```
406 Захват лямбды — []
408 Объявляет — FClassTagDefinitionMap ClassTagsTmp;
410 Объявляет — const UObject* ClassDefault = GetDefault<UClass>();
411 Объявляет — FAssetRegistryTagsContextData TagsContext(ClassDefault, EAssetRegistryTagsCaller::Uncategorized);
412 Вызывает ClassDefault->GetAssetRegistryTags(TagsContext)
414 Перебор — for (const TPair<FName,UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
416   Объявляет — FClassTagDefinition& ClassTag = ClassTagsTmp.Add(TagPair.Key);
417   Записывает в ClassTag.TagType значение TagPair.Value.Type
418   Записывает в ClassTag.DisplayFlags значение TagPair.Value.DisplayFlags
419   Записывает в ClassTag.DisplayName значение FText::AsCultureInvariant(FName::NameToDisplayString(TagPair.Key.ToString(), /*bIsBool*/false))
422 Возвращает ClassTagsTmp
```

<a id="sym-167154"></a>

## ContentBrowserClassData::GetClassItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 428 · function

```
void ContentBrowserClassData::GetClassItemAttribute(const bool InIncludeMetaData,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 428–441

```
430 Вызывает OutAttributeValue.SetValue(NAME_Class)
432 Если (InIncludeMetaData)
434   Объявляет — static const FText ClassDisplayName = LOCTEXT("AttributeDisplayName_Class", "Class");
436   Объявляет — FContentBrowserItemDataAttributeMetaData AttributeMetaData;
437   Записывает в AttributeMetaData.AttributeType значение UObject::FAssetRegistryTag::TT_Hidden
438   Записывает в AttributeMetaData.DisplayName значение ClassDisplayName
439   Вызывает OutAttributeValue.SetMetaData(MoveTemp(AttributeMetaData))
```

<a id="sym-167155"></a>

## ContentBrowserClassData::GetGenericItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 443 · function

```
void ContentBrowserClassData::GetGenericItemAttribute(const FName InTagKey,const FString & InTagValue,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 443–475

```
445 Вызывает check(!InTagKey.IsNone())
447 Если (FTextStringHelper::IsComplexText(*InTagValue))
449   Объявляет — FText TmpText;
450   Если (FTextStringHelper::ReadFromBuffer(*InTagValue, TmpText))
452     Вызывает OutAttributeValue.SetValue(MoveTemp(TmpText))
455 Если (!OutAttributeValue.IsValid())
457   Вызывает OutAttributeValue.SetValue(InTagValue)
460 Если (InIncludeMetaData)
462   Объявляет — FContentBrowserItemDataAttributeMetaData AttributeMetaData;
463   Если (const FClassTagDefinition* ClassTagCache = GetAvailableClassTags().Find(InTagKey))
465     Записывает в AttributeMetaData.AttributeType значение ClassTagCache->TagType
466     Записывает в AttributeMetaData.DisplayFlags значение ClassTagCache->DisplayFlags
467     Записывает в AttributeMetaData.DisplayName значение ClassTagCache->DisplayName
469   Иначе
471     Записывает в AttributeMetaData.DisplayName значение FText::AsCultureInvariant(FName::NameToDisplayString(InTagKey.ToString(), /*bIsBool*/false))
473   Вызывает OutAttributeValue.SetMetaData(MoveTemp(AttributeMetaData))
```

<a id="sym-167156"></a>

## ContentBrowserClassData::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 477 · function

```
bool ContentBrowserClassData::GetItemAttribute(IAssetTypeActions * InClassTypeActions,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 477–490

```
479 Если (TSharedPtr<const FContentBrowserClassFolderItemDataPayload> FolderPayload = GetClassFolderItemPayload(InOwnerDataSource, InItem))
481   Возвращает GetClassFolderItemAttribute(*FolderPayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
484 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
486   Возвращает GetClassFileItemAttribute(InClassTypeActions, *ClassPayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
489 Возвращает false
```

<a id="sym-167157"></a>

## ContentBrowserClassData::GetClassFolderItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 492 · function

```
bool ContentBrowserClassData::GetClassFolderItemAttribute(const FContentBrowserClassFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 492–519

```
496 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsEngineContent)
498   Объявляет — const bool bIsEngineFolder = IsEngineClass(InFolderPayload.GetInternalPath());
499   Вызывает OutAttributeValue.SetValue(bIsEngineFolder)
500   Возвращает true
503 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsProjectContent)
505   Объявляет — const bool bIsProjectFolder = IsProjectClass(InFolderPayload.GetInternalPath());
506   Вызывает OutAttributeValue.SetValue(bIsProjectFolder)
507   Возвращает true
510 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsPluginContent)
512   Объявляет — const bool bIsPluginFolder = IsPluginClass(InFolderPayload.GetInternalPath());
513   Вызывает OutAttributeValue.SetValue(bIsPluginFolder)
514   Возвращает true
518 Возвращает false
```

<a id="sym-167158"></a>

## ContentBrowserClassData::GetClassFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 521 · function

```
bool ContentBrowserClassData::GetClassFileItemAttribute(IAssetTypeActions * InClassTypeActions,const FContentBrowserClassFileItemDataPayload & InClassPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 521–602

```
525 Объявляет — static const FName NAME_Type = "Type";
527 Если (InAttributeKey == ContentBrowserItemAttributes::ItemTypeName || InAttributeKey == NAME_Class || InAttributeKey == NAME_Type)
529   Вызывает GetClassItemAttribute(InIncludeMetaData, OutAttributeValue)
530   Возвращает true
533 Если (InAttributeKey == ContentBrowserItemAttributes::ItemTypeDisplayName)
535   Объявляет — const FText AssetDisplayName = InClassTypeActions->GetDisplayNameFromAssetData(InClassPayload.GetAssetData());
536   Если (!AssetDisplayName.IsEmpty())
538     Вызывает OutAttributeValue.SetValue(AssetDisplayName)
540   Иначе
542     Вызывает OutAttributeValue.SetValue(InClassTypeActions->GetName())
545   Возвращает true
548 Если (InAttributeKey == ContentBrowserItemAttributes::ItemDescription)
550   Объявляет — const FText AssetDescription = InClassTypeActions->GetAssetDescription(InClassPayload.GetAssetData());
551   Если (!AssetDescription.IsEmpty())
553     Вызывает OutAttributeValue.SetValue(AssetDescription)
554     Возвращает true
556   Возвращает false
559 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsEngineContent)
561   Объявляет — const bool bIsEngineFolder = IsEngineClass(InClassPayload.GetInternalPath());
562   Вызывает OutAttributeValue.SetValue(bIsEngineFolder)
563   Возвращает true
566 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsProjectContent)
568   Объявляет — const bool bIsProjectFolder = IsProjectClass(InClassPayload.GetInternalPath());
569   Вызывает OutAttributeValue.SetValue(bIsProjectFolder)
570   Возвращает true
573 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsPluginContent)
575   Объявляет — const bool bIsPluginFolder = IsPluginClass(InClassPayload.GetInternalPath());
576   Вызывает OutAttributeValue.SetValue(bIsPluginFolder)
577   Возвращает true
580 Если (InAttributeKey == ContentBrowserItemAttributes::ItemColor)
582   Объявляет — const FLinearColor AssetColor = InClassTypeActions->GetTypeColor();
583   Вызывает OutAttributeValue.SetValue(AssetColor.ToString())
584   Возвращает true
590 Объявляет — const FAssetData& AssetData = InClassPayload.GetAssetData();
592 Объявляет — FName FoundAttributeKey = InAttributeKey;
593 Объявляет — FAssetDataTagMapSharedView::FFindTagResult FoundValue = AssetData.TagsAndValues.FindTag(FoundAttributeKey);
594 Если (FoundValue.IsSet())
596   Вызывает GetGenericItemAttribute(FoundAttributeKey, FoundValue.GetValue(), InIncludeMetaData, OutAttributeValue)
597   Возвращает true
601 Возвращает false
```

<a id="sym-167159"></a>

## ContentBrowserClassData::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 604 · function

```
bool ContentBrowserClassData::GetItemAttributes(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 604–612

```
606 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InOwnerDataSource, InItem))
608   Возвращает GetClassFileItemAttributes(*ClassPayload, InIncludeMetaData, OutAttributeValues)
611 Возвращает false
```

<a id="sym-167160"></a>

## ContentBrowserClassData::GetClassFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataCore.cpp, строка 614 · function

```
bool ContentBrowserClassData::GetClassFileItemAttributes(const FContentBrowserClassFileItemDataPayload & InClassPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 614–635

```
618 Объявляет — FContentBrowserItemDataAttributeValue& ClassAttributeValue = OutAttributeValues.Add(NAME_Class);
619 Вызывает GetClassItemAttribute(InIncludeMetaData, ClassAttributeValue)
624 Объявляет — const FAssetData& AssetData = InClassPayload.GetAssetData();
626 Вызывает OutAttributeValues.Reserve(OutAttributeValues.Num() + AssetData.TagsAndValues.Num())
627 Перебор — for (const auto& TagAndValue : AssetData.TagsAndValues)
629   Объявляет — FContentBrowserItemDataAttributeValue& GenericAttributeValue = OutAttributeValues.Add(TagAndValue.Key);
630   Вызывает GetGenericItemAttribute(TagAndValue.Key, TagAndValue.Value.AsString(), InIncludeMetaData, GenericAttributeValue)
634 Возвращает true
```

<a id="sym-167161"></a>

## FContentBrowserClassFolderItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataPayload.cpp, строка 8 · function

```
const FString & FContentBrowserClassFolderItemDataPayload::GetFilename() const
```

Границы Ctags · строки 8–34

```
10 Если (!bHasCachedFilename)
13   Объявляет — TArray<FString> ClassPathParts;
14   Вызывает InternalPath.ToString().ParseIntoArray(ClassPathParts, TEXT("/"), true)
17   Если (ClassPathParts.Num() >= 2)
20     Если (FSourceCodeNavigation::FindModulePath(ClassPathParts[1], CachedFilename))
22       Цикл — for (int32 PathPartIndex = 2; PathPartIndex < ClassPathParts.Num(); ++PathPartIndex)
24         Обновляет CachedFilename операцией /= с ClassPathParts[PathPartIndex]
27       Записывает в CachedFilename значение FPaths::ConvertRelativePathToFull(CachedFilename)
31   Записывает в bHasCachedFilename значение true
33 Возвращает CachedFilename
```

<a id="sym-167162"></a>

## FContentBrowserClassFileItemDataPayload::FContentBrowserClassFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataPayload.cpp, строка 37 · function

```
FContentBrowserClassFileItemDataPayload::FContentBrowserClassFileItemDataPayload(const FName InInternalPath,UClass * InClass)
```

AST · строки 37–42

```
38 Инициализирует — : InternalPath(InInternalPath) , Class(InClass) , AssetData(InClass)
41 Пустое тело функции.
```

<a id="sym-167163"></a>

## FContentBrowserClassFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataPayload.cpp, строка 44 · function

```
const FString & FContentBrowserClassFileItemDataPayload::GetFilename() const
```

Границы Ctags · строки 44–70

```
46 Если (!bHasCachedFilename)
48   Объявляет — const FString PackageNameStr = AssetData.PackageName.ToString();
50   Объявляет — static const FStringView ScriptString = TEXT("/Script/");
51   Если (FStringView(PackageNameStr).StartsWith(ScriptString))
54     Объявляет — const FString ModuleName = PackageNameStr.RightChop(ScriptString.Len());
55     Объявляет — FString ModulePath;
56     Если (FSourceCodeNavigation::FindModulePath(ModuleName, ModulePath))
58       Объявляет — FString RelativePath;
59       Если (AssetData.GetTagValue("ModuleRelativePath", RelativePath))
61         Записывает в CachedFilename значение FPaths::ConvertRelativePathToFull(ModulePath / RelativePath)
66   Записывает в bHasCachedFilename значение true
69 Возвращает CachedFilename
```

<a id="sym-167164"></a>

## FContentBrowserClassFileItemDataPayload::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataPayload.cpp, строка 72 · function

```
void FContentBrowserClassFileItemDataPayload::UpdateThumbnail(FAssetThumbnail & InThumbnail) const
```

Передаёт управление InThumbnail.SetAsset с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает InThumbnail.SetAsset(AssetData)
```

<a id="sym-167165"></a>

## UContentBrowserClassDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 28 · function

```
void UContentBrowserClassDataSource::Initialize(const bool InAutoRegister)
```

AST · строки 28–47

```
30 Вызывает Super::Initialize(InAutoRegister)
34 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AddNewContextMenu"))
36   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserClassDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserClassDataSource* This = WeakThis.Get()) { This->PopulateAddNewContextMenu(InMenu); } }))
46 Вызывает BuildRootPathVirtualTree()
```

<a id="sym-167166"></a>

## UContentBrowserClassDataSource::Initialize::__anon2046c4d30102

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 37 · function

```
UContentBrowserClassDataSource::Initialize::__anon2046c4d30102(UToolMenu* InMenu)
```

Лямбда AST · строки 37–42

```
36 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserClassDataSource>(this)]
38 Если (UContentBrowserClassDataSource* This = WeakThis.Get())
40   Вызывает This->PopulateAddNewContextMenu(InMenu)
```

<a id="sym-167167"></a>

## UContentBrowserClassDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 49 · function

```
void UContentBrowserClassDataSource::Shutdown()
```

AST · строки 49–54

```
51 Вызывает NativeClassHierarchy.Reset()
53 Вызывает Super::Shutdown()
```

<a id="sym-167168"></a>

## UContentBrowserClassDataSource::GetClassTypeActions

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 56 · function

```
TSharedPtr<IAssetTypeActions> UContentBrowserClassDataSource::GetClassTypeActions()
```

AST · строки 56–66

```
58 Если (!ClassTypeActions)
60   Объявляет — static const FName NAME_AssetTools = "AssetTools";
61   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(NAME_AssetTools);
62   Записывает в ClassTypeActions значение AssetToolsModule.Get().GetAssetTypeActionsForClass(UClass::StaticClass()).Pin()
65 Возвращает ClassTypeActions
```

<a id="sym-167169"></a>

## UContentBrowserClassDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 68 · function

```
void UContentBrowserClassDataSource::BuildRootPathVirtualTree()
```

AST · строки 68–81

```
70 Вызывает Super::BuildRootPathVirtualTree()
72 Вызывает ConditionalCreateNativeClassHierarchy()
74 Объявляет — TArray<FName> InternalRoots;
75 Вызывает NativeClassHierarchy->GetClassRoots(InternalRoots, true, true)
77 Перебор — for (const FName InternalRoot : InternalRoots)
79   Вызывает RootPathAdded(FNameBuilder(InternalRoot))
```

<a id="sym-167170"></a>

## UContentBrowserClassDataSource::RootClassPathPassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 83 · function

```
bool UContentBrowserClassDataSource::RootClassPathPassesFilter(const FName InRootClassPath,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

AST · строки 83–91

```
86 Объявляет — FNameBuilder RootNodeString(InRootClassPath);
87 Объявляет — FStringView RootNodeNameView(RootNodeString);
88 Вызывает RootNodeNameView.RightChopInline(1)
90 Возвращает NativeClassHierarchy->RootNodePassesFilter(FName(RootNodeNameView), bIncludeEngineClasses, bIncludePluginClasses)
```

<a id="sym-167171"></a>

## UContentBrowserClassDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 93 · function

```
void UContentBrowserClassDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

AST · строки 93–319

```
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserClassDataSource::CompileFilter)
97 Объявляет — const FContentBrowserDataClassFilter* ClassFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataClassFilter>();
98 Объявляет — const FContentBrowserDataCollectionFilter* CollectionFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataCollectionFilter>();
100 Объявляет — const FPathPermissionList* ClassPermissionList = ClassFilter && ClassFilter->ClassPermissionList && ClassFilter->ClassPermissionList->HasFiltering() ? ClassFilter->ClassPermissionList.Get() : nullptr;
102 Объявляет — const bool bIncludeFolders = EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders);
103 Объявляет — const bool bIncludeFiles = EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles);
105 Объявляет — const bool bIncludeClasses = EnumHasAnyFlags(InFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeClasses);
107 Объявляет — FContentBrowserDataFilterList& FilterList = OutCompiledFilter.CompiledFilters.FindOrAdd(this);
108 Объявляет — FContentBrowserCompiledClassDataFilter& ClassDataFilter = FilterList.FindOrAddFilter<FContentBrowserCompiledClassDataFilter>();
111 Если (!bIncludeClasses || (!bIncludeFolders && !bIncludeFiles))
113   Завершает вызов без значения
116 Вызывает ConditionalCreateNativeClassHierarchy()
117 Вызывает RefreshVirtualPathTreeIfNeeded()
119 Объявляет — FName ConvertedPath;
120 Объявляет — const EContentBrowserPathType ConvertedPathType = TryConvertVirtualPath(InPath, ConvertedPath);
122 Объявляет — TSet<FName> InternalPaths;
123 Если (ConvertedPathType == EContentBrowserPathType::Internal)
125   Вызывает InternalPaths.Add(ConvertedPath)
127 Иначе
127   Если (ConvertedPathType != EContentBrowserPathType::Virtual)
129     Завершает вызов без значения
132 Объявляет — const bool bIncludeEngine = EnumHasAnyFlags(InFilter.ItemAttributeFilter, EContentBrowserItemAttributeFilter::IncludeEngine);
133 Объявляет — const bool bIncludePlugins = EnumHasAnyFlags(InFilter.ItemAttributeFilter, EContentBrowserItemAttributeFilter::IncludePlugins);
135 Если (bIncludeFolders)
137   Если (InFilter.bRecursivePaths)
139     Если (ConvertedPathType == EContentBrowserPathType::Virtual)
141       Вызывает RootPathVirtualTree.EnumerateSubPaths(InPath, [this, &InternalPaths, bIncludeEngine, bIncludePlugins](FName VirtualSubPath, FName InternalSubPath) { if (!InternalSubPath.IsNone()) { if (RootClassPathPassesFilter(InternalSubPath, bIncludeEngine, bIncludePlugins)) { InternalPaths.Add(InternalSubPath); } } return true; }, true)
154   Иначе
156     Если (ConvertedPathType == EContentBrowserPathType::Virtual)
158       Объявляет — FContentBrowserCompiledVirtualFolderFilter* VirtualFolderFilter = nullptr;
159       Вызывает RootPathVirtualTree.EnumerateSubPaths(InPath, [this, &InternalPaths, &VirtualFolderFilter, &FilterList, bIncludeEngine, bIncludePlugins](FName VirtualSubPath, FName InternalSubPath) { if (!InternalSubPath.IsNone()) { if (RootClassPathPassesFilter(InternalSubPath, bIncludeEngine, bIncludePlugins)) { InternalPaths.Add(InternalSubPath); } } else { // Determine if any internal path under VirtualSubPath passes bool bPassesFilter = false; RootPathVirtualTree.EnumerateSubPaths(VirtualSubPath, [this, &VirtualFolderFilter, &FilterList, &bPassesFilter, bIncludeEngine, bIncludePlugins](FName RecursiveVirtualSubPath, FName RecursiveInternalSubPath) { bPassesFilter = bPassesFilter || (!RecursiveInternalSubPath.IsNone() && RootClassPathPassesFilter(RecursiveInternalSubPath, bIncludeEngine, bIncludePlugins)); return bPassesFilter == false; }, true); if (bPassesFilter) { if (!VirtualFolderFilter) { VirtualFolderFilter = &FilterList.FindOrAddFilter<FContentBrowserCompiledVirtualFolderFilter>(); } if (!VirtualFolderFilter->CachedSubPaths.Contains(VirtualSubPath)) { VirtualFolderFilter->CachedSubPaths.Add(VirtualSubPath, CreateVirtualFolderItem(VirtualSubPath)); } } } return true; }, false)
195       Вызывает ClassDataFilter.ValidFolders.Append(InternalPaths)
196       Завершает вызов без значения
200 Иначе
200   Если (bIncludeFiles)
202     Если (InFilter.bRecursivePaths)
204       Если (ConvertedPathType == EContentBrowserPathType::Internal)
208       Иначе
208         Если (ConvertedPathType == EContentBrowserPathType::Virtual)
211           Вызывает RootPathVirtualTree.EnumerateSubPaths(InPath, [this, &InternalPaths, bIncludeEngine, bIncludePlugins](FName VirtualSubPath, FName InternalSubPath) { if (!InternalSubPath.IsNone()) { if (RootClassPathPassesFilter(InternalSubPath, bIncludeEngine, bIncludePlugins)) { InternalPaths.Add(InternalSubPath); } } return true; }, true)
223           Если (InternalPaths.Num() == 0)
226             Завершает вызов без значения
230     Иначе
232       Если (ConvertedPathType == EContentBrowserPathType::Internal)
236       Иначе
236         Если (ConvertedPathType == EContentBrowserPathType::Virtual)
239           Завершает вызов без значения
244 Если (InternalPaths.Num() == 0)
246   Завершает вызов без значения
249 Объявляет — FNativeClassHierarchyFilter ClassHierarchyFilter;
250 Вызывает ClassHierarchyFilter.ClassPaths.Reserve(InternalPaths.Num())
251 Перебор — for (const FName InternalPath : InternalPaths)
253   Вызывает ClassHierarchyFilter.ClassPaths.Add(InternalPath)
255 Записывает в ClassHierarchyFilter.bRecursivePaths значение InFilter.bRecursivePaths
258 Если (bIncludeFolders && !ClassHierarchyFilter.IsEmpty())
260   Объявляет — TArray<FString> ChildClassFolders;
261   Вызывает NativeClassHierarchy->GetMatchingFolders(ClassHierarchyFilter, ChildClassFolders)
263   Если (ConvertedPathType == EContentBrowserPathType::Virtual)
265     Перебор — for (const FName InternalPath : InternalPaths)
267       Вызывает ClassDataFilter.ValidFolders.Add(InternalPath)
271   Перебор — for (const FString& ChildClassFolder : ChildClassFolders)
273     Вызывает ClassDataFilter.ValidFolders.Add(*ChildClassFolder)
278 Если ((ClassFilter && (ClassFilter->ClassNamesToInclude.Num() > 0 && !ClassFilter->ClassNamesToInclude.Contains(TEXT("/Script/CoreUObject.Class")))) || (ClassFilter && (ClassFilter->ClassNamesToExclude.Num() > 0 && ClassFilter->ClassNamesToExclude.Contains(TEXT("/Script/CoreUObject.Class")))) || (ClassPermissionList && (ClassPermissionList->IsDenyListAll() || !ClassPermissionList->PassesFilter(TEXT("/Script/CoreUObject.Class")))) )
283   Завершает вызов без значения
287 Если (bIncludeFiles && !ClassHierarchyFilter.IsEmpty())
289   Объявляет — TArray<UClass*> ChildClassObjects;
290   Вызывает NativeClassHierarchy->GetMatchingClasses(ClassHierarchyFilter, ChildClassObjects)
292   Если (ChildClassObjects.Num() > 0)
294     Объявляет — TSet<FTopLevelAssetPath> ClassPathsToInclude;
295     Если (CollectionFilter)
297       Объявляет — TArray<FTopLevelAssetPath> ClassPathsForCollections;
298       Если (GetClassPathsForCollections(CollectionFilter->Collections, CollectionFilter->bIncludeChildCollections, ClassPathsForCollections) && ClassPathsForCollections.Num() == 0)
301         Завершает вызов без значения
304       Вызывает ClassPathsToInclude.Append(ClassPathsForCollections)
307     Перебор — for (UClass* ChildClassObject : ChildClassObjects)
309       Объявляет — const bool bPassesInclusiveFilter = ClassPathsToInclude.Num() == 0 || ClassPathsToInclude.Contains(FTopLevelAssetPath(ChildClassObject));
310       Объявляет — const bool bPassesPermissionCheck = !ClassPermissionList || ClassPermissionList->PassesFilter(ChildClassObject->GetClassPathName().ToString());
312       Если (bPassesInclusiveFilter && bPassesPermissionCheck)
314         Вызывает ClassDataFilter.ValidClasses.Add(ChildClassObject)
```

<a id="sym-167172"></a>

## UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30202

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 142 · function

```
UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30202(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 142–151

```
141 Захват лямбды — [this, &InternalPaths, bIncludeEngine, bIncludePlugins]
143 Если (!InternalSubPath.IsNone())
145   Если (RootClassPathPassesFilter(InternalSubPath, bIncludeEngine, bIncludePlugins))
147     Вызывает InternalPaths.Add(InternalSubPath)
150 Возвращает true
```

<a id="sym-167173"></a>

## UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30302

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 160 · function

```
UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30302(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 160–192

```
159 Захват лямбды — [this, &InternalPaths, &VirtualFolderFilter, &FilterList, bIncludeEngine, bIncludePlugins]
161 Если (!InternalSubPath.IsNone())
163   Если (RootClassPathPassesFilter(InternalSubPath, bIncludeEngine, bIncludePlugins))
165     Вызывает InternalPaths.Add(InternalSubPath)
168 Иначе
171   Объявляет — bool bPassesFilter = false;
172   Вызывает RootPathVirtualTree.EnumerateSubPaths(VirtualSubPath, [this, &VirtualFolderFilter, &FilterList, &bPassesFilter, bIncludeEngine, bIncludePlugins](FName RecursiveVirtualSubPath, FName RecursiveInternalSubPath) { bPassesFilter = bPassesFilter || (!RecursiveInternalSubPath.IsNone() && RootClassPathPassesFilter(RecursiveInternalSubPath, bIncludeEngine, bIncludePlugins)); return bPassesFilter == false; }, true)
178   Если (bPassesFilter)
180     Если (!VirtualFolderFilter)
182       Записывает в VirtualFolderFilter значение &FilterList.FindOrAddFilter<FContentBrowserCompiledVirtualFolderFilter>()
185     Если (!VirtualFolderFilter->CachedSubPaths.Contains(VirtualSubPath))
187       Вызывает VirtualFolderFilter->CachedSubPaths.Add(VirtualSubPath, CreateVirtualFolderItem(VirtualSubPath))
191 Возвращает true
```

<a id="sym-167174"></a>

## UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30302::__anon2046c4d30402

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 173 · function

```
UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30302::__anon2046c4d30402(FName RecursiveVirtualSubPath, FName RecursiveInternalSubPath)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [this, &VirtualFolderFilter, &FilterList, &bPassesFilter, bIncludeEngine, bIncludePlugins]
174 Записывает в bPassesFilter значение bPassesFilter || (!RecursiveInternalSubPath.IsNone() && RootClassPathPassesFilter(RecursiveInternalSubPath, bIncludeEngine, bIncludePlugins))
175 Возвращает bPassesFilter == false
```

<a id="sym-167175"></a>

## UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30502

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 212 · function

```
UContentBrowserClassDataSource::CompileFilter::__anon2046c4d30502(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 212–221

```
211 Захват лямбды — [this, &InternalPaths, bIncludeEngine, bIncludePlugins]
213 Если (!InternalSubPath.IsNone())
215   Если (RootClassPathPassesFilter(InternalSubPath, bIncludeEngine, bIncludePlugins))
217     Вызывает InternalPaths.Add(InternalSubPath)
220 Возвращает true
```

<a id="sym-167176"></a>

## UContentBrowserClassDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 321 · function

```
void UContentBrowserClassDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 321–358

```
323 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
324 Если (!FilterList)
326   Завершает вызов без значения
329 Объявляет — const FContentBrowserCompiledClassDataFilter* ClassDataFilter = FilterList->FindFilter<FContentBrowserCompiledClassDataFilter>();
330 Если (!ClassDataFilter)
332   Завершает вызов без значения
335 Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
337   Перебор — for (const FName& ValidFolder : ClassDataFilter->ValidFolders)
339     Если (!InCallback(CreateClassFolderItem(ValidFolder)))
341       Завершает вызов без значения
346 Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
348   Объявляет — FNativeClassHierarchyGetClassPathCache Cache;
349   Перебор — for (UClass* ValidClass : ClassDataFilter->ValidClasses)
351     Если (!InCallback(CreateClassFileItem(ValidClass, Cache)))
353       Завершает вызов без значения
```

<a id="sym-167177"></a>

## UContentBrowserClassDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 360 · function

```
void UContentBrowserClassDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 360–385

```
362 Объявляет — FName InternalPath;
363 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
365   Завершает вызов без значения
368 Вызывает ConditionalCreateNativeClassHierarchy()
370 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
372   Если (TSharedPtr<const FNativeClassHierarchyNode> FolderNode = NativeClassHierarchy->FindNode(InternalPath, ENativeClassHierarchyNodeType::Folder))
374     Вызывает InCallback(CreateClassFolderItem(InternalPath))
378 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
380   Если (TSharedPtr<const FNativeClassHierarchyNode> ClassNode = NativeClassHierarchy->FindNode(InternalPath, ENativeClassHierarchyNodeType::Class))
382     Вызывает InCallback(CreateClassFileItem(InternalPath, ClassNode))
```

<a id="sym-167178"></a>

## UContentBrowserClassDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 387 · function

```
void UContentBrowserClassDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 387–424

```
389 Если (!InPath.StartsWith(TEXT("/Script/")))
391   Завершает вызов без значения
394 Объявляет — const FTopLevelAssetPath Path(InPath);
395 Если (!Path.IsValid())
397   Завершает вызов без значения
400 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders) && Path.GetAssetName().IsNone())
402   Объявляет — const FName FolderPath = NativeClassHierarchy->GetFolderPathForModule(FPackageName::GetShortFName(Path.GetPackageName()), NativeClassHierarchyGetClassPathCache.GameModules);
403   Если (TSharedPtr<const FNativeClassHierarchyNode> ClassNode = NativeClassHierarchy->FindNode(FolderPath, ENativeClassHierarchyNodeType::Folder))
405     Вызывает InCallback(CreateClassFolderItem(FolderPath, ClassNode))
409 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !Path.GetAssetName().IsNone())
411   Если (UClass* Class = FindObject<UClass>(Path))
413     Объявляет — FString InternalPath;
414     Если (NativeClassHierarchy->GetClassPath(Class, InternalPath, NativeClassHierarchyGetClassPathCache.GameModules))
416       Объявляет — FName ClassPath = FName(InternalPath);
417       Если (TSharedPtr<const FNativeClassHierarchyNode> ClassNode = NativeClassHierarchy->FindNode(ClassPath, ENativeClassHierarchyNodeType::Class))
419         Вызывает InCallback(CreateClassFileItem(ClassPath, ClassNode))
```

<a id="sym-167179"></a>

## UContentBrowserClassDataSource::EnumerateItemsForObjects

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 426 · function

```
bool UContentBrowserClassDataSource::EnumerateItemsForObjects(const TArrayView<UObject * > InObjects,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 426–451

```
428 Вызывает ConditionalCreateNativeClassHierarchy()
430 Объявляет — FString InternalPath;
431 Перебор — for (UObject* InObject : InObjects)
433   Если (UClass* InClass = Cast<UClass>(InObject))
435     Вызывает InternalPath.Reset()
436     Если (NativeClassHierarchy->GetClassPath(InClass, InternalPath, NativeClassHierarchyGetClassPathCache.GameModules))
438       Объявляет — FName ClassPath = FName(InternalPath);
439       Если (TSharedPtr<const FNativeClassHierarchyNode> ClassNode = NativeClassHierarchy->FindNode(ClassPath, ENativeClassHierarchyNodeType::Class))
441         Если (!InCallback(CreateClassFileItem(ClassPath, ClassNode)))
443           Возвращает false
450 Возвращает true
```

<a id="sym-167180"></a>

## UContentBrowserClassDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 453 · function

```
bool UContentBrowserClassDataSource::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & InContentsFilter)
```

AST · строки 453–492

```
456 Если (!EnumHasAnyFlags(InContentsFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeClasses))
458   Возвращает false
461 Объявляет — FName ConvertedPath;
462 Объявляет — const EContentBrowserPathType ConvertedPathType = TryConvertVirtualPath(InPath, ConvertedPath);
463 Если (ConvertedPathType == EContentBrowserPathType::Internal)
465   Если (!IsKnownClassPath(ConvertedPath))
467     Возвращает false
470 Иначе
470   Если (ConvertedPathType == EContentBrowserPathType::Virtual)
472     Возвращает true
474   Иначе
476     Возвращает false
479 Вызывает ConditionalCreateNativeClassHierarchy()
481 Если (ContentBrowserDataUtils::IsTopLevelFolder(ConvertedPath))
483   Возвращает true
487 Если (!NativeClassHierarchy->HasClasses(ConvertedPath, /*bRecursive*/ true))
489   Возвращает false
491 Возвращает true
```

<a id="sym-167181"></a>

## UContentBrowserClassDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 494 · function

```
bool UContentBrowserClassDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

AST · строки 494–535

```
496 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
497 Если (!FilterList)
499   Возвращает false
502 Объявляет — const FContentBrowserCompiledClassDataFilter* ClassDataFilter = FilterList->FindFilter<FContentBrowserCompiledClassDataFilter>();
503 Если (!ClassDataFilter)
505   Возвращает false
508 Выбор ветви — switch (InItem.GetItemType())
510   Ветка EContentBrowserItemFlags::Type_Folder
511     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders) && ClassDataFilter->ValidFolders.Num() > 0)
513       Если (TSharedPtr<const FContentBrowserClassFolderItemDataPayload> FolderPayload = GetClassFolderItemPayload(InItem))
515         Возвращает ClassDataFilter->ValidFolders.Contains(FolderPayload->GetInternalPath())
518     Выходит из ближайшего цикла или switch — break;
520   Ветка EContentBrowserItemFlags::Type_File
521     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && ClassDataFilter->ValidClasses.Num() > 0)
523       Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InItem))
525         Возвращает ClassDataFilter->ValidClasses.Contains(ClassPayload->GetClass())
528     Выходит из ближайшего цикла или switch — break;
530   Ветка default
531     Выходит из ближайшего цикла или switch — break;
534 Возвращает false
```

<a id="sym-167182"></a>

## UContentBrowserClassDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 537 · function

```
bool UContentBrowserClassDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 537–540

```
539 Возвращает ContentBrowserClassData::GetItemAttribute(GetClassTypeActions().Get(), this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue)
```

<a id="sym-167183"></a>

## UContentBrowserClassDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 542 · function

```
bool UContentBrowserClassDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

Возвращает результат ContentBrowserClassData::GetItemAttributes с аргументами this, InItem, InIncludeMetaData, OutAttributeValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает ContentBrowserClassData::GetItemAttributes(this, InItem, InIncludeMetaData, OutAttributeValues)
```

<a id="sym-167184"></a>

## UContentBrowserClassDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 547 · function

```
bool UContentBrowserClassDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

Возвращает результат ContentBrowserClassData::GetItemPhysicalPath с аргументами this, InItem, OutDiskPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает ContentBrowserClassData::GetItemPhysicalPath(this, InItem, OutDiskPath)
```

<a id="sym-167185"></a>

## UContentBrowserClassDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 552 · function

```
bool UContentBrowserClassDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserClassData::CanEditItem с аргументами this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает ContentBrowserClassData::CanEditItem(this, InItem, OutErrorMsg)
```

<a id="sym-167186"></a>

## UContentBrowserClassDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 557 · function

```
bool UContentBrowserClassDataSource::EditItem(const FContentBrowserItemData & InItem)
```

AST · строки 557–560

```
559 Возвращает ContentBrowserClassData::EditItems(GetClassTypeActions().Get(), this, MakeArrayView(&InItem, 1))
```

<a id="sym-167187"></a>

## UContentBrowserClassDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 562 · function

```
bool UContentBrowserClassDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 562–565

```
564 Возвращает ContentBrowserClassData::EditItems(GetClassTypeActions().Get(), this, InItems)
```

<a id="sym-167188"></a>

## UContentBrowserClassDataSource::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 567 · function

```
bool UContentBrowserClassDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Возвращает результат ContentBrowserClassData::AppendItemReference с аргументами this, InItem, InOutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает ContentBrowserClassData::AppendItemReference(this, InItem, InOutStr)
```

<a id="sym-167189"></a>

## UContentBrowserClassDataSource::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 572 · function

```
bool UContentBrowserClassDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Возвращает результат ContentBrowserClassData::AppendItemObjectPath с аргументами this, InItem, InOutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает ContentBrowserClassData::AppendItemObjectPath(this, InItem, InOutStr)
```

<a id="sym-167190"></a>

## UContentBrowserClassDataSource::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 577 · function

```
bool UContentBrowserClassDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Возвращает результат ContentBrowserClassData::AppendItemPackageName с аргументами this, InItem, InOutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает ContentBrowserClassData::AppendItemPackageName(this, InItem, InOutStr)
```

<a id="sym-167191"></a>

## UContentBrowserClassDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 582 · function

```
bool UContentBrowserClassDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

Возвращает результат ContentBrowserClassData::UpdateItemThumbnail с аргументами this, InItem, InThumbnail. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает ContentBrowserClassData::UpdateItemThumbnail(this, InItem, InThumbnail)
```

<a id="sym-167192"></a>

## UContentBrowserClassDataSource::TryGetCollectionId

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 587 · function

```
bool UContentBrowserClassDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

AST · строки 587–595

```
589 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InItem))
591   Записывает в OutCollectionId значение FSoftObjectPath(ClassPayload->GetAssetData().GetSoftObjectPath())
592   Возвращает true
594 Возвращает false
```

<a id="sym-167193"></a>

## UContentBrowserClassDataSource::Legacy_TryGetPackagePath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 597 · function

```
bool UContentBrowserClassDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 597–600

```
599 Возвращает false
```

<a id="sym-167194"></a>

## UContentBrowserClassDataSource::Legacy_TryGetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 602 · function

```
bool UContentBrowserClassDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

AST · строки 602–610

```
604 Если (TSharedPtr<const FContentBrowserClassFileItemDataPayload> ClassPayload = GetClassFileItemPayload(InItem))
606   Записывает в OutAssetData значение ClassPayload->GetAssetData()
607   Возвращает true
609 Возвращает false
```

<a id="sym-167195"></a>

## UContentBrowserClassDataSource::Legacy_TryConvertPackagePathToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 612 · function

```
bool UContentBrowserClassDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 612–615

```
614 Возвращает false
```

<a id="sym-167196"></a>

## UContentBrowserClassDataSource::Legacy_TryConvertAssetDataToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 617 · function

```
bool UContentBrowserClassDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

AST с фрагментами · строки 617–623

```
619 Возвращает (InAssetData.AssetClassPath == FTopLevelAssetPath(TEXT("/Script/CoreUObject"), TEXT("Class"))) // Ignore non-class class items
620 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS && TryConvertInternalPathToVirtual(InUseFolderPaths ? InAssetData.PackagePath : InAssetData.ObjectPath, OutPath)
622 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-167197"></a>

## UContentBrowserClassDataSource::IsKnownClassPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 625 · function

```
bool UContentBrowserClassDataSource::IsKnownClassPath(const FName InPackagePath) const
```

AST · строки 625–629

```
627 Объявляет — FNameBuilder PackagePathStr(InPackagePath);
628 Возвращает FStringView(PackagePathStr).StartsWith(TEXT("/Classes_"))
```

<a id="sym-167198"></a>

## UContentBrowserClassDataSource::GetClassPathsForCollections

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 631 · function

```
bool UContentBrowserClassDataSource::GetClassPathsForCollections(TArrayView<const FCollectionRef> InCollections,const bool bIncludeChildCollections,TArray<FTopLevelAssetPath> & OutClassPaths)
```

AST · строки 631–649

```
633 Если (InCollections.Num() > 0)
635   Объявляет — const ECollectionRecursionFlags::Flags CollectionRecursionMode = bIncludeChildCollections ? ECollectionRecursionFlags::SelfAndChildren : ECollectionRecursionFlags::Self;
637   Перебор — for (const FCollectionRef& Collection : InCollections)
639     Если (Collection.Container)
641       Вызывает Collection.Container->GetClassesInCollection(Collection.Name, Collection.Type, OutClassPaths, CollectionRecursionMode)
645   Возвращает true
648 Возвращает false
```

<a id="sym-167199"></a>

## UContentBrowserClassDataSource::CreateClassFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 651 · function

```
FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFolderItem(const FName InFolderPath)
```

AST · строки 651–656

```
653 Объявляет — TSharedPtr<const FNativeClassHierarchyNode> FolderNode = NativeClassHierarchy->FindNode(InFolderPath, ENativeClassHierarchyNodeType::Folder);
655 Возвращает CreateClassFolderItem(InFolderPath, FolderNode)
```

<a id="sym-167200"></a>

## UContentBrowserClassDataSource::CreateClassFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 658 · function

```
FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFolderItem(const FName InFolderPath,const TSharedPtr<const FNativeClassHierarchyNode> & InFolderNode)
```

AST · строки 658–664

```
660 Объявляет — FName VirtualizedPath;
661 Вызывает TryConvertInternalPathToVirtual(InFolderPath, VirtualizedPath)
663 Возвращает ContentBrowserClassData::CreateClassFolderItem(this, VirtualizedPath, InFolderPath, InFolderNode->LoadedFrom.IsSet())
```

<a id="sym-167201"></a>

## UContentBrowserClassDataSource::CreateClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 666 · function

```
FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFileItem(UClass * InClass,FNativeClassHierarchyGetClassPathCache & InCache)
```

AST · строки 666–681

```
668 Вызывает ConditionalCreateNativeClassHierarchy()
670 Объявляет — FName ClassPath;
672 Объявляет — FString ClassPathStr;
673 Объявляет — const bool bValidClassPath = NativeClassHierarchy->GetClassPath(InClass, ClassPathStr, InCache.GameModules);
674 Вызывает checkf(bValidClassPath, TEXT("GetClassPath failed to return a result for '%s'"), *InClass->GetPathName())
675 Записывает в ClassPath значение *ClassPathStr
678 Объявляет — TSharedPtr<const FNativeClassHierarchyNode> ClassNode = NativeClassHierarchy->FindNode(ClassPath, ENativeClassHierarchyNodeType::Class);
680 Возвращает CreateClassFileItem(ClassPath, ClassNode)
```

<a id="sym-167202"></a>

## UContentBrowserClassDataSource::CreateClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 683 · function

```
FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFileItem(const FName InClassPath,const TSharedPtr<const FNativeClassHierarchyNode> & InClassNode)
```

AST · строки 683–689

```
685 Объявляет — FName VirtualizedPath;
686 Вызывает TryConvertInternalPathToVirtual(InClassPath, VirtualizedPath)
688 Возвращает ContentBrowserClassData::CreateClassFileItem(this, VirtualizedPath, InClassPath, InClassNode->Class, InClassNode->LoadedFrom.IsSet())
```

<a id="sym-167203"></a>

## UContentBrowserClassDataSource::GetClassFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 691 · function

```
TSharedPtr<const FContentBrowserClassFolderItemDataPayload> UContentBrowserClassDataSource::GetClassFolderItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserClassData::GetClassFolderItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает ContentBrowserClassData::GetClassFolderItemPayload(this, InItem)
```

<a id="sym-167204"></a>

## UContentBrowserClassDataSource::GetClassFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 696 · function

```
TSharedPtr<const FContentBrowserClassFileItemDataPayload> UContentBrowserClassDataSource::GetClassFileItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserClassData::GetClassFileItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает ContentBrowserClassData::GetClassFileItemPayload(this, InItem)
```

<a id="sym-167205"></a>

## UContentBrowserClassDataSource::PopulateAddNewContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 701 · function

```
void UContentBrowserClassDataSource::PopulateAddNewContextMenu(UToolMenu * InMenu)
```

AST · строки 701–734

```
703 Если (ensure(GUnrealEd) && !GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed())
705   Завершает вызов без значения
708 Объявляет — const UContentBrowserDataMenuContext_AddNewMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_AddNewMenu>();
709 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_AddNewMenu was missing!"))
712 Объявляет — TArray<FName> SelectedClassPaths;
713 Перебор — for (const FName& SelectedPath : ContextObject->SelectedPaths)
715   Объявляет — FName InternalPath;
716   Если (TryConvertVirtualPathToInternal(SelectedPath, InternalPath) && IsKnownClassPath(InternalPath))
718     Вызывает SelectedClassPaths.Add(InternalPath)
723 Объявляет — FNewClassContextMenu::FOnNewClassRequested OnNewClassRequested;
724 Если (SelectedClassPaths.Num() > 0)
726   Записывает в OnNewClassRequested значение FNewClassContextMenu::FOnNewClassRequested::CreateUObject(this, &UContentBrowserClassDataSource::OnNewClassRequested)
729 Вызывает FNewClassContextMenu::MakeContextMenu( InMenu, SelectedClassPaths, OnNewClassRequested )
```

<a id="sym-167206"></a>

## UContentBrowserClassDataSource::OnNewClassRequested

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 736 · function

```
void UContentBrowserClassDataSource::OnNewClassRequested(const FName InSelectedPath)
```

AST · строки 736–752

```
738 Вызывает ConditionalCreateNativeClassHierarchy()
741 Объявляет — FString ExistingFolderPath;
742 Если (!InSelectedPath.IsNone())
744   Вызывает NativeClassHierarchy->GetFileSystemPath(InSelectedPath.ToString(), ExistingFolderPath)
747 Вызывает FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .InitialPath(ExistingFolderPath) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow()) )
```

<a id="sym-167207"></a>

## UContentBrowserClassDataSource::ConditionalCreateNativeClassHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 754 · function

```
void UContentBrowserClassDataSource::ConditionalCreateNativeClassHierarchy()
```

AST · строки 754–765

```
756 Если (!NativeClassHierarchy)
758   Записывает в NativeClassHierarchy значение MakeShared<FNativeClassHierarchy>()
760   Вызывает NativeClassHierarchy->OnClassesAdded().AddUObject(this, &UContentBrowserClassDataSource::OnClassesAdded)
761   Вызывает NativeClassHierarchy->OnClassesRemoved().AddUObject(this, &UContentBrowserClassDataSource::OnClassesRemoved)
762   Вызывает NativeClassHierarchy->OnFoldersAdded().AddUObject(this, &UContentBrowserClassDataSource::OnFoldersAdded)
763   Вызывает NativeClassHierarchy->OnFoldersRemoved().AddUObject(this, &UContentBrowserClassDataSource::OnFoldersRemoved)
```

<a id="sym-167208"></a>

## UContentBrowserClassDataSource::OnFoldersAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 767 · function

```
void UContentBrowserClassDataSource::OnFoldersAdded(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InFolders)
```

AST · строки 767–776

```
769 Вызывает NativeClassHierarchyGetClassPathCache.Reset()
770 Вызывает SetVirtualPathTreeNeedsRebuild()
772 Перебор — for (const TSharedRef<const FNativeClassHierarchyNode>& Folder : InFolders)
774   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateClassFolderItem(*Folder->EntryPath, Folder)))
```

<a id="sym-167209"></a>

## UContentBrowserClassDataSource::OnFoldersRemoved

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 778 · function

```
void UContentBrowserClassDataSource::OnFoldersRemoved(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InFolders)
```

AST · строки 778–787

```
780 Вызывает NativeClassHierarchyGetClassPathCache.Reset()
781 Вызывает SetVirtualPathTreeNeedsRebuild()
783 Перебор — for (const TSharedRef<const FNativeClassHierarchyNode>& Folder : InFolders)
785   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(CreateClassFolderItem(*Folder->EntryPath, Folder)))
```

<a id="sym-167210"></a>

## UContentBrowserClassDataSource::OnClassesAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 789 · function

```
void UContentBrowserClassDataSource::OnClassesAdded(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InClasses)
```

AST · строки 789–795

```
791 Перебор — for (const TSharedRef<const FNativeClassHierarchyNode>& Class : InClasses)
793   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateClassFileItem(*Class->EntryPath, Class)))
```

<a id="sym-167211"></a>

## UContentBrowserClassDataSource::OnClassesRemoved

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSource.cpp, строка 797 · function

```
void UContentBrowserClassDataSource::OnClassesRemoved(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InClasses)
```

AST · строки 797–803

```
799 Перебор — for (const TSharedRef<const FNativeClassHierarchyNode>& Class : InClasses)
801   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(CreateClassFileItem(*Class->EntryPath, Class)))
```

<a id="sym-167212"></a>

## FContentBrowserClassDataSourceModule::StartupModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSourceModule.cpp, строка 10 · function

```
void FContentBrowserClassDataSourceModule::StartupModule()
```

AST · строки 10–14

```
12 Вызывает ClassDataSource.Reset(NewObject<UContentBrowserClassDataSource>(GetTransientPackage(), "ClassData"))
13 Вызывает ClassDataSource->Initialize()
```

<a id="sym-167213"></a>

## FContentBrowserClassDataSourceModule::ShutdownModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSourceModule.cpp, строка 16 · function

```
void FContentBrowserClassDataSourceModule::ShutdownModule()
```

Передаёт управление ClassDataSource.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ClassDataSource.Reset()
```

<a id="sym-167214"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/ContentBrowserClassDataSourceModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FContentBrowserClassDataSourceModule,ContentBrowserClassDataSource)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-167215"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNativeClassHierarchy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-167216"></a>

## FNativeClassHierarchyNode::MakeFolderEntry

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 21 · function

```
TSharedRef<FNativeClassHierarchyNode> FNativeClassHierarchyNode::MakeFolderEntry(FName InEntryName,FString InEntryPath,TOptional<EPluginLoadedFrom> LoadedFrom)
```

AST · строки 21–30

```
23 Объявляет — TSharedRef<FNativeClassHierarchyNode> NewEntry = MakeShareable(new FNativeClassHierarchyNode());
24 Записывает в NewEntry->Type значение ENativeClassHierarchyNodeType::Folder
25 Записывает в NewEntry->Class значение nullptr
26 Записывает в NewEntry->EntryName значение InEntryName
27 Записывает в NewEntry->EntryPath значение MoveTemp(InEntryPath)
28 Записывает в NewEntry->LoadedFrom значение LoadedFrom
29 Возвращает NewEntry
```

<a id="sym-167217"></a>

## FNativeClassHierarchyNode::MakeClassEntry

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 32 · function

```
TSharedRef<FNativeClassHierarchyNode> FNativeClassHierarchyNode::MakeClassEntry(UClass * InClass,FName InClassModuleName,FString InClassModuleRelativePath,FString InEntryPath,TOptional<EPluginLoadedFrom> LoadedFrom)
```

AST · строки 32–43

```
34 Объявляет — TSharedRef<FNativeClassHierarchyNode> NewEntry = MakeShareable(new FNativeClassHierarchyNode());
35 Записывает в NewEntry->Type значение ENativeClassHierarchyNodeType::Class
36 Записывает в NewEntry->Class значение InClass
37 Записывает в NewEntry->ClassModuleName значение MoveTemp(InClassModuleName)
38 Записывает в NewEntry->ClassModuleRelativePath значение MoveTemp(InClassModuleRelativePath)
39 Записывает в NewEntry->EntryName значение InClass->GetFName()
40 Записывает в NewEntry->EntryPath значение MoveTemp(InEntryPath)
41 Записывает в NewEntry->LoadedFrom значение LoadedFrom
42 Возвращает NewEntry
```

<a id="sym-167218"></a>

## FNativeClassHierarchyNode::AddChild

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 45 · function

```
void FNativeClassHierarchyNode::AddChild(TSharedRef<FNativeClassHierarchyNode> ChildEntry)
```

AST · строки 45–49

```
47 Вызывает check(Type == ENativeClassHierarchyNodeType::Folder)
48 Вызывает Children.Add(FNativeClassHierarchyNodeKey(ChildEntry->EntryName, ChildEntry->Type), MoveTemp(ChildEntry))
```

<a id="sym-167219"></a>

## FNativeClassHierarchy::FNativeClassHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 51 · function

```
FNativeClassHierarchy::FNativeClassHierarchy()
```

AST · строки 51–61

```
53 Вызывает PopulateHierarchy()
56 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FNativeClassHierarchy::OnModulesChanged)
59 Вызывает FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.AddRaw(this, &FNativeClassHierarchy::OnReloadReinstancingComplete)
60 Вызывает FCoreUObjectDelegates::ReloadAddedClassesDelegate.AddRaw(this, &FNativeClassHierarchy::OnReloadClassesAdded)
```

<a id="sym-167220"></a>

## FNativeClassHierarchy::~FNativeClassHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 63 · function

```
FNativeClassHierarchy::~FNativeClassHierarchy()
```

AST · строки 63–69

```
65 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
67 Вызывает FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.RemoveAll(this)
68 Вызывает FCoreUObjectDelegates::ReloadAddedClassesDelegate.RemoveAll(this)
```

<a id="sym-167221"></a>

## FNativeClassHierarchy::FindNode

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 71 · function

```
TSharedPtr<const FNativeClassHierarchyNode> FNativeClassHierarchy::FindNode(const FName InClassPath,const ENativeClassHierarchyNodeType InType) const
```

AST · строки 71–85

```
73 Объявляет — TArray<TSharedRef<FNativeClassHierarchyNode>, TInlineAllocator<4>> NodesFound;
74 Вызывает GatherMatchingNodesForPaths(TArrayView<const FName>(&InClassPath, 1), NodesFound, InType)
76 Перебор — for(const auto& NodeFound : NodesFound)
78   Если (NodeFound->Type == InType)
80     Возвращает NodeFound
84 Возвращает nullptr
```

<a id="sym-167222"></a>

## FNativeClassHierarchy::RootNodePassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 87 · function

```
bool FNativeClassHierarchy::RootNodePassesFilter(const FName InRootName,const TSharedPtr<const FNativeClassHierarchyNode> & InRootNode,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

AST · строки 87–96

```
89 Объявляет — static const FName EngineRootNodeName = "Classes_Engine";
90 Объявляет — static const FName GameRootNodeName = "Classes_Game";
92 Возвращает (InRootName == GameRootNodeName) || // Always include game classes (InRootName == EngineRootNodeName && bIncludeEngineClasses) || // Only include engine classes if we were asked for them (bIncludePluginClasses && InRootNode->LoadedFrom == EPluginLoadedFrom::Project) || // Only include Game plugin classes if we were asked for them (bIncludePluginClasses && bIncludeEngineClasses && InRootNode->LoadedFrom == EPluginLoadedFrom::Engine)
```

<a id="sym-167223"></a>

## FNativeClassHierarchy::RootNodePassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 98 · function

```
bool FNativeClassHierarchy::RootNodePassesFilter(const FName InRootName,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

AST · строки 98–106

```
100 Если (const TSharedPtr<FNativeClassHierarchyNode>* Found = RootNodes.Find(InRootName))
102   Возвращает RootNodePassesFilter(InRootName, *Found, bIncludeEngineClasses, bIncludePluginClasses)
105 Возвращает false
```

<a id="sym-167224"></a>

## FNativeClassHierarchy::HasClasses

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 108 · function

```
bool FNativeClassHierarchy::HasClasses(const FName InClassPath,const bool bRecursive) const
```

AST · строки 108–122

```
110 Объявляет — TArray<TSharedRef<FNativeClassHierarchyNode>, TInlineAllocator<4>> NodesToSearch;
111 Вызывает GatherMatchingNodesForPaths(TArrayView<const FName>(&InClassPath, 1), NodesToSearch)
113 Перебор — for(const auto& NodeToSearch : NodesToSearch)
115   Если (HasClassesRecursive(NodeToSearch, bRecursive))
117     Возвращает true
121 Возвращает false
```

<a id="sym-167225"></a>

## FNativeClassHierarchy::HasFolders

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 124 · function

```
bool FNativeClassHierarchy::HasFolders(const FName InClassPath,const bool bRecursive) const
```

AST · строки 124–138

```
126 Объявляет — TArray<TSharedRef<FNativeClassHierarchyNode>, TInlineAllocator<4>> NodesToSearch;
127 Вызывает GatherMatchingNodesForPaths(TArrayView<const FName>(&InClassPath, 1), NodesToSearch)
129 Перебор — for(const auto& NodeToSearch : NodesToSearch)
131   Если (HasFoldersRecursive(NodeToSearch, bRecursive))
133     Возвращает true
137 Возвращает false
```

<a id="sym-167226"></a>

## FNativeClassHierarchy::GetMatchingClasses

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 140 · function

```
void FNativeClassHierarchy::GetMatchingClasses(const FNativeClassHierarchyFilter & Filter,TArray<UClass * > & OutClasses) const
```

AST · строки 140–149

```
142 Объявляет — TArray<TSharedRef<FNativeClassHierarchyNode>, TInlineAllocator<4>> NodesToSearch;
143 Вызывает GatherMatchingNodesForPaths(Filter.ClassPaths, NodesToSearch)
145 Перебор — for(const auto& NodeToSearch : NodesToSearch)
147   Вызывает GetClassesRecursive(NodeToSearch, OutClasses, Filter.bRecursivePaths)
```

<a id="sym-167227"></a>

## FNativeClassHierarchy::GetMatchingFolders

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 151 · function

```
void FNativeClassHierarchy::GetMatchingFolders(const FNativeClassHierarchyFilter & Filter,TArray<FString> & OutFolders) const
```

AST · строки 151–160

```
153 Объявляет — TArray<TSharedRef<FNativeClassHierarchyNode>, TInlineAllocator<4>> NodesToSearch;
154 Вызывает GatherMatchingNodesForPaths(Filter.ClassPaths, NodesToSearch)
156 Перебор — for(const auto& NodeToSearch : NodesToSearch)
158   Вызывает GetFoldersRecursive(NodeToSearch, OutFolders, Filter.bRecursivePaths)
```

<a id="sym-167228"></a>

## FNativeClassHierarchy::GetClassRoots

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 162 · function

```
void FNativeClassHierarchy::GetClassRoots(TArray<FName> & OutClassRoots,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

AST · строки 162–180

```
164 Объявляет — static const FName EngineRootNodeName = "Classes_Engine";
165 Объявляет — static const FName GameRootNodeName = "Classes_Game";
167 Перебор — for(const auto& RootNode : RootNodes)
169   Объявляет — bool bRootNodePassesFilter = (RootNode.Key == GameRootNodeName) || // Always include game classes (RootNode.Key == EngineRootNodeName && bIncludeEngineClasses) || // Only include engine classes if we were asked for them (bIncludePluginClasses && RootNode.Value->LoadedFrom == EPluginLoadedFrom::Project) || // Only include Game plugin classes if we were asked for them (bIncludePluginClasses && bIncludeEngineClasses && RootNode.Value->LoadedFrom == EPluginLoadedFrom::Engine);
175   Если (bRootNodePassesFilter)
177     Вызывает OutClassRoots.Add(*RootNode.Value->EntryPath)
```

<a id="sym-167229"></a>

## FNativeClassHierarchy::GetClassFolders

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 182 · function

```
void FNativeClassHierarchy::GetClassFolders(TArray<FName> & OutClassRoots,TArray<FString> & OutClassFolders,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

AST · строки 182–201

```
184 Объявляет — static const FName EngineRootNodeName = "Classes_Engine";
185 Объявляет — static const FName GameRootNodeName = "Classes_Game";
187 Перебор — for(const auto& RootNode : RootNodes)
189   Объявляет — bool bRootNodePassesFilter = (RootNode.Key == GameRootNodeName) || // Always include game classes (RootNode.Key == EngineRootNodeName && bIncludeEngineClasses) || // Only include engine classes if we were asked for them (bIncludePluginClasses && RootNode.Value->LoadedFrom == EPluginLoadedFrom::Project) || // Only include Game plugin classes if we were asked for them (bIncludePluginClasses && bIncludeEngineClasses && RootNode.Value->LoadedFrom == EPluginLoadedFrom::Engine);
195   Если (bRootNodePassesFilter)
197     Вызывает OutClassRoots.Add(*RootNode.Value->EntryPath)
198     Вызывает GetFoldersRecursive(RootNode.Value.ToSharedRef(), OutClassFolders)
```

<a id="sym-167230"></a>

## FNativeClassHierarchy::HasClassesRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 203 · function

```
bool FNativeClassHierarchy::HasClassesRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,const bool bRecurse)
```

AST · строки 203–219

```
205 Перебор — for(const auto& ChildNode : HierarchyNode->Children)
207   Если (ChildNode.Value->Type == ENativeClassHierarchyNodeType::Class)
209     Возвращает true
212   Если (bRecurse && HasClassesRecursive(ChildNode.Value.ToSharedRef()))
214     Возвращает true
218 Возвращает false
```

<a id="sym-167231"></a>

## FNativeClassHierarchy::HasFoldersRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 221 · function

```
bool FNativeClassHierarchy::HasFoldersRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,const bool bRecurse)
```

AST · строки 221–237

```
223 Перебор — for(const auto& ChildNode : HierarchyNode->Children)
225   Если (ChildNode.Value->Type == ENativeClassHierarchyNodeType::Folder)
227     Возвращает true
230   Если (bRecurse && HasFoldersRecursive(ChildNode.Value.ToSharedRef()))
232     Возвращает true
236 Возвращает false
```

<a id="sym-167232"></a>

## FNativeClassHierarchy::GetClassesRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 239 · function

```
void FNativeClassHierarchy::GetClassesRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,TArray<UClass * > & OutClasses,const bool bRecurse)
```

AST · строки 239–253

```
241 Перебор — for(const auto& ChildNode : HierarchyNode->Children)
243   Если (ChildNode.Value->Type == ENativeClassHierarchyNodeType::Class)
245     Вызывает OutClasses.Add(ChildNode.Value->Class)
248   Если (bRecurse)
250     Вызывает GetClassesRecursive(ChildNode.Value.ToSharedRef(), OutClasses)
```

<a id="sym-167233"></a>

## FNativeClassHierarchy::GetFoldersRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 255 · function

```
void FNativeClassHierarchy::GetFoldersRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,TArray<FString> & OutFolders,const bool bRecurse)
```

AST · строки 255–269

```
257 Перебор — for(const auto& ChildNode : HierarchyNode->Children)
259   Если (ChildNode.Value->Type == ENativeClassHierarchyNodeType::Folder)
261     Вызывает OutFolders.Add(ChildNode.Value->EntryPath)
264   Если (bRecurse)
266     Вызывает GetFoldersRecursive(ChildNode.Value.ToSharedRef(), OutFolders)
```

<a id="sym-167234"></a>

## FNativeClassHierarchy::GatherMatchingNodesForPaths

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 271 · function

```
void FNativeClassHierarchy::GatherMatchingNodesForPaths(const TArrayView<const FName> & InClassPaths,TArray<TSharedRef<FNativeClassHierarchyNode>,TInlineAllocator<4>> & OutMatchingNodes,const ENativeClassHierarchyNodeType InType) const
```

AST · строки 271–319

```
273 Если (InClassPaths.Num() == 0)
276   Вызывает OutMatchingNodes.Reserve(RootNodes.Num())
277   Перебор — for(const auto& RootNode : RootNodes)
279     Вызывает OutMatchingNodes.Add(RootNode.Value.ToSharedRef())
282 Иначе
284   Перебор — for(const FName& ClassPath : InClassPaths)
286     Объявляет — TSharedPtr<FNativeClassHierarchyNode> CurrentNode;
288     Объявляет — TArray<FString> ClassPathParts;
289     Вызывает ClassPath.ToString().ParseIntoArray(ClassPathParts, TEXT("/"), true)
290     Перебор — for(const FString& ClassPathPart : ClassPathParts)
293       Объявляет — const FName ClassPathPartName = *ClassPathPart;
296       Если (InType == ENativeClassHierarchyNodeType::Class && &ClassPathPart == &ClassPathParts.Last())
299         Записывает в CurrentNode значение (CurrentNode.IsValid()) ? CurrentNode->Children.FindRef(FNativeClassHierarchyNodeKey(ClassPathPartName, ENativeClassHierarchyNodeType::Class)) : RootNodes.FindRef(ClassPathPartName)
301       Иначе
303         Записывает в CurrentNode значение (CurrentNode.IsValid()) ? CurrentNode->Children.FindRef(FNativeClassHierarchyNodeKey(ClassPathPartName, ENativeClassHierarchyNodeType::Folder)) : RootNodes.FindRef(ClassPathPartName)
307       Если (!CurrentNode.IsValid())
309         Выходит из ближайшего цикла или switch — break;
313     Если (CurrentNode.IsValid())
315       Вызывает OutMatchingNodes.Add(CurrentNode.ToSharedRef())
```

<a id="sym-167235"></a>

## FNativeClassHierarchy::PopulateHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 321 · function

```
void FNativeClassHierarchy::PopulateHierarchy()
```

AST · строки 321–349

```
323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNativeClassHierarchy::PopulateHierarchy)
325 Объявляет — double StartTime = FPlatformTime::Seconds();
327 Объявляет — FClassChanges ClassChanges;
329 Вызывает RootNodes.Empty()
331 Объявляет — TSet<FName> GameModules = GetGameModules();
333 Цикл — for(TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
335   Объявляет — UClass* const CurrentClass = *ClassIt;
336   Вызывает AddClass(CurrentClass, GameModules, ClassChanges)
339 Вызывает UE_LOGF(LogNativeClassHierarchy, Verbose, "Native class hierarchy populated in %0.4f seconds. Added %d classes and %d folders.", FPlatformTime::Seconds() - StartTime, ClassChanges.ClassesModified.Num(), ClassChanges.FoldersModified.Num())
341 Если (!ClassChanges.FoldersModified.IsEmpty())
343   Вызывает FoldersAddedDelegate.Broadcast(ClassChanges.FoldersModified)
345 Если (!ClassChanges.ClassesModified.IsEmpty())
347   Вызывает ClassesAddedDelegate.Broadcast(ClassChanges.ClassesModified)
```

<a id="sym-167236"></a>

## FNativeClassHierarchy::AddClassesForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 351 · function

```
void FNativeClassHierarchy::AddClassesForModule(const FName & InModuleName)
```

AST · строки 351–390

```
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNativeClassHierarchy::AddClassesForModule)
355 Объявляет — double StartTime = FPlatformTime::Seconds();
356 Объявляет — FClassChanges ClassChanges;
359 Объявляет — UPackage* const ClassPackage = FindPackage(nullptr, *(FString("/Script/") + InModuleName.ToString()));
360 Если (!ClassPackage)
362   Завершает вызов без значения
365 Объявляет — TSet<FName> GameModules = GetGameModules();
367 Объявляет — TArray<UObject*> PackageObjects;
368 Вызывает GetObjectsWithOuter(ClassPackage, PackageObjects, EGetObjectsFlags::None)
369 Вызывает ClassChanges.ClassesModified.Reserve(PackageObjects.Num())
371 Перебор — for(UObject* Object : PackageObjects)
373   Объявляет — UClass* const CurrentClass = Cast<UClass>(Object);
374   Если (CurrentClass)
376     Вызывает AddClass(CurrentClass, GameModules, ClassChanges)
380 Вызывает UE_LOGF(LogNativeClassHierarchy, Verbose, "Native class hierarchy updated for '%ls' in %0.4f seconds. Added %d classes and %d folders.", *InModuleName.ToString(), FPlatformTime::Seconds() - StartTime, ClassChanges.ClassesModified.Num(), ClassChanges.FoldersModified.Num())
382 Если (!ClassChanges.FoldersModified.IsEmpty())
384   Вызывает FoldersAddedDelegate.Broadcast(ClassChanges.FoldersModified)
386 Если (!ClassChanges.ClassesModified.IsEmpty())
388   Вызывает ClassesAddedDelegate.Broadcast(ClassChanges.ClassesModified)
```

<a id="sym-167237"></a>

## FNativeClassHierarchy::RemoveClassesForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 392 · function

```
void FNativeClassHierarchy::RemoveClassesForModule(const FName & InModuleName)
```

AST · строки 392–431

```
394 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNativeClassHierarchy::RemoveClassesForModule)
397 Перебор — for(const auto& RootNode : RootNodes)
399   Объявляет — TSharedPtr<FNativeClassHierarchyNode> ModuleNode = RootNode.Value->Children.FindRef(FNativeClassHierarchyNodeKey(InModuleName, ENativeClassHierarchyNodeType::Folder));
400   Если (ModuleNode.IsValid())
402     Объявляет — FClassChanges ClassChanges;
405     Если (RootNode.Value->Children.Num() == 1)
407       Вызывает PopulateClassChanges(RootNode.Value, ClassChanges)
408       Вызывает RootNodes.Remove(RootNode.Key)
410     Иначе
413       Объявляет — TSharedPtr<FNativeClassHierarchyNode> RemovedNode;
414       Вызывает RootNode.Value->Children.RemoveAndCopyValue(FNativeClassHierarchyNodeKey(InModuleName, ENativeClassHierarchyNodeType::Folder), RemovedNode)
415       Вызывает PopulateClassChanges(RemovedNode, ClassChanges)
418     Если (!ClassChanges.ClassesModified.IsEmpty())
420       Вызывает ClassesRemovedDelegate.Broadcast(ClassChanges.ClassesModified)
422     Если (!ClassChanges.FoldersModified.IsEmpty())
424       Вызывает FoldersRemovedDelegate.Broadcast(ClassChanges.FoldersModified)
428     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167238"></a>

## FNativeClassHierarchy::AddClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 433 · function

```
void FNativeClassHierarchy::AddClass(UClass * InClass,const TSet<FName> & InGameModules,FClassChanges & ClassChanges)
```

AST · строки 433–491

```
436 Если (InClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists) || FKismetEditorUtilities::IsClassABlueprintSkeleton(InClass))
438   Завершает вызов без значения
441 Объявляет — const FName ClassModuleName = GetClassModuleName(InClass);
442 Если (ClassModuleName.IsNone())
444   Завершает вызов без значения
447 Объявляет — static const FName ModuleRelativePathMetaDataKey = "ModuleRelativePath";
448 Объявляет — const FString& ClassModuleRelativeIncludePath = InClass->GetMetaData(ModuleRelativePathMetaDataKey);
449 Если (ClassModuleRelativeIncludePath.IsEmpty())
451   Завершает вызов без значения
455 Объявляет — TOptional<EPluginLoadedFrom> WhereLoadedFrom;
456 Объявляет — const FName RootNodeName = GetClassPathRootForModule(ClassModuleName, InGameModules, WhereLoadedFrom);
459 Объявляет — const FString ClassModuleRelativePath = ClassModuleRelativeIncludePath.Left(ClassModuleRelativeIncludePath.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd));
460 Объявляет — const FString ClassHierarchyPath = ClassModuleName.ToString() + TEXT("/") + ClassModuleRelativePath;
463 Объявляет — TSharedPtr<FNativeClassHierarchyNode>& RootNode = RootNodes.FindOrAdd(RootNodeName);
464 Если (!RootNode.IsValid())
466   Записывает в RootNode значение FNativeClassHierarchyNode::MakeFolderEntry(RootNodeName, TEXT("/") + RootNodeName.ToString(), WhereLoadedFrom)
467   Записывает в RootNode->LoadedFrom значение WhereLoadedFrom
468   Вызывает ClassChanges.FoldersModified.Add(RootNode.ToSharedRef())
472 Объявляет — TArray<FString> HierarchyPathParts;
473 Вызывает ClassHierarchyPath.ParseIntoArray(HierarchyPathParts, TEXT("/"), true)
474 Объявляет — TSharedPtr<FNativeClassHierarchyNode> CurrentNode = RootNode;
475 Перебор — for(const FString& HierarchyPathPart : HierarchyPathParts)
477   Объявляет — const FName HierarchyPathPartName = *HierarchyPathPart;
478   Объявляет — TSharedPtr<FNativeClassHierarchyNode>& ChildNode = CurrentNode->Children.FindOrAdd(FNativeClassHierarchyNodeKey(HierarchyPathPartName, ENativeClassHierarchyNodeType::Folder));
479   Если (!ChildNode.IsValid())
481     Записывает в ChildNode значение FNativeClassHierarchyNode::MakeFolderEntry(HierarchyPathPartName, CurrentNode->EntryPath + TEXT("/") + HierarchyPathPart, WhereLoadedFrom)
482     Вызывает ClassChanges.FoldersModified.Add(ChildNode.ToSharedRef())
484   Записывает в CurrentNode значение ChildNode
488 Объявляет — TSharedRef<FNativeClassHierarchyNode> ClassNode = FNativeClassHierarchyNode::MakeClassEntry(InClass, ClassModuleName, ClassModuleRelativePath, CurrentNode->EntryPath + TEXT("/") + InClass->GetName(), WhereLoadedFrom);
489 Вызывает ClassChanges.ClassesModified.Add(ClassNode)
490 Вызывает CurrentNode->AddChild(MoveTemp(ClassNode))
```

<a id="sym-167239"></a>

## FNativeClassHierarchy::RemoveClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 493 · function

```
void FNativeClassHierarchy::RemoveClass(UClass * InClass,TSet<FName> & InGameModules,FClassChanges & ClassChanges)
```

AST · строки 493–570

```
495 Объявляет — FString OutClassPath;
496 Объявляет — constexpr bool bIncludeClass = false;
497 Если (!GetClassPath(InClass, OutClassPath, InGameModules, bIncludeClass))
499   Завершает вызов без значения
503 Объявляет — TArray<TSharedRef<FNativeClassHierarchyNode>, TInlineAllocator<10>> FoldersVisited;
504 Объявляет — bool bHasProcessRootNodes = false;
506 Объявляет — auto Visitor = [&FoldersVisited, &bHasProcessRootNodes, this](FStringView Token) { if (!bHasProcessRootNodes) { if (TSharedPtr<FNativeClassHierarchyNode>* NodePtr = RootNodes.Find(FName(Token))) { FoldersVisited.Add(NodePtr->ToSharedRef()); } bHasProcessRootNodes = true; } else if (!FoldersVisited.IsEmpty()) { if (TSharedPtr<FNativeClassHierarchyNode>* NodePtr = FoldersVisited.Last()->Children.Find(FNativeClassHierarchyNodeKey(FName(Token), ENativeClassHierarchyNodeType::Folder))) { FoldersVisited.Add(NodePtr->ToSharedRef()); } } };
527 Вызывает UE::String::ParseTokens(FStringView(OutClassPath), TEXT('/'), TFunctionRef<void (FStringView)>(Visitor))
529 Если (!FoldersVisited.IsEmpty())
531   Объявляет — TSharedPtr<FNativeClassHierarchyNode> RemovedClass;
532   Объявляет — bool bHasRemovedNode = false;
534   Записывает в bHasRemovedNode значение FoldersVisited.Last()->Children.RemoveAndCopyValue(FNativeClassHierarchyNodeKey(InClass->GetFName(), ENativeClassHierarchyNodeType::Class), RemovedClass)
535   Вызывает ClassChanges.ClassesModified.Add(RemovedClass.ToSharedRef())
537   Если (bHasRemovedNode)
539     Цикл — for (int Index = FoldersVisited.Num() - 2; Index >= 0; --Index)
541       Объявляет — const TSharedRef<FNativeClassHierarchyNode> ToRemoveIfEmpty = FoldersVisited[Index + 1];
542       Если (ToRemoveIfEmpty->Children.IsEmpty())
544         Вызывает ClassChanges.FoldersModified.Add(ToRemoveIfEmpty)
545         Вызывает FoldersVisited[Index]->Children.Remove(FNativeClassHierarchyNodeKey(ToRemoveIfEmpty->EntryName, ENativeClassHierarchyNodeType::Folder))
547       Иначе
549         Записывает в bHasRemovedNode значение false
552       Если (!bHasRemovedNode)
554         Выходит из ближайшего цикла или switch — break;
559     Если (bHasRemovedNode)
561       Объявляет — const TSharedRef<FNativeClassHierarchyNode>& ToRemoveIfEmpty = FoldersVisited[0];
562       Если (ToRemoveIfEmpty->Children.IsEmpty())
564         Вызывает ClassChanges.FoldersModified.Add(ToRemoveIfEmpty)
565         Вызывает RootNodes.Remove(ToRemoveIfEmpty->EntryName)
```

<a id="sym-167240"></a>

## FNativeClassHierarchy::RemoveClass::__anon1735c70f0102

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 507 · function

```
FNativeClassHierarchy::RemoveClass::__anon1735c70f0102(FStringView Token)
```

Лямбда AST · строки 507–525

```
506 Захват лямбды — [&FoldersVisited, &bHasProcessRootNodes, this]
508 Если (!bHasProcessRootNodes)
510   Если (TSharedPtr<FNativeClassHierarchyNode>* NodePtr = RootNodes.Find(FName(Token)))
512     Вызывает FoldersVisited.Add(NodePtr->ToSharedRef())
515   Записывает в bHasProcessRootNodes значение true
517 Иначе
517   Если (!FoldersVisited.IsEmpty())
519     Если (TSharedPtr<FNativeClassHierarchyNode>* NodePtr = FoldersVisited.Last()->Children.Find(FNativeClassHierarchyNodeKey(FName(Token), ENativeClassHierarchyNodeType::Folder)))
521       Вызывает FoldersVisited.Add(NodePtr->ToSharedRef())
```

<a id="sym-167241"></a>

## FNativeClassHierarchy::GetFileSystemPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 572 · function

```
bool FNativeClassHierarchy::GetFileSystemPath(const FString & InClassPath,FString & OutFileSystemPath) const
```

AST · строки 572–609

```
575 Объявляет — TArray<FString> ClassPathParts;
576 Вызывает InClassPath.ParseIntoArray(ClassPathParts, TEXT("/"), true)
579 Если (ClassPathParts.Num() < 2)
581   Возвращает false
585 Объявляет — TSharedPtr<FNativeClassHierarchyNode> RootNode = RootNodes.FindRef(*ClassPathParts[0]);
586 Если (!RootNode.IsValid())
588   Возвращает false
592 Объявляет — TSharedPtr<FNativeClassHierarchyNode> ModuleNode = RootNode->Children.FindRef(FNativeClassHierarchyNodeKey(*ClassPathParts[1], ENativeClassHierarchyNodeType::Folder));
593 Если (!ModuleNode.IsValid())
595   Возвращает false
599 Если (FSourceCodeNavigation::FindModulePath(ClassPathParts[1], OutFileSystemPath))
601   Цикл — for(int32 PathPartIndex = 2; PathPartIndex < ClassPathParts.Num(); ++PathPartIndex)
603     Обновляет OutFileSystemPath операцией /= с ClassPathParts[PathPartIndex]
605   Возвращает true
608 Возвращает false
```

<a id="sym-167242"></a>

## FNativeClassHierarchy::GetClassPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 611 · function

```
bool FNativeClassHierarchy::GetClassPath(const UClass * InClass,FString & OutClassPath,TSet<FName> & InGameModuleCache,const bool bIncludeClassName) const
```

AST · строки 611–650

```
613 Объявляет — const FName ClassModuleName = GetClassModuleName(InClass);
614 Если (ClassModuleName.IsNone())
616   Возвращает false
619 Объявляет — static const FName ModuleRelativePathMetaDataKey = "ModuleRelativePath";
620 Объявляет — const FString& ClassModuleRelativeIncludePath = InClass->GetMetaData(ModuleRelativePathMetaDataKey);
621 Если (ClassModuleRelativeIncludePath.IsEmpty())
623   Возвращает false
626 Если (InGameModuleCache.Num() == 0)
628   Записывает в InGameModuleCache значение GetGameModules()
632 Объявляет — TOptional<EPluginLoadedFrom> WhereLoadedFrom;
633 Объявляет — const FName RootNodeName = GetClassPathRootForModule(ClassModuleName, InGameModuleCache, WhereLoadedFrom);
636 Объявляет — const FString ClassModuleRelativePath = ClassModuleRelativeIncludePath.Left(ClassModuleRelativeIncludePath.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd));
637 Записывает в OutClassPath значение FString(TEXT("/")) + RootNodeName.ToString() + TEXT("/") + ClassModuleName.ToString()
639 Если (!ClassModuleRelativePath.IsEmpty())
641   Обновляет OutClassPath операцией += с TEXT("/") + ClassModuleRelativePath
644 Если (bIncludeClassName)
646   Обновляет OutClassPath операцией += с TEXT("/") + InClass->GetName()
649 Возвращает true
```

<a id="sym-167243"></a>

## FNativeClassHierarchy::GetFolderPathForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 652 · function

```
FName FNativeClassHierarchy::GetFolderPathForModule(FName InModuleName,TSet<FName> & InGameModuleCache) const
```

AST · строки 652–669

```
654 Если (InGameModuleCache.Num() == 0)
656   Записывает в InGameModuleCache значение GetGameModules()
659 Объявляет — TOptional<EPluginLoadedFrom> WhereLoadedFrom;
660 Объявляет — const FName RootNodeName = GetClassPathRootForModule(InModuleName, InGameModuleCache, WhereLoadedFrom);
662 Объявляет — FNameBuilder FolderPath;
663 Вызывает FolderPath.AppendChar(TEXT('/'))
664 Вызывает RootNodeName.AppendString(FolderPath)
665 Вызывает FolderPath.AppendChar(TEXT('/'))
666 Вызывает InModuleName.AppendString(FolderPath)
668 Возвращает FName(FolderPath)
```

<a id="sym-167244"></a>

## FNativeClassHierarchy::OnModulesChanged

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 671 · function

```
void FNativeClassHierarchy::OnModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

AST · строки 671–686

```
673 Выбор ветви — switch(InModuleChangeReason)
675   Ветка EModuleChangeReason::ModuleLoaded
676     Вызывает AddClassesForModule(InModuleName)
677     Выходит из ближайшего цикла или switch — break;
679   Ветка EModuleChangeReason::ModuleUnloaded
680     Вызывает RemoveClassesForModule(InModuleName)
681     Выходит из ближайшего цикла или switch — break;
683   Ветка default
684     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167245"></a>

## FNativeClassHierarchy::OnReloadReinstancingComplete

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 688 · function

```
void FNativeClassHierarchy::OnReloadReinstancingComplete()
```

AST · строки 688–749

```
690 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNativeClassHierarchy::OnReloadReinstancingComplete)
692 Если (IReload* ActiveReload = GetActiveReloadInterface())
694   Объявляет — const TMap<UClass*, UClass*>& ReinstancedClasses = ActiveReload->GetReinstancedClasses();
695   Объявляет — const TArray<UClass*>& NewClasses = ActiveReload->GetNewClasses();
696   Если (!ReinstancedClasses.IsEmpty() || !NewClasses.IsEmpty())
698     Объявляет — FClassChanges ClassChanges;
700     Объявляет — TSet<FName> GameModules = GetGameModules();
703     Перебор — for (UClass* NewClass : NewClasses)
705       Вызывает AddClass(NewClass, GameModules, ClassChanges)
709     Перебор — for (const TPair<UClass*, UClass*>& OldAndNew : ReinstancedClasses)
711       Если (OldAndNew.Value)
714         Вызывает AddClass(OldAndNew.Value, GameModules, ClassChanges)
718     Если (!ClassChanges.FoldersModified.IsEmpty())
720       Вызывает FoldersAddedDelegate.Broadcast(ClassChanges.FoldersModified)
722     Если (!ClassChanges.ClassesModified.IsEmpty())
724       Вызывает ClassesAddedDelegate.Broadcast(ClassChanges.ClassesModified)
728     Вызывает ClassChanges.Reset()
731     Перебор — for (const TPair<UClass*, UClass*>& OldAndNew : ReinstancedClasses)
733       Если (OldAndNew.Key && !OldAndNew.Value)
735         Вызывает RemoveClass(OldAndNew.Key, GameModules, ClassChanges)
739     Если (!ClassChanges.ClassesModified.IsEmpty())
741       Вызывает ClassesRemovedDelegate.Broadcast(ClassChanges.ClassesModified)
743     Если (!ClassChanges.FoldersModified.IsEmpty())
745       Вызывает FoldersRemovedDelegate.Broadcast(ClassChanges.FoldersModified)
```

<a id="sym-167246"></a>

## FNativeClassHierarchy::OnReloadClassesAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 751 · function

```
void FNativeClassHierarchy::OnReloadClassesAdded(const TArray<UClass * > & InAddedClasses)
```

AST · строки 751–771

```
753 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNativeClassHierarchy::InAddedClasses)
755 Объявляет — FClassChanges ClassChanges;
756 Объявляет — TSet<FName> GameModules = GetGameModules();
758 Перебор — for (UClass* AddedClass : InAddedClasses)
760   Вызывает AddClass(AddedClass, GameModules, ClassChanges)
763 Если (!ClassChanges.FoldersModified.IsEmpty())
765   Вызывает FoldersAddedDelegate.Broadcast(ClassChanges.FoldersModified)
767 Если (!ClassChanges.ClassesModified.IsEmpty())
769   Вызывает ClassesAddedDelegate.Broadcast(ClassChanges.ClassesModified)
```

<a id="sym-167247"></a>

## FNativeClassHierarchy::GetClassModuleName

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 773 · function

```
FName FNativeClassHierarchy::GetClassModuleName(const UClass * InClass)
```

AST · строки 773–783

```
775 Объявляет — UPackage* const ClassPackage = InClass->GetOuterUPackage();
777 Если (ClassPackage)
779   Возвращает FPackageName::GetShortFName(ClassPackage->GetFName())
782 Возвращает NAME_None
```

<a id="sym-167248"></a>

## FNativeClassHierarchy::GetClassPathRootForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 785 · function

```
FName FNativeClassHierarchy::GetClassPathRootForModule(const FName & InModuleName,const TSet<FName> & InGameModules,TOptional<EPluginLoadedFrom> & OutWhereLoadedFrom)
```

AST · строки 785–808

```
787 Объявляет — static const FName EngineRootNodeName = "Classes_Engine";
788 Объявляет — static const FName GameRootNodeName = "Classes_Game";
791 Объявляет — FName RootNodeName = EngineRootNodeName;
793 Если (InGameModules.Contains(InModuleName))
795   Записывает в RootNodeName значение GameRootNodeName
797 Иначе
799   Объявляет — TSharedPtr<IPlugin> ModulePlugin = IPluginManager::Get().GetModuleOwnerPlugin(InModuleName);
800   Если (ModulePlugin.IsValid())
802     Записывает в RootNodeName значение FName(*(TEXT("Classes_") + ModulePlugin->GetName()))
803     Записывает в OutWhereLoadedFrom значение ModulePlugin->GetLoadedFrom()
807 Возвращает RootNodeName
```

<a id="sym-167249"></a>

## FNativeClassHierarchy::GetGameModules

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 810 · function

```
TSet<FName> FNativeClassHierarchy::GetGameModules()
```

AST · строки 810–826

```
812 Объявляет — TSet<FName> GameModules;
814 Если (FApp::HasProjectName())
816   Если (const FProjectDescriptor* const CurrentProject = IProjectManager::Get().GetCurrentProject())
818     Перебор — for (const FModuleDescriptor& Module : CurrentProject->Modules)
820       Вызывает GameModules.Add(Module.Name)
825 Возвращает GameModules
```

<a id="sym-167250"></a>

## FNativeClassHierarchy::PopulateClassChanges

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.cpp, строка 828 · function

```
void FNativeClassHierarchy::PopulateClassChanges(const TSharedPtr<FNativeClassHierarchyNode> & InNode,FClassChanges & OutClassChanges)
```

AST · строки 828–843

```
830 Перебор — for (const TPair<FNativeClassHierarchyNodeKey, TSharedPtr<FNativeClassHierarchyNode>>& Childs : InNode->Children)
832   Вызывает PopulateClassChanges(Childs.Value, OutClassChanges)
835 Если (InNode->Type == ENativeClassHierarchyNodeType::Folder)
837   Вызывает OutClassChanges.FoldersModified.Add(InNode.ToSharedRef())
839 Иначе
839   Если (InNode->Type == ENativeClassHierarchyNodeType::Class)
841     Вызывает OutClassChanges.ClassesModified.Add(InNode.ToSharedRef())
```

<a id="sym-167251"></a>

## FNativeClassHierarchyGetClassPathCache::Reset

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 26 · function

```
void FNativeClassHierarchyGetClassPathCache::Reset()
```

Передаёт управление GameModules.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает GameModules.Reset()
```

<a id="sym-167252"></a>

## FNativeClassHierarchyNodeKey::FNativeClassHierarchyNodeKey

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 37 · function

```
FNativeClassHierarchyNodeKey::FNativeClassHierarchyNodeKey(const FName InName,const ENativeClassHierarchyNodeType InType)
```

AST · строки 37–41

```
38 Инициализирует — : Name(InName) , Type(InType)
40 Пустое тело функции.
```

<a id="sym-167253"></a>

## FNativeClassHierarchyNodeKey::operator ==

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 43 · function

```
bool FNativeClassHierarchyNodeKey::operator ==(const FNativeClassHierarchyNodeKey & Other) const
```

AST · строки 43–46

```
45 Возвращает Name == Other.Name && Type == Other.Type
```

<a id="sym-167254"></a>

## FNativeClassHierarchyNodeKey::operator !=

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 48 · function

```
bool FNativeClassHierarchyNodeKey::operator !=(const FNativeClassHierarchyNodeKey & Other) const
```

AST · строки 48–51

```
50 Возвращает Name != Other.Name || Type != Other.Type
```

<a id="sym-167255"></a>

## GetTypeHash

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 53 · function

```
uint32 GetTypeHash(const FNativeClassHierarchyNodeKey & InKey)
```

AST · строки 53–59

```
55 Объявляет — uint32 KeyHash = 0;
56 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(InKey.Name))
57 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(InKey.Type))
58 Возвращает KeyHash
```

<a id="sym-167256"></a>

## FNativeClassHierarchyNode::MakeFolderEntry

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 74 · prototype

```
TSharedRef<FNativeClassHierarchyNode> FNativeClassHierarchyNode::MakeFolderEntry(FName InEntryName,FString InEntryPath,TOptional<EPluginLoadedFrom> LoadedFrom)
```

[Разбор связанной реализации](symbols-0168.md#sym-167216)

Комментарий исходника

```
Helper function to make a folder node entry
```

<a id="sym-167257"></a>

## FNativeClassHierarchyNode::MakeClassEntry

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 77 · prototype

```
TSharedRef<FNativeClassHierarchyNode> FNativeClassHierarchyNode::MakeClassEntry(UClass * InClass,FName InClassModuleName,FString InClassModuleRelativePath,FString InEntryPath,TOptional<EPluginLoadedFrom> LoadedFrom)
```

[Разбор связанной реализации](symbols-0168.md#sym-167217)

Комментарий исходника

```
Helper function to make a class node entry
```

<a id="sym-167258"></a>

## FNativeClassHierarchyNode::AddChild

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 79 · prototype

```
void FNativeClassHierarchyNode::AddChild(TSharedRef<FNativeClassHierarchyNode> ChildEntry)
```

[Разбор связанной реализации](symbols-0168.md#sym-167218)

<a id="sym-167259"></a>

## FNativeClassHierarchyFilter::FNativeClassHierarchyFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 117 · function

```
FNativeClassHierarchyFilter::FNativeClassHierarchyFilter()
```

Выполняет присваивание bRecursivePaths из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в bRecursivePaths значение false
```

<a id="sym-167260"></a>

## FNativeClassHierarchyFilter::Append

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 123 · function

```
void FNativeClassHierarchyFilter::Append(const FNativeClassHierarchyFilter & Other)
```

AST · строки 123–128

```
125 Вызывает ClassPaths.Append(Other.ClassPaths)
127 Обновляет bRecursivePaths операцией |= с Other.bRecursivePaths
```

<a id="sym-167261"></a>

## FNativeClassHierarchyFilter::IsEmpty

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 131 · function

```
bool FNativeClassHierarchyFilter::IsEmpty() const
```

AST · строки 131–134

```
133 Возвращает ClassPaths.Num() == 0
```

<a id="sym-167262"></a>

## FNativeClassHierarchyFilter::Clear

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 137 · function

```
void FNativeClassHierarchyFilter::Clear()
```

AST · строки 137–144

```
139 Вызывает ClassPaths.Empty()
141 Записывает в bRecursivePaths значение false
143 Вызывает ensure(IsEmpty())
```

<a id="sym-167263"></a>

## FNativeClassHierarchy::FNativeClassHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 155 · prototype

```
FNativeClassHierarchy::FNativeClassHierarchy()
```

[Разбор связанной реализации](symbols-0168.md#sym-167219)

Комментарий исходника

```
Constructor and destructor
```

<a id="sym-167264"></a>

## FNativeClassHierarchy::~FNativeClassHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 156 · prototype

```
FNativeClassHierarchy::~FNativeClassHierarchy()
```

[Разбор связанной реализации](symbols-0168.md#sym-167220)

<a id="sym-167265"></a>

## FNativeClassHierarchy::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 159 · function

```
FNativeClassHierarchy::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodesChanged,const TArrayView<TSharedRef<const FNativeClassHierarchyNode>>)
```

Границы Ctags · строки 159–165

```
164 Возвращает FoldersAddedDelegate
```

<a id="sym-167266"></a>

## FNativeClassHierarchy::OnClassesAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 168 · function

```
FOnNodesChanged & FNativeClassHierarchy::OnClassesAdded()
```

Границы Ctags · строки 168–171

```
170 Возвращает ClassesAddedDelegate
```

<a id="sym-167267"></a>

## FNativeClassHierarchy::OnFoldersRemoved

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 174 · function

```
FOnNodesChanged & FNativeClassHierarchy::OnFoldersRemoved()
```

Границы Ctags · строки 174–177

```
176 Возвращает FoldersRemovedDelegate
```

<a id="sym-167268"></a>

## FNativeClassHierarchy::OnClassesRemoved

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 180 · function

```
FOnNodesChanged & FNativeClassHierarchy::OnClassesRemoved()
```

Границы Ctags · строки 180–183

```
182 Возвращает ClassesRemovedDelegate
```

<a id="sym-167269"></a>

## FNativeClassHierarchy::FindNode

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 191 · prototype

```
TSharedPtr<const FNativeClassHierarchyNode> FNativeClassHierarchy::FindNode(const FName InClassPath,const ENativeClassHierarchyNodeType InType) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167221)

Комментарий исходника

```
Find the node for the given path, if any.

@param InClassPath - The path to get the node of
@param InType - The type of node to find
```

<a id="sym-167270"></a>

## FNativeClassHierarchy::HasClasses

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 199 · prototype

```
bool FNativeClassHierarchy::HasClasses(const FName InClassPath,const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167224)

Комментарий исходника

```
Does the given path contain classes, optionally also testing sub-paths?

@param InClassPath - The path to query classes in
@param bRecursive - If true, the supplied path will be tested recursively
```

<a id="sym-167271"></a>

## FNativeClassHierarchy::HasFolders

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 207 · prototype

```
bool FNativeClassHierarchy::HasFolders(const FName InClassPath,const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167225)

Комментарий исходника

```
Does the given path contain folders, optionally also testing sub-paths?

@param InClassPath - The path to query classes in
@param bRecursive - If true, the supplied path will be tested recursively
```

<a id="sym-167272"></a>

## FNativeClassHierarchy::GetMatchingClasses

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 215 · prototype

```
void FNativeClassHierarchy::GetMatchingClasses(const FNativeClassHierarchyFilter & Filter,TArray<UClass * > & OutClasses) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167226)

Комментарий исходника

```
Work out which classes known to the class hierarchy match the given filter

@param Filter - The filter to apply when working out which classes match
@param OutClasses - Array to be populated with matching classes
```

<a id="sym-167273"></a>

## FNativeClassHierarchy::GetMatchingFolders

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 223 · prototype

```
void FNativeClassHierarchy::GetMatchingFolders(const FNativeClassHierarchyFilter & Filter,TArray<FString> & OutFolders) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167227)

Комментарий исходника

```
Work out which folders known to the class hierarchy match the given filter

@param Filter - The filter to apply when working out which folders match
@param OutFolders - Array to be populated with matching folder paths (these are in the form "/Classes_Name/ModuleName/SubFolder")
```

<a id="sym-167274"></a>

## FNativeClassHierarchy::GetClassRoots

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 232 · prototype

```
void FNativeClassHierarchy::GetClassRoots(TArray<FName> & OutClassRoots,const bool bIncludeEngineClasses=true,const bool bIncludePluginClasses=true) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167228)

Комментарий исходника

```
Get all root folders known to the class hierarchy

@param OutClassRoots - Array to be populated with the known class path root folders (these are in the form "/Classes_Name")
@param bIncludeEngineClasses - Whether we should include the "/Classes_Engine" root (and its associated folders) in the returned results
@param bIncludePluginClasses - Whether we should include plugin class path roots (and their associated folders) in the returned results (these are all roots except for "/Classes_Game" and "/Classes_Engine")
```

<a id="sym-167275"></a>

## FNativeClassHierarchy::GetClassFolders

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 242 · prototype

```
void FNativeClassHierarchy::GetClassFolders(TArray<FName> & OutClassRoots,TArray<FString> & OutClassFolders,const bool bIncludeEngineClasses=true,const bool bIncludePluginClasses=true) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167229)

Комментарий исходника

```
Get all folders known to the class hierarchy

@param OutClassRoots - Array to be populated with the known class path root folders (these are in the form "/Classes_Name")
@param OutClassFolders - Array to be populated with known class folder paths (these are in the form "/Classes_Name/ModuleName/SubFolder")
@param bIncludeEngineClasses - Whether we should include the "/Classes_Engine" root (and its associated folders) in the returned results
@param bIncludePluginClasses - Whether we should include plugin class path roots (and their associated folders) in the returned results (these are all roots except for "/Classes_Game" and "/Classes_Engine")
```

<a id="sym-167276"></a>

## FNativeClassHierarchy::GetFileSystemPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 253 · prototype

```
bool FNativeClassHierarchy::GetFileSystemPath(const FString & InClassPath,FString & OutFileSystemPath) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167241)

Комментарий исходника

```
Given a class path, work out the corresponding filesystem path on disk
eg) Given "/Classes_Game/MyGame/MyAwesomeCode", we might resolve that to "../../../MyGame/Source/MyGame/MyAwesomeCode"

@param InClassPath - The class path to try and resolve, eg) "/Classes_Game/MyGame/MyAwesomeCode"
@param OutFileSystemPath - The string to fill with the resolved filesystem path, eg) "../../../MyGame/Source/MyGame/MyAwesomeCode"

@return true if the file system path could be resolved and OutFileSystemPath was filled in, false otherwise
```

<a id="sym-167277"></a>

## FNativeClassHierarchy::GetClassPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 264 · prototype

```
bool FNativeClassHierarchy::GetClassPath(const UClass * InClass,FString & OutClassPath,TSet<FName> & InGameModuleCache,const bool bIncludeClassName=true) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167242)

Комментарий исходника

```
Work out the class path that should be used for the given class

@param InClass - The class path to try and get the class path for
@param OutClassPath - The string to fill with the resolved class path, eg) "/Classes_Game/MyGame/MyAwesomeCode/MyAwesomeClass"
@param bIncludeClassName - true to include the class name on the returned class path, false to get the class path of the containing folder

@return true if the class path could be resolved and OutClassPath was filled in, false otherwise
```

<a id="sym-167278"></a>

## FNativeClassHierarchy::GetFolderPathForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 274 · prototype

```
FName FNativeClassHierarchy::GetFolderPathForModule(FName InModuleName,TSet<FName> & InGameModuleCache) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167243)

Комментарий исходника

```
Work out the folder path that should be used for the given module

@param InModuleName - The module we want to find the folder path for
@param InGameModuleCache - The list of modules that belong to the "/Classes_Game" root

@return The folder path for the module
```

<a id="sym-167279"></a>

## FNativeClassHierarchy::RootNodePassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 279 · prototype

```
bool FNativeClassHierarchy::RootNodePassesFilter(const FName InRootName,const TSharedPtr<const FNativeClassHierarchyNode> & InRootNode,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167222)

Комментарий исходника

```
Test if root node passes given rules
```

<a id="sym-167280"></a>

## FNativeClassHierarchy::RootNodePassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 284 · prototype

```
bool FNativeClassHierarchy::RootNodePassesFilter(const FName InRootName,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167223)

Комментарий исходника

```
Test if root node passes given rules
```

<a id="sym-167281"></a>

## FNativeClassHierarchy::FClassChanges::FClassChanges

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 289 · function

```
FNativeClassHierarchy::FClassChanges::FClassChanges()
```

AST · строки 289–291

```
290 Пустое тело функции.
```

<a id="sym-167282"></a>

## FNativeClassHierarchy::FClassChanges::Reset

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 293 · function

```
void FNativeClassHierarchy::FClassChanges::Reset()
```

AST · строки 293–297

```
295 Вызывает ClassesModified.Reset()
296 Вызывает FoldersModified.Reset()
```

<a id="sym-167283"></a>

## FNativeClassHierarchy::HasClassesRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 311 · prototype

```
bool FNativeClassHierarchy::HasClassesRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,const bool bRecurse=true)
```

[Разбор связанной реализации](symbols-0168.md#sym-167230)

Комментарий исходника

```
Test to see whether the given node has any child classes

@param HierarchyNode - The node to test the children of
@param bRecurse - True to recurse into sub-folders, false to only check the given node

@return True if the node has child classes, false otherwise
```

<a id="sym-167284"></a>

## FNativeClassHierarchy::HasFoldersRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 321 · prototype

```
bool FNativeClassHierarchy::HasFoldersRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,const bool bRecurse=true)
```

[Разбор связанной реализации](symbols-0168.md#sym-167231)

Комментарий исходника

```
Test to see whether the given node has any child folders

@param HierarchyNode - The node to test the children of
@param bRecurse - True to recurse into sub-folders, false to only check the given node

@return True if the node has child folders, false otherwise
```

<a id="sym-167285"></a>

## FNativeClassHierarchy::GetClassesRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 330 · prototype

```
void FNativeClassHierarchy::GetClassesRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,TArray<UClass * > & OutClasses,const bool bRecurse=true)
```

[Разбор связанной реализации](symbols-0168.md#sym-167232)

Комментарий исходника

```
Update OutClasses with any classes that are children of the given node

@param HierarchyNode - The node to add the children of
@param OutClasses - Array to be populated with the child classes
@param bRecurse - True to recurse into sub-folders, false to only check the given node
```

<a id="sym-167286"></a>

## FNativeClassHierarchy::GetFoldersRecursive

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 339 · prototype

```
void FNativeClassHierarchy::GetFoldersRecursive(const TSharedRef<FNativeClassHierarchyNode> & HierarchyNode,TArray<FString> & OutFolders,const bool bRecurse=true)
```

[Разбор связанной реализации](symbols-0168.md#sym-167233)

Комментарий исходника

```
Update OutFolders with any folders that are children of the given node

@param HierarchyNode - The node to add the children of
@param OutFolders - Array to be populated with the child folders
@param bRecurse - True to recurse into sub-folders, false to only check the given node
```

<a id="sym-167287"></a>

## FNativeClassHierarchy::GatherMatchingNodesForPaths

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 348 · prototype

```
void FNativeClassHierarchy::GatherMatchingNodesForPaths(const TArrayView<const FName> & InClassPaths,TArray<TSharedRef<FNativeClassHierarchyNode>,TInlineAllocator<4>> & OutMatchingNodes,const ENativeClassHierarchyNodeType InType=ENativeClassHierarchyNodeType::Folder) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167234)

Комментарий исходника

```
Populate OutMatchingNodes with the nodes that correspond to the given class paths

@param InClassPaths - The class paths to find the nodes for, or an empty list to get all root nodes
@param OutMatchingNodes - Array to be populated the nodes that correspond to the given class paths
@param InType - Type of node to search for, ie: class / folder
```

<a id="sym-167288"></a>

## FNativeClassHierarchy::PopulateHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 353 · prototype

```
void FNativeClassHierarchy::PopulateHierarchy()
```

[Разбор связанной реализации](symbols-0168.md#sym-167235)

Комментарий исходника

```
Completely clear and re-populate the known class hierarchy
```

<a id="sym-167289"></a>

## FNativeClassHierarchy::AddClassesForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 360 · prototype

```
void FNativeClassHierarchy::AddClassesForModule(const FName & InModuleName)
```

[Разбор связанной реализации](symbols-0168.md#sym-167236)

Комментарий исходника

```
Append any classes from the given module to the known class hierarchy

@param InModuleName - The name of the module to add
```

<a id="sym-167290"></a>

## FNativeClassHierarchy::RemoveClassesForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 367 · prototype

```
void FNativeClassHierarchy::RemoveClassesForModule(const FName & InModuleName)
```

[Разбор связанной реализации](symbols-0168.md#sym-167237)

Комментарий исходника

```
Remove any classes in the given module from the known class hierarchy

@param InModuleName - The name of the module to remove
```

<a id="sym-167291"></a>

## FNativeClassHierarchy::AddClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 376 · prototype

```
void FNativeClassHierarchy::AddClass(UClass * InClass,const TSet<FName> & InGameModules,FClassChanges & ClassChanges)
```

[Разбор связанной реализации](symbols-0168.md#sym-167238)

Комментарий исходника

```
Add a single class to the known class hierarchy, creating any folders as required

@param InClass - The class that is to be added
@param InGameModules - The list of modules that belong to the "/Classes_Game" root
@param FClassChanges - Track the new classes and folders that were added.
```

<a id="sym-167292"></a>

## FNativeClassHierarchy::RemoveClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 385 · prototype

```
void FNativeClassHierarchy::RemoveClass(UClass * InClass,TSet<FName> & InGameModules,FClassChanges & ClassChanges)
```

[Разбор связанной реализации](symbols-0168.md#sym-167239)

Комментарий исходника

```
Remove a single class to the known class hierarchy, removing any empty folders left

@param InClass - The class that is to be removed
@param InGameModules - The list of modules that belong to the "/Classes_Game" root
@param FClassChanges - Track the classes and folders that were removed.
```

<a id="sym-167293"></a>

## FNativeClassHierarchy::OnModulesChanged

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 393 · prototype

```
void FNativeClassHierarchy::OnModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

[Разбор связанной реализации](symbols-0168.md#sym-167244)

Комментарий исходника

```
Called when we're notified that a module has changed status

@param InModuleName - The module that changed status
@param InModuleChangeReason - Why the module changed status
```

<a id="sym-167294"></a>

## FNativeClassHierarchy::OnReloadReinstancingComplete

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 398 · prototype

```
void FNativeClassHierarchy::OnReloadReinstancingComplete()
```

[Разбор связанной реализации](symbols-0168.md#sym-167245)

Комментарий исходника

```
Called when we're notified that a reloaded module has reinstanced some classes.
```

<a id="sym-167295"></a>

## FNativeClassHierarchy::OnReloadClassesAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 403 · prototype

```
void FNativeClassHierarchy::OnReloadClassesAdded(const TArray<UClass * > & InAddedClasses)
```

[Разбор связанной реализации](symbols-0168.md#sym-167246)

Комментарий исходника

```
Called when we're notified that a reloaded module has some new classes.
```

<a id="sym-167296"></a>

## FNativeClassHierarchy::GetClassModuleName

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 412 · prototype

```
FName FNativeClassHierarchy::GetClassModuleName(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0168.md#sym-167247)

Комментарий исходника

```
Given a class, work out which module it belongs to

@param InClass - The class we want to find the module for

@return The name of the module that holds the class, eg) "CoreUObject"
```

<a id="sym-167297"></a>

## FNativeClassHierarchy::GetClassPathRootForModule

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 423 · prototype

```
FName FNativeClassHierarchy::GetClassPathRootForModule(const FName & InModuleName,const TSet<FName> & InGameModules,TOptional<EPluginLoadedFrom> & OutWhereLoadedFrom)
```

[Разбор связанной реализации](symbols-0168.md#sym-167248)

Комментарий исходника

```
Given a module, work out which root path it should use as a parent

@param InModuleName - The module we want to find the root path for
@param InGameModules - The list of modules that belong to the "/Classes_Game" root
@param WhereLoadedFrom - Determine where this class was loaded from.

@return The name of the root path to use, eg "/Classes_Game"
```

<a id="sym-167298"></a>

## FNativeClassHierarchy::GetGameModules

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 428 · prototype

```
TSet<FName> FNativeClassHierarchy::GetGameModules()
```

[Разбор связанной реализации](symbols-0168.md#sym-167249)

Комментарий исходника

```
Calculate the list of modules that belong to the "/Classes_Game" root
```

<a id="sym-167299"></a>

## FNativeClassHierarchy::PopulateClassChanges

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NativeClassHierarchy.h, строка 430 · prototype

```
void FNativeClassHierarchy::PopulateClassChanges(const TSharedPtr<FNativeClassHierarchyNode> & InNode,FClassChanges & OutClassChanges)
```

[Разбор связанной реализации](symbols-0168.md#sym-167250)

<a id="sym-167300"></a>

## FNewClassContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NewClassContextMenu.cpp, строка 9 · function

```
void FNewClassContextMenu::MakeContextMenu(UToolMenu * Menu,const TArray<FName> & InSelectedClassPaths,const FOnNewClassRequested & InOnNewClassRequested)
```

AST · строки 9–58

```
15 Если (InSelectedClassPaths.Num() == 0)
17   Завершает вызов без значения
20 Объявляет — const FName FirstSelectedPath = InSelectedClassPaths[0];
21 Объявляет — const bool bHasSinglePathSelected = InSelectedClassPaths.Num() == 1;
23 Объявляет — auto CanExecuteClassActions = [bHasSinglePathSelected]() -> bool { // We can execute class actions when we only have a single path selected return bHasSinglePathSelected; };
28 Объявляет — const FCanExecuteAction CanExecuteClassActionsDelegate = FCanExecuteAction::CreateLambda(CanExecuteClassActions);
31 Если (InOnNewClassRequested.IsBound())
33   Объявляет — FName ClassCreationPath = FirstSelectedPath;
34   Объявляет — FText NewClassToolTip;
35   Если (bHasSinglePathSelected)
37     Записывает в NewClassToolTip значение FText::Format(LOCTEXT("NewClassTooltip_CreateIn", "Create a new class in {0}."), FText::FromName(ClassCreationPath))
39   Иначе
41     Записывает в NewClassToolTip значение LOCTEXT("NewClassTooltip_InvalidNumberOfPaths", "Can only create classes when there is a single path selected.")
45   Объявляет — FToolMenuSection& Section = Menu->AddSection("ContentBrowserNewClass", LOCTEXT("ClassMenuHeading", "C++ Class"));
46   Вызывает Section.AddMenuEntry( "NewClass", LOCTEXT("NewClassLabel", "New C++ Class..."), NewClassToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.AddCodeToProject"), FUIAction( FExecuteAction::CreateStatic(&FNewClassContextMenu::ExecuteNewClass, ClassCreationPath, InOnNewClassRequested), CanExecuteClassActionsDelegate ) )
```

<a id="sym-167301"></a>

## FNewClassContextMenu::MakeContextMenu::__anon6826fded0102

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NewClassContextMenu.cpp, строка 24 · function

```
bool FNewClassContextMenu::MakeContextMenu::__anon6826fded0102()
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [bHasSinglePathSelected]
26 Возвращает bHasSinglePathSelected
```

<a id="sym-167302"></a>

## FNewClassContextMenu::ExecuteNewClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NewClassContextMenu.cpp, строка 60 · function

```
void FNewClassContextMenu::ExecuteNewClass(FName InPath,FOnNewClassRequested InOnNewClassRequested)
```

Передаёт управление InOnNewClassRequested.ExecuteIfBound с аргументами InPath. Сам вызов записан как отдельная инструкция.

AST · строки 60–64

```
63 Вызывает InOnNewClassRequested.ExecuteIfBound(InPath)
```

<a id="sym-167303"></a>

## FNewClassContextMenu::DECLARE_DELEGATE_OneParam

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NewClassContextMenu.h, строка 12 · prototype

```
FNewClassContextMenu::DECLARE_DELEGATE_OneParam(FOnNewClassRequested,const FName)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewClassRequested,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-167304"></a>

## FNewClassContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NewClassContextMenu.h, строка 15 · prototype

```
void FNewClassContextMenu::MakeContextMenu(UToolMenu * Menu,const TArray<FName> & InSelectedClassPaths,const FOnNewClassRequested & InOnNewClassRequested)
```

[Разбор связанной реализации](symbols-0168.md#sym-167300)

Комментарий исходника

```
Makes the context menu widget
```

<a id="sym-167305"></a>

## FNewClassContextMenu::ExecuteNewClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Private/NewClassContextMenu.h, строка 23 · prototype

```
void FNewClassContextMenu::ExecuteNewClass(FName InPath,FOnNewClassRequested InOnNewClassRequested)
```

[Разбор связанной реализации](symbols-0168.md#sym-167302)

Комментарий исходника

```
Create a new class at the specified path
```

<a id="sym-167306"></a>

## ContentBrowserClassData::IsEngineClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 17 · prototype

```
bool ContentBrowserClassData::IsEngineClass(const FName InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167125)

<a id="sym-167307"></a>

## ContentBrowserClassData::IsProjectClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 19 · prototype

```
bool ContentBrowserClassData::IsProjectClass(const FName InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167126)

<a id="sym-167308"></a>

## ContentBrowserClassData::IsPluginClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 21 · prototype

```
bool ContentBrowserClassData::IsPluginClass(const FName InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167127)

<a id="sym-167309"></a>

## ContentBrowserClassData::CreateClassFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 23 · prototype

```
FContentBrowserItemData ContentBrowserClassData::CreateClassFolderItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InFolderPath,const bool bIsFromPlugin)
```

[Разбор связанной реализации](symbols-0168.md#sym-167128)

<a id="sym-167310"></a>

## ContentBrowserClassData::CreateClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 25 · prototype

```
FContentBrowserItemData ContentBrowserClassData::CreateClassFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InClassPath,UClass * InClass,const bool bIsFromPlugin)
```

[Разбор связанной реализации](symbols-0168.md#sym-167129)

<a id="sym-167311"></a>

## ContentBrowserClassData::GetClassFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 27 · prototype

```
TSharedPtr<const FContentBrowserClassFolderItemDataPayload> ContentBrowserClassData::GetClassFolderItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167130)

<a id="sym-167312"></a>

## ContentBrowserClassData::GetClassFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 29 · prototype

```
TSharedPtr<const FContentBrowserClassFileItemDataPayload> ContentBrowserClassData::GetClassFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167131)

<a id="sym-167313"></a>

## ContentBrowserClassData::EnumerateClassFolderItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 31 · prototype

```
void ContentBrowserClassData::EnumerateClassFolderItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFolderItemDataPayload> &)> InFolderPayloadCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167132)

<a id="sym-167314"></a>

## ContentBrowserClassData::EnumerateClassFileItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 33 · prototype

```
void ContentBrowserClassData::EnumerateClassFileItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFileItemDataPayload> &)> InClassPayloadCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167133)

<a id="sym-167315"></a>

## ContentBrowserClassData::EnumerateClassItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 35 · prototype

```
void ContentBrowserClassData::EnumerateClassItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserClassFileItemDataPayload> &)> InClassPayloadCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167134)

<a id="sym-167316"></a>

## ContentBrowserClassData::SetOptionalErrorMessage

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 37 · prototype

```
void ContentBrowserClassData::SetOptionalErrorMessage(FText * OutErrorMsg,FText InErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167135)

<a id="sym-167317"></a>

## ContentBrowserClassData::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 39 · prototype

```
bool ContentBrowserClassData::CanEditItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167136)

<a id="sym-167318"></a>

## ContentBrowserClassData::CanEditClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 41 · prototype

```
bool ContentBrowserClassData::CanEditClassFileItem(const FContentBrowserClassFileItemDataPayload & InClassPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167137)

<a id="sym-167319"></a>

## ContentBrowserClassData::EditItems

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 43 · prototype

```
bool ContentBrowserClassData::EditItems(IAssetTypeActions * InClassTypeActions,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167138)

<a id="sym-167320"></a>

## ContentBrowserClassData::EditClassFileItems

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 45 · prototype

```
bool ContentBrowserClassData::EditClassFileItems(IAssetTypeActions * InClassTypeActions,TArrayView<const TSharedRef<const FContentBrowserClassFileItemDataPayload>> InClassPayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167140)

<a id="sym-167321"></a>

## ContentBrowserClassData::UpdateItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 47 · prototype

```
bool ContentBrowserClassData::UpdateItemThumbnail(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0168.md#sym-167141)

<a id="sym-167322"></a>

## ContentBrowserClassData::UpdateClassFileItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 49 · prototype

```
bool ContentBrowserClassData::UpdateClassFileItemThumbnail(const FContentBrowserClassFileItemDataPayload & InClassPayload,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0168.md#sym-167142)

<a id="sym-167323"></a>

## ContentBrowserClassData::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 51 · prototype

```
bool ContentBrowserClassData::AppendItemReference(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167143)

<a id="sym-167324"></a>

## ContentBrowserClassData::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 53 · prototype

```
bool ContentBrowserClassData::AppendItemObjectPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167144)

<a id="sym-167325"></a>

## ContentBrowserClassData::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 55 · prototype

```
bool ContentBrowserClassData::AppendItemPackageName(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167145)

<a id="sym-167326"></a>

## ContentBrowserClassData::AppendClassFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 57 · prototype

```
bool ContentBrowserClassData::AppendClassFileItemReference(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167146)

<a id="sym-167327"></a>

## ContentBrowserClassData::AppendObjectPathFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 59 · prototype

```
bool ContentBrowserClassData::AppendObjectPathFileItemReference(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167147)

<a id="sym-167328"></a>

## ContentBrowserClassData::AppendPackageNameItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 61 · prototype

```
bool ContentBrowserClassData::AppendPackageNameItemReference(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167148)

<a id="sym-167329"></a>

## ContentBrowserClassData::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 63 · prototype

```
bool ContentBrowserClassData::GetItemPhysicalPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167149)

<a id="sym-167330"></a>

## ContentBrowserClassData::GetClassFolderItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 65 · prototype

```
bool ContentBrowserClassData::GetClassFolderItemPhysicalPath(const FContentBrowserClassFolderItemDataPayload & InFolderPayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167150)

<a id="sym-167331"></a>

## ContentBrowserClassData::GetClassFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 67 · prototype

```
bool ContentBrowserClassData::GetClassFileItemPhysicalPath(const FContentBrowserClassFileItemDataPayload & InClassPayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167151)

<a id="sym-167332"></a>

## ContentBrowserClassData::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 69 · prototype

```
bool ContentBrowserClassData::GetItemAttribute(IAssetTypeActions * InClassTypeActions,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167156)

<a id="sym-167333"></a>

## ContentBrowserClassData::GetClassFolderItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 71 · prototype

```
bool ContentBrowserClassData::GetClassFolderItemAttribute(const FContentBrowserClassFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167157)

<a id="sym-167334"></a>

## ContentBrowserClassData::GetClassFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 73 · prototype

```
bool ContentBrowserClassData::GetClassFileItemAttribute(IAssetTypeActions * InClassTypeActions,const FContentBrowserClassFileItemDataPayload & InClassPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167158)

<a id="sym-167335"></a>

## ContentBrowserClassData::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 75 · prototype

```
bool ContentBrowserClassData::GetItemAttributes(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167159)

<a id="sym-167336"></a>

## ContentBrowserClassData::GetClassFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataCore.h, строка 77 · prototype

```
bool ContentBrowserClassData::GetClassFileItemAttributes(const FContentBrowserClassFileItemDataPayload & InClassPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167160)

<a id="sym-167337"></a>

## FContentBrowserClassFolderItemDataPayload::FContentBrowserClassFolderItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 15 · function

```
FContentBrowserClassFolderItemDataPayload::FContentBrowserClassFolderItemDataPayload(const FName InInternalPath)
```

AST · строки 15–18

```
16 Инициализирует — : InternalPath(InInternalPath)
17 Пустое тело функции.
```

<a id="sym-167338"></a>

## FContentBrowserClassFolderItemDataPayload::GetInternalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 20 · function

```
FName FContentBrowserClassFolderItemDataPayload::GetInternalPath() const
```

AST · строки 20–23

```
22 Возвращает InternalPath
```

<a id="sym-167339"></a>

## FContentBrowserClassFolderItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 25 · prototype

```
UE_API const FString & FContentBrowserClassFolderItemDataPayload::GetFilename() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167161)

<a id="sym-167340"></a>

## FContentBrowserClassFileItemDataPayload::FContentBrowserClassFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 37 · prototype

```
UE_API FContentBrowserClassFileItemDataPayload::FContentBrowserClassFileItemDataPayload(const FName InInternalPath,UClass * InClass)
```

[Разбор связанной реализации](symbols-0168.md#sym-167162)

<a id="sym-167341"></a>

## FContentBrowserClassFileItemDataPayload::GetInternalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 39 · function

```
FName FContentBrowserClassFileItemDataPayload::GetInternalPath() const
```

AST · строки 39–42

```
41 Возвращает InternalPath
```

<a id="sym-167342"></a>

## FContentBrowserClassFileItemDataPayload::GetClass

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 44 · function

```
UClass * FContentBrowserClassFileItemDataPayload::GetClass() const
```

Возвращает результат Class.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Class.Get()
```

<a id="sym-167343"></a>

## FContentBrowserClassFileItemDataPayload::GetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 49 · function

```
const FAssetData & FContentBrowserClassFileItemDataPayload::GetAssetData() const
```

Границы Ctags · строки 49–52

```
51 Возвращает AssetData
```

<a id="sym-167344"></a>

## FContentBrowserClassFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 54 · prototype

```
UE_API const FString & FContentBrowserClassFileItemDataPayload::GetFilename() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167163)

<a id="sym-167345"></a>

## FContentBrowserClassFileItemDataPayload::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataPayload.h, строка 56 · prototype

```
UE_API void FContentBrowserClassFileItemDataPayload::UpdateThumbnail(FAssetThumbnail & InThumbnail) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167164)

<a id="sym-167346"></a>

## UContentBrowserClassDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 39 · prototype

```
UE_API void UContentBrowserClassDataSource::Initialize(const bool InAutoRegister=true)
```

[Разбор связанной реализации](symbols-0168.md#sym-167165)

<a id="sym-167347"></a>

## UContentBrowserClassDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 41 · prototype

```
UE_API void UContentBrowserClassDataSource::Shutdown()
```

[Разбор связанной реализации](symbols-0168.md#sym-167167)

<a id="sym-167348"></a>

## UContentBrowserClassDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 43 · prototype

```
UE_API void UContentBrowserClassDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167171)

<a id="sym-167349"></a>

## UContentBrowserClassDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 45 · prototype

```
UE_API void UContentBrowserClassDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167176)

<a id="sym-167350"></a>

## UContentBrowserClassDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 47 · prototype

```
UE_API void UContentBrowserClassDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167177)

<a id="sym-167351"></a>

## UContentBrowserClassDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 49 · prototype

```
UE_API void UContentBrowserClassDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167178)

<a id="sym-167352"></a>

## UContentBrowserClassDataSource::EnumerateItemsForObjects

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 51 · prototype

```
UE_API bool UContentBrowserClassDataSource::EnumerateItemsForObjects(const TArrayView<UObject * > InObjects,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167179)

<a id="sym-167353"></a>

## UContentBrowserClassDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 53 · prototype

```
UE_API bool UContentBrowserClassDataSource::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & InContentsFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167180)

<a id="sym-167354"></a>

## UContentBrowserClassDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 55 · prototype

```
UE_API bool UContentBrowserClassDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167181)

<a id="sym-167355"></a>

## UContentBrowserClassDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 57 · prototype

```
UE_API bool UContentBrowserClassDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167182)

<a id="sym-167356"></a>

## UContentBrowserClassDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 59 · prototype

```
UE_API bool UContentBrowserClassDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167183)

<a id="sym-167357"></a>

## UContentBrowserClassDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 61 · prototype

```
UE_API bool UContentBrowserClassDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167184)

<a id="sym-167358"></a>

## UContentBrowserClassDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 63 · prototype

```
UE_API bool UContentBrowserClassDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167185)

<a id="sym-167359"></a>

## UContentBrowserClassDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 65 · prototype

```
UE_API bool UContentBrowserClassDataSource::EditItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167186)

<a id="sym-167360"></a>

## UContentBrowserClassDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 67 · prototype

```
UE_API bool UContentBrowserClassDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167187)

<a id="sym-167361"></a>

## UContentBrowserClassDataSource::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 69 · prototype

```
UE_API bool UContentBrowserClassDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167188)

<a id="sym-167362"></a>

## UContentBrowserClassDataSource::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 71 · prototype

```
UE_API bool UContentBrowserClassDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167189)

<a id="sym-167363"></a>

## UContentBrowserClassDataSource::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 73 · prototype

```
UE_API bool UContentBrowserClassDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167190)

<a id="sym-167364"></a>

## UContentBrowserClassDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 75 · prototype

```
UE_API bool UContentBrowserClassDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0168.md#sym-167191)

<a id="sym-167365"></a>

## UContentBrowserClassDataSource::TryGetCollectionId

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 77 · prototype

```
UE_API bool UContentBrowserClassDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

[Разбор связанной реализации](symbols-0168.md#sym-167192)

<a id="sym-167366"></a>

## UContentBrowserClassDataSource::Legacy_TryGetPackagePath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 79 · prototype

```
UE_API bool UContentBrowserClassDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167193)

<a id="sym-167367"></a>

## UContentBrowserClassDataSource::Legacy_TryGetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 81 · prototype

```
UE_API bool UContentBrowserClassDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

[Разбор связанной реализации](symbols-0168.md#sym-167194)

<a id="sym-167368"></a>

## UContentBrowserClassDataSource::Legacy_TryConvertPackagePathToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 83 · prototype

```
UE_API bool UContentBrowserClassDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167195)

<a id="sym-167369"></a>

## UContentBrowserClassDataSource::Legacy_TryConvertAssetDataToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 85 · prototype

```
UE_API bool UContentBrowserClassDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167196)

<a id="sym-167370"></a>

## UContentBrowserClassDataSource::GetClassTypeActions

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 88 · prototype

```
UE_API TSharedPtr<IAssetTypeActions> UContentBrowserClassDataSource::GetClassTypeActions()
```

[Разбор связанной реализации](symbols-0168.md#sym-167168)

<a id="sym-167371"></a>

## UContentBrowserClassDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 90 · prototype

```
UE_API void UContentBrowserClassDataSource::BuildRootPathVirtualTree()
```

[Разбор связанной реализации](symbols-0168.md#sym-167169)

<a id="sym-167372"></a>

## UContentBrowserClassDataSource::RootClassPathPassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 91 · prototype

```
UE_API bool UContentBrowserClassDataSource::RootClassPathPassesFilter(const FName InRootClassPath,const bool bIncludeEngineClasses,const bool bIncludePluginClasses) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167170)

<a id="sym-167373"></a>

## UContentBrowserClassDataSource::IsKnownClassPath

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 94 · prototype

```
UE_API bool UContentBrowserClassDataSource::IsKnownClassPath(const FName InPackagePath) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167197)

<a id="sym-167374"></a>

## UContentBrowserClassDataSource::GetClassPathsForCollections

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 96 · prototype

```
UE_API bool UContentBrowserClassDataSource::GetClassPathsForCollections(TArrayView<const FCollectionRef> InCollections,const bool bIncludeChildCollections,TArray<FTopLevelAssetPath> & OutClassPaths)
```

[Разбор связанной реализации](symbols-0168.md#sym-167198)

<a id="sym-167375"></a>

## UContentBrowserClassDataSource::CreateClassFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 98 · prototype

```
UE_API FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFolderItem(const FName InFolderPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167199)

<a id="sym-167376"></a>

## UContentBrowserClassDataSource::CreateClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 100 · prototype

```
UE_API FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFileItem(UClass * InClass,FNativeClassHierarchyGetClassPathCache & InCache)
```

[Разбор связанной реализации](symbols-0168.md#sym-167201)

<a id="sym-167377"></a>

## UContentBrowserClassDataSource::CreateClassFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 102 · prototype

```
UE_API FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFolderItem(const FName InFolderPath,const TSharedPtr<const FNativeClassHierarchyNode> & InFolderNode)
```

[Разбор связанной реализации](symbols-0168.md#sym-167200)

<a id="sym-167378"></a>

## UContentBrowserClassDataSource::CreateClassFileItem

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 104 · prototype

```
UE_API FContentBrowserItemData UContentBrowserClassDataSource::CreateClassFileItem(const FName InClassPath,const TSharedPtr<const FNativeClassHierarchyNode> & InClassNode)
```

[Разбор связанной реализации](symbols-0168.md#sym-167202)

<a id="sym-167379"></a>

## UContentBrowserClassDataSource::GetClassFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 106 · prototype

```
UE_API TSharedPtr<const FContentBrowserClassFolderItemDataPayload> UContentBrowserClassDataSource::GetClassFolderItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167203)

<a id="sym-167380"></a>

## UContentBrowserClassDataSource::GetClassFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 108 · prototype

```
UE_API TSharedPtr<const FContentBrowserClassFileItemDataPayload> UContentBrowserClassDataSource::GetClassFileItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167204)

<a id="sym-167381"></a>

## UContentBrowserClassDataSource::OnNewClassRequested

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 110 · prototype

```
UE_API void UContentBrowserClassDataSource::OnNewClassRequested(const FName InSelectedPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167206)

<a id="sym-167382"></a>

## UContentBrowserClassDataSource::PopulateAddNewContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 112 · prototype

```
UE_API void UContentBrowserClassDataSource::PopulateAddNewContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0168.md#sym-167205)

<a id="sym-167383"></a>

## UContentBrowserClassDataSource::ConditionalCreateNativeClassHierarchy

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 114 · prototype

```
UE_API void UContentBrowserClassDataSource::ConditionalCreateNativeClassHierarchy()
```

[Разбор связанной реализации](symbols-0168.md#sym-167207)

<a id="sym-167384"></a>

## UContentBrowserClassDataSource::OnFoldersAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 116 · prototype

```
UE_API void UContentBrowserClassDataSource::OnFoldersAdded(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InFolders)
```

[Разбор связанной реализации](symbols-0168.md#sym-167208)

<a id="sym-167385"></a>

## UContentBrowserClassDataSource::OnFoldersRemoved

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 118 · prototype

```
UE_API void UContentBrowserClassDataSource::OnFoldersRemoved(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InFolders)
```

[Разбор связанной реализации](symbols-0168.md#sym-167209)

<a id="sym-167386"></a>

## UContentBrowserClassDataSource::OnClassesAdded

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 120 · prototype

```
UE_API void UContentBrowserClassDataSource::OnClassesAdded(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InClasses)
```

[Разбор связанной реализации](symbols-0168.md#sym-167210)

<a id="sym-167387"></a>

## UContentBrowserClassDataSource::OnClassesRemoved

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/Public/ContentBrowserClassDataSource.h, строка 122 · prototype

```
UE_API void UContentBrowserClassDataSource::OnClassesRemoved(const TArrayView<TSharedRef<const FNativeClassHierarchyNode>> InClasses)
```

[Разбор связанной реализации](symbols-0168.md#sym-167211)

<a id="sym-167388"></a>

## ContentBrowserFileData::CreateFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 20 · function

```
FContentBrowserItemData ContentBrowserFileData::CreateFolderItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FDirectoryActions> InDirectoryActions)
```

AST · строки 20–36

```
27 Объявляет — const FString FolderItemName = FPaths::GetCleanFilename(InFilename);
28 Возвращает FContentBrowserItemData( InOwnerDataSource, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Misc, InVirtualPath, *FolderItemName, FText(), MakeShared<FContentBrowserFolderItemDataPayload>(InInternalPath, InFilename, MoveTemp(InDirectoryActions)), { InInternalPath })
```

<a id="sym-167389"></a>

## ContentBrowserFileData::CreateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 38 · function

```
FContentBrowserItemData ContentBrowserFileData::CreateFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FFileActions> InFileActions)
```

AST · строки 38–54

```
45 Объявляет — const FString FileItemName = FPaths::GetBaseFilename(InFilename);
46 Возвращает FContentBrowserItemData( InOwnerDataSource, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Misc, InVirtualPath, *FileItemName, FText(), MakeShared<FContentBrowserFileItemDataPayload>(InInternalPath, InFilename, MoveTemp(InFileActions)), { InInternalPath })
```

<a id="sym-167390"></a>

## ContentBrowserFileData::GetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 56 · function

```
TSharedPtr<const FContentBrowserFolderItemDataPayload> ContentBrowserFileData::GetFolderItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 56–64

```
59 Если (InItem.GetOwnerDataSource() == InOwnerDataSource && InItem.IsFolder())
61   Возвращает StaticCastSharedPtr<const FContentBrowserFolderItemDataPayload>(InItem.GetPayload())
63 Возвращает nullptr
```

<a id="sym-167391"></a>

## ContentBrowserFileData::GetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 66 · function

```
TSharedPtr<const FContentBrowserFileItemDataPayload> ContentBrowserFileData::GetFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 66–73

```
68 Если (InItem.GetOwnerDataSource() == InOwnerDataSource && InItem.IsFile())
70   Возвращает StaticCastSharedPtr<const FContentBrowserFileItemDataPayload>(InItem.GetPayload())
72 Возвращает nullptr
```

<a id="sym-167392"></a>

## ContentBrowserFileData::EnumerateFolderItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 75 · function

```
void ContentBrowserFileData::EnumerateFolderItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserFolderItemDataPayload> &)> InFolderPayloadCallback)
```

AST · строки 75–87

```
77 Перебор — for (const FContentBrowserItemData& Item : InItems)
79   Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, Item))
81     Если (!InFolderPayloadCallback(FolderPayload.ToSharedRef()))
83       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167393"></a>

## ContentBrowserFileData::EnumerateFileItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 89 · function

```
void ContentBrowserFileData::EnumerateFileItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserFileItemDataPayload> &)> InFilePayloadCallback)
```

AST · строки 89–101

```
91 Перебор — for (const FContentBrowserItemData& Item : InItems)
93   Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, Item))
95     Если (!InFilePayloadCallback(FilePayload.ToSharedRef()))
97       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167394"></a>

## ContentBrowserFileData::EnumerateItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 103 · function

```
void ContentBrowserFileData::EnumerateItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserFileItemDataPayload> &)> InFilePayloadCallback)
```

AST · строки 103–123

```
105 Перебор — for (const FContentBrowserItemData& Item : InItems)
107   Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, Item))
109     Если (!InFolderPayloadCallback(FolderPayload.ToSharedRef()))
111       Выходит из ближайшего цикла или switch — break;
115   Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, Item))
117     Если (!InFilePayloadCallback(FilePayload.ToSharedRef()))
119       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167395"></a>

## ContentBrowserFileData::SetOptionalErrorMessage

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 125 · function

```
void ContentBrowserFileData::SetOptionalErrorMessage(FText * OutErrorMsg,FText InErrorMsg)
```

AST · строки 125–131

```
127 Если (OutErrorMsg)
129   Записывает в *OutErrorMsg значение MoveTemp(InErrorMsg)
```

<a id="sym-167396"></a>

## ContentBrowserFileData::MakeUniqueFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 133 · function

```
void ContentBrowserFileData::MakeUniqueFilename(FString & InOutFilename)
```

AST · строки 133–188

```
135 Объявляет — const FString Extension = FPaths::GetExtension(InOutFilename, /*bIncludeDot*/true);
136 Объявляет — const FString FilePath = FPaths::GetPath(InOutFilename);
137 Объявляет — const FString BaseFileName = FPaths::GetBaseFilename(InOutFilename);
139 Объявляет — int32 IntSuffix = 0;
140 Объявляет — FString TrailingInteger;
141 Объявляет — FString TrimmedBaseFileName = BaseFileName;
143 Объявляет — int32 CharIndex = BaseFileName.Len() - 1;
144 Цикл с условием — while (CharIndex >= 0 && BaseFileName[CharIndex] >= TEXT('0') && BaseFileName[CharIndex] <= TEXT('9'))
146   Операция — --CharIndex
148 Если (BaseFileName.Len() > 0 && CharIndex == -1)
151   Обновляет TrimmedBaseFileName операцией += с TEXT("_")
152   Записывает в IntSuffix значение 2
154 Если (CharIndex >= 0 && CharIndex < BaseFileName.Len() - 1)
156   Записывает в TrailingInteger значение BaseFileName.RightChop(CharIndex + 1)
157   Записывает в TrimmedBaseFileName значение BaseFileName.Left(CharIndex + 1)
158   Записывает в IntSuffix значение FCString::Atoi(*TrailingInteger)
162 Объявляет — bool bFileExists = false;
163 Тело цикла — do
165   Записывает в bFileExists значение false
167   Объявляет — FString PotentialBaseFileName;
168   Если (IntSuffix < 1)
170     Записывает в PotentialBaseFileName значение BaseFileName
172   Иначе
174     Объявляет — FString Suffix = FString::Printf(TEXT("%d"), IntSuffix);
175     Цикл с условием — while (Suffix.Len() < TrailingInteger.Len())
177       Вызывает Suffix.InsertAt(0, TEXT("0"))
179     Записывает в PotentialBaseFileName значение FString::Printf(TEXT("%s%s"), *TrimmedBaseFileName, *Suffix)
182   Записывает в InOutFilename значение FilePath / PotentialBaseFileName + Extension
183   Записывает в bFileExists значение IFileManager::Get().FileExists(*InOutFilename)
185   Операция — IntSuffix++
163 Условие продолжения — (bFileExists)
```

<a id="sym-167397"></a>

## ContentBrowserFileData::DeleteDirectoryIfEmpty

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 190 · function

```
bool ContentBrowserFileData::DeleteDirectoryIfEmpty(const FString & InDirToDelete)
```

AST · строки 190–211

```
192 Объявляет — IFileManager& FileManager = IFileManager::Get();
194 Объявляет — bool bDirContainsFiles = false;
195 Вызывает FileManager.IterateDirectoryRecursively(*InDirToDelete, [&bDirContainsFiles](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (!bIsDirectory) { bDirContainsFiles = true; } return !bDirContainsFiles; })
205 Если (!bDirContainsFiles)
207   Возвращает FileManager.DeleteDirectory(*InDirToDelete, false, true)
210 Возвращает false
```

<a id="sym-167398"></a>

## ContentBrowserFileData::DeleteDirectoryIfEmpty::__anon92b8aba90102

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 196 · function

```
bool ContentBrowserFileData::DeleteDirectoryIfEmpty::__anon92b8aba90102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 196–203

```
195 Захват лямбды — [&bDirContainsFiles]
197 Если (!bIsDirectory)
199   Записывает в bDirContainsFiles значение true
202 Возвращает !bDirContainsFiles
```

<a id="sym-167399"></a>

## ContentBrowserFileData::MigrateDirectoryContents

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 219 · function

```
bool ContentBrowserFileData::MigrateDirectoryContents(const FFileConfigData & InConfig,TArrayView<const FDirectoryToMigrate> InDirectoriesToMigrate,const bool bDeleteSource)
```

AST · строки 219–292

```
221 Объявляет — bool bDidMigrate = false;
223 Объявляет — FScopedSlowTask SlowTask(InDirectoriesToMigrate.Num(), LOCTEXT("MigrateDirectoryContents", "Migrating Directory Contents..."));
224 Вызывает SlowTask.MakeDialogDelayed(1.0f, /*bShowCancel*/true)
227 Объявляет — int32 TaskProgress = 0;
228 Перебор — for (const FDirectoryToMigrate& DirectoryToMigrate : InDirectoriesToMigrate)
230   Если (SlowTask.ShouldCancel())
232     Выходит из ближайшего цикла или switch — break;
235   Объявляет — IFileManager& FileManager = IFileManager::Get();
238   Если (FileManager.MakeDirectory(*DirectoryToMigrate.DestDir, true))
240     Объявляет — TArray<FString> FilesToAdd;
241     Объявляет — TArray<FString> FilesToDelete;
242     Вызывает FileManager.IterateDirectoryRecursively(*DirectoryToMigrate.SourceDir, [&FilesToAdd, &FilesToDelete, &InConfig, &DirectoryToMigrate, &SlowTask, &FileManager, &bDidMigrate](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { FString NewDestDir = FilenameOrDirectory; NewDestDir.ReplaceInline(*DirectoryToMigrate.SourceDir, *DirectoryToMigrate.DestDir); bDidMigrate |= FileManager.MakeDirectory(*NewDestDir, false); } else { const bool bValidFile = InConfig.FindFileActionsForFilename(FilenameOrDirectory).IsValid(); if (bValidFile) { FString NewDestFile = FilenameOrDirectory; NewDestFile.ReplaceInline(*DirectoryToMigrate.SourceDir, *DirectoryToMigrate.DestDir); if (FileManager.Copy(*NewDestFile, FilenameOrDirectory, /*bReplace*/false) == COPY_OK) { bDidMigrate = true;; FilesToAdd.Add(NewDestFile); FilesToDelete.Add(FilenameOrDirectory); } } } SlowTask.EnterProgressFrame(0.0f); return !SlowTask.ShouldCancel(); })
272     Вызывает USourceControlHelpers::MarkFilesForAdd(FilesToAdd, /*bSilent*/true)
273     Если (bDeleteSource)
275       Если (!USourceControlHelpers::MarkFilesForDelete(FilesToDelete, /*bSilent*/true))
277         Перебор — for (const FString& FileToDelete : FilesToDelete)
279           Вызывает FileManager.Delete(*FileToDelete)
284       Вызывает DeleteDirectoryIfEmpty(DirectoryToMigrate.SourceDir)
288   Вызывает SlowTask.EnterProgressFrame(1.0f)
291 Возвращает bDidMigrate
```

<a id="sym-167400"></a>

## ContentBrowserFileData::MigrateDirectoryContents::__anon92b8aba90202

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 243 · function

```
bool ContentBrowserFileData::MigrateDirectoryContents::__anon92b8aba90202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 243–270

```
242 Захват лямбды — [&FilesToAdd, &FilesToDelete, &InConfig, &DirectoryToMigrate, &SlowTask, &FileManager, &bDidMigrate]
244 Если (bIsDirectory)
246   Объявляет — FString NewDestDir = FilenameOrDirectory;
247   Вызывает NewDestDir.ReplaceInline(*DirectoryToMigrate.SourceDir, *DirectoryToMigrate.DestDir)
249   Обновляет bDidMigrate операцией |= с FileManager.MakeDirectory(*NewDestDir, false)
251 Иначе
253   Объявляет — const bool bValidFile = InConfig.FindFileActionsForFilename(FilenameOrDirectory).IsValid();
254   Если (bValidFile)
256     Объявляет — FString NewDestFile = FilenameOrDirectory;
257     Вызывает NewDestFile.ReplaceInline(*DirectoryToMigrate.SourceDir, *DirectoryToMigrate.DestDir)
259     Если (FileManager.Copy(*NewDestFile, FilenameOrDirectory, /*bReplace*/false) == COPY_OK)
261       Записывает в bDidMigrate значение true
261       Операция — ;
262       Вызывает FilesToAdd.Add(NewDestFile)
263       Вызывает FilesToDelete.Add(FilenameOrDirectory)
268 Вызывает SlowTask.EnterProgressFrame(0.0f)
269 Возвращает !SlowTask.ShouldCancel()
```

<a id="sym-167401"></a>

## ContentBrowserFileData::CanModifyDirectory

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 294 · function

```
bool ContentBrowserFileData::CanModifyDirectory(const FString & InFilename,FText * OutErrorMsg)
```

AST · строки 294–303

```
296 Если (IFileManager::Get().IsReadOnly(*InFilename))
298   Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_DirectoryReadOnly", "Directory is read-only"))
299   Возвращает false
302 Возвращает true
```

<a id="sym-167402"></a>

## ContentBrowserFileData::CanModifyFile

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 305 · function

```
bool ContentBrowserFileData::CanModifyFile(const FString & InFilename,FText * OutErrorMsg)
```

AST · строки 305–314

```
307 Если (IFileManager::Get().IsReadOnly(*InFilename))
309   Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FileReadOnly", "File is read-only"))
310   Возвращает false
313 Возвращает true
```

<a id="sym-167403"></a>

## ContentBrowserFileData::CanModifyItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 316 · function

```
bool ContentBrowserFileData::CanModifyItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 316–329

```
318 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
320   Возвращает CanModifyFolderItem(*FolderPayload, OutErrorMsg)
323 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
325   Возвращает CanModifyFileItem(*FilePayload, OutErrorMsg)
328 Возвращает false
```

<a id="sym-167404"></a>

## ContentBrowserFileData::CanModifyFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 331 · function

```
bool ContentBrowserFileData::CanModifyFolderItem(const FContentBrowserFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

AST · строки 331–334

```
333 Возвращает CanModifyDirectory(InFolderPayload.GetFilename(), OutErrorMsg)
```

<a id="sym-167405"></a>

## ContentBrowserFileData::CanModifyFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 336 · function

```
bool ContentBrowserFileData::CanModifyFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

AST · строки 336–339

```
338 Возвращает CanModifyFile(InFilePayload.GetFilename(), OutErrorMsg)
```

<a id="sym-167406"></a>

## ContentBrowserFileData::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 341 · function

```
bool ContentBrowserFileData::CanEditItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 341–349

```
343 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
345   Возвращает CanEditFileItem(*FilePayload, OutErrorMsg)
348 Возвращает false
```

<a id="sym-167407"></a>

## ContentBrowserFileData::CanEditFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 351 · function

```
bool ContentBrowserFileData::CanEditFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

AST · строки 351–359

```
353 Если (TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions())
355   Возвращает !FileActions->CanEdit.IsBound() || FileActions->CanEdit.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), OutErrorMsg)
358 Возвращает false
```

<a id="sym-167408"></a>

## ContentBrowserFileData::EditItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 361 · function

```
bool ContentBrowserFileData::EditItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 361–375

```
363 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>, TInlineAllocator<16>> FilePayloads;
365 Вызывает EnumerateFileItemPayloads(InOwnerDataSource, InItems, [&FilePayloads](const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload) { if (CanEditFileItem(*InFilePayload, nullptr)) { FilePayloads.Add(InFilePayload); } return true; })
374 Возвращает EditFileItems(FilePayloads)
```

<a id="sym-167409"></a>

## ContentBrowserFileData::EditItems::__anon92b8aba90302

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 366 · function

```
ContentBrowserFileData::EditItems::__anon92b8aba90302(const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload)
```

Лямбда AST · строки 366–372

```
365 Захват лямбды — [&FilePayloads]
367 Если (CanEditFileItem(*InFilePayload, nullptr))
369   Вызывает FilePayloads.Add(InFilePayload)
371 Возвращает true
```

<a id="sym-167410"></a>

## ContentBrowserFileData::EditFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 377 · function

```
bool ContentBrowserFileData::EditFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads)
```

AST · строки 377–398

```
379 Объявляет — bool bDidEdit = false;
381 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& FilePayload : InFilePayloads)
383   Если (TSharedPtr<const FFileActions> FileActions = FilePayload->GetFileActions())
385     Если (FileActions->Edit.IsBound())
387       Обновляет bDidEdit операцией |= с FileActions->Edit.Execute(FilePayload->GetInternalPath(), FilePayload->GetFilename())
389     Иначе
391       Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FilePayload->GetFilename(), nullptr, FileActions->DefaultEditVerb)
392       Записывает в bDidEdit значение true
397 Возвращает bDidEdit
```

<a id="sym-167411"></a>

## ContentBrowserFileData::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 400 · function

```
bool ContentBrowserFileData::CanPreviewItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 400–408

```
402 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
404   Возвращает CanPreviewFileItem(*FilePayload, OutErrorMsg)
407 Возвращает false
```

<a id="sym-167412"></a>

## ContentBrowserFileData::CanPreviewFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 410 · function

```
bool ContentBrowserFileData::CanPreviewFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

AST · строки 410–419

```
412 Если (TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions())
414   Возвращает (!FileActions->CanPreview.IsBound() || FileActions->CanPreview.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), OutErrorMsg)) && FileActions->Preview.IsBound()
418 Возвращает false
```

<a id="sym-167413"></a>

## ContentBrowserFileData::PreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 421 · function

```
bool ContentBrowserFileData::PreviewItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 421–435

```
423 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>, TInlineAllocator<16>> FilePayloads;
425 Вызывает EnumerateFileItemPayloads(InOwnerDataSource, InItems, [&FilePayloads](const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload) { if (CanPreviewFileItem(*InFilePayload, nullptr)) { FilePayloads.Add(InFilePayload); } return true; })
434 Возвращает PreviewFileItems(FilePayloads)
```

<a id="sym-167414"></a>

## ContentBrowserFileData::PreviewItems::__anon92b8aba90402

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 426 · function

```
ContentBrowserFileData::PreviewItems::__anon92b8aba90402(const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload)
```

Лямбда AST · строки 426–432

```
425 Захват лямбды — [&FilePayloads]
427 Если (CanPreviewFileItem(*InFilePayload, nullptr))
429   Вызывает FilePayloads.Add(InFilePayload)
431 Возвращает true
```

<a id="sym-167415"></a>

## ContentBrowserFileData::PreviewFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 437 · function

```
bool ContentBrowserFileData::PreviewFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads)
```

AST · строки 437–453

```
439 Объявляет — bool bDidPreview = false;
441 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& FilePayload : InFilePayloads)
443   Если (TSharedPtr<const FFileActions> FileActions = FilePayload->GetFileActions())
445     Если (FileActions->Preview.IsBound())
447       Обновляет bDidPreview операцией |= с FileActions->Preview.Execute(FilePayload->GetInternalPath(), FilePayload->GetFilename())
452 Возвращает bDidPreview
```

<a id="sym-167416"></a>

## ContentBrowserFileData::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 455 · function

```
bool ContentBrowserFileData::CanDuplicateItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 455–463

```
457 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
459   Возвращает CanDuplicateFileItem(*FilePayload, OutErrorMsg)
462 Возвращает false
```

<a id="sym-167417"></a>

## ContentBrowserFileData::CanDuplicateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 465 · function

```
bool ContentBrowserFileData::CanDuplicateFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

AST · строки 465–476

```
467 Если (TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions())
469   Если (FileActions->CanDuplicate.IsBound())
471     Возвращает FileActions->CanDuplicate.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), OutErrorMsg)
475 Возвращает true
```

<a id="sym-167418"></a>

## ContentBrowserFileData::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 478 · function

```
bool ContentBrowserFileData::DuplicateItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,TSharedPtr<const FContentBrowserFileItemDataPayload_Duplication> & OutNewItemPayload)
```

AST · строки 478–486

```
480 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
482   Возвращает DuplicateFileItem(*FilePayload, OutNewItemPayload)
485 Возвращает false
```

<a id="sym-167419"></a>

## ContentBrowserFileData::DuplicateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 488 · function

```
bool ContentBrowserFileData::DuplicateFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,TSharedPtr<const FContentBrowserFileItemDataPayload_Duplication> & OutNewItemPayload)
```

AST · строки 488–498

```
490 Объявляет — FString NewFilename = InFilePayload.GetFilename();
491 Вызывает MakeUniqueFilename(NewFilename)
493 Объявляет — const FString NewInternalPath = FPaths::GetPath(InFilePayload.GetInternalPath().ToString()) / FPaths::GetCleanFilename(NewFilename);
495 Записывает в OutNewItemPayload значение MakeShared<FContentBrowserFileItemDataPayload_Duplication>(*NewInternalPath, NewFilename, InFilePayload.GetFileActions(), InFilePayload.GetFilename())
497 Возвращает true
```

<a id="sym-167420"></a>

## ContentBrowserFileData::DuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 500 · function

```
bool ContentBrowserFileData::DuplicateItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TArray<TSharedRef<const FContentBrowserFileItemDataPayload>> & OutNewFilePayloads)
```

AST · строки 500–514

```
502 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>, TInlineAllocator<16>> FilePayloads;
504 Вызывает EnumerateFileItemPayloads(InOwnerDataSource, InItems, [&FilePayloads](const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload) { if (CanDuplicateFileItem(*InFilePayload, nullptr)) { FilePayloads.Add(InFilePayload); } return true; })
513 Возвращает DuplicateFileItems(FilePayloads, OutNewFilePayloads)
```

<a id="sym-167421"></a>

## ContentBrowserFileData::DuplicateItems::__anon92b8aba90502

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 505 · function

```
ContentBrowserFileData::DuplicateItems::__anon92b8aba90502(const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload)
```

Лямбда AST · строки 505–511

```
504 Захват лямбды — [&FilePayloads]
506 Если (CanDuplicateFileItem(*InFilePayload, nullptr))
508   Вызывает FilePayloads.Add(InFilePayload)
510 Возвращает true
```

<a id="sym-167422"></a>

## ContentBrowserFileData::DuplicateFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 516 · function

```
bool ContentBrowserFileData::DuplicateFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads,TArray<TSharedRef<const FContentBrowserFileItemDataPayload>> & OutNewFilePayloads)
```

AST · строки 516–538

```
518 Объявляет — bool bDidDuplicate = false;
519 Объявляет — TArray<FString> FilesToAdd;
521 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& FilePayload : InFilePayloads)
523   Объявляет — FString NewFilename = FilePayload->GetFilename();
524   Вызывает MakeUniqueFilename(NewFilename)
526   Если (IFileManager::Get().Copy(*NewFilename, *FilePayload->GetFilename(), /*bReplace*/false) == COPY_OK)
528     Объявляет — const FString NewInternalPath = FPaths::GetPath(FilePayload->GetInternalPath().ToString()) / FPaths::GetCleanFilename(NewFilename);
529     Вызывает OutNewFilePayloads.Emplace(MakeShared<FContentBrowserFileItemDataPayload>(*NewInternalPath, NewFilename, FilePayload->GetFileActions()))
530     Записывает в bDidDuplicate значение true
531     Вызывает FilesToAdd.Add(NewFilename)
535 Вызывает USourceControlHelpers::MarkFilesForAdd(FilesToAdd, /*bSilent*/true)
537 Возвращает bDidDuplicate
```

<a id="sym-167423"></a>

## ContentBrowserFileData::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 540 · function

```
bool ContentBrowserFileData::CanDeleteItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 540–553

```
542 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
544   Возвращает CanDeleteFolderItem(*FolderPayload, OutErrorMsg)
547 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
549   Возвращает CanDeleteFileItem(*FilePayload, OutErrorMsg)
552 Возвращает false
```

<a id="sym-167424"></a>

## ContentBrowserFileData::CanDeleteFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 555 · function

```
bool ContentBrowserFileData::CanDeleteFolderItem(const FContentBrowserFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

AST · строки 555–566

```
557 Если (TSharedPtr<const FDirectoryActions> DirectoryActions = InFolderPayload.GetDirectoryActions())
559   Если (DirectoryActions->CanDelete.IsBound())
561     Возвращает DirectoryActions->CanDelete.Execute(InFolderPayload.GetInternalPath(), InFolderPayload.GetFilename(), OutErrorMsg)
565 Возвращает CanModifyFolderItem(InFolderPayload, OutErrorMsg)
```

<a id="sym-167425"></a>

## ContentBrowserFileData::CanDeleteFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 568 · function

```
bool ContentBrowserFileData::CanDeleteFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

AST · строки 568–579

```
570 Если (TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions())
572   Если (FileActions->CanDelete.IsBound())
574     Возвращает FileActions->CanDelete.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), OutErrorMsg)
578 Возвращает CanModifyFileItem(InFilePayload, OutErrorMsg)
```

<a id="sym-167426"></a>

## ContentBrowserFileData::DeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 581 · function

```
bool ContentBrowserFileData::DeleteItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 581–619

```
583 Объявляет — TArray<TSharedRef<const FContentBrowserFolderItemDataPayload>, TInlineAllocator<16>> FolderPayloads;
584 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>, TInlineAllocator<16>> FilePayloads;
586 Объявляет — auto ProcessFolderItem = [&FolderPayloads](const TSharedRef<const FContentBrowserFolderItemDataPayload>& InFolderPayload) { if (CanDeleteFolderItem(*InFolderPayload, nullptr)) { FolderPayloads.Add(InFolderPayload); } return true; };
595 Объявляет — auto ProcessFileItem = [&FilePayloads](const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload) { if (CanDeleteFileItem(*InFilePayload, nullptr)) { FilePayloads.Add(InFilePayload); } return true; };
604 Вызывает EnumerateItemPayloads(InOwnerDataSource, InItems, ProcessFolderItem, ProcessFileItem)
606 Объявляет — bool bDidDelete = false;
608 Если (FolderPayloads.Num() > 0)
610   Обновляет bDidDelete операцией |= с DeleteFolderItems(FolderPayloads)
613 Если (FilePayloads.Num() > 0)
615   Обновляет bDidDelete операцией |= с DeleteFileItems(FilePayloads)
618 Возвращает bDidDelete
```

<a id="sym-167427"></a>

## ContentBrowserFileData::DeleteItems::__anon92b8aba90602

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 587 · function

```
ContentBrowserFileData::DeleteItems::__anon92b8aba90602(const TSharedRef<const FContentBrowserFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 587–593

```
586 Захват лямбды — [&FolderPayloads]
588 Если (CanDeleteFolderItem(*InFolderPayload, nullptr))
590   Вызывает FolderPayloads.Add(InFolderPayload)
592 Возвращает true
```

<a id="sym-167428"></a>

## ContentBrowserFileData::DeleteItems::__anon92b8aba90702

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 596 · function

```
ContentBrowserFileData::DeleteItems::__anon92b8aba90702(const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload)
```

Лямбда AST · строки 596–602

```
595 Захват лямбды — [&FilePayloads]
597 Если (CanDeleteFileItem(*InFilePayload, nullptr))
599   Вызывает FilePayloads.Add(InFilePayload)
601 Возвращает true
```

<a id="sym-167429"></a>

## ContentBrowserFileData::DeleteFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 621 · function

```
bool ContentBrowserFileData::DeleteFolderItems(TArrayView<const TSharedRef<const FContentBrowserFolderItemDataPayload>> InFolderPayloads)
```

AST · строки 621–632

```
623 Объявляет — bool bDidDelete = false;
625 Перебор — for (const TSharedRef<const FContentBrowserFolderItemDataPayload>& FolderPayload : InFolderPayloads)
628   Обновляет bDidDelete операцией |= с DeleteDirectoryIfEmpty(FolderPayload->GetFilename())
631 Возвращает bDidDelete
```

<a id="sym-167430"></a>

## ContentBrowserFileData::DeleteFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 634 · function

```
bool ContentBrowserFileData::DeleteFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads)
```

AST · строки 634–658

```
636 Объявляет — bool bDidDelete = false;
637 Объявляет — TArray<FString> FilesToDelete;
639 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& FilePayload : InFilePayloads)
641   Вызывает FilesToDelete.Add(FilePayload->GetFilename())
644 Если (USourceControlHelpers::MarkFilesForDelete(FilesToDelete, /*bSilent*/true))
646   Записывает в bDidDelete значение true
648 Иначе
650   Объявляет — IFileManager& FileManager = IFileManager::Get();
651   Перебор — for (const FString& FileToDelete : FilesToDelete)
653     Обновляет bDidDelete операцией |= с FileManager.Delete(*FileToDelete)
657 Возвращает bDidDelete
```

<a id="sym-167431"></a>

## ContentBrowserFileData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 660 · function

```
bool ContentBrowserFileData::CanRenameItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 660–664

```
662 Объявляет — constexpr bool bCheckUniqueName = true;
663 Возвращает CanRenameItem(InOwnerDataSource, InItem, bCheckUniqueName, InNewName, OutErrorMsg)
```

<a id="sym-167432"></a>

## ContentBrowserFileData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 666 · function

```
bool ContentBrowserFileData::CanRenameItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 666–679

```
668 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
670   Возвращает CanRenameFolderItem(*FolderPayload, bCheckUniqueName, InNewName, OutErrorMsg)
673 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
675   Возвращает CanRenameFileItem(*FilePayload, bCheckUniqueName, InNewName, OutErrorMsg)
678 Возвращает false
```

<a id="sym-167433"></a>

## ContentBrowserFileData::IsValidName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 681 · function

```
bool ContentBrowserFileData::IsValidName(const bool bIsDirectory,const bool bCheckUniqueName,const FString & InCurrentFilename,const FString & InNewName,FText * OutErrorMsg)
```

AST с фрагментами · строки 681–730

```
684 Объявляет — FText LocalErrorMsg;
685 Если (!FFileHelper::IsFilenameValidForSaving(InNewName, LocalErrorMsg))
687   Вызывает SetOptionalErrorMessage(OutErrorMsg, LocalErrorMsg)
690   Возвращает false
694 Если (!FName::IsValidXName(InNewName, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, OutErrorMsg))
697   Возвращает false
701 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
702 Если (!AssetToolsModule.Get().IsNameAllowed(InNewName, OutErrorMsg))
704   Возвращает false
708 Если (bCheckUniqueName)
710   Объявляет — const FString NewFilename = FPaths::GetPath(InCurrentFilename) / InNewName + FPaths::GetExtension(InCurrentFilename, /*bIncludeDot*/true);
711   Если (bIsDirectory)
713     Если (IFileManager::Get().DirectoryExists(*NewFilename))
715       Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_DirectoryExists", "A directory already exists with this name"))
716       Возвращает false
719   Иначе
721     Если (IFileManager::Get().FileExists(*NewFilename))
723       Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FileExists", "A file already exists with this name"))
724       Возвращает false
729 Возвращает true
```

<a id="sym-167434"></a>

## ContentBrowserFileData::CanRenameFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 732 · function

```
bool ContentBrowserFileData::CanRenameFolderItem(const FContentBrowserFolderItemDataPayload & InFolderPayload,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 732–748

```
734 Если (TSharedPtr<const FDirectoryActions> DirectoryActions = InFolderPayload.GetDirectoryActions())
736   Если (DirectoryActions->CanRename.IsBound())
738     Возвращает DirectoryActions->CanRename.Execute(InFolderPayload.GetInternalPath(), InFolderPayload.GetFilename(), InNewName, OutErrorMsg)
742 Если (InNewName && !IsValidName(/*bIsDirectory*/true, bCheckUniqueName, InFolderPayload.GetFilename(), *InNewName, OutErrorMsg))
744   Возвращает false
747 Возвращает CanModifyFolderItem(InFolderPayload, OutErrorMsg)
```

<a id="sym-167435"></a>

## ContentBrowserFileData::CanRenameFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 750 · function

```
bool ContentBrowserFileData::CanRenameFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 750–766

```
752 Если (TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions())
754   Если (FileActions->CanRename.IsBound())
756     Возвращает FileActions->CanRename.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), InNewName, OutErrorMsg)
760 Если (InNewName && !IsValidName(/*bIsDirectory*/false, bCheckUniqueName, InFilePayload.GetFilename(), *InNewName, OutErrorMsg))
762   Возвращает false
765 Возвращает CanModifyFileItem(InFilePayload, OutErrorMsg)
```

<a id="sym-167436"></a>

## ContentBrowserFileData::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 768 · function

```
bool ContentBrowserFileData::RenameItem(const FFileConfigData & InConfig,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString & InNewName,FName & OutNewInternalPath,FString & OutNewFilename)
```

AST · строки 768–787

```
770 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
772   Если (CanRenameFolderItem(*FolderPayload, /*bCheckUniqueName*/false, &InNewName, nullptr))
774     Возвращает RenameFolderItem(InConfig, *FolderPayload, InNewName, OutNewInternalPath, OutNewFilename)
778 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
780   Если (CanRenameFileItem(*FilePayload, /*bCheckUniqueName*/false, &InNewName, nullptr))
782     Возвращает RenameFileItem(*FilePayload, InNewName, OutNewInternalPath, OutNewFilename)
786 Возвращает false
```

<a id="sym-167437"></a>

## ContentBrowserFileData::RenameFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 789 · function

```
bool ContentBrowserFileData::RenameFolderItem(const FFileConfigData & InConfig,const FContentBrowserFolderItemDataPayload & InFolderPayload,const FString & InNewName,FName & OutNewInternalPath,FString & OutNewFilename)
```

AST · строки 789–801

```
791 Объявляет — const FString NewFilename = FPaths::GetPath(InFolderPayload.GetFilename()) / InNewName;
792 Объявляет — const FDirectoryToMigrate DirectoryToMigrate{ NewFilename, InFolderPayload.GetFilename() };
793 Если (MigrateDirectoryContents(InConfig, MakeArrayView(&DirectoryToMigrate, 1), /*bDeleteSource*/true))
795   Записывает в OutNewInternalPath значение *(FPaths::GetPath(InFolderPayload.GetInternalPath().ToString()) / InNewName)
796   Записывает в OutNewFilename значение NewFilename
797   Возвращает true
800 Возвращает false
```

<a id="sym-167438"></a>

## ContentBrowserFileData::RenameFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 803 · function

```
bool ContentBrowserFileData::RenameFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,const FString & InNewName,FName & OutNewInternalPath,FString & OutNewFilename)
```

AST · строки 803–824

```
805 Объявляет — IFileManager& FileManager = IFileManager::Get();
807 Объявляет — const FString Extension = FPaths::GetExtension(InFilePayload.GetFilename(), /*bIncludeDot*/true);
808 Объявляет — const FString NewFilename = FPaths::GetPath(InFilePayload.GetFilename()) / InNewName + Extension;
809 Если (FileManager.Copy(*NewFilename, *InFilePayload.GetFilename(), /*bReplace*/false) == COPY_OK)
812   Если (!USourceControlHelpers::MarkFileForDelete(InFilePayload.GetFilename(), /*bSilent*/false))
814     Вызывает FileManager.Delete(*InFilePayload.GetFilename())
816   Вызывает USourceControlHelpers::MarkFileForAdd(NewFilename, /*bSilent*/true)
818   Записывает в OutNewInternalPath значение *(FPaths::GetPath(InFilePayload.GetInternalPath().ToString()) / InNewName + Extension)
819   Записывает в OutNewFilename значение NewFilename
820   Возвращает true
823 Возвращает false
```

<a id="sym-167439"></a>

## ContentBrowserFileData::CopyItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 826 · function

```
bool ContentBrowserFileData::CopyItems(const FFileConfigData & InConfig,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FString & InDestDiskPath)
```

AST · строки 826–864

```
829 Если (!CanModifyDirectory(InDestDiskPath, nullptr))
831   Возвращает false
834 Объявляет — TArray<TSharedRef<const FContentBrowserFolderItemDataPayload>, TInlineAllocator<16>> FolderPayloads;
835 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>, TInlineAllocator<16>> FilePayloads;
837 Объявляет — auto ProcessFolderItem = [&FolderPayloads](const TSharedRef<const FContentBrowserFolderItemDataPayload>& InFolderPayload) { FolderPayloads.Add(InFolderPayload); return true; };
843 Объявляет — auto ProcessFileItem = [&FilePayloads](const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload) { FilePayloads.Add(InFilePayload); return true; };
849 Вызывает EnumerateItemPayloads(InOwnerDataSource, InItems, ProcessFolderItem, ProcessFileItem)
851 Объявляет — bool bDidCopy = false;
853 Если (FolderPayloads.Num() > 0)
855   Обновляет bDidCopy операцией |= с CopyFolderItems(InConfig, FolderPayloads, InDestDiskPath)
858 Если (FilePayloads.Num() > 0)
860   Обновляет bDidCopy операцией |= с CopyFileItems(FilePayloads, InDestDiskPath)
863 Возвращает bDidCopy
```

<a id="sym-167440"></a>

## ContentBrowserFileData::CopyItems::__anon92b8aba90802

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 838 · function

```
ContentBrowserFileData::CopyItems::__anon92b8aba90802(const TSharedRef<const FContentBrowserFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 838–841

```
837 Захват лямбды — [&FolderPayloads]
839 Вызывает FolderPayloads.Add(InFolderPayload)
840 Возвращает true
```

<a id="sym-167441"></a>

## ContentBrowserFileData::CopyItems::__anon92b8aba90902

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 844 · function

```
ContentBrowserFileData::CopyItems::__anon92b8aba90902(const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload)
```

Лямбда AST · строки 844–847

```
843 Захват лямбды — [&FilePayloads]
845 Вызывает FilePayloads.Add(InFilePayload)
846 Возвращает true
```

<a id="sym-167442"></a>

## ContentBrowserFileData::CopyFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 866 · function

```
bool ContentBrowserFileData::CopyFolderItems(const FFileConfigData & InConfig,TArrayView<const TSharedRef<const FContentBrowserFolderItemDataPayload>> InFolderPayloads,const FString & InDestDiskPath)
```

AST · строки 866–875

```
868 Объявляет — TArray<FDirectoryToMigrate, TInlineAllocator<16>> DirectoriesToMigrate;
869 Перебор — for (const TSharedRef<const FContentBrowserFolderItemDataPayload>& FolderPayload : InFolderPayloads)
871   Вызывает DirectoriesToMigrate.Add(FDirectoryToMigrate{ InDestDiskPath / FPaths::GetCleanFilename(FolderPayload->GetFilename()), FolderPayload->GetFilename() })
874 Возвращает MigrateDirectoryContents(InConfig, DirectoriesToMigrate, /*bDeleteSource*/false)
```

<a id="sym-167443"></a>

## ContentBrowserFileData::CopyFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 877 · function

```
bool ContentBrowserFileData::CopyFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads,const FString & InDestDiskPath)
```

AST · строки 877–895

```
879 Объявляет — bool bDidCopy = false;
880 Объявляет — TArray<FString> FilesToAdd;
882 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& FilePayload : InFilePayloads)
884   Объявляет — const FString NewFilename = InDestDiskPath / FPaths::GetCleanFilename(FilePayload->GetFilename());
885   Если (IFileManager::Get().Copy(*NewFilename, *FilePayload->GetFilename(), /*bReplace*/false) == COPY_OK)
887     Записывает в bDidCopy значение true
888     Вызывает FilesToAdd.Add(NewFilename)
892 Вызывает USourceControlHelpers::MarkFilesForAdd(FilesToAdd, /*bSilent*/true)
894 Возвращает bDidCopy
```

<a id="sym-167444"></a>

## ContentBrowserFileData::MoveItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 897 · function

```
bool ContentBrowserFileData::MoveItems(const FFileConfigData & InConfig,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FString & InDestDiskPath)
```

AST · строки 897–943

```
900 Если (!CanModifyDirectory(InDestDiskPath, nullptr))
902   Возвращает false
905 Объявляет — TArray<TSharedRef<const FContentBrowserFolderItemDataPayload>, TInlineAllocator<16>> FolderPayloads;
906 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>, TInlineAllocator<16>> FilePayloads;
908 Объявляет — auto ProcessFolderItem = [&FolderPayloads](const TSharedRef<const FContentBrowserFolderItemDataPayload>& InFolderPayload) { // Moving has to be able to delete the original item if (CanModifyFolderItem(*InFolderPayload, nullptr)) { FolderPayloads.Add(InFolderPayload); } return true; };
918 Объявляет — auto ProcessFileItem = [&FilePayloads](const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload) { // Moving has to be able to delete the original item if (CanModifyFileItem(*InFilePayload, nullptr)) { FilePayloads.Add(InFilePayload); } return true; };
928 Вызывает EnumerateItemPayloads(InOwnerDataSource, InItems, ProcessFolderItem, ProcessFileItem)
930 Объявляет — bool bDidMove = false;
932 Если (FolderPayloads.Num() > 0)
934   Обновляет bDidMove операцией |= с MoveFolderItems(InConfig, FolderPayloads, InDestDiskPath)
937 Если (FilePayloads.Num() > 0)
939   Обновляет bDidMove операцией |= с MoveFileItems(FilePayloads, InDestDiskPath)
942 Возвращает bDidMove
```

<a id="sym-167445"></a>

## ContentBrowserFileData::MoveItems::__anon92b8aba90a02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 909 · function

```
ContentBrowserFileData::MoveItems::__anon92b8aba90a02(const TSharedRef<const FContentBrowserFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 909–916

```
908 Захват лямбды — [&FolderPayloads]
911 Если (CanModifyFolderItem(*InFolderPayload, nullptr))
913   Вызывает FolderPayloads.Add(InFolderPayload)
915 Возвращает true
```

<a id="sym-167446"></a>

## ContentBrowserFileData::MoveItems::__anon92b8aba90b02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 919 · function

```
ContentBrowserFileData::MoveItems::__anon92b8aba90b02(const TSharedRef<const FContentBrowserFileItemDataPayload>& InFilePayload)
```

Лямбда AST · строки 919–926

```
918 Захват лямбды — [&FilePayloads]
921 Если (CanModifyFileItem(*InFilePayload, nullptr))
923   Вызывает FilePayloads.Add(InFilePayload)
925 Возвращает true
```

<a id="sym-167447"></a>

## ContentBrowserFileData::MoveFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 945 · function

```
bool ContentBrowserFileData::MoveFolderItems(const FFileConfigData & InConfig,TArrayView<const TSharedRef<const FContentBrowserFolderItemDataPayload>> InFolderPayloads,const FString & InDestDiskPath)
```

AST · строки 945–954

```
947 Объявляет — TArray<FDirectoryToMigrate, TInlineAllocator<16>> DirectoriesToMigrate;
948 Перебор — for (const TSharedRef<const FContentBrowserFolderItemDataPayload>& FolderPayload : InFolderPayloads)
950   Вызывает DirectoriesToMigrate.Add(FDirectoryToMigrate{ InDestDiskPath / FPaths::GetCleanFilename(FolderPayload->GetFilename()), FolderPayload->GetFilename() })
953 Возвращает MigrateDirectoryContents(InConfig, DirectoriesToMigrate, /*bDeleteSource*/true)
```

<a id="sym-167448"></a>

## ContentBrowserFileData::MoveFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 956 · function

```
bool ContentBrowserFileData::MoveFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads,const FString & InDestDiskPath)
```

AST · строки 956–986

```
958 Объявляет — bool bDidMove = false;
959 Объявляет — TArray<FString> FilesToAdd;
960 Объявляет — TArray<FString> FilesToDelete;
962 Объявляет — IFileManager& FileManager = IFileManager::Get();
964 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& FilePayload : InFilePayloads)
967   Объявляет — const FString NewFilename = InDestDiskPath / FPaths::GetCleanFilename(FilePayload->GetFilename());
968   Если (FileManager.Copy(*NewFilename, *FilePayload->GetFilename(), /*bReplace*/false) == COPY_OK)
970     Записывает в bDidMove значение true
971     Вызывает FilesToAdd.Add(NewFilename)
972     Вызывает FilesToDelete.Add(FilePayload->GetFilename())
976 Вызывает USourceControlHelpers::MarkFilesForAdd(FilesToAdd, /*bSilent*/true)
977 Если (!USourceControlHelpers::MarkFilesForDelete(FilesToDelete, /*bSilent*/true))
979   Перебор — for (const FString& FileToDelete : FilesToDelete)
981     Вызывает FileManager.Delete(*FileToDelete)
985 Возвращает bDidMove
```

<a id="sym-167449"></a>

## ContentBrowserFileData::UpdateItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 988 · function

```
bool ContentBrowserFileData::UpdateItemThumbnail(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

AST · строки 988–996

```
990 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
992   Возвращает UpdateFileItemThumbnail(*FilePayload, InThumbnail)
995 Возвращает false
```

<a id="sym-167450"></a>

## ContentBrowserFileData::UpdateFileItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 998 · function

```
bool ContentBrowserFileData::UpdateFileItemThumbnail(const FContentBrowserFileItemDataPayload & InFilePayload,FAssetThumbnail & InThumbnail)
```

AST · строки 998–1007

```
1000 Если (TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions())
1002   Вызывает InThumbnail.SetAsset(FAssetData(InFilePayload.GetInternalPath(), *FPaths::GetPath(InFilePayload.GetInternalPath().ToString()), *FPaths::GetBaseFilename(InFilePayload.GetFilename()), FileActions->TypeName))
1003   Возвращает true
1006 Возвращает false
```

<a id="sym-167451"></a>

## ContentBrowserFileData::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1009 · function

```
bool ContentBrowserFileData::GetItemPhysicalPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

AST · строки 1009–1022

```
1011 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
1013   Возвращает GetFolderItemPhysicalPath(*FolderPayload, OutDiskPath)
1016 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
1018   Возвращает GetFileItemPhysicalPath(*FilePayload, OutDiskPath)
1021 Возвращает false
```

<a id="sym-167452"></a>

## ContentBrowserFileData::GetFolderItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1024 · function

```
bool ContentBrowserFileData::GetFolderItemPhysicalPath(const FContentBrowserFolderItemDataPayload & InFolderPayload,FString & OutDiskPath)
```

AST · строки 1024–1034

```
1026 Объявляет — const FString& Filename = InFolderPayload.GetFilename();
1027 Если (!Filename.IsEmpty())
1029   Записывает в OutDiskPath значение Filename
1030   Возвращает true
1033 Возвращает false
```

<a id="sym-167453"></a>

## ContentBrowserFileData::GetFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1036 · function

```
bool ContentBrowserFileData::GetFileItemPhysicalPath(const FContentBrowserFileItemDataPayload & InFilePayload,FString & OutDiskPath)
```

AST · строки 1036–1046

```
1038 Объявляет — const FString& Filename = InFilePayload.GetFilename();
1039 Если (!Filename.IsEmpty())
1041   Записывает в OutDiskPath значение Filename
1042   Возвращает true
1045 Возвращает false
```

<a id="sym-167454"></a>

## ContentBrowserFileData::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1048 · function

```
bool ContentBrowserFileData::GetItemAttribute(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1048–1061

```
1050 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
1052   Возвращает GetFolderItemAttribute(*FolderPayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
1055 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
1057   Возвращает GetFileItemAttribute(*FilePayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
1060 Возвращает false
```

<a id="sym-167455"></a>

## ContentBrowserFileData::GetFolderItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1063 · function

```
bool ContentBrowserFileData::GetFolderItemAttribute(const FContentBrowserFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1063–1078

```
1065 Объявляет — TSharedPtr<const FDirectoryActions> DirectoryActions = InFolderPayload.GetDirectoryActions();
1066 Если (!DirectoryActions)
1068   Возвращает false
1072 Если (DirectoryActions->GetAttribute.IsBound() && DirectoryActions->GetAttribute.Execute(InFolderPayload.GetInternalPath(), InFolderPayload.GetFilename(), InIncludeMetaData, InAttributeKey, OutAttributeValue))
1074   Возвращает true
1077 Возвращает false
```

<a id="sym-167456"></a>

## ContentBrowserFileData::GetFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1080 · function

```
bool ContentBrowserFileData::GetFileItemAttribute(const FContentBrowserFileItemDataPayload & InFilePayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1080–1118

```
1082 Объявляет — TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions();
1083 Если (!FileActions)
1085   Возвращает false
1089 Если (FileActions->GetAttribute.IsBound() && FileActions->GetAttribute.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), InIncludeMetaData, InAttributeKey, OutAttributeValue))
1091   Возвращает true
1096 Объявляет — static const FName NAME_Type = "Type";
1098 Если (InAttributeKey == ContentBrowserItemAttributes::ItemTypeName || InAttributeKey == NAME_Class || InAttributeKey == NAME_Type)
1100   Вызывает OutAttributeValue.SetValue(FileActions->TypeName.ToString())
1101   Возвращает true
1104 Если (InAttributeKey == ContentBrowserItemAttributes::ItemTypeDisplayName)
1106   Вызывает OutAttributeValue.SetValue(FileActions->TypeDisplayName)
1107   Возвращает true
1110 Если (InAttributeKey == ContentBrowserItemAttributes::ItemColor)
1112   Вызывает OutAttributeValue.SetValue(FileActions->TypeColor.ToString())
1113   Возвращает true
1117 Возвращает false
```

<a id="sym-167457"></a>

## ContentBrowserFileData::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1120 · function

```
bool ContentBrowserFileData::GetItemAttributes(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1120–1133

```
1122 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InOwnerDataSource, InItem))
1124   Возвращает GetFolderItemAttributes(*FolderPayload, InIncludeMetaData, OutAttributeValues)
1127 Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InOwnerDataSource, InItem))
1129   Возвращает GetFileItemAttributes(*FilePayload, InIncludeMetaData, OutAttributeValues)
1132 Возвращает false
```

<a id="sym-167458"></a>

## ContentBrowserFileData::GetFolderItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1135 · function

```
bool ContentBrowserFileData::GetFolderItemAttributes(const FContentBrowserFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1135–1150

```
1137 Объявляет — TSharedPtr<const FDirectoryActions> DirectoryActions = InFolderPayload.GetDirectoryActions();
1138 Если (!DirectoryActions)
1140   Возвращает false
1144 Если (DirectoryActions->GetAttributes.IsBound() && DirectoryActions->GetAttributes.Execute(InFolderPayload.GetInternalPath(), InFolderPayload.GetFilename(), InIncludeMetaData, OutAttributeValues))
1146   Возвращает true
1149 Возвращает false
```

<a id="sym-167459"></a>

## ContentBrowserFileData::GetFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1152 · function

```
bool ContentBrowserFileData::GetFileItemAttributes(const FContentBrowserFileItemDataPayload & InFilePayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1152–1167

```
1154 Объявляет — TSharedPtr<const FFileActions> FileActions = InFilePayload.GetFileActions();
1155 Если (!FileActions)
1157   Возвращает false
1161 Если (FileActions->GetAttributes.IsBound() && FileActions->GetAttributes.Execute(InFilePayload.GetInternalPath(), InFilePayload.GetFilename(), InIncludeMetaData, OutAttributeValues))
1163   Возвращает true
1166 Возвращает false
```

<a id="sym-167460"></a>

## ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1169 · function

```
bool ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter(const FName InFilePath,const FString & InFilename,const FContentBrowserDataFilter & InFilter,const bool bIsFile)
```

AST · строки 1169–1178

```
1171 Объявляет — const FContentBrowserDataPackageFilter* PackageFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataPackageFilter>();
1172 Если (PackageFilter && PackageFilter->PathPermissionList && PackageFilter->PathPermissionList->HasFiltering())
1174   Возвращает PackageFilter->PathPermissionList->PassesStartsWithFilter(InFilePath, /*bAllowParentPaths*/!bIsFile)
1177 Возвращает true
```

<a id="sym-167461"></a>

## ContentBrowserFileData::FDefaultFileActions::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataCore.cpp, строка 1180 · function

```
bool ContentBrowserFileData::FDefaultFileActions::GetItemAttribute(const FName InFilePath,const FString & InFilename,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1180–1218

```
1182 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsDeveloperContent)
1184   Объявляет — const bool bIsDevelopersFolder = AssetViewUtils::IsDevelopersFolder(FNameBuilder(InFilePath));
1185   Вызывает OutAttributeValue.SetValue(bIsDevelopersFolder)
1186   Возвращает true
1189 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsLocalizedContent)
1191   Объявляет — const bool bIsLocalizedFolder = FPackageName::IsLocalizedPackage(FNameBuilder(InFilePath));
1192   Вызывает OutAttributeValue.SetValue(bIsLocalizedFolder)
1193   Возвращает true
1196 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsEngineContent)
1198   Объявляет — const bool bIsEngineFolder = AssetViewUtils::IsEngineFolder(FNameBuilder(InFilePath), /*bIncludePlugins*/true);
1199   Вызывает OutAttributeValue.SetValue(bIsEngineFolder)
1200   Возвращает true
1203 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsProjectContent)
1205   Объявляет — const bool bIsProjectFolder = AssetViewUtils::IsProjectFolder(FNameBuilder(InFilePath), /*bIncludePlugins*/true);
1206   Вызывает OutAttributeValue.SetValue(bIsProjectFolder)
1207   Возвращает true
1210 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsPluginContent)
1212   Объявляет — const bool bIsPluginFolder = AssetViewUtils::IsPluginFolder(FNameBuilder(InFilePath));
1213   Вызывает OutAttributeValue.SetValue(bIsPluginFolder)
1214   Возвращает true
1217 Возвращает false
```

<a id="sym-167462"></a>

## ContentBrowserFileData::FFileConfigData::SetDirectoryActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 11 · function

```
void ContentBrowserFileData::FFileConfigData::SetDirectoryActions(const FDirectoryActions & InDirectoryActions)
```

AST · строки 11–14

```
13 Записывает в DirectoryActions значение MakeShared<FDirectoryActions>(InDirectoryActions)
```

<a id="sym-167463"></a>

## ContentBrowserFileData::FFileConfigData::GetDirectoryActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 16 · function

```
TSharedPtr<const FDirectoryActions> ContentBrowserFileData::FFileConfigData::GetDirectoryActions()
```

AST · строки 16–19

```
18 Возвращает DirectoryActions
```

<a id="sym-167464"></a>

## ContentBrowserFileData::FFileConfigData::RegisterFileActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 21 · function

```
void ContentBrowserFileData::FFileConfigData::RegisterFileActions(const FFileActions & InFileActions)
```

AST · строки 21–25

```
23 Вызывает checkf(!FileActionsMap.Contains(InFileActions.TypeExtension), TEXT("Extension '%s' was already registered!"), *InFileActions.TypeExtension)
24 Вызывает FileActionsMap.Add(InFileActions.TypeExtension, MakeShared<FFileActions>(InFileActions))
```

<a id="sym-167465"></a>

## ContentBrowserFileData::FFileConfigData::FindFileActionsForExtension

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 27 · function

```
TSharedPtr<const FFileActions> ContentBrowserFileData::FFileConfigData::FindFileActionsForExtension(FStringView InTypeExtension) const
```

AST · строки 27–31

```
29 Объявляет — const TSharedPtr<const FFileActions>* FileActionsPtr = FileActionsMap.FindByHash(GetTypeHash(InTypeExtension), InTypeExtension);
30 Возвращает FileActionsPtr ? *FileActionsPtr : nullptr
```

<a id="sym-167466"></a>

## ContentBrowserFileData::FFileConfigData::FindFileActionsForFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 33 · function

```
TSharedPtr<const FFileActions> ContentBrowserFileData::FFileConfigData::FindFileActionsForFilename(FStringView InFilename) const
```

AST · строки 33–37

```
35 Объявляет — const FStringView FileExtension = FPathViews::GetExtension(InFilename);
36 Возвращает FindFileActionsForExtension(FileExtension)
```

<a id="sym-167467"></a>

## ContentBrowserFileData::FFileConfigData::EnumerateFileActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 39 · function

```
void ContentBrowserFileData::FFileConfigData::EnumerateFileActions(TFunctionRef<bool (TSharedRef<const FFileActions>)> InCallback) const
```

AST · строки 39–48

```
41 Перебор — for (const auto& FileActionsPair : FileActionsMap)
43   Если (!InCallback(FileActionsPair.Value.ToSharedRef()))
45     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167468"></a>

## ContentBrowserFileData::FFileConfigData::GetDiscoveryDescription

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataPayload.cpp, строка 50 · function

```
FText ContentBrowserFileData::FFileConfigData::GetDiscoveryDescription() const
```

AST · строки 50–66

```
52 Если (FileActionsMap.Num() > 0)
54   Объявляет — const auto& FileActionsPair = *FileActionsMap.begin();
55   Если (FileActionsMap.Num() == 1)
57     Возвращает FText::Format(LOCTEXT("DiscoveringFileType", "Discovering {0} files..."), FileActionsPair.Value->TypeDisplayName)
59   Иначе
61     Возвращает FText::Format(LOCTEXT("DiscoveringFileTypes", "Discovering {0} (and {1} other) files..."), FileActionsPair.Value->TypeDisplayName, FileActionsMap.Num() - 1)
65 Возвращает FText()
```

<a id="sym-167469"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogContentBrowserFileDataSource,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-167470"></a>

## ContentBrowserFileDataSource::GetRootOfPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 28 · function

```
FStringView ContentBrowserFileDataSource::GetRootOfPath(FStringView InPath)
```

AST · строки 28–40

```
30 Объявляет — const TCHAR* DataPtr = InPath.GetData();
31 Цикл — for (int32 i=1; i < InPath.Len(); ++i)
33   Если (DataPtr[i] == TEXT('/'))
35     Возвращает InPath.Left(i)
39 Возвращает InPath
```

<a id="sym-167471"></a>

## ContentBrowserFileDataSource::GetFilterNamePrefix

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 42 · function

```
FString ContentBrowserFileDataSource::GetFilterNamePrefix()
```

Возвращает результат TEXT с аргументами "ContentBrowserDataFilterFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TEXT("ContentBrowserDataFilterFile")
```

<a id="sym-167472"></a>

## FAssetTypeActions_FileDataSource::GetCategories

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 53 · function

```
uint32 FAssetTypeActions_FileDataSource::GetCategories()
```

AST · строки 53–53

```
53 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-167473"></a>

## FAssetTypeActions_FileDataSource::IsImportedAsset

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 54 · function

```
bool FAssetTypeActions_FileDataSource::IsImportedAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-167474"></a>

## FAssetTypeActions_FileDataSource::GetName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 56 · prototype

```
FText FAssetTypeActions_FileDataSource::GetName() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167482)

<a id="sym-167475"></a>

## FAssetTypeActions_FileDataSource::GetAssetDescription

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 57 · prototype

```
FText FAssetTypeActions_FileDataSource::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167480)

<a id="sym-167476"></a>

## FAssetTypeActions_FileDataSource::GetSupportedClass

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 58 · prototype

```
UClass * FAssetTypeActions_FileDataSource::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167481)

<a id="sym-167477"></a>

## FAssetTypeActions_FileDataSource::GetTypeColor

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 59 · prototype

```
FColor FAssetTypeActions_FileDataSource::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167483)

<a id="sym-167478"></a>

## FAssetTypeActions_FileDataSource::GetFilterName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 60 · prototype

```
FName FAssetTypeActions_FileDataSource::GetFilterName() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167484)

<a id="sym-167479"></a>

## FAssetTypeActions_FileDataSource::GetClassPathName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 61 · prototype

```
FTopLevelAssetPath FAssetTypeActions_FileDataSource::GetClassPathName() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167485)

<a id="sym-167480"></a>

## FAssetTypeActions_FileDataSource::GetAssetDescription

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 71 · function

```
FText FAssetTypeActions_FileDataSource::GetAssetDescription(const struct FAssetData & AssetData) const
```

AST · строки 71–74

```
73 Возвращает Description
```

<a id="sym-167481"></a>

## FAssetTypeActions_FileDataSource::GetSupportedClass

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 76 · function

```
UClass * FAssetTypeActions_FileDataSource::GetSupportedClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 76–79

```
78 Возвращает nullptr
```

<a id="sym-167482"></a>

## FAssetTypeActions_FileDataSource::GetName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 81 · function

```
FText FAssetTypeActions_FileDataSource::GetName() const
```

AST · строки 81–84

```
83 Возвращает Name
```

<a id="sym-167483"></a>

## FAssetTypeActions_FileDataSource::GetTypeColor

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 86 · function

```
FColor FAssetTypeActions_FileDataSource::GetTypeColor() const
```

AST · строки 86–89

```
88 Возвращает TypeColor
```

<a id="sym-167484"></a>

## FAssetTypeActions_FileDataSource::GetFilterName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 91 · function

```
FName FAssetTypeActions_FileDataSource::GetFilterName() const
```

AST · строки 91–94

```
93 Возвращает FilterName
```

<a id="sym-167485"></a>

## FAssetTypeActions_FileDataSource::GetClassPathName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 96 · function

```
FTopLevelAssetPath FAssetTypeActions_FileDataSource::GetClassPathName() const
```

AST · строки 96–99

```
98 Возвращает ClassPathName
```

<a id="sym-167486"></a>

## FContentBrowserFileDataDiscovery::FContentBrowserFileDataDiscovery

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 117 · prototype

```
FContentBrowserFileDataDiscovery::FContentBrowserFileDataDiscovery(const ContentBrowserFileData::FFileConfigData * InConfig)
```

[Разбор связанной реализации](symbols-0168.md#sym-167498)

<a id="sym-167487"></a>

## FContentBrowserFileDataDiscovery::~FContentBrowserFileDataDiscovery

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 118 · prototype

```
FContentBrowserFileDataDiscovery::~FContentBrowserFileDataDiscovery()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-167488"></a>

## FContentBrowserFileDataDiscovery::Init

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 121 · prototype

```
bool FContentBrowserFileDataDiscovery::Init()
```

[Разбор связанной реализации](symbols-0168.md#sym-167499)

Комментарий исходника

```
~ FRunnable interface
```

<a id="sym-167489"></a>

## FContentBrowserFileDataDiscovery::Run

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 122 · prototype

```
uint32 FContentBrowserFileDataDiscovery::Run()
```

[Разбор связанной реализации](symbols-0168.md#sym-167500)

<a id="sym-167490"></a>

## FContentBrowserFileDataDiscovery::Stop

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 123 · prototype

```
void FContentBrowserFileDataDiscovery::Stop()
```

[Разбор связанной реализации](symbols-0168.md#sym-167502)

<a id="sym-167491"></a>

## FContentBrowserFileDataDiscovery::Exit

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 124 · prototype

```
void FContentBrowserFileDataDiscovery::Exit()
```

[Разбор связанной реализации](symbols-0168.md#sym-167503)

<a id="sym-167492"></a>

## FContentBrowserFileDataDiscovery::EnsureCompletion

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 127 · prototype

```
void FContentBrowserFileDataDiscovery::EnsureCompletion()
```

[Разбор связанной реализации](symbols-0168.md#sym-167504)

Комментарий исходника

```
Signals to end the thread and waits for it to close before returning
```

<a id="sym-167493"></a>

## FContentBrowserFileDataDiscovery::GetAndTrimSearchResults

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 130 · prototype

```
bool FContentBrowserFileDataDiscovery::GetAndTrimSearchResults(TArray<FDiscoveredItem> & OutDiscoveredItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167505)

Комментарий исходника

```
Gets search results from the file discovery
```

<a id="sym-167494"></a>

## FContentBrowserFileDataDiscovery::AddPathToSearch

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 133 · prototype

```
void FContentBrowserFileDataDiscovery::AddPathToSearch(const FString & InMountPath,const FString & InDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167506)

Комментарий исходника

```
Adds a path to the search queue
```

<a id="sym-167495"></a>

## FContentBrowserFileDataDiscovery::RemovePathFromSearch

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 136 · prototype

```
void FContentBrowserFileDataDiscovery::RemovePathFromSearch(const FString & InMountPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167507)

Комментарий исходника

```
Removes a path from the search queue, including any sub-paths and pending discovered items
```

<a id="sym-167496"></a>

## FContentBrowserFileDataDiscovery::PrioritizeSearchPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 139 · prototype

```
void FContentBrowserFileDataDiscovery::PrioritizeSearchPath(const FString & PathToPrioritize)
```

[Разбор связанной реализации](symbols-0168.md#sym-167510)

Комментарий исходника

```
If files are currently being asynchronously scanned in the specified path, this will cause them to be scanned before other files
```

<a id="sym-167497"></a>

## FContentBrowserFileDataDiscovery::IsDiscoveringFiles

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 142 · prototype

```
bool FContentBrowserFileDataDiscovery::IsDiscoveringFiles() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167511)

Комментарий исходника

```
True if in the process of discovering files in PathsToSearch
```

<a id="sym-167498"></a>

## FContentBrowserFileDataDiscovery::FContentBrowserFileDataDiscovery

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 173 · function

```
FContentBrowserFileDataDiscovery::FContentBrowserFileDataDiscovery(const ContentBrowserFileData::FFileConfigData * InConfig)
```

AST · строки 173–179

```
174 Инициализирует — : Config(InConfig)
176 Вызывает checkf(Config, TEXT("Config data cannot be null!"))
177 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FContentBrowserFileDataDiscovery"), 0, TPri_BelowNormal)
178 Вызывает checkf(Thread, TEXT("Failed to create content file data discovery thread"))
```

<a id="sym-167499"></a>

## FContentBrowserFileDataDiscovery::Init

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 181 · function

```
bool FContentBrowserFileDataDiscovery::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–184

```
183 Возвращает true
```

<a id="sym-167500"></a>

## FContentBrowserFileDataDiscovery::Run

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 186 · function

```
uint32 FContentBrowserFileDataDiscovery::Run()
```

AST · строки 186–263

```
188 Цикл с условием — while (StopTaskCounter.GetValue() == 0)
190   Объявляет — FScanPath LocalScanPath;
192   Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
194   Если (PendingScanPaths.Num() > 0)
196     Записывает в bIsDiscoveringFiles значение true
199     Записывает в LocalScanPath значение PendingScanPaths[0]
200     Вызывает PendingScanPaths.RemoveAt(0, EAllowShrinking::No)
204   Если (LocalScanPath.DiskPath.Len() > 0)
206     Объявляет — TArray<FScanPath> LocalPendingScanPaths;
207     Объявляет — TArray<FDiscoveredItem> LocalDiscoveredItems;
210     Вызывает IFileManager::Get().IterateDirectory(*LocalScanPath.DiskPath, [this, &LocalScanPath, &LocalPendingScanPaths, &LocalDiscoveredItems](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { bool bIsValidItem = true; FString FilenameOrDirectoryStr = FPaths::ConvertRelativePathToFull(FilenameOrDirectory); if (!bIsDirectory) { bIsValidItem = Config->FindFileActionsForFilename(FilenameOrDirectoryStr).IsValid(); } if (bIsValidItem) { FDiscoveredItem& DiscoveredItem = LocalDiscoveredItems.AddDefaulted_GetRef(); DiscoveredItem.Type = bIsDirectory ? FDiscoveredItem::EType::Directory : FDiscoveredItem::EType::File; DiscoveredItem.DiskPath = MoveTemp(FilenameOrDirectoryStr); DiscoveredItem.MountPath = DiscoveredItem.DiskPath.Replace(*LocalScanPath.DiskPath, *LocalScanPath.MountPath); if (bIsDirectory) { LocalPendingScanPaths.Add(FScanPath{ DiscoveredItem.MountPath, DiscoveredItem.DiskPath }); } } return StopTaskCounter.GetValue() == 0; })
237     Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
242     Вызывает PendingScanPaths.Insert(MoveTemp(LocalPendingScanPaths), 0)
243     Вызывает LocalPendingScanPaths.Reset()
246     Вызывает DiscoveredItems.Append(MoveTemp(LocalDiscoveredItems))
247     Вызывает LocalDiscoveredItems.Reset()
250   Иначе
253     Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
254     Записывает в bIsDiscoveringFiles значение false
258     Вызывает FPlatformProcess::Sleep(0.1f)
262 Возвращает 0
```

<a id="sym-167501"></a>

## FContentBrowserFileDataDiscovery::Run::__anon8d5721510102

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 211 · function

```
bool FContentBrowserFileDataDiscovery::Run::__anon8d5721510102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 211–234

```
210 Захват лямбды — [this, &LocalScanPath, &LocalPendingScanPaths, &LocalDiscoveredItems]
212 Объявляет — bool bIsValidItem = true;
214 Объявляет — FString FilenameOrDirectoryStr = FPaths::ConvertRelativePathToFull(FilenameOrDirectory);
215 Если (!bIsDirectory)
217   Записывает в bIsValidItem значение Config->FindFileActionsForFilename(FilenameOrDirectoryStr).IsValid()
220 Если (bIsValidItem)
222   Объявляет — FDiscoveredItem& DiscoveredItem = LocalDiscoveredItems.AddDefaulted_GetRef();
223   Записывает в DiscoveredItem.Type значение bIsDirectory ? FDiscoveredItem::EType::Directory : FDiscoveredItem::EType::File
224   Записывает в DiscoveredItem.DiskPath значение MoveTemp(FilenameOrDirectoryStr)
225   Записывает в DiscoveredItem.MountPath значение DiscoveredItem.DiskPath.Replace(*LocalScanPath.DiskPath, *LocalScanPath.MountPath)
227   Если (bIsDirectory)
229     Вызывает LocalPendingScanPaths.Add(FScanPath{ DiscoveredItem.MountPath, DiscoveredItem.DiskPath })
233 Возвращает StopTaskCounter.GetValue() == 0
```

<a id="sym-167502"></a>

## FContentBrowserFileDataDiscovery::Stop

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 265 · function

```
void FContentBrowserFileDataDiscovery::Stop()
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает StopTaskCounter.Increment()
```

<a id="sym-167503"></a>

## FContentBrowserFileDataDiscovery::Exit

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 270 · function

```
void FContentBrowserFileDataDiscovery::Exit()
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-167504"></a>

## FContentBrowserFileDataDiscovery::EnsureCompletion

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 274 · function

```
void FContentBrowserFileDataDiscovery::EnsureCompletion()
```

AST · строки 274–289

```
277 Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
278 Вызывает PendingScanPaths.Reset()
281 Вызывает Stop()
283 Если (Thread)
285   Вызывает Thread->WaitForCompletion()
286   Операция — delete Thread
287   Записывает в Thread значение nullptr
```

<a id="sym-167505"></a>

## FContentBrowserFileDataDiscovery::GetAndTrimSearchResults

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 291 · function

```
bool FContentBrowserFileDataDiscovery::GetAndTrimSearchResults(TArray<FDiscoveredItem> & OutDiscoveredItems)
```

AST · строки 291–299

```
293 Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
295 Вызывает OutDiscoveredItems.Append(MoveTemp(DiscoveredItems))
296 Вызывает DiscoveredItems.Reset()
298 Возвращает bIsDiscoveringFiles
```

<a id="sym-167506"></a>

## FContentBrowserFileDataDiscovery::AddPathToSearch

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 301 · function

```
void FContentBrowserFileDataDiscovery::AddPathToSearch(const FString & InMountPath,const FString & InDiskPath)
```

AST · строки 301–305

```
303 Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
304 Вызывает PendingScanPaths.Add(FScanPath{ InMountPath, InDiskPath })
```

<a id="sym-167507"></a>

## FContentBrowserFileDataDiscovery::RemovePathFromSearch

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 307 · function

```
void FContentBrowserFileDataDiscovery::RemovePathFromSearch(const FString & InMountPath)
```

AST · строки 307–327

```
309 Объявляет — const FString MountPathRoot = InMountPath / FString();
313 Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
316 Вызывает PendingScanPaths.RemoveAll([&InMountPath, &MountPathRoot](const FScanPath& InScanPath) { return InScanPath.MountPath == InMountPath || InScanPath.MountPath.StartsWith(MountPathRoot); })
323 Вызывает DiscoveredItems.RemoveAll([&MountPathRoot](const FDiscoveredItem& InDiscoveredItem) { return InDiscoveredItem.MountPath.StartsWith(MountPathRoot); })
```

<a id="sym-167508"></a>

## FContentBrowserFileDataDiscovery::RemovePathFromSearch::__anon8d5721510202

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 317 · function

```
FContentBrowserFileDataDiscovery::RemovePathFromSearch::__anon8d5721510202(const FScanPath& InScanPath)
```

Лямбда AST · строки 317–320

```
316 Захват лямбды — [&InMountPath, &MountPathRoot]
318 Возвращает InScanPath.MountPath == InMountPath || InScanPath.MountPath.StartsWith(MountPathRoot)
```

<a id="sym-167509"></a>

## FContentBrowserFileDataDiscovery::RemovePathFromSearch::__anon8d5721510302

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 324 · function

```
FContentBrowserFileDataDiscovery::RemovePathFromSearch::__anon8d5721510302(const FDiscoveredItem& InDiscoveredItem)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [&MountPathRoot]
325 Возвращает InDiscoveredItem.MountPath.StartsWith(MountPathRoot)
```

<a id="sym-167510"></a>

## FContentBrowserFileDataDiscovery::PrioritizeSearchPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 329 · function

```
void FContentBrowserFileDataDiscovery::PrioritizeSearchPath(const FString & PathToPrioritize)
```

AST · строки 329–346

```
331 Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
334 Если (PathToPrioritize.Len() > 0)
336   Объявляет — int32 LowestNonPriorityPathIdx = 0;
337   Цикл — for (int32 DirIdx = 0; DirIdx < PendingScanPaths.Num(); ++DirIdx)
339     Если (PendingScanPaths[DirIdx].MountPath.StartsWith(PathToPrioritize))
341       Вызывает PendingScanPaths.Swap(DirIdx, LowestNonPriorityPathIdx)
342       Операция — LowestNonPriorityPathIdx++
```

<a id="sym-167511"></a>

## FContentBrowserFileDataDiscovery::IsDiscoveringFiles

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 348 · function

```
bool FContentBrowserFileDataDiscovery::IsDiscoveringFiles() const
```

AST · строки 348–353

```
350 Объявляет — FScopeLock CritSectionLock(&WorkerThreadCriticalSection);
352 Возвращает bIsDiscoveringFiles
```

<a id="sym-167512"></a>

## UContentBrowserFileDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 356 · function

```
void UContentBrowserFileDataSource::Initialize(const ContentBrowserFileData::FFileConfigData & InConfig,const bool InAutoRegister)
```

AST · строки 356–400

```
358 Вызывает Super::Initialize(InAutoRegister)
360 Записывает в Config значение InConfig
362 Если (FPlatformProcess::SupportsMultithreading())
364   Записывает в BackgroundDiscovery значение MakeShared<FContentBrowserFileDataDiscovery>(&Config)
366 Иначе
368   Вызывает UE_LOGF(LogContentBrowserFileDataSource, Error, "UContentBrowserFileDataSource '%ls': Unable to start data source, support for threads is required.", *GetFullName())
373 Объявляет — FToolMenuOwnerScoped MenuOwnerScoped(GetFName());
374 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AddNewContextMenu"))
376   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserFileDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserFileDataSource* This = WeakThis.Get()) { This->PopulateAddNewContextMenu(InMenu); } }))
387 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
388 Вызывает Config.EnumerateFileActions([this, &AssetTools](TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions) { TSharedRef<FAssetTypeActions_FileDataSource> AssetTypeAction = MakeShared<FAssetTypeActions_FileDataSource>(); AssetTypeAction->Name = InFileActions->TypeShortDescription; AssetTypeAction->Description = InFileActions->TypeFullDescription; AssetTypeAction->TypeColor = InFileActions->TypeColor.ToFColor(true); AssetTypeAction->FilterName = *(ContentBrowserFileDataSource::GetFilterNamePrefix() + InFileActions->TypeName.GetAssetName().ToString()); AssetTypeAction->ClassPathName = InFileActions->TypeName; AssetTools.RegisterAssetTypeActions(AssetTypeAction); RegisteredAssetTypeActions.Add(AssetTypeAction); return true; })
```

<a id="sym-167513"></a>

## UContentBrowserFileDataSource::Initialize::__anon8d5721510402

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 377 · function

```
UContentBrowserFileDataSource::Initialize::__anon8d5721510402(UToolMenu* InMenu)
```

Лямбда AST · строки 377–382

```
376 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserFileDataSource>(this)]
378 Если (UContentBrowserFileDataSource* This = WeakThis.Get())
380   Вызывает This->PopulateAddNewContextMenu(InMenu)
```

<a id="sym-167514"></a>

## UContentBrowserFileDataSource::Initialize::__anon8d5721510502

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 389 · function

```
UContentBrowserFileDataSource::Initialize::__anon8d5721510502(TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions)
```

Лямбда AST · строки 389–399

```
388 Захват лямбды — [this, &AssetTools]
390 Объявляет — TSharedRef<FAssetTypeActions_FileDataSource> AssetTypeAction = MakeShared<FAssetTypeActions_FileDataSource>();
391 Записывает в AssetTypeAction->Name значение InFileActions->TypeShortDescription
392 Записывает в AssetTypeAction->Description значение InFileActions->TypeFullDescription
393 Записывает в AssetTypeAction->TypeColor значение InFileActions->TypeColor.ToFColor(true)
394 Записывает в AssetTypeAction->FilterName значение *(ContentBrowserFileDataSource::GetFilterNamePrefix() + InFileActions->TypeName.GetAssetName().ToString())
395 Записывает в AssetTypeAction->ClassPathName значение InFileActions->TypeName
396 Вызывает AssetTools.RegisterAssetTypeActions(AssetTypeAction)
397 Вызывает RegisteredAssetTypeActions.Add(AssetTypeAction)
398 Возвращает true
```

<a id="sym-167515"></a>

## UContentBrowserFileDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 402 · function

```
void UContentBrowserFileDataSource::Shutdown()
```

AST · строки 402–422

```
405 Если (FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
407   Перебор — for (const TSharedRef<IAssetTypeActions>& Action : RegisteredAssetTypeActions)
409     Вызывает AssetToolsModule->Get().UnregisterAssetTypeActions(Action)
413 Вызывает UToolMenus::UnregisterOwner(GetFName())
415 Если (BackgroundDiscovery)
417   Вызывает BackgroundDiscovery->EnsureCompletion()
418   Вызывает BackgroundDiscovery.Reset()
421 Вызывает Super::Shutdown()
```

<a id="sym-167516"></a>

## UContentBrowserFileDataSource::AddFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 424 · function

```
void UContentBrowserFileDataSource::AddFileMount(const FName InFileMountPath,const FString & InFileMountDiskPath)
```

AST · строки 424–479

```
426 Объявляет — FString FileMountPath = InFileMountPath.ToString();
427 Вызывает checkf(FileMountPath.Len() > 0 && FileMountPath[FileMountPath.Len() - 1] != TEXT('/'), TEXT("File mount path '%s' should not be empty or have a trailing slash!"), *FileMountPath)
429 Объявляет — FString FileMountDiskPath = FPaths::ConvertRelativePathToFull(InFileMountDiskPath);
430 Вызывает checkf(FileMountDiskPath.Len() > 0 && FileMountDiskPath[FileMountDiskPath.Len() - 1] != TEXT('/'), TEXT("File mount disk path '%s' should not be empty or have a trailing slash!"), *FileMountDiskPath)
432 Если (!ensureMsgf(!RegisteredFileMounts.Contains(InFileMountPath), TEXT("File mount '%s' already registered!"), *FileMountPath))
434   Завершает вызов без значения
437 Объявляет — FFileMount& RegisteredFileMount = RegisteredFileMounts.Add(InFileMountPath);
438 Записывает в RegisteredFileMount.DiskPath значение FileMountDiskPath
441 Вызывает AddDiscoveredItem(FDiscoveredItem::EType::Directory, FileMountPath, FileMountDiskPath, /*bIsRootPath*/true)
446 Объявляет — const FStringView FileMountPathRoot = ContentBrowserFileDataSource::GetRootOfPath(FileMountPath);
447 Объявляет — const FName FileMountPathRootName(FileMountPathRoot);
448 Объявляет — TArray<FName>& Children = RegisteredFileMountRoots.FindOrAdd(FileMountPathRootName);
449 Вызывает Children.AddUnique(*FileMountPath)
451 Вызывает RootPathAdded(FileMountPathRoot)
455 Вызывает OnAlwaysShowPath(FileMountPath)
457 Если (FPaths::DirectoryExists(FileMountDiskPath))
460   Если (BackgroundDiscovery)
462     Вызывает BackgroundDiscovery->AddPathToSearch(FileMountPath, FileMountDiskPath)
467   Объявляет — static const FName NAME_DirectoryWatcher = "DirectoryWatcher";
468   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(NAME_DirectoryWatcher);
469   Если (IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get())
471     Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( FileMountDiskPath, IDirectoryWatcher::FDirectoryChanged::CreateUObject(this, &UContentBrowserFileDataSource::OnDirectoryChanged, FileMountPath, FileMountDiskPath), RegisteredFileMount.DirectoryWatcherHandle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges )
```

<a id="sym-167517"></a>

## UContentBrowserFileDataSource::RemoveFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 481 · function

```
void UContentBrowserFileDataSource::RemoveFileMount(const FName InFileMountPath)
```

AST · строки 481–534

```
485 Объявляет — FNameBuilder FileMountPathBuilder(InFileMountPath);
486 Объявляет — const FStringView FileMountPathRoot = ContentBrowserFileDataSource::GetRootOfPath(FileMountPathBuilder);
487 Объявляет — const FName FileMountPathRootName(FileMountPathRoot);
489 Объявляет — bool bRemoveRoot = true;
492 Если (TArray<FName>* Children = RegisteredFileMountRoots.Find(FileMountPathRootName))
494   Вызывает Children->Remove(InFileMountPath)
496   Если (Children->Num() > 0)
498     Записывает в bRemoveRoot значение false
500   Иначе
502     Вызывает RegisteredFileMountRoots.Remove(FileMountPathRootName)
506 Если (bRemoveRoot)
508   Вызывает RootPathRemoved(FileMountPathRoot)
512 Объявляет — FFileMount RegisteredFileMount;
513 Если (RegisteredFileMounts.RemoveAndCopyValue(InFileMountPath, RegisteredFileMount))
517   Объявляет — static const FName NAME_DirectoryWatcher = "DirectoryWatcher";
518   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(NAME_DirectoryWatcher);
519   Если (IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get())
521     Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(RegisteredFileMount.DiskPath, RegisteredFileMount.DirectoryWatcherHandle)
526   Если (BackgroundDiscovery)
528     Вызывает BackgroundDiscovery->RemovePathFromSearch(InFileMountPath.ToString())
532   Вызывает RemoveDiscoveredItem(InFileMountPath)
```

<a id="sym-167518"></a>

## UContentBrowserFileDataSource::HasFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 536 · function

```
bool UContentBrowserFileDataSource::HasFileMount(const FName InFileMountPath) const
```

Возвращает результат RegisteredFileMounts.Contains с аргументами InFileMountPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает RegisteredFileMounts.Contains(InFileMountPath)
```

<a id="sym-167519"></a>

## UContentBrowserFileDataSource::Tick

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 541 · function

```
void UContentBrowserFileDataSource::Tick(const float InDeltaTime)
```

AST · строки 541–560

```
543 Вызывает Super::Tick(InDeltaTime)
545 Если (BackgroundDiscovery)
547   Объявляет — TArray<FContentBrowserFileDataDiscovery::FDiscoveredItem> BackgroundDiscoveredItems;
548   Вызывает BackgroundDiscovery->GetAndTrimSearchResults(BackgroundDiscoveredItems)
550   Перебор — for (const FContentBrowserFileDataDiscovery::FDiscoveredItem& BackgroundDiscoveredItem : BackgroundDiscoveredItems)
552     Вызывает AddDiscoveredItem( BackgroundDiscoveredItem.Type == FContentBrowserFileDataDiscovery::FDiscoveredItem::EType::Directory ? FDiscoveredItem::EType::Directory : FDiscoveredItem::EType::File, BackgroundDiscoveredItem.MountPath, BackgroundDiscoveredItem.DiskPath, /*bIsRootPath*/false )
```

<a id="sym-167520"></a>

## UContentBrowserFileDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 562 · function

```
void UContentBrowserFileDataSource::BuildRootPathVirtualTree()
```

AST · строки 562–570

```
564 Вызывает Super::BuildRootPathVirtualTree()
566 Перебор — for (const auto& RegisteredFileMount : RegisteredFileMounts)
568   Вызывает RootPathAdded(ContentBrowserFileDataSource::GetRootOfPath(FNameBuilder(RegisteredFileMount.Key)))
```

<a id="sym-167521"></a>

## UContentBrowserFileDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 572 · function

```
void UContentBrowserFileDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

AST · строки 572–659

```
574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserFileDataSource::CompileFilter)
576 Объявляет — const FContentBrowserDataObjectFilter* ObjectFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataObjectFilter>();
577 Объявляет — const FContentBrowserDataPackageFilter* PackageFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataPackageFilter>();
578 Объявляет — const FContentBrowserDataClassFilter* ClassFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataClassFilter>();
579 Объявляет — const FContentBrowserDataCollectionFilter* CollectionFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataCollectionFilter>();
581 Объявляет — const bool bIncludeFolders = EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders);
582 Объявляет — const bool bIncludeFiles = EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles);
584 Объявляет — const bool bIncludeMisc = EnumHasAnyFlags(InFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeMisc);
586 Объявляет — FContentBrowserDataFilterList& FilterList = OutCompiledFilter.CompiledFilters.FindOrAdd(this);
587 Объявляет — FContentBrowserCompiledFileDataFilter& FileDataFilter = FilterList.FindOrAddFilter<FContentBrowserCompiledFileDataFilter>();
590 Если (!bIncludeMisc || (!bIncludeFolders && !bIncludeFiles))
592   Завершает вызов без значения
595 Объявляет — TArray<FString> FileExtensionsToInclude;
596 Если (ClassFilter)
598   Если (ClassFilter->ClassNamesToInclude.Num() > 0)
600     Объявляет — TArray<FString, TInlineAllocator<2>> ClassNamesToLookFor;
601     Объявляет — TArray<FString, TInlineAllocator<2>> ClassFileExtensions;
603     Вызывает Config.EnumerateFileActions([&ClassNamesToLookFor, &ClassFileExtensions](TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions) { TStringBuilder<64> ClassNameToLookFor; ClassNameToLookFor.Append(ContentBrowserFileDataSource::GetFilterNamePrefix()); ClassNameToLookFor.Append(InFileActions->TypeName.ToString()); ClassNamesToLookFor.Add(ClassNameToLookFor.ToString()); ClassFileExtensions.Add(InFileActions->TypeExtension); return true; })
615     Перебор — for (const FString& ClassName : ClassFilter->ClassNamesToInclude)
617       Объявляет — int32 FoundIndex = INDEX_NONE;
618       Если (ClassNamesToLookFor.Find(ClassName, FoundIndex))
620         Вызывает FileExtensionsToInclude.Add(ClassFileExtensions[FoundIndex])
627 Если ((ObjectFilter && (ObjectFilter->ObjectNamesToInclude.Num() > 0 || ObjectFilter->TagsAndValuesToInclude.Num() > 0)) || (PackageFilter && (PackageFilter->PackageNamesToInclude.Num() > 0 || PackageFilter->PackagePathsToInclude.Num() > 0)) )
631   Завершает вызов без значения
635 Если (ClassFilter && (ClassFilter->ClassNamesToInclude.Num() > 0))
637   Если (FileExtensionsToInclude.Num() == 0)
639     Завершает вызов без значения
644 Если (CollectionFilter && CollectionFilter->Collections.Num() > 0)
646   Завершает вызов без значения
650 Записывает в FileDataFilter.VirtualPathName значение InPath
651 Записывает в FileDataFilter.VirtualPath значение InPath.ToString()
652 Записывает в FileDataFilter.bRecursivePaths значение InFilter.bRecursivePaths
653 Записывает в FileDataFilter.ItemAttributeFilter значение InFilter.ItemAttributeFilter
654 Вызывает FileDataFilter.FileExtensionsToInclude.Append(FileExtensionsToInclude)
655 Если (PackageFilter && PackageFilter->PathPermissionList && PackageFilter->PathPermissionList->HasFiltering())
657   Записывает в FileDataFilter.PermissionList значение PackageFilter->PathPermissionList
```

<a id="sym-167522"></a>

## UContentBrowserFileDataSource::CompileFilter::__anon8d5721510602

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 604 · function

```
UContentBrowserFileDataSource::CompileFilter::__anon8d5721510602(TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions)
```

Лямбда AST · строки 604–612

```
603 Захват лямбды — [&ClassNamesToLookFor, &ClassFileExtensions]
605 Объявляет — TStringBuilder<64> ClassNameToLookFor;
606 Вызывает ClassNameToLookFor.Append(ContentBrowserFileDataSource::GetFilterNamePrefix())
607 Вызывает ClassNameToLookFor.Append(InFileActions->TypeName.ToString())
608 Вызывает ClassNamesToLookFor.Add(ClassNameToLookFor.ToString())
610 Вызывает ClassFileExtensions.Add(InFileActions->TypeExtension)
611 Возвращает true
```

<a id="sym-167523"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 661 · function

```
void UContentBrowserFileDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 661–957

```
663 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
664 Если (!FilterList)
666   Завершает вызов без значения
669 Объявляет — const FContentBrowserCompiledFileDataFilter* FileDataFilter = FilterList->FindFilter<FContentBrowserCompiledFileDataFilter>();
670 Если (!FileDataFilter)
672   Завершает вызов без значения
675 Если (FileDataFilter->VirtualPath.Len() == 0)
677   Завершает вызов без значения
680 Операция — struct FLocalVisitor { FLocalVisitor(UContentBrowserFileDataSource* InDataSource, const FContentBrowserDataCompiledFilter& InFilter, TFunctionRef<bool(FContentBrowserItemData&&)> InCallback, const FContentBrowserCompiledFileDataFilter& InFileDataFilter) : DataSource(InDataSource), Filter(InFilter), Callback(InCallback), FileDataFilter(InFileDataFilter) { bIncludeFolders = EnumHasAnyFlags(Filter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders); bIncludeFiles = EnumHasAnyFlags(Filter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles); bRecursivePaths = FileDataFilter.bRecursivePaths; } public: bool OnReachedInternalPath(const FName InPath, bool bCreateFolderItemForThisFolder, bool bNeedsFilterCheck) { const FDiscoveredItem* DiscoveredItem = DataSource->DiscoveredItems.Find(InPath); if (DiscoveredItem && DiscoveredItem->Type == UContentBrowserFileDataSource::FDiscoveredItem::EType::Directory) { int32 FolderDepth = 0; { FNameBuilder PathBuilder(InPath); if (bNeedsFilterCheck && !UContentBrowserFileDataSource::PassesFilters(PathBuilder, *DiscoveredItem, 0, FileDataFilter)) { return true; } FolderDepth = ContentBrowserDataUtils::CalculateFolderDepthOfPath(PathBuilder); } if (bIncludeFolders && bCreateFolderItemForThisFolder) { if (!Callback(DataSource->CreateFolderItem(InPath, DiscoveredItem->DiskPath))) { return false; } if (!bRecursivePaths) { return true; } } return EnumerateSubPaths(InPath, *DiscoveredItem, FolderDepth); } return true; } static int32 CalculateFolderDepthOfPath(const FName InPath) { return ContentBrowserDataUtils::CalculateFolderDepthOfPath(FNameBuilder(InPath)); } bool PassesFilters(const FName InPath) const { return DataSource->PassesFilters(InPath, 0, FileDataFilter); } /** Returns true if any internal root path under the given virtual path passes filters */ bool FullyVirtualPathPassesFilters(const FName FullyVirtualPath) const { bool bAnyChildPassesFilters = false; DataSource->RootPathVirtualTree.EnumerateSubPaths(FullyVirtualPath, [this, &bAnyChildPassesFilters](FName VirtualSubPath, FName InternalSubPath) { if (bAnyChildPassesFilters == true) { // Stop enumeration return false; } else if (!InternalSubPath.IsNone() && PassesFilters(InternalSubPath)) { // Stop enumeration bAnyChildPassesFilters = true; return false; } return true; }, true); return bAnyChildPassesFilters; } /** * Enumerate and call function on each child item of a folder that passes filter * * @param ItemMountPath Mount path of folder item (eg, /Game/Scripts) * @param InDiscoveredItem Folder from DataSource->DiscoveredItems TMap * @param InFolderDepthChecked Number of folders deep of ItemMountPath that have already been checked by PassesFilter (eg, 0 if none, 1 if /A, 2 if /A/B, etc..) * @return True if enumerate was not stopped, False if enumerate should stop */ bool EnumerateSubPaths(const FName ItemMountPath, const FDiscoveredItem& InDiscoveredItem, const int32 InFolderDepthChecked) { for (const FName ChildItemName : InDiscoveredItem.ChildItems) { if (const FDiscoveredItem* DiscoveredChildItem = DataSource->DiscoveredItems.Find(ChildItemName)) { if (DiscoveredChildItem->Type == FDiscoveredItem::EType::Directory) { if (!UContentBrowserFileDataSource::PassesFilters(FNameBuilder(ChildItemName), *DiscoveredChildItem, InFolderDepthChecked, FileDataFilter)) { continue; } if (bIncludeFolders) { if (!Callback(DataSource->CreateFolderItem(ChildItemName, DiscoveredChildItem->DiskPath))) { return false; } } if (FileDataFilter.bRecursivePaths) { if (!EnumerateSubPaths(ChildItemName, *DiscoveredChildItem, InFolderDepthChecked + 1)) { return false; } } } else if (DiscoveredChildItem->Type == FDiscoveredItem::EType::File) { if (bIncludeFiles && PassesFileTypeFilter(DiscoveredChildItem->DiskPath)) { if (!Callback(DataSource->CreateFileItem(ChildItemName, DiscoveredChildItem->DiskPath))) { return false; } } } } } return true; }; bool PassesFileTypeFilter(const FStringView DiskPath) { if (FileDataFilter.FileExtensionsToInclude.Num() == 0) { return true; } int32 LastDot = INDEX_NONE; if (DiskPath.FindLastChar(TEXT('.'), LastDot)) { const FStringView FileExtension = DiskPath.Right(DiskPath.Len() - LastDot - 1); if (FileDataFilter.FileExtensionsToInclude.Contains(FileExtension)) { return true; } } return false; } bool IncludeFolders() const { return bIncludeFolders; } bool IncludeFiles() const { return bIncludeFiles; } private: UContentBrowserFileDataSource* DataSource; const FContentBrowserDataCompiledFilter& Filter; TFunctionRef<bool(FContentBrowserItemData&&)> Callback; const FContentBrowserCompiledFileDataFilter& FileDataFilter; bool bIncludeFolders = false; bool bIncludeFiles = false; bool bRecursivePaths = false; }
858 Объявляет — FLocalVisitor Visitor(this, InFilter, InCallback, *FileDataFilter);
859 Если (!Visitor.IncludeFolders() && !Visitor.IncludeFiles())
861   Завершает вызов без значения
864 Вызывает RefreshVirtualPathTreeIfNeeded()
866 Объявляет — FName ConvertedPath;
867 Объявляет — const FName StartingVirtualPath = FileDataFilter->VirtualPathName;
868 Объявляет — const EContentBrowserPathType ConvertedPathType = TryConvertVirtualPath(StartingVirtualPath, ConvertedPath);
869 Если (ConvertedPathType == EContentBrowserPathType::Internal)
871   Вызывает Visitor.OnReachedInternalPath(ConvertedPath, /*bCreateFolderItemForThisFolder*/false, /*bNeedsFilterCheck*/true)
873 Иначе
873   Если (ConvertedPathType == EContentBrowserPathType::Virtual)
875     Если (FileDataFilter->bRecursivePaths)
878       Объявляет — TSet<FName> VirtualPathsPassedFilter;
879       Вызывает VirtualPathsPassedFilter.Reserve(RootPathVirtualTree.NumPaths())
880       Вызывает RootPathVirtualTree.EnumerateSubPaths(StartingVirtualPath, [this, &Visitor, &VirtualPathsPassedFilter](FName VirtualSubPath, FName InternalSubPath) { if (!InternalSubPath.IsNone()) { if (Visitor.PassesFilters(InternalSubPath)) { // Propagate result to parents for (FName It = VirtualSubPath; !It.IsNone(); It = RootPathVirtualTree.GetParentPath(It)) { bool bIsAlreadySet = false; VirtualPathsPassedFilter.Add(It, &bIsAlreadySet); if (bIsAlreadySet) { break; } } } } return true; }, /*recurse*/true)
902       Вызывает RootPathVirtualTree.EnumerateSubPaths(StartingVirtualPath, [this, &Visitor, &InCallback, &VirtualPathsPassedFilter](const FName VirtualSubPath, const FName InternalSubPath) { if (VirtualPathsPassedFilter.Contains(VirtualSubPath)) { if (!InternalSubPath.IsNone()) { if (!Visitor.OnReachedInternalPath(InternalSubPath, /*bCreateFolderItemForThisFolder*/true, /*bNeedsFilterCheck*/false)) { return false; } } else { if (Visitor.IncludeFolders()) { if (!InCallback(CreateVirtualFolderItem(VirtualSubPath))) { return false; } } } } return true; }, /*recurse*/true)
928     Иначе
930       Вызывает RootPathVirtualTree.EnumerateSubPaths(StartingVirtualPath, [this, &Visitor, &InCallback](const FName VirtualSubPath, const FName InternalSubPath) { if (!InternalSubPath.IsNone()) { if (!Visitor.OnReachedInternalPath(InternalSubPath, /*bCreateFolderItemForThisFolder*/true, /*bNeedsFilterCheck*/true)) { return false; } } else { if (Visitor.IncludeFolders()) { if (Visitor.FullyVirtualPathPassesFilters(VirtualSubPath)) { if (!InCallback(CreateVirtualFolderItem(VirtualSubPath))) { return false; } } } } return true; }, /*recurse*/false)
```

<a id="sym-167524"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::FLocalVisitor

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 682 · function

```
UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::FLocalVisitor(UContentBrowserFileDataSource * InDataSource,const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback,const FContentBrowserCompiledFileDataFilter & InFileDataFilter)
```

AST · строки 682–691

```
682 Инициализирует — : DataSource(InDataSource), Filter(InFilter), Callback(InCallback), FileDataFilter(InFileDataFilter)
688 Записывает в bIncludeFolders значение EnumHasAnyFlags(Filter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders)
689 Записывает в bIncludeFiles значение EnumHasAnyFlags(Filter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles)
690 Записывает в bRecursivePaths значение FileDataFilter.bRecursivePaths
```

<a id="sym-167525"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::OnReachedInternalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 695 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::OnReachedInternalPath(const FName InPath,bool bCreateFolderItemForThisFolder,bool bNeedsFilterCheck)
```

AST · строки 695–728

```
697 Объявляет — const FDiscoveredItem* DiscoveredItem = DataSource->DiscoveredItems.Find(InPath);
698 Если (DiscoveredItem && DiscoveredItem->Type == UContentBrowserFileDataSource::FDiscoveredItem::EType::Directory)
700   Объявляет — int32 FolderDepth = 0;
702   Объявляет — FNameBuilder PathBuilder(InPath);
703   Если (bNeedsFilterCheck && !UContentBrowserFileDataSource::PassesFilters(PathBuilder, *DiscoveredItem, 0, FileDataFilter))
705     Возвращает true
708   Записывает в FolderDepth значение ContentBrowserDataUtils::CalculateFolderDepthOfPath(PathBuilder)
711   Если (bIncludeFolders && bCreateFolderItemForThisFolder)
713     Если (!Callback(DataSource->CreateFolderItem(InPath, DiscoveredItem->DiskPath)))
715       Возвращает false
718     Если (!bRecursivePaths)
720       Возвращает true
724   Возвращает EnumerateSubPaths(InPath, *DiscoveredItem, FolderDepth)
727 Возвращает true
```

<a id="sym-167526"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::CalculateFolderDepthOfPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 730 · function

```
int32 UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::CalculateFolderDepthOfPath(const FName InPath)
```

AST · строки 730–733

```
732 Возвращает ContentBrowserDataUtils::CalculateFolderDepthOfPath(FNameBuilder(InPath))
```

<a id="sym-167527"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::PassesFilters

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 735 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::PassesFilters(const FName InPath) const
```

Возвращает результат DataSource->PassesFilters с аргументами InPath, 0, FileDataFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает DataSource->PassesFilters(InPath, 0, FileDataFilter)
```

<a id="sym-167528"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::FullyVirtualPathPassesFilters

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 741 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::FullyVirtualPathPassesFilters(const FName FullyVirtualPath) const
```

AST · строки 741–763

```
743 Объявляет — bool bAnyChildPassesFilters = false;
745 Вызывает DataSource->RootPathVirtualTree.EnumerateSubPaths(FullyVirtualPath, [this, &bAnyChildPassesFilters](FName VirtualSubPath, FName InternalSubPath) { if (bAnyChildPassesFilters == true) { // Stop enumeration return false; } else if (!InternalSubPath.IsNone() && PassesFilters(InternalSubPath)) { // Stop enumeration bAnyChildPassesFilters = true; return false; } return true; }, true)
762 Возвращает bAnyChildPassesFilters
```

<a id="sym-167529"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::FullyVirtualPathPassesFilters::__anon8d5721510702

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 746 · function

```
UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::FullyVirtualPathPassesFilters::__anon8d5721510702(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 746–760

```
745 Захват лямбды — [this, &bAnyChildPassesFilters]
747 Если (bAnyChildPassesFilters == true)
750   Возвращает false
752 Иначе
752   Если (!InternalSubPath.IsNone() && PassesFilters(InternalSubPath))
755     Записывает в bAnyChildPassesFilters значение true
756     Возвращает false
759 Возвращает true
```

<a id="sym-167530"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::EnumerateSubPaths

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 773 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::EnumerateSubPaths(const FName ItemMountPath,const FDiscoveredItem & InDiscoveredItem,const int32 InFolderDepthChecked)
```

AST · строки 773–816

```
775 Перебор — for (const FName ChildItemName : InDiscoveredItem.ChildItems)
777   Если (const FDiscoveredItem* DiscoveredChildItem = DataSource->DiscoveredItems.Find(ChildItemName))
779     Если (DiscoveredChildItem->Type == FDiscoveredItem::EType::Directory)
781       Если (!UContentBrowserFileDataSource::PassesFilters(FNameBuilder(ChildItemName), *DiscoveredChildItem, InFolderDepthChecked, FileDataFilter))
783         Переходит к следующей итерации — continue;
786       Если (bIncludeFolders)
788         Если (!Callback(DataSource->CreateFolderItem(ChildItemName, DiscoveredChildItem->DiskPath)))
790           Возвращает false
794       Если (FileDataFilter.bRecursivePaths)
796         Если (!EnumerateSubPaths(ChildItemName, *DiscoveredChildItem, InFolderDepthChecked + 1))
798           Возвращает false
802     Иначе
802       Если (DiscoveredChildItem->Type == FDiscoveredItem::EType::File)
804         Если (bIncludeFiles && PassesFileTypeFilter(DiscoveredChildItem->DiskPath))
806           Если (!Callback(DataSource->CreateFileItem(ChildItemName, DiscoveredChildItem->DiskPath)))
808             Возвращает false
815 Возвращает true
```

<a id="sym-167531"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::PassesFileTypeFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 818 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::PassesFileTypeFilter(const FStringView DiskPath)
```

AST · строки 818–836

```
820 Если (FileDataFilter.FileExtensionsToInclude.Num() == 0)
822   Возвращает true
825 Объявляет — int32 LastDot = INDEX_NONE;
826 Если (DiskPath.FindLastChar(TEXT('.'), LastDot))
828   Объявляет — const FStringView FileExtension = DiskPath.Right(DiskPath.Len() - LastDot - 1);
829   Если (FileDataFilter.FileExtensionsToInclude.Contains(FileExtension))
831     Возвращает true
835 Возвращает false
```

<a id="sym-167532"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::IncludeFolders

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 838 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::IncludeFolders() const
```

AST · строки 838–841

```
840 Возвращает bIncludeFolders
```

<a id="sym-167533"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::IncludeFiles

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 843 · function

```
bool UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::FLocalVisitor::IncludeFiles() const
```

AST · строки 843–846

```
845 Возвращает bIncludeFiles
```

<a id="sym-167534"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::__anon8d5721510802

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 881 · function

```
UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::__anon8d5721510802(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 881–900

```
880 Захват лямбды — [this, &Visitor, &VirtualPathsPassedFilter]
882 Если (!InternalSubPath.IsNone())
884   Если (Visitor.PassesFilters(InternalSubPath))
887     Цикл — for (FName It = VirtualSubPath; !It.IsNone(); It = RootPathVirtualTree.GetParentPath(It))
889       Объявляет — bool bIsAlreadySet = false;
890       Вызывает VirtualPathsPassedFilter.Add(It, &bIsAlreadySet)
891       Если (bIsAlreadySet)
893         Выходит из ближайшего цикла или switch — break;
899 Возвращает true
```

<a id="sym-167535"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::__anon8d5721510902

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 903 · function

```
UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::__anon8d5721510902(const FName VirtualSubPath, const FName InternalSubPath)
```

Лямбда AST · строки 903–926

```
902 Захват лямбды — [this, &Visitor, &InCallback, &VirtualPathsPassedFilter]
904 Если (VirtualPathsPassedFilter.Contains(VirtualSubPath))
906   Если (!InternalSubPath.IsNone())
908     Если (!Visitor.OnReachedInternalPath(InternalSubPath, /*bCreateFolderItemForThisFolder*/true, /*bNeedsFilterCheck*/false))
910       Возвращает false
913   Иначе
915     Если (Visitor.IncludeFolders())
917       Если (!InCallback(CreateVirtualFolderItem(VirtualSubPath)))
919         Возвращает false
925 Возвращает true
```

<a id="sym-167536"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::__anon8d5721510a02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 931 · function

```
UContentBrowserFileDataSource::EnumerateItemsMatchingFilter::__anon8d5721510a02(const FName VirtualSubPath, const FName InternalSubPath)
```

Лямбда AST · строки 931–954

```
930 Захват лямбды — [this, &Visitor, &InCallback]
932 Если (!InternalSubPath.IsNone())
934   Если (!Visitor.OnReachedInternalPath(InternalSubPath, /*bCreateFolderItemForThisFolder*/true, /*bNeedsFilterCheck*/true))
936     Возвращает false
939 Иначе
941   Если (Visitor.IncludeFolders())
943     Если (Visitor.FullyVirtualPathPassesFilters(VirtualSubPath))
945       Если (!InCallback(CreateVirtualFolderItem(VirtualSubPath)))
947         Возвращает false
953 Возвращает true
```

<a id="sym-167537"></a>

## UContentBrowserFileDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 959 · function

```
void UContentBrowserFileDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 959–979

```
961 Объявляет — FName InternalPath;
962 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
964   Завершает вызов без значения
967 Если (const FDiscoveredItem* DiscoveredItem = DiscoveredItems.Find(InternalPath))
969   Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders) && DiscoveredItem->Type == FDiscoveredItem::EType::Directory)
971     Вызывает InCallback(CreateFolderItem(InternalPath, DiscoveredItem->DiskPath))
974   Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && DiscoveredItem->Type == FDiscoveredItem::EType::File)
976     Вызывает InCallback(CreateFileItem(InternalPath, DiscoveredItem->DiskPath))
```

<a id="sym-167538"></a>

## UContentBrowserFileDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 981 · function

```
void UContentBrowserFileDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 981–1024

```
983 Объявляет — TStringBuilder<256> PathBuilder;
984 Вызывает PathBuilder.Append(InPath)
985 Вызывает FPathViews::NormalizeDirectoryName(PathBuilder)
987 Объявляет — const FStringView Path(PathBuilder);
989 Перебор — for (const TPair<FName, FFileMount>& RegisteredFileMount : RegisteredFileMounts)
991   Если (Path.StartsWith(RegisteredFileMount.Value.DiskPath) && (Path.Len() == RegisteredFileMount.Value.DiskPath.Len() || Path[RegisteredFileMount.Value.DiskPath.Len()] == TEXT('/')))
994     Объявляет — TStringBuilder<256> InternalPathBuilder;
995     Вызывает RegisteredFileMount.Key.AppendString(InternalPathBuilder)
996     Вызывает InternalPathBuilder.Append(FStringView(Path).RightChop(RegisteredFileMount.Value.DiskPath.Len()))
998     Объявляет — FName InternalPath(InternalPathBuilder, FNAME_Find);
999     Если (!InternalPath.IsNone())
1001       Если (const FDiscoveredItem* DiscoveredItem = DiscoveredItems.Find(InternalPath))
1003         Выбор ветви — switch (DiscoveredItem->Type)
1005           Ветка FDiscoveredItem::EType::Directory
1006             Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
1008               Вызывает InCallback(CreateFolderItem(InternalPath, DiscoveredItem->DiskPath))
1010             Выходит из ближайшего цикла или switch — break;
1011           Ветка FDiscoveredItem::EType::File
1012             Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
1014               Вызывает InCallback(CreateFileItem(InternalPath, DiscoveredItem->DiskPath))
1016             Выходит из ближайшего цикла или switch — break;
1019         Завершает вызов без значения
```

<a id="sym-167539"></a>

## UContentBrowserFileDataSource::CanCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1026 · function

```
bool UContentBrowserFileDataSource::CanCreateFolder(const FName InPath,FText * OutErrorMsg)
```

AST · строки 1026–1049

```
1028 Объявляет — FName InternalPath;
1029 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
1031   Возвращает false
1034 Объявляет — FString InternalDiskPath;
1035 Если (!IsKnownFileMount(InternalPath, &InternalDiskPath))
1037   Возвращает false
1040 Если (TSharedPtr<const ContentBrowserFileData::FDirectoryActions> DirectoryActions = Config.GetDirectoryActions())
1042   Если (DirectoryActions->CanCreate.IsBound() && !DirectoryActions->CanCreate.Execute(InternalPath, InternalDiskPath, OutErrorMsg))
1044     Возвращает false
1048 Возвращает ContentBrowserFileData::CanModifyDirectory(InternalDiskPath, OutErrorMsg)
```

<a id="sym-167540"></a>

## UContentBrowserFileDataSource::CreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1051 · function

```
bool UContentBrowserFileDataSource::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

AST · строки 1051–1091

```
1053 Объявляет — FName InternalPath;
1054 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
1056   Возвращает false
1059 Объявляет — FString InternalDiskPath;
1060 Если (!IsKnownFileMount(InternalPath, &InternalDiskPath))
1062   Возвращает false
1065 Объявляет — const FString FolderItemName = FPaths::GetCleanFilename(InternalDiskPath);
1067 Объявляет — FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Misc | EContentBrowserItemFlags::Temporary_Creation, InPath, *FolderItemName, FText::AsCultureInvariant(FolderItemName), MakeShared<FContentBrowserFolderItemDataPayload>(InternalPath, InternalDiskPath, Config.GetDirectoryActions()), { InternalPath });
1077 Записывает в OutPendingItem значение FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateLambda([DataSource = TWeakObjectPtr<UContentBrowserFileDataSource>(this), HideFolderIfEmptyFilter](const FContentBrowserItemData& InItem, const FString& InProposedName, FText* OutErrorMsg) { if (UContentBrowserFileDataSource* DataSourcePtr = DataSource.Get()) { return DataSourcePtr->CanRenameItem(InItem, &InProposedName, HideFolderIfEmptyFilter.Get(), OutErrorMsg); } return false; }), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject( this, &UContentBrowserFileDataSource::OnFinalizeCreateFolder))
1090 Возвращает true
```

<a id="sym-167541"></a>

## UContentBrowserFileDataSource::CreateFolder::__anon8d5721510b02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1080 · function

```
UContentBrowserFileDataSource::CreateFolder::__anon8d5721510b02(const FContentBrowserItemData& InItem, const FString& InProposedName, FText* OutErrorMsg)
```

Лямбда AST · строки 1080–1086

```
1079 Захват лямбды — [DataSource = TWeakObjectPtr<UContentBrowserFileDataSource>(this), HideFolderIfEmptyFilter]
1081 Если (UContentBrowserFileDataSource* DataSourcePtr = DataSource.Get())
1083   Возвращает DataSourcePtr->CanRenameItem(InItem, &InProposedName, HideFolderIfEmptyFilter.Get(), OutErrorMsg)
1085 Возвращает false
```

<a id="sym-167542"></a>

## UContentBrowserFileDataSource::IsDiscoveringItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1093 · function

```
bool UContentBrowserFileDataSource::IsDiscoveringItems(FText * OutStatus)
```

AST · строки 1093–1102

```
1095 Если (BackgroundDiscovery && BackgroundDiscovery->IsDiscoveringFiles())
1097   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutStatus, Config.GetDiscoveryDescription())
1098   Возвращает true
1101 Возвращает false
```

<a id="sym-167543"></a>

## UContentBrowserFileDataSource::PrioritizeSearchPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1104 · function

```
bool UContentBrowserFileDataSource::PrioritizeSearchPath(const FName InPath)
```

AST · строки 1104–1117

```
1106 Объявляет — FName InternalPath;
1107 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
1109   Возвращает false
1112 Если (BackgroundDiscovery)
1114   Вызывает BackgroundDiscovery->PrioritizeSearchPath(InternalPath.ToString())
1116 Возвращает true
```

<a id="sym-167544"></a>

## UContentBrowserFileDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1119 · function

```
bool UContentBrowserFileDataSource::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & ContentsFilter)
```

AST · строки 1119–1163

```
1121 Если (!EnumHasAllFlags(ContentsFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeMisc))
1123   Возвращает false
1126 Объявляет — FName ConvertedPath;
1127 Объявляет — const EContentBrowserPathType ConvertedPathType = TryConvertVirtualPath(InPath, ConvertedPath);
1128 Если (ConvertedPathType == EContentBrowserPathType::Internal)
1130   Если (!IsKnownFileMount(ConvertedPath))
1132     Возвращает false
1135 Иначе
1135   Если (ConvertedPathType == EContentBrowserPathType::Virtual)
1137     Возвращает true
1139   Иначе
1141     Возвращает false
1144 Объявляет — FNameBuilder InternalPathStr(ConvertedPath);
1145 Объявляет — const FStringView InternalPathStrView = InternalPathStr;
1146 Объявляет — const uint32 InternalPathHash = GetTypeHash(InternalPathStrView);
1148 Если (AlwaysVisibleFolders.ContainsByHash(InternalPathHash, InternalPathStrView))
1150   Возвращает true
1154 Если (EmptyFolders.ContainsByHash(InternalPathHash, InternalPathStrView))
1156   Если (ContentsFilter.HideFolderIfEmptyFilter)
1158     Возвращает !HideFolderIfEmpty(*ContentsFilter.HideFolderIfEmptyFilter, ConvertedPath, InternalPathStrView)
1160   Возвращает false
1162 Возвращает true
```

<a id="sym-167545"></a>

## UContentBrowserFileDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1165 · function

```
bool UContentBrowserFileDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

AST · строки 1165–1255

```
1167 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
1168 Если (!FilterList)
1170   Возвращает false
1173 Объявляет — const FContentBrowserCompiledFileDataFilter* FileDataFilter = FilterList->FindFilter<FContentBrowserCompiledFileDataFilter>();
1174 Если (!FileDataFilter)
1176   Возвращает false
1179 Объявляет — FName InternalPath;
1180 Выбор ветви — switch (InItem.GetItemType())
1182   Ветка EContentBrowserItemFlags::Type_Folder
1183     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
1185       Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InItem))
1187         Записывает в InternalPath значение FolderPayload->GetInternalPath()
1190     Выходит из ближайшего цикла или switch — break;
1192   Ветка EContentBrowserItemFlags::Type_File
1193     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
1195       Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = GetFileItemPayload(InItem))
1197         Записывает в InternalPath значение FilePayload->GetInternalPath()
1200     Выходит из ближайшего цикла или switch — break;
1202   Ветка default
1203     Выходит из ближайшего цикла или switch — break;
1206 Если (!InternalPath.IsNone())
1208   Объявляет — const FName VirtualPath = InItem.GetVirtualPath();
1209   Объявляет — FNameBuilder VirtualPathBuilder(VirtualPath);
1210   Объявляет — const FStringView VirtualPathView(VirtualPathBuilder);
1212   Если (VirtualPathView.StartsWith(FileDataFilter->VirtualPath))
1214     Объявляет — const bool bIsExactMatch = VirtualPathView.Len() <= FileDataFilter->VirtualPath.Len();
1217     Если (bIsExactMatch)
1219       Возвращает false
1222     Если (VirtualPathView[FileDataFilter->VirtualPath.Len()] == TEXT('/'))
1224       Объявляет — bool bIsUnderSearchPath = false;
1225       Если (FileDataFilter->bRecursivePaths)
1227         Записывает в bIsUnderSearchPath значение true
1229       Иначе
1231         Объявляет — const FStringView RemainingView = VirtualPathView.RightChop(FileDataFilter->VirtualPath.Len() + 1);
1232         Объявляет — int32 FoundIndex = INDEX_NONE;
1233         Если (!RemainingView.FindChar(TEXT('/'), FoundIndex))
1235           Записывает в bIsUnderSearchPath значение true
1239       Если (bIsUnderSearchPath)
1241         Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_Folder)
1243           Возвращает PassesFilters(InternalPath, 0, *FileDataFilter)
1245         Иначе
1245           Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_File)
1247             Возвращает PassesFilters(InternalPath, 0, *FileDataFilter)
1254 Возвращает false
```

<a id="sym-167546"></a>

## UContentBrowserFileDataSource::PassesFilters

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1257 · function

```
bool UContentBrowserFileDataSource::PassesFilters(const FStringView InPath,const FDiscoveredItem & InDiscoveredItem,const int32 InFolderDepthChecked,const FContentBrowserCompiledFileDataFilter & InFileDataFilter)
```

AST · строки 1257–1273

```
1259 Если (InFileDataFilter.PermissionList.IsValid())
1261   Если (!InFileDataFilter.PermissionList->PassesStartsWithFilter(InPath, /*bAllowParentPaths*/ InDiscoveredItem.Type == UContentBrowserFileDataSource::FDiscoveredItem::EType::File))
1263     Возвращает false
1267 Если (!ContentBrowserDataUtils::PathPassesAttributeFilter(InPath, InFolderDepthChecked, InFileDataFilter.ItemAttributeFilter))
1269   Возвращает false
1272 Возвращает true
```

<a id="sym-167547"></a>

## UContentBrowserFileDataSource::PassesFilters

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1275 · function

```
bool UContentBrowserFileDataSource::PassesFilters(const FName InPath,const int32 InFolderDepthChecked,const FContentBrowserCompiledFileDataFilter & InFileDataFilter) const
```

AST · строки 1275–1283

```
1277 Если (const FDiscoveredItem* DiscoveredItem = DiscoveredItems.Find(InPath))
1279   Возвращает PassesFilters(FNameBuilder(InPath), *DiscoveredItem, InFolderDepthChecked, InFileDataFilter)
1282 Возвращает false
```

<a id="sym-167548"></a>

## UContentBrowserFileDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1285 · function

```
bool UContentBrowserFileDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

Возвращает результат ContentBrowserFileData::GetItemAttribute с аргументами this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1288

```
1287 Возвращает ContentBrowserFileData::GetItemAttribute(this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue)
```

<a id="sym-167549"></a>

## UContentBrowserFileDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1290 · function

```
bool UContentBrowserFileDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

Возвращает результат ContentBrowserFileData::GetItemAttributes с аргументами this, InItem, InIncludeMetaData, OutAttributeValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1290–1293

```
1292 Возвращает ContentBrowserFileData::GetItemAttributes(this, InItem, InIncludeMetaData, OutAttributeValues)
```

<a id="sym-167550"></a>

## UContentBrowserFileDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1295 · function

```
bool UContentBrowserFileDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

Возвращает результат ContentBrowserFileData::GetItemPhysicalPath с аргументами this, InItem, OutDiskPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1295–1298

```
1297 Возвращает ContentBrowserFileData::GetItemPhysicalPath(this, InItem, OutDiskPath)
```

<a id="sym-167551"></a>

## UContentBrowserFileDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1300 · function

```
bool UContentBrowserFileDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserFileData::CanEditItem с аргументами this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1300–1303

```
1302 Возвращает ContentBrowserFileData::CanEditItem(this, InItem, OutErrorMsg)
```

<a id="sym-167552"></a>

## UContentBrowserFileDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1305 · function

```
bool UContentBrowserFileDataSource::EditItem(const FContentBrowserItemData & InItem)
```

AST · строки 1305–1308

```
1307 Возвращает ContentBrowserFileData::EditItems(this, MakeArrayView(&InItem, 1))
```

<a id="sym-167553"></a>

## UContentBrowserFileDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1310 · function

```
bool UContentBrowserFileDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserFileData::EditItems с аргументами this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1310–1313

```
1312 Возвращает ContentBrowserFileData::EditItems(this, InItems)
```

<a id="sym-167554"></a>

## UContentBrowserFileDataSource::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1315 · function

```
bool UContentBrowserFileDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserFileData::CanPreviewItem с аргументами this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1318

```
1317 Возвращает ContentBrowserFileData::CanPreviewItem(this, InItem, OutErrorMsg)
```

<a id="sym-167555"></a>

## UContentBrowserFileDataSource::PreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1320 · function

```
bool UContentBrowserFileDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

AST · строки 1320–1323

```
1322 Возвращает ContentBrowserFileData::PreviewItems(this, MakeArrayView(&InItem, 1))
```

<a id="sym-167556"></a>

## UContentBrowserFileDataSource::BulkPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1325 · function

```
bool UContentBrowserFileDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserFileData::PreviewItems с аргументами this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1325–1328

```
1327 Возвращает ContentBrowserFileData::PreviewItems(this, InItems)
```

<a id="sym-167557"></a>

## UContentBrowserFileDataSource::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1330 · function

```
bool UContentBrowserFileDataSource::CanDuplicateItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserFileData::CanDuplicateItem с аргументами this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1330–1333

```
1332 Возвращает ContentBrowserFileData::CanDuplicateItem(this, InItem, OutErrorMsg)
```

<a id="sym-167558"></a>

## UContentBrowserFileDataSource::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1335 · function

```
bool UContentBrowserFileDataSource::DuplicateItem(const FContentBrowserItemData & InItem,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

AST · строки 1335–1369

```
1337 Объявляет — TSharedPtr<const FContentBrowserFileItemDataPayload_Duplication> NewItemPayload;
1338 Если (ContentBrowserFileData::DuplicateItem(this, InItem, NewItemPayload))
1340   Вызывает checkf(NewItemPayload, TEXT("DuplicateItem returned true, but NewItemPayload was null!"))
1342   Объявляет — FName VirtualizedPath;
1343   Объявляет — FName InternalPath = NewItemPayload->GetInternalPath();
1344   Вызывает TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath)
1346   Объявляет — const FString FileItemName = FPaths::GetBaseFilename(NewItemPayload->GetFilename());
1348   Объявляет — FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Misc | EContentBrowserItemFlags::Temporary_Duplication, VirtualizedPath, *FileItemName, FText::AsCultureInvariant(FileItemName), NewItemPayload, { InternalPath });
1358   Записывает в OutPendingItem значение FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateUObject( this, &UContentBrowserFileDataSource::OnValidateItemName), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject( this, &UContentBrowserFileDataSource::OnFinalizeDuplicateFile))
1365   Возвращает true
1368 Возвращает false
```

<a id="sym-167559"></a>

## UContentBrowserFileDataSource::BulkDuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1371 · function

```
bool UContentBrowserFileDataSource::BulkDuplicateItems(TArrayView<const FContentBrowserItemData> InItems,TArray<FContentBrowserItemData> & OutNewItems)
```

AST · строки 1371–1398

```
1373 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>> NewItemPayloads;
1374 Если (ContentBrowserFileData::DuplicateItems(this, InItems, NewItemPayloads))
1376   Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& NewItemPayload : NewItemPayloads)
1378     Объявляет — FName VirtualizedPath;
1379     Объявляет — FName InternalPath = NewItemPayload->GetInternalPath();
1380     Вызывает TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath)
1382     Объявляет — const FString FileItemName = FPaths::GetBaseFilename(NewItemPayload->GetFilename());
1384     Вызывает OutNewItems.Emplace(FContentBrowserItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Misc, VirtualizedPath, *FileItemName, FText(), NewItemPayload, { InternalPath }))
1394   Возвращает true
1397 Возвращает false
```

<a id="sym-167560"></a>

## UContentBrowserFileDataSource::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1400 · function

```
bool UContentBrowserFileDataSource::CanDeleteItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserFileData::CanDeleteItem с аргументами this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1403

```
1402 Возвращает ContentBrowserFileData::CanDeleteItem(this, InItem, OutErrorMsg)
```

<a id="sym-167561"></a>

## UContentBrowserFileDataSource::DeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1405 · function

```
bool UContentBrowserFileDataSource::DeleteItem(const FContentBrowserItemData & InItem)
```

AST · строки 1405–1408

```
1407 Возвращает ContentBrowserFileData::DeleteItems(this, MakeArrayView(&InItem, 1))
```

<a id="sym-167562"></a>

## UContentBrowserFileDataSource::BulkDeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1410 · function

```
bool UContentBrowserFileDataSource::BulkDeleteItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserFileData::DeleteItems с аргументами this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1410–1413

```
1412 Возвращает ContentBrowserFileData::DeleteItems(this, InItems)
```

<a id="sym-167563"></a>

## UContentBrowserFileDataSource::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1415 · function

```
bool UContentBrowserFileDataSource::CanRenameItem(const FContentBrowserItemData & InItem,const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg)
```

AST · строки 1415–1458

```
1418 Объявляет — FName InternalPath;
1419 Если (!TryConvertVirtualPathToInternal(InItem.GetVirtualPath(), InternalPath))
1421   Возвращает false
1425 Если (IsRootFileMount(InternalPath))
1427   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsFileRoot", "Folder '{0}' is a root file path and cannot be renamed"), FText::FromName(InternalPath)))
1428   Возвращает false
1432 Если (!IsKnownFileMount(InternalPath))
1434   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsNotFilePath", "Folder '{0}' is not a known file path"), FText::FromName(InternalPath)))
1435   Возвращает false
1438 Объявляет — bool bCheckUniqueName = true;
1440 Если (InNewName != nullptr && HideFolderIfEmptyFilter != nullptr)
1442   Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InItem))
1444     Объявляет — FString NewInternalPath = FPaths::GetPath(FolderPayload->GetInternalPath().ToString()) / *InNewName;
1445     Объявляет — const uint32 NewInternalPathHash = GetTypeHash(NewInternalPath);
1447     Если (!AlwaysVisibleFolders.ContainsByHash(NewInternalPathHash, NewInternalPath) && EmptyFolders.ContainsByHash(NewInternalPathHash, NewInternalPath) && HideFolderIfEmpty(*HideFolderIfEmptyFilter, FName(NewInternalPath), NewInternalPath))
1452       Записывает в bCheckUniqueName значение false
1457 Возвращает ContentBrowserFileData::CanRenameItem(this, InItem, bCheckUniqueName, InNewName, OutErrorMsg)
```

<a id="sym-167564"></a>

## UContentBrowserFileDataSource::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1460 · function

```
bool UContentBrowserFileDataSource::RenameItem(const FContentBrowserItemData & InItem,const FString & InNewName,FContentBrowserItemData & OutNewItem)
```

AST · строки 1460–1484

```
1462 Объявляет — FName NewInternalPath;
1463 Объявляет — FString NewFilename;
1464 Если (ContentBrowserFileData::RenameItem(Config, this, InItem, InNewName, NewInternalPath, NewFilename))
1466   Выбор ветви — switch (InItem.GetItemType())
1468     Ветка EContentBrowserItemFlags::Type_Folder
1469       Записывает в OutNewItem значение CreateFolderItem(NewInternalPath, NewFilename)
1470       Выходит из ближайшего цикла или switch — break;
1472     Ветка EContentBrowserItemFlags::Type_File
1473       Записывает в OutNewItem значение CreateFileItem(NewInternalPath, NewFilename)
1474       Выходит из ближайшего цикла или switch — break;
1476     Ветка default
1477       Выходит из ближайшего цикла или switch — break;
1480   Возвращает true
1483 Возвращает false
```

<a id="sym-167565"></a>

## UContentBrowserFileDataSource::CanCopyItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1486 · function

```
bool UContentBrowserFileDataSource::CanCopyItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

AST · строки 1486–1518

```
1489 Объявляет — FName InternalDestPath;
1490 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
1492   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsUnknown", "Folder '{0}' is outside the mount roots of this data source"), FText::FromName(InDestPath)))
1493   Возвращает false
1497 Объявляет — FString InternalDestDiskPath;
1498 Если (!IsKnownFileMount(InternalDestPath, &InternalDestDiskPath))
1500   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsNotFilePath", "Folder '{0}' is not a known file path"), FText::FromName(InDestPath)))
1501   Возвращает false
1505 Если (!ContentBrowserFileData::CanModifyDirectory(InternalDestDiskPath, OutErrorMsg))
1507   Возвращает false
1511 Объявляет — const FName VirtualPath = InItem.GetVirtualPath();
1512 Если (InDestPath == VirtualPath)
1514   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("CopyError_ItemInsideItself", "Can't copy folder inside itself"))
1515   Возвращает false
1517 Возвращает true
```

<a id="sym-167566"></a>

## UContentBrowserFileDataSource::CopyItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1520 · function

```
bool UContentBrowserFileDataSource::CopyItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

AST · строки 1520–1535

```
1522 Объявляет — FName InternalDestPath;
1523 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
1525   Возвращает false
1528 Объявляет — FString InternalDestDiskPath;
1529 Если (!IsKnownFileMount(InternalDestPath, &InternalDestDiskPath))
1531   Возвращает false
1534 Возвращает ContentBrowserFileData::CopyItems(Config, this, MakeArrayView(&InItem, 1), InternalDestDiskPath)
```

<a id="sym-167567"></a>

## UContentBrowserFileDataSource::BulkCopyItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1537 · function

```
bool UContentBrowserFileDataSource::BulkCopyItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 1537–1552

```
1539 Объявляет — FName InternalDestPath;
1540 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
1542   Возвращает false
1545 Объявляет — FString InternalDestDiskPath;
1546 Если (!IsKnownFileMount(InternalDestPath, &InternalDestDiskPath))
1548   Возвращает false
1551 Возвращает ContentBrowserFileData::CopyItems(Config, this, InItems, InternalDestDiskPath)
```

<a id="sym-167568"></a>

## UContentBrowserFileDataSource::CanMoveItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1554 · function

```
bool UContentBrowserFileDataSource::CanMoveItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

AST · строки 1554–1609

```
1557 Объявляет — FName InternalDestPath;
1558 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
1560   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsUnknown", "Folder '{0}' is outside the mount roots of this data source"), FText::FromName(InDestPath)))
1561   Возвращает false
1565 Объявляет — FString InternalDestDiskPath;
1566 Если (!IsKnownFileMount(InternalDestPath, &InternalDestDiskPath))
1568   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsNotFilePath", "Folder '{0}' is not a known file path"), FText::FromName(InDestPath)))
1569   Возвращает false
1573 Если (!ContentBrowserFileData::CanModifyDirectory(InternalDestDiskPath, OutErrorMsg))
1575   Возвращает false
1579 Если (!ContentBrowserFileData::CanModifyItem(this, InItem, OutErrorMsg))
1581   Возвращает false
1586 Объявляет — FName VirtualPath = InItem.GetVirtualPath();
1587 Если (InDestPath == VirtualPath)
1589   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("MoveError_ItemInsideItself", "Can't move Item inside itself"))
1590   Возвращает false
1594 Объявляет — FString VirtualPathAsString = VirtualPath.ToString();
1595 Объявляет — int32 LastSlashIndex = INDEX_NONE;
1596 Вызывает VirtualPathAsString.FindLastChar('/', LastSlashIndex)
1597 Если (LastSlashIndex != INDEX_NONE)
1599   Записывает в VirtualPathAsString значение VirtualPathAsString.Left(VirtualPathAsString.Len() - (VirtualPathAsString.Len() - LastSlashIndex))
1602 Если (InDestPath == FName(VirtualPathAsString))
1604   Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("MoveError_ItemInsideSamePath", "Can't move Item inside the same location"))
1605   Возвращает false
1608 Возвращает true
```

<a id="sym-167569"></a>

## UContentBrowserFileDataSource::MoveItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1611 · function

```
bool UContentBrowserFileDataSource::MoveItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

AST · строки 1611–1626

```
1613 Объявляет — FName InternalDestPath;
1614 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
1616   Возвращает false
1619 Объявляет — FString InternalDestDiskPath;
1620 Если (!IsKnownFileMount(InternalDestPath, &InternalDestDiskPath))
1622   Возвращает false
1625 Возвращает ContentBrowserFileData::MoveItems(Config, this, MakeArrayView(&InItem, 1), InternalDestDiskPath)
```

<a id="sym-167570"></a>

## UContentBrowserFileDataSource::BulkMoveItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1628 · function

```
bool UContentBrowserFileDataSource::BulkMoveItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 1628–1643

```
1630 Объявляет — FName InternalDestPath;
1631 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
1633   Возвращает false
1636 Объявляет — FString InternalDestDiskPath;
1637 Если (!IsKnownFileMount(InternalDestPath, &InternalDestDiskPath))
1639   Возвращает false
1642 Возвращает ContentBrowserFileData::MoveItems(Config, this, InItems, InternalDestDiskPath)
```

<a id="sym-167571"></a>

## UContentBrowserFileDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1645 · function

```
bool UContentBrowserFileDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

Возвращает результат ContentBrowserFileData::UpdateItemThumbnail с аргументами this, InItem, InThumbnail. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1645–1648

```
1647 Возвращает ContentBrowserFileData::UpdateItemThumbnail(this, InItem, InThumbnail)
```

<a id="sym-167572"></a>

## UContentBrowserFileDataSource::CreateFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1650 · function

```
FContentBrowserItemData UContentBrowserFileDataSource::CreateFolderItem(const FName InInternalPath,const FString & InFilename)
```

AST · строки 1650–1662

```
1652 Объявляет — FName VirtualizedPath;
1653 Вызывает TryConvertInternalPathToVirtual(InInternalPath, VirtualizedPath)
1655 Объявляет — FString AlternativeName;
1656 Если (InFilename.IsEmpty())
1658   Записывает в AlternativeName значение FPackageName::GetShortName(VirtualizedPath)
1661 Возвращает ContentBrowserFileData::CreateFolderItem(this, VirtualizedPath, InInternalPath, InFilename.IsEmpty() ? AlternativeName : InFilename, Config.GetDirectoryActions())
```

<a id="sym-167573"></a>

## UContentBrowserFileDataSource::CreateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1664 · function

```
FContentBrowserItemData UContentBrowserFileDataSource::CreateFileItem(const FName InInternalPath,const FString & InFilename)
```

AST · строки 1664–1670

```
1666 Объявляет — FName VirtualizedPath;
1667 Вызывает TryConvertInternalPathToVirtual(InInternalPath, VirtualizedPath)
1669 Возвращает ContentBrowserFileData::CreateFileItem(this, VirtualizedPath, InInternalPath, InFilename, Config.FindFileActionsForFilename(InFilename))
```

<a id="sym-167574"></a>

## UContentBrowserFileDataSource::CreateItemFromDiscovered

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1672 · function

```
FContentBrowserItemData UContentBrowserFileDataSource::CreateItemFromDiscovered(const FName InInternalPath,const FDiscoveredItem & InDiscoveredItem)
```

AST · строки 1672–1679

```
1674 Если (InDiscoveredItem.Type == FDiscoveredItem::EType::Directory)
1676   Возвращает CreateFolderItem(InInternalPath, InDiscoveredItem.DiskPath)
1678 Возвращает CreateFileItem(InInternalPath, InDiscoveredItem.DiskPath)
```

<a id="sym-167575"></a>

## UContentBrowserFileDataSource::GetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1681 · function

```
TSharedPtr<const FContentBrowserFolderItemDataPayload> UContentBrowserFileDataSource::GetFolderItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserFileData::GetFolderItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1681–1684

```
1683 Возвращает ContentBrowserFileData::GetFolderItemPayload(this, InItem)
```

<a id="sym-167576"></a>

## UContentBrowserFileDataSource::GetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1686 · function

```
TSharedPtr<const FContentBrowserFileItemDataPayload> UContentBrowserFileDataSource::GetFileItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserFileData::GetFileItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1686–1689

```
1688 Возвращает ContentBrowserFileData::GetFileItemPayload(this, InItem)
```

<a id="sym-167577"></a>

## UContentBrowserFileDataSource::HideFolderIfEmpty

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1691 · function

```
bool UContentBrowserFileDataSource::HideFolderIfEmpty(const IContentBrowserHideFolderIfEmptyFilter & HideFolderIfEmptyFilter,FName Path,FStringView PathString) const
```

AST · строки 1691–1716

```
1693 Вызывает check(EmptyFolders.ContainsByHash(GetTypeHash(PathString), PathString))
1695 Если (!HideFolderIfEmptyFilter.HideFolderIfEmpty(Path, PathString))
1697   Возвращает false
1700 Если (const FDiscoveredItem* DiscoveredItem = DiscoveredItems.Find(Path))
1702   Вызывает checkf(DiscoveredItem->Type == FDiscoveredItem::EType::Directory, TEXT("Empty folders should not contain files."))
1704   Перебор — for (const FName ChildItem : DiscoveredItem->ChildItems)
1706     Объявляет — FNameBuilder ChildPathBuilder(ChildItem);
1707     Если (!HideFolderIfEmpty(HideFolderIfEmptyFilter, ChildItem, ChildPathBuilder))
1710       Возвращает false
1715 Возвращает true
```

<a id="sym-167578"></a>

## UContentBrowserFileDataSource::IsKnownFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1718 · function

```
bool UContentBrowserFileDataSource::IsKnownFileMount(const FName InMountPath,FString * OutDiskPath) const
```

AST · строки 1718–1745

```
1720 Объявляет — FNameBuilder MountPathStr(InMountPath);
1722 Объявляет — const FStringView MountPathStrView = MountPathStr;
1723 Перебор — for (const auto& RegisteredFileMount : RegisteredFileMounts)
1725   Объявляет — FNameBuilder FileMountMountRootStr(RegisteredFileMount.Key);
1727   Объявляет — const FStringView FileMountMountRootStrView = FileMountMountRootStr;
1728   Если (MountPathStrView.StartsWith(FileMountMountRootStrView, ESearchCase::IgnoreCase) && (MountPathStrView.Len() == FileMountMountRootStrView.Len() || (MountPathStrView.Len() > FileMountMountRootStrView.Len() && MountPathStrView[FileMountMountRootStrView.Len()] == TEXT('/'))) )
1732     Если (OutDiskPath)
1734       Записывает в *OutDiskPath значение MountPathStrView
1735       Вызывает OutDiskPath->RightChopInline(FileMountMountRootStr.Len())
1737       Объявляет — FString Path = FPaths::ConvertRelativePathToFull(*FileMountMountRootStr, *RegisteredFileMount.Value.DiskPath);
1738       Записывает в *OutDiskPath значение Path.Append(*OutDiskPath)
1740     Возвращает true
1744 Возвращает false
```

<a id="sym-167579"></a>

## UContentBrowserFileDataSource::IsRootFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1747 · function

```
bool UContentBrowserFileDataSource::IsRootFileMount(const FName InMountPath,FString * OutDiskPath) const
```

AST · строки 1747–1760

```
1749 Если (const FFileMount* RegisteredFileMount = RegisteredFileMounts.Find(InMountPath))
1751   Если (OutDiskPath)
1753     Записывает в *OutDiskPath значение RegisteredFileMount->DiskPath
1756   Возвращает true
1759 Возвращает false
```

<a id="sym-167580"></a>

## UContentBrowserFileDataSource::AddDiscoveredItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1762 · function

```
void UContentBrowserFileDataSource::AddDiscoveredItem(FDiscoveredItem::EType InItemType,const FString & InMountPath,const FString & InDiskPath,const bool bIsRootPath)
```

Передаёт управление AddDiscoveredItemImpl с аргументами InItemType, InMountPath, InDiskPath, NAME_None, bIsRootPath. Сам вызов записан как отдельная инструкция.

AST · строки 1762–1765

```
1764 Вызывает AddDiscoveredItemImpl(InItemType, InMountPath, InDiskPath, NAME_None, bIsRootPath)
```

<a id="sym-167581"></a>

## UContentBrowserFileDataSource::AddDiscoveredItemImpl

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1767 · function

```
void UContentBrowserFileDataSource::AddDiscoveredItemImpl(FDiscoveredItem::EType InItemType,const FString & InMountPath,const FString & InDiskPath,const FName InChildMountPathName,const bool bIsRootPath)
```

AST · строки 1767–1830

```
1769 Объявляет — const FName MountPathName = *InMountPath;
1772 Если (FDiscoveredItem* DiscoveredItemPtr = DiscoveredItems.Find(MountPathName))
1774   Если (!InChildMountPathName.IsNone())
1776     Вызывает checkf(DiscoveredItemPtr->Type == FDiscoveredItem::EType::Directory, TEXT("Only directory items may have children!"))
1777     Вызывает DiscoveredItemPtr->ChildItems.Add(InChildMountPathName)
1779   Если (DiscoveredItemPtr->Type == FDiscoveredItem::EType::File)
1782     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateItemFromDiscovered(MountPathName, *DiscoveredItemPtr)))
1784   Завершает вызов без значения
1789 Объявляет — FDiscoveredItem& DiscoveredItem = DiscoveredItems.Add(MountPathName);
1790 Записывает в DiscoveredItem.Type значение InItemType
1791 Записывает в DiscoveredItem.DiskPath значение InDiskPath
1792 Если (!InChildMountPathName.IsNone())
1794   Вызывает checkf(DiscoveredItem.Type == FDiscoveredItem::EType::Directory, TEXT("Only directory items may have children!"))
1795   Вызывает DiscoveredItem.ChildItems.Add(InChildMountPathName)
1799 Если (InItemType == FDiscoveredItem::EType::Directory)
1801   Вызывает EmptyFolders.Add(InMountPath)
1807 Если (InMountPath != TEXT("/"))
1809   Объявляет — FString ParentMountPath = FPaths::GetPath(InMountPath);
1810   Если (ParentMountPath.IsEmpty())
1813     Записывает в ParentMountPath значение TEXT("/")
1817   Если (InItemType == FDiscoveredItem::EType::File)
1819     Вызывает OnPathPopulated(ParentMountPath)
1822   Объявляет — const FString ParentDiskPath = bIsRootPath ? FString() : FPaths::GetPath(InDiskPath);
1823   Вызывает AddDiscoveredItemImpl(FDiscoveredItem::EType::Directory, ParentMountPath, ParentDiskPath, MountPathName, bIsRootPath)
1828 Объявляет — FDiscoveredItem& DiscoveredItem = DiscoveredItems.FindChecked(MountPathName);
1829 Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateItemFromDiscovered(MountPathName, DiscoveredItem)))
```

<a id="sym-167582"></a>

## UContentBrowserFileDataSource::RemoveDiscoveredItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1832 · function

```
void UContentBrowserFileDataSource::RemoveDiscoveredItem(const FString & InMountPath)
```

Передаёт управление RemoveDiscoveredItemImpl с аргументами *InMountPath, /*bParentIsOrphan*/false. Сам вызов записан как отдельная инструкция.

AST · строки 1832–1835

```
1834 Вызывает RemoveDiscoveredItemImpl(*InMountPath, /*bParentIsOrphan*/false)
```

<a id="sym-167583"></a>

## UContentBrowserFileDataSource::RemoveDiscoveredItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1837 · function

```
void UContentBrowserFileDataSource::RemoveDiscoveredItem(const FName InMountPath)
```

Передаёт управление RemoveDiscoveredItemImpl с аргументами InMountPath, /*bParentIsOrphan*/false. Сам вызов записан как отдельная инструкция.

AST · строки 1837–1840

```
1839 Вызывает RemoveDiscoveredItemImpl(InMountPath, /*bParentIsOrphan*/false)
```

<a id="sym-167584"></a>

## UContentBrowserFileDataSource::RemoveDiscoveredItemImpl

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1842 · function

```
void UContentBrowserFileDataSource::RemoveDiscoveredItemImpl(const FName InMountPath,const bool bParentIsOrphan)
```

AST · строки 1842–1888

```
1845 Объявляет — FDiscoveredItem DiscoveredItem;
1846 Если (!DiscoveredItems.RemoveAndCopyValue(InMountPath, DiscoveredItem))
1849   Завершает вызов без значения
1853 Если (!bParentIsOrphan)
1855   Объявляет — FString ParentMountPath = FPaths::GetPath(InMountPath.ToString());
1856   Если (ParentMountPath.IsEmpty())
1859     Записывает в ParentMountPath значение TEXT("/")
1862   Если (FDiscoveredItem* ParentItemPtr = DiscoveredItems.Find(*ParentMountPath))
1864     Вызывает ParentItemPtr->ChildItems.Remove(InMountPath)
1869 Перебор — for (const FName& ChildItemMountPath : DiscoveredItem.ChildItems)
1871   Вызывает RemoveDiscoveredItemImpl(ChildItemMountPath, /*bParentIsOrphan*/true)
1874 Если (DiscoveredItem.Type == FDiscoveredItem::EType::Directory)
1876   Объявляет — FNameBuilder MountPathStr(InMountPath);
1877   Объявляет — const FStringView MountPathStrView = MountPathStr;
1878   Объявляет — const uint32 MountPathStrHash = GetTypeHash(MountPathStrView);
1881   Вызывает AlwaysVisibleFolders.RemoveByHash(MountPathStrHash, MountPathStrView)
1882   Вызывает EmptyFolders.RemoveByHash(MountPathStrHash, MountPathStrView)
1887 Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(CreateItemFromDiscovered(InMountPath, DiscoveredItem)))
```

<a id="sym-167585"></a>

## UContentBrowserFileDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1890 · function

```
void UContentBrowserFileDataSource::OnPathPopulated(const FName InPath)
```

AST · строки 1890–1893

```
1892 Вызывает OnPathPopulated(FNameBuilder(InPath))
```

<a id="sym-167586"></a>

## UContentBrowserFileDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1895 · function

```
void UContentBrowserFileDataSource::OnPathPopulated(const FStringView InPath)
```

AST · строки 1895–1928

```
1898 Если (InPath.Len() > 1)
1901   Объявляет — FStringView Path = InPath;
1902   Если (Path[Path.Len() - 1] == TEXT('/'))
1904     Записывает в Path значение Path.Left(Path.Len() - 1)
1909   Объявляет — int32 LastSlashIndex = INDEX_NONE;
1910   Если (Path.FindLastChar(TEXT('/'), LastSlashIndex) && LastSlashIndex > 0)
1912     Вызывает OnPathPopulated(Path.Left(LastSlashIndex))
1917   Объявляет — const uint32 PathHash = GetTypeHash(Path);
1918   Если (EmptyFolders.RemoveByHash(PathHash, Path) > 0)
1921     Объявляет — const FName InternalPath = FName(Path);
1922     Если (const FDiscoveredItem* DiscoveredItem = DiscoveredItems.Find(InternalPath))
1924       Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateFolderItem(InternalPath, DiscoveredItem->DiskPath)))
```

<a id="sym-167587"></a>

## UContentBrowserFileDataSource::OnAlwaysShowPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1930 · function

```
void UContentBrowserFileDataSource::OnAlwaysShowPath(const FName InPath)
```

AST · строки 1930–1933

```
1932 Вызывает OnAlwaysShowPath(FNameBuilder(InPath))
```

<a id="sym-167588"></a>

## UContentBrowserFileDataSource::OnAlwaysShowPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1935 · function

```
void UContentBrowserFileDataSource::OnAlwaysShowPath(const FStringView InPath)
```

AST · строки 1935–1970

```
1938 Если (InPath.Len() > 1)
1941   Объявляет — FStringView Path = InPath;
1942   Если (Path[Path.Len() - 1] == TEXT('/'))
1944     Вызывает Path.LeftInline(Path.Len() - 1)
1949   Объявляет — int32 LastSlashIndex = INDEX_NONE;
1950   Если (Path.FindLastChar(TEXT('/'), LastSlashIndex) && LastSlashIndex > 0)
1952     Вызывает OnAlwaysShowPath(Path.Left(LastSlashIndex))
1957   Объявляет — const uint32 PathHash = GetTypeHash(Path);
1958   Если (!AlwaysVisibleFolders.ContainsByHash(PathHash, Path))
1960     Вызывает AlwaysVisibleFolders.Add(FString(Path))
1963     Объявляет — const FName InternalPath = FName(Path);
1964     Если (const FDiscoveredItem* DiscoveredItem = DiscoveredItems.Find(InternalPath))
1966       Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateFolderItem(InternalPath, DiscoveredItem->DiskPath)))
```

<a id="sym-167589"></a>

## UContentBrowserFileDataSource::OnDirectoryChanged

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 1972 · function

```
void UContentBrowserFileDataSource::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges,const FString InFileMountPath,const FString InFileMountDiskPath)
```

AST · строки 1972–2046

```
1974 Перебор — for (const FFileChangeData& FileChange : InFileChanges)
1979   Объявляет — const FStringView FileExtension = FPathViews::GetExtension(FileChange.Filename);
1980   Объявляет — const bool bHasExtension = !FileExtension.IsEmpty();
1981   Объявляет — const bool bKnownFileType = bHasExtension && Config.FindFileActionsForExtension(FileExtension).IsValid();
1983   Если (bKnownFileType)
1985     Объявляет — const FString FileDiskPath = FPaths::ConvertRelativePathToFull(FileChange.Filename);
1986     Объявляет — const FString FileMountPath = FileDiskPath.Replace(*InFileMountDiskPath, *InFileMountPath);
1988     Выбор ветви — switch (FileChange.Action)
1990       Ветка FFileChangeData::FCA_Added
1991       Ветка FFileChangeData::FCA_Modified
1994         Объявляет — const bool bIsFile = FPaths::FileExists(FileChange.Filename) || !FPaths::DirectoryExists(FileChange.Filename);
1995         Вызывает AddDiscoveredItem(bIsFile ? FDiscoveredItem::EType::File : FDiscoveredItem::EType::Directory, FileMountPath, FileDiskPath, /*bIsRootPath*/false)
1998         Если (!bIsFile && BackgroundDiscovery)
2000           Вызывает BackgroundDiscovery->AddPathToSearch(FileMountPath, FileDiskPath)
2003         Выходит из ближайшего цикла или switch — break;
2005       Ветка FFileChangeData::FCA_Removed
2006         Вызывает RemoveDiscoveredItem(FileMountPath)
2007         Выходит из ближайшего цикла или switch — break;
2009       Ветка default
2010         Выходит из ближайшего цикла или switch — break;
2013   Иначе
2013     Если (!bHasExtension)
2015       Объявляет — const FString FileDiskPath = FPaths::ConvertRelativePathToFull(FileChange.Filename);
2016       Объявляет — const FString FileMountPath = FileDiskPath.Replace(*InFileMountDiskPath, *InFileMountPath);
2018       Выбор ветви — switch (FileChange.Action)
2020         Ветка FFileChangeData::FCA_Added
2023           Объявляет — const bool bIsDirectory = FPaths::DirectoryExists(FileChange.Filename) || !FPaths::FileExists(FileChange.Filename);
2024           Если (bIsDirectory)
2026             Вызывает AddDiscoveredItem(FDiscoveredItem::EType::Directory, FileMountPath, FileDiskPath, /*bIsRootPath*/false)
2029             Если (BackgroundDiscovery)
2031               Вызывает BackgroundDiscovery->AddPathToSearch(FileMountPath, FileDiskPath)
2035           Выходит из ближайшего цикла или switch — break;
2037         Ветка FFileChangeData::FCA_Removed
2038           Вызывает RemoveDiscoveredItem(FileMountPath)
2039           Выходит из ближайшего цикла или switch — break;
2041         Ветка default
2042           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167590"></a>

## UContentBrowserFileDataSource::PopulateAddNewContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2048 · function

```
void UContentBrowserFileDataSource::PopulateAddNewContextMenu(UToolMenu * InMenu)
```

AST · строки 2048–2106

```
2050 Объявляет — const UContentBrowserDataMenuContext_AddNewMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_AddNewMenu>();
2051 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_AddNewMenu was missing!"))
2054 Объявляет — TArray<FName> SelectedFilePaths;
2055 Перебор — for (const FName& SelectedPath : ContextObject->SelectedPaths)
2057   Объявляет — FName InternalPath;
2058   Если (TryConvertVirtualPathToInternal(SelectedPath, InternalPath) && IsKnownFileMount(InternalPath))
2060     Вызывает SelectedFilePaths.Add(InternalPath)
2065 Если (SelectedFilePaths.Num() > 0)
2067   Объявляет — const FCanExecuteAction CanExecuteAssetActionsDelegate = FCanExecuteAction::CreateLambda([NumSelectedFilePaths = SelectedFilePaths.Num()]() { // We can execute file actions when we only have a single file path selected return NumSelectedFilePaths == 1; });
2073   Объявляет — const FName FirstSelectedPath = (SelectedFilePaths.Num() > 0) ? SelectedFilePaths[0] : FName();
2074   Объявляет — FString FirstSelectedDiskPath;
2075   Вызывает IsKnownFileMount(FirstSelectedPath, &FirstSelectedDiskPath)
2079   Объявляет — FToolMenuSection& Section = InMenu->AddSection("ContentBrowserCreateFile", LOCTEXT("CreateFileMenuHeading", "Create File"));
2081   Вызывает Config.EnumerateFileActions([this, ContextObject, &Section, &CanExecuteAssetActionsDelegate, &FirstSelectedPath, &FirstSelectedDiskPath](TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions) { if (!InFileActions->CanCreate.IsBound() || InFileActions->CanCreate.Execute(FirstSelectedPath, FirstSelectedDiskPath, nullptr)) { const FName MenuItemName = *FString::Printf(TEXT("CreateFile_%s"), *InFileActions->TypeName.GetAssetName().ToString()); const FText MenuItemTitle = InFileActions->TypeShortDescription.IsEmpty() ? FText::Format(LOCTEXT("CreateFileWithName", "Create {0} file"), InFileActions->TypeDisplayName) : FText::Format(LOCTEXT("CreateFileWithDesc", "Create {0}"), InFileActions->TypeShortDescription); Section.AddMenuEntry( MenuItemName, MenuItemTitle, InFileActions->TypeFullDescription, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UContentBrowserFileDataSource::OnNewFileRequested, FirstSelectedPath, FirstSelectedDiskPath, InFileActions, ContextObject->OnBeginItemCreation), CanExecuteAssetActionsDelegate ) ); } return true; })
```

<a id="sym-167591"></a>

## UContentBrowserFileDataSource::PopulateAddNewContextMenu::__anon8d5721510c02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2068 · function

```
UContentBrowserFileDataSource::PopulateAddNewContextMenu::__anon8d5721510c02()
```

Лямбда AST · строки 2068–2071

```
2067 Захват лямбды — [NumSelectedFilePaths = SelectedFilePaths.Num()]
2070 Возвращает NumSelectedFilePaths == 1
```

<a id="sym-167592"></a>

## UContentBrowserFileDataSource::PopulateAddNewContextMenu::__anon8d5721510d02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2082 · function

```
UContentBrowserFileDataSource::PopulateAddNewContextMenu::__anon8d5721510d02(TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions)
```

Лямбда AST · строки 2082–2103

```
2081 Захват лямбды — [this, ContextObject, &Section, &CanExecuteAssetActionsDelegate, &FirstSelectedPath, &FirstSelectedDiskPath]
2083 Если (!InFileActions->CanCreate.IsBound() || InFileActions->CanCreate.Execute(FirstSelectedPath, FirstSelectedDiskPath, nullptr))
2085   Объявляет — const FName MenuItemName = *FString::Printf(TEXT("CreateFile_%s"), *InFileActions->TypeName.GetAssetName().ToString());
2086   Объявляет — const FText MenuItemTitle = InFileActions->TypeShortDescription.IsEmpty() ? FText::Format(LOCTEXT("CreateFileWithName", "Create {0} file"), InFileActions->TypeDisplayName) : FText::Format(LOCTEXT("CreateFileWithDesc", "Create {0}"), InFileActions->TypeShortDescription);
2090   Вызывает Section.AddMenuEntry( MenuItemName, MenuItemTitle, InFileActions->TypeFullDescription, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(this, &UContentBrowserFileDataSource::OnNewFileRequested, FirstSelectedPath, FirstSelectedDiskPath, InFileActions, ContextObject->OnBeginItemCreation), CanExecuteAssetActionsDelegate ) )
2102 Возвращает true
```

<a id="sym-167593"></a>

## UContentBrowserFileDataSource::OnNewFileRequested

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2108 · function

```
void UContentBrowserFileDataSource::OnNewFileRequested(const FName InDestFolderPath,const FString InDestFolder,TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation InOnBeginItemCreation)
```

AST · строки 2108–2162

```
2110 Если (!ensure(InOnBeginItemCreation.IsBound()))
2112   Завершает вызов без значения
2115 Объявляет — FStructOnScope CreationConfig;
2116 Объявляет — FString SuggestedFilename;
2117 Если (InFileActions->ConfigureCreation.IsBound())
2119   Если (!InFileActions->ConfigureCreation.Execute(SuggestedFilename, CreationConfig))
2121     Завершает вызов без значения
2125 Если (SuggestedFilename.IsEmpty())
2127   Записывает в SuggestedFilename значение InFileActions->DefaultNewFileName.IsEmpty() ? FString::Printf(TEXT("New%sFile"), *InFileActions->TypeName.GetAssetName().ToString()) : InFileActions->DefaultNewFileName
2129 Обновляет SuggestedFilename операцией += с TEXT(".")
2130 Обновляет SuggestedFilename операцией += с InFileActions->TypeExtension
2132 Объявляет — FString NewFilename = InDestFolder / SuggestedFilename;
2133 Вызывает ContentBrowserFileData::MakeUniqueFilename(NewFilename)
2135 Объявляет — FString NewFilePath = NewFilename;
2136 Вызывает NewFilePath.ReplaceInline(*InDestFolder, *InDestFolderPath.ToString())
2138 Объявляет — FName NewInternalFilePath = *NewFilePath;
2140 Объявляет — FName VirtualizedPath;
2141 Вызывает TryConvertInternalPathToVirtual(NewInternalFilePath, VirtualizedPath)
2143 Объявляет — const FString NewFileItemName = FPaths::GetBaseFilename(NewFilename);
2145 Объявляет — FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Misc | EContentBrowserItemFlags::Temporary_Creation, VirtualizedPath, *NewFileItemName, FText::AsCultureInvariant(NewFileItemName), MakeShared<FContentBrowserFileItemDataPayload_Creation>( NewInternalFilePath, NewFilename, InFileActions, MoveTemp(CreationConfig)), { NewInternalFilePath });
2156 Вызывает InOnBeginItemCreation.Execute(FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateUObject( this, &UContentBrowserFileDataSource::OnValidateItemName), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject( this, &UContentBrowserFileDataSource::OnFinalizeCreateFile)))
```

<a id="sym-167594"></a>

## UContentBrowserFileDataSource::OnValidateItemName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2164 · function

```
bool UContentBrowserFileDataSource::OnValidateItemName(const FContentBrowserItemData & InItem,const FString & InProposedName,FText * OutErrorMsg)
```

Возвращает результат CanRenameItem с аргументами InItem, &InProposedName, nullptr, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2164–2167

```
2166 Возвращает CanRenameItem(InItem, &InProposedName, nullptr, OutErrorMsg)
```

<a id="sym-167595"></a>

## UContentBrowserFileDataSource::OnFinalizeCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2169 · function

```
FContentBrowserItemData UContentBrowserFileDataSource::OnFinalizeCreateFolder(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

AST · строки 2169–2200

```
2171 Вызывает checkf(InItemData.GetOwnerDataSource() == this, TEXT("OnFinalizeCreateFolder was bound to an instance from the wrong data source!"))
2172 Вызывает checkf(EnumHasAllFlags(InItemData.GetItemFlags(), EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Temporary_Creation), TEXT("OnFinalizeCreateFolder called for an instance with the incorrect type flags!"))
2175 Если (TSharedPtr<const FContentBrowserFolderItemDataPayload> FolderPayload = GetFolderItemPayload(InItemData))
2177   Объявляет — auto CreateDirectory = [&FolderPayload](const FName InNewInternalPath, const FString& InNewInternalDiskPath) { if (TSharedPtr<const ContentBrowserFileData::FDirectoryActions> DirectoryActions = FolderPayload->GetDirectoryActions()) { if (DirectoryActions->Create.IsBound()) { return DirectoryActions->Create.Execute(InNewInternalPath, InNewInternalDiskPath, FStructOnScope()); } } return IFileManager::Get().MakeDirectory(*InNewInternalDiskPath, true); };
2190   Объявляет — const FName NewInternalPath = *(FPaths::GetPath(FolderPayload->GetInternalPath().ToString()) / InProposedName);
2191   Объявляет — const FString NewPathOnDisk = FPaths::GetPath(FolderPayload->GetFilename()) / InProposedName;
2192   Если (CreateDirectory(NewInternalPath, NewPathOnDisk))
2194     Возвращает CreateFolderItem(NewInternalPath, NewPathOnDisk)
2198 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FailedToCreateFolder", "Failed to create folder"))
2199 Возвращает FContentBrowserItemData()
```

<a id="sym-167596"></a>

## UContentBrowserFileDataSource::OnFinalizeCreateFolder::__anon8d5721510e02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2178 · function

```
UContentBrowserFileDataSource::OnFinalizeCreateFolder::__anon8d5721510e02(const FName InNewInternalPath, const FString& InNewInternalDiskPath)
```

Лямбда AST · строки 2178–2188

```
2177 Захват лямбды — [&FolderPayload]
2179 Если (TSharedPtr<const ContentBrowserFileData::FDirectoryActions> DirectoryActions = FolderPayload->GetDirectoryActions())
2181   Если (DirectoryActions->Create.IsBound())
2183     Возвращает DirectoryActions->Create.Execute(InNewInternalPath, InNewInternalDiskPath, FStructOnScope())
2187 Возвращает IFileManager::Get().MakeDirectory(*InNewInternalDiskPath, true)
```

<a id="sym-167597"></a>

## UContentBrowserFileDataSource::OnFinalizeCreateFile

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2202 · function

```
FContentBrowserItemData UContentBrowserFileDataSource::OnFinalizeCreateFile(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

AST · строки 2202–2234

```
2204 Вызывает checkf(InItemData.GetOwnerDataSource() == this, TEXT("OnFinalizeCreateFile was bound to an instance from the wrong data source!"))
2205 Вызывает checkf(EnumHasAllFlags(InItemData.GetItemFlags(), EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Temporary_Creation), TEXT("OnFinalizeCreateFile called for an instance with the incorrect type flags!"))
2208 Если (TSharedPtr<const FContentBrowserFileItemDataPayload_Creation> CreateFilePayload = StaticCastSharedPtr<const FContentBrowserFileItemDataPayload_Creation>(GetFileItemPayload(InItemData)))
2210   Объявляет — auto CreateFile = [&CreateFilePayload](const FName InNewInternalPath, const FString& InNewInternalDiskPath) { if (TSharedPtr<const ContentBrowserFileData::FFileActions> FileActions = CreateFilePayload->GetFileActions()) { if (FileActions->Create.IsBound()) { return FileActions->Create.Execute(InNewInternalPath, InNewInternalDiskPath, CreateFilePayload->GetCreationConfig()); } } return FFileHelper::SaveStringToFile(TEXT(""), *InNewInternalDiskPath); };
2223   Объявляет — const FString Extension = FPaths::GetExtension(CreateFilePayload->GetFilename(), /*bIncludeDot*/true);
2224   Объявляет — const FName NewInternalPath = *(FPaths::GetPath(CreateFilePayload->GetInternalPath().ToString()) / InProposedName + Extension);
2225   Объявляет — const FString NewPathOnDisk = FPaths::GetPath(CreateFilePayload->GetFilename()) / InProposedName + Extension;
2226   Если (CreateFile(NewInternalPath, NewPathOnDisk))
2228     Возвращает CreateFileItem(NewInternalPath, NewPathOnDisk)
2232 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FailedToCreateFile", "Failed to create file"))
2233 Возвращает FContentBrowserItemData()
```

<a id="sym-167598"></a>

## UContentBrowserFileDataSource::OnFinalizeCreateFile::__anon8d5721510f02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2211 · function

```
UContentBrowserFileDataSource::OnFinalizeCreateFile::__anon8d5721510f02(const FName InNewInternalPath, const FString& InNewInternalDiskPath)
```

Лямбда AST · строки 2211–2221

```
2210 Захват лямбды — [&CreateFilePayload]
2212 Если (TSharedPtr<const ContentBrowserFileData::FFileActions> FileActions = CreateFilePayload->GetFileActions())
2214   Если (FileActions->Create.IsBound())
2216     Возвращает FileActions->Create.Execute(InNewInternalPath, InNewInternalDiskPath, CreateFilePayload->GetCreationConfig())
2220 Возвращает FFileHelper::SaveStringToFile(TEXT(""), *InNewInternalDiskPath)
```

<a id="sym-167599"></a>

## UContentBrowserFileDataSource::OnFinalizeDuplicateFile

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSource.cpp, строка 2236 · function

```
FContentBrowserItemData UContentBrowserFileDataSource::OnFinalizeDuplicateFile(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

AST · строки 2236–2259

```
2238 Вызывает checkf(InItemData.GetOwnerDataSource() == this, TEXT("OnFinalizeDuplicateFile was bound to an instance from the wrong data source!"))
2239 Вызывает checkf(EnumHasAllFlags(InItemData.GetItemFlags(), EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Temporary_Duplication), TEXT("OnFinalizeDuplicateFile called for an instance with the incorrect type flags!"))
2243 Объявляет — TSharedPtr<const FContentBrowserFileItemDataPayload_Duplication> DuplicationContext = StaticCastSharedPtr<const FContentBrowserFileItemDataPayload_Duplication>(InItemData.GetPayload());
2245 Объявляет — const FString Extension = FPaths::GetExtension(DuplicationContext->GetFilename(), /*bIncludeDot*/true);
2246 Объявляет — const FString NewFilename = FPaths::GetPath(DuplicationContext->GetFilename()) / InProposedName + Extension;
2248 Если (IFileManager::Get().Copy(*NewFilename, *DuplicationContext->GetSourceFilename(), /*bReplace*/false) == COPY_OK)
2250   Вызывает USourceControlHelpers::MarkFileForAdd(NewFilename, /*bSilent*/true)
2252   Объявляет — const FString NewInternalPath = FPaths::GetPath(DuplicationContext->GetInternalPath().ToString()) / InProposedName + Extension;
2253   Возвращает CreateFileItem(*NewInternalPath, NewFilename)
2257 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FailedToCreateFile", "Failed to create file"))
2258 Возвращает FContentBrowserItemData()
```

<a id="sym-167600"></a>

## FContentBrowserFileDataSourceModule::StartupModule

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSourceModule.cpp, строка 11 · function

```
void FContentBrowserFileDataSourceModule::StartupModule()
```

AST · строки 11–38

```
13 Записывает в SCCContextMenu значение MakeShared<FFileSourceControlContextMenu>()
15 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu"))
17   Вызывает Menu->AddDynamicSection(TEXT("DynamicSection_FileDataSource_SCC"), FNewToolMenuDelegate::CreateLambda([WeakSCCContextMenu = TWeakPtr<FFileSourceControlContextMenu>(SCCContextMenu)](UToolMenu* InMenu) { if (TSharedPtr<FFileSourceControlContextMenu> SCCContextMenuPin = WeakSCCContextMenu.Pin()) { FToolMenuSection& Section = InMenu->FindOrAddSection("AssetContextReferences"); SCCContextMenuPin->MakeContextMenu(Section, InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>(), InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>()); } }))
27 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu"))
29   Вызывает Menu->AddDynamicSection(TEXT("DynamicSection_FileDataSource_SCC"), FNewToolMenuDelegate::CreateLambda([WeakSCCContextMenu = TWeakPtr<FFileSourceControlContextMenu>(SCCContextMenu)](UToolMenu* InMenu) { if (TSharedPtr<FFileSourceControlContextMenu> SCCContextMenuPin = WeakSCCContextMenu.Pin()) { FToolMenuSection& Section = InMenu->FindOrAddSection("PathContextBulkOperations"); SCCContextMenuPin->MakeContextMenu(Section, InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>(), InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>()); } }))
```

<a id="sym-167601"></a>

## FContentBrowserFileDataSourceModule::StartupModule::__anonf3aeea970102

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSourceModule.cpp, строка 18 · function

```
FContentBrowserFileDataSourceModule::StartupModule::__anonf3aeea970102(UToolMenu* InMenu)
```

Лямбда AST · строки 18–24

```
17 Захват лямбды — [WeakSCCContextMenu = TWeakPtr<FFileSourceControlContextMenu>(SCCContextMenu)]
19 Если (TSharedPtr<FFileSourceControlContextMenu> SCCContextMenuPin = WeakSCCContextMenu.Pin())
21   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("AssetContextReferences");
22   Вызывает SCCContextMenuPin->MakeContextMenu(Section, InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>(), InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>())
```

<a id="sym-167602"></a>

## FContentBrowserFileDataSourceModule::StartupModule::__anonf3aeea970202

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSourceModule.cpp, строка 30 · function

```
FContentBrowserFileDataSourceModule::StartupModule::__anonf3aeea970202(UToolMenu* InMenu)
```

Лямбда AST · строки 30–36

```
29 Захват лямбды — [WeakSCCContextMenu = TWeakPtr<FFileSourceControlContextMenu>(SCCContextMenu)]
31 Если (TSharedPtr<FFileSourceControlContextMenu> SCCContextMenuPin = WeakSCCContextMenu.Pin())
33   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("PathContextBulkOperations");
34   Вызывает SCCContextMenuPin->MakeContextMenu(Section, InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>(), InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>())
```

<a id="sym-167603"></a>

## FContentBrowserFileDataSourceModule::ShutdownModule

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSourceModule.cpp, строка 40 · function

```
void FContentBrowserFileDataSourceModule::ShutdownModule()
```

Передаёт управление SCCContextMenu.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SCCContextMenu.Reset()
```

<a id="sym-167604"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/ContentBrowserFileDataSourceModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FContentBrowserFileDataSourceModule,ContentBrowserFileDataSource)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-167605"></a>

## UE::FileSourceControlContextMenu::Private::DECLARE_DELEGATE_RetVal

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 32 · prototype

```
UE::FileSourceControlContextMenu::Private::DECLARE_DELEGATE_RetVal(bool,FIsAsyncProcessingActive)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsAsyncProcessingActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-167606"></a>

## UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 34 · function

```
FNewToolMenuCustomWidget UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate(const TAttribute<FText> & Label,const TAttribute<FSlateIcon> & Icon,const FIsAsyncProcessingActive & IsAsyncProcessingActive)
```

AST · строки 34–77

```
36 Возвращает FNewToolMenuCustomWidget::CreateLambda([Label, Icon, IsAsyncProcessingActive](const FToolMenuContext& InContext, const FToolMenuCustomWidgetContext& WidgetContext) { return SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Image(TAttribute<const FSlateBrush*>::CreateLambda([Icon]() { return Icon.IsSet() ? Icon.Get().GetIcon() : nullptr; })) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8, 0, 0, 0)) .AutoWidth() [ SNew(STextBlock) .Text(Label) .TextStyle(WidgetContext.StyleSet, ISlateStyle::Join(WidgetContext.StyleName, ".Label")) ] +SHorizontalBox::Slot() .Padding(FMargin(8, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SThrobber) .PieceImage(WidgetContext.StyleSet->GetBrush("Throbber.CircleChunk")) .Visibility_Lambda([IsAsyncProcessingActive]() { if (IsAsyncProcessingActive.Execute()) { return EVisibility::Visible; } return EVisibility::Hidden; }) ]; })
```

<a id="sym-167607"></a>

## UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon7a8e5e530102

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 37 · function

```
UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon7a8e5e530102(const FToolMenuContext& InContext, const FToolMenuCustomWidgetContext& WidgetContext)
```

Лямбда AST · строки 37–76

```
36 Захват лямбды — [Label, Icon, IsAsyncProcessingActive]
38 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Image(TAttribute<const FSlateBrush*>::CreateLambda([Icon]() { return Icon.IsSet() ? Icon.Get().GetIcon() : nullptr; })) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8, 0, 0, 0)) .AutoWidth() [ SNew(STextBlock) .Text(Label) .TextStyle(WidgetContext.StyleSet, ISlateStyle::Join(WidgetContext.StyleName, ".Label")) ] +SHorizontalBox::Slot() .Padding(FMargin(8, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SThrobber) .PieceImage(WidgetContext.StyleSet->GetBrush("Throbber.CircleChunk")) .Visibility_Lambda([IsAsyncProcessingActive]() { if (IsAsyncProcessingActive.Execute()) { return EVisibility::Visible; } return EVisibility::Hidden; }) ]
```

<a id="sym-167608"></a>

## UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon7a8e5e530102::__anon7a8e5e530202

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 47 · function

```
UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon7a8e5e530102::__anon7a8e5e530202()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [Icon]
48 Возвращает Icon.IsSet() ? Icon.Get().GetIcon() : nullptr
```

<a id="sym-167609"></a>

## UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon7a8e5e530102::__anon7a8e5e530302

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 68 · function

```
UE::FileSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon7a8e5e530102::__anon7a8e5e530302()
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [IsAsyncProcessingActive]
69 Если (IsAsyncProcessingActive.Execute())
71   Возвращает EVisibility::Visible
73 Возвращает EVisibility::Hidden
```

<a id="sym-167610"></a>

## UE::FileSourceControlContextMenu::Private::AddAsyncMenuEntry

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 80 · function

```
FToolMenuEntry & UE::FileSourceControlContextMenu::Private::AddAsyncMenuEntry(FToolMenuSection & Section,FName Name,const TAttribute<FText> & Label,const TAttribute<FText> & ToolTip,const TAttribute<FSlateIcon> & Icon,const FToolUIActionChoice & Action,const FIsAsyncProcessingActive & IsAsyncProcessingActive)
```

Границы Ctags · строки 80–103

```
90 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( Name, Label, ToolTip, Icon, Action );
98 Если (IsAsyncProcessingActive.IsBound())
100   Записывает в MenuEntry.MakeCustomWidget значение MakeCustomWidgetDelegate(Label, Icon, IsAsyncProcessingActive)
102 Возвращает Section.AddEntry(MenuEntry)
```

<a id="sym-167611"></a>

## FFileSourceControlContextMenuState::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 109 · prototype

```
void FFileSourceControlContextMenuState::Initialize(FToolMenuSection & InSection,const UContentBrowserDataMenuContext_FileMenu * InFileMenuContext,const UContentBrowserDataMenuContext_FolderMenu * InFolderMenuContext)
```

[Разбор связанной реализации](symbols-0168.md#sym-167644)

<a id="sym-167612"></a>

## FFileSourceControlContextMenuState::IsValid

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 111 · prototype

```
bool FFileSourceControlContextMenuState::IsValid() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167645)

<a id="sym-167613"></a>

## FFileSourceControlContextMenuState::Close

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 113 · prototype

```
void FFileSourceControlContextMenuState::Close()
```

[Разбор связанной реализации](symbols-0168.md#sym-167646)

<a id="sym-167614"></a>

## FFileSourceControlContextMenuState::AddSourceControlMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 116 · prototype

```
bool FFileSourceControlContextMenuState::AddSourceControlMenuOptions(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0168.md#sym-167647)

<a id="sym-167615"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 117 · prototype

```
void FFileSourceControlContextMenuState::FillSourceControlSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0168.md#sym-167650)

<a id="sym-167616"></a>

## FFileSourceControlContextMenuState::ExecutionCheck

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 119 · prototype

```
FExecuteAction FFileSourceControlContextMenuState::ExecutionCheck(FExecuteAction && InAction) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167673)

<a id="sym-167617"></a>

## FFileSourceControlContextMenuState::ExecuteSCCCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 121 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCCheckOut() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167675)

<a id="sym-167618"></a>

## FFileSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 122 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167676)

<a id="sym-167619"></a>

## FFileSourceControlContextMenuState::ExecuteSCCMakeWritable

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 123 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCMakeWritable() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167677)

<a id="sym-167620"></a>

## FFileSourceControlContextMenuState::ExecuteSCCOpenForAdd

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 124 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCOpenForAdd() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167678)

<a id="sym-167621"></a>

## FFileSourceControlContextMenuState::ExecuteSCCCheckIn

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 125 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCCheckIn() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167679)

<a id="sym-167622"></a>

## FFileSourceControlContextMenuState::ExecuteSCCHistory

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 126 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCHistory() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167680)

<a id="sym-167623"></a>

## FFileSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 127 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167681)

<a id="sym-167624"></a>

## FFileSourceControlContextMenuState::ExecuteSCCRevert

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 128 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCRevert() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167682)

<a id="sym-167625"></a>

## FFileSourceControlContextMenuState::ExecuteSCCSync

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 129 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCSync() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167683)

<a id="sym-167626"></a>

## FFileSourceControlContextMenuState::ExecuteSCCRefresh

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 130 · prototype

```
void FFileSourceControlContextMenuState::ExecuteSCCRefresh() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167684)

<a id="sym-167627"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 132 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCCheckOut() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167685)

<a id="sym-167628"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 133 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167686)

<a id="sym-167629"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCMakeWritable

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 134 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCMakeWritable() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167687)

<a id="sym-167630"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCOpenForAdd

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 135 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCOpenForAdd() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167688)

<a id="sym-167631"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCCheckIn

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 136 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCCheckIn() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167689)

<a id="sym-167632"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCHistory

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 137 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCHistory() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167690)

<a id="sym-167633"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCRevert

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 138 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCRevert() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167692)

<a id="sym-167634"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCSync

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 139 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCSync() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167693)

<a id="sym-167635"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 140 · prototype

```
bool FFileSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167691)

<a id="sym-167636"></a>

## FFileSourceControlContextMenuState::IsActionEnabled

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 154 · prototype

```
bool FFileSourceControlContextMenuState::IsActionEnabled(bool bEnabled) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167694)

<a id="sym-167637"></a>

## FFileSourceControlContextMenuState::IsStillScanning

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 156 · prototype

```
bool FFileSourceControlContextMenuState::IsStillScanning(bool bEnabled) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167695)

<a id="sym-167638"></a>

## FFileSourceControlContextMenuState::TrySetAsyncState

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 158 · prototype

```
bool FFileSourceControlContextMenuState::TrySetAsyncState(EAsyncState FromState,EAsyncState ToState)
```

[Разбор связанной реализации](symbols-0168.md#sym-167696)

<a id="sym-167639"></a>

## FFileSourceControlContextMenuState::NextAsyncState

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 161 · prototype

```
void FFileSourceControlContextMenuState::NextAsyncState()
```

[Разбор связанной реализации](symbols-0168.md#sym-167697)

Комментарий исходника

```
Initializes some variable used to in "CanExecute" checks that won't change at runtime or are too expensive to check every frame.
```

<a id="sym-167640"></a>

## FFileSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 164 · prototype

```
void FFileSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler(const FSourceControlOperationRef & InOperation,ECommandResult::Type Result)
```

[Разбор связанной реализации](symbols-0168.md#sym-167699)

Комментарий исходника

```
Callback from a perforce update call.
```

<a id="sym-167641"></a>

## FFileSourceControlContextMenuState::TryCacheCanExecuteVars

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 167 · prototype

```
void FFileSourceControlContextMenuState::TryCacheCanExecuteVars(const TArray<FString> & InSelectedPaths,TArray<FString> * OptionalPathsWithUnknownState)
```

[Разбор связанной реализации](symbols-0168.md#sym-167700)

Комментарий исходника

```
Try using perforce cache to update state
```

<a id="sym-167642"></a>

## FFileSourceControlContextMenu::~FFileSourceControlContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 193 · function

```
FFileSourceControlContextMenu::~FFileSourceControlContextMenu()
```

AST · строки 193–199

```
195 Если (InnerState)
197   Вызывает InnerState->Close()
```

<a id="sym-167643"></a>

## FFileSourceControlContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 201 · function

```
void FFileSourceControlContextMenu::MakeContextMenu(FToolMenuSection & InSection,const UContentBrowserDataMenuContext_FileMenu * InFileMenuContext,const UContentBrowserDataMenuContext_FolderMenu * InFolderMenuContext)
```

AST · строки 201–210

```
203 Если (InnerState)
205   Вызывает InnerState->Close()
208 Записывает в InnerState значение MakeShared<FFileSourceControlContextMenuState>()
209 Вызывает InnerState->Initialize(InSection, InFileMenuContext, InFolderMenuContext)
```

<a id="sym-167644"></a>

## FFileSourceControlContextMenuState::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 212 · function

```
void FFileSourceControlContextMenuState::Initialize(FToolMenuSection & InSection,const UContentBrowserDataMenuContext_FileMenu * InFileMenuContext,const UContentBrowserDataMenuContext_FolderMenu * InFolderMenuContext)
```

AST · строки 212–279

```
214 Если (InFileMenuContext && InFileMenuContext->bCanBeModified)
216   Перебор — for (const FContentBrowserItem& SelectedItem : InFileMenuContext->SelectedItems)
218     Если (SelectedItem.IsFile())
220       Перебор — for (const FContentBrowserItemData& SelectedItemData : SelectedItem.GetInternalItems())
222         Если (Cast<UContentBrowserFileDataSource>(SelectedItemData.GetOwnerDataSource()))
224           Объявляет — FString ItemDiskPath;
225           Если (ContentBrowserFileData::GetItemPhysicalPath(SelectedItemData.GetOwnerDataSource(), SelectedItemData, ItemDiskPath))
227             Вызывает SelectedFiles.Add(MoveTemp(ItemDiskPath))
275 Если (IsValid())
277   Вызывает AddSourceControlMenuOptions(InSection)
```

<a id="sym-167645"></a>

## FFileSourceControlContextMenuState::IsValid

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 281 · function

```
bool FFileSourceControlContextMenuState::IsValid() const
```

AST · строки 281–284

```
283 Возвращает SelectedFiles.Num() > 0
```

<a id="sym-167646"></a>

## FFileSourceControlContextMenuState::Close

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 286 · function

```
void FFileSourceControlContextMenuState::Close()
```

AST · строки 286–294

```
288 Вызывает AsyncState.store(EAsyncState::Cancelled)
290 Если (SCCOperation.IsValid())
292   Вызывает ISourceControlModule::Get().GetProvider().CancelOperation(SCCOperation.ToSharedRef())
```

<a id="sym-167647"></a>

## FFileSourceControlContextMenuState::AddSourceControlMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 296 · function

```
bool FFileSourceControlContextMenuState::AddSourceControlMenuOptions(FToolMenuSection & InSection)
```

AST · строки 296–347

```
298 Если (ISourceControlModule::Get().IsEnabled())
300   Если (ISourceControlModule::Get().GetProvider().IsAvailable())
303     Вызывает NextAsyncState()
306     Вызывает InSection.AddSubMenu( "SourceControlSubMenu", LOCTEXT("SourceControlSubMenuLabel", "Revision Control"), LOCTEXT("SourceControlSubMenuToolTip", "Revision Control actions."), FNewToolMenuDelegate::CreateSP(this, &FFileSourceControlContextMenuState::FillSourceControlSubMenu), false, FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon", FRevisionControlStyleManager::GetStyleSetName() , "RevisionControl.Icon.ConnectedBadge") )
315   Иначе
317     Вызывает InSection.AddSubMenu( "SourceControlSubMenu", LOCTEXT("SourceControlSubMenuUnavailableLabel", "Revision Control (Unavailable)"), LOCTEXT("SourceControlSubMenuUnavailableToolTip", "Revision Control servers are currently unavailable, check your network connection."), FNewToolMenuDelegate(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; }) ), EUserInterfaceActionType::Button, false, FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon", FRevisionControlStyleManager::GetStyleSetName() , "RevisionControl.Icon.WarningBadge") )
332 Иначе
334   Вызывает InSection.AddMenuEntry( "SCCConnectToSourceControl", LOCTEXT("SCCConnectToSourceControl", "Connect to Revision Control..."), LOCTEXT("SCCConnectToSourceControlTooltip", "Connect to a revision control system for tracking changes to your content and levels."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon"), FUIAction( FExecuteAction::CreateLambda([]() { ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless); }), FCanExecuteAction() ) )
346 Возвращает true
```

<a id="sym-167648"></a>

## FFileSourceControlContextMenuState::AddSourceControlMenuOptions::__anon7a8e5e530402

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 324 · function

```
FFileSourceControlContextMenuState::AddSourceControlMenuOptions::__anon7a8e5e530402()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — []
324 Возвращает false
```

<a id="sym-167649"></a>

## FFileSourceControlContextMenuState::AddSourceControlMenuOptions::__anon7a8e5e530502

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 340 · function

```
FFileSourceControlContextMenuState::AddSourceControlMenuOptions::__anon7a8e5e530502()
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless)
```

<a id="sym-167650"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 349 · function

```
void FFileSourceControlContextMenuState::FillSourceControlSubMenu(UToolMenu * Menu)
```

AST · строки 349–518

```
351 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
353 Объявляет — FToolMenuSection& Section = Menu->AddSection("FileSourceControlActions", LOCTEXT("FileSourceControlActionsMenuHeading", "Revision Control"));
355 Объявляет — using namespace UE::FileSourceControlContextMenu::Private;
357 Объявляет — const bool bUsesCheckout = SourceControlProvider.UsesCheckout();
358 Объявляет — const bool bUsesFileRevisions = SourceControlProvider.UsesFileRevisions();
359 Объявляет — const bool bUsesSnapshots = SourceControlProvider.UsesSnapshots();
360 Объявляет — const bool bUsesReadOnly = SourceControlProvider.UsesLocalReadOnlyState();
361 Объявляет — const bool bUsesDiffAgainstDepot = SourceControlProvider.AllowsDiffAgainstDepot();
363 Если (bUsesFileRevisions)
365   Вызывает AddAsyncMenuEntry(Section, "SCCSync", LOCTEXT("SCCSync", "Sync"), LOCTEXT("SCCSyncTooltip", "Updates the selected files to the latest version in revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Sync"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCSync)), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCSync()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCSync()); }) )
378 Если (bUsesCheckout)
380   Вызывает AddAsyncMenuEntry(Section, "SCCCheckOut", LOCTEXT("SCCCheckOut", "Check Out"), TAttribute<FText>::CreateLambda([this]() { if (IsStillScanning(CanExecuteSCCCheckOut()) || CheckedOutUsers.Num() == 0) { return LOCTEXT("SCCCheckOutTooltip", "Check out the selected files from revision control."); } return FText::Format(LOCTEXT("SCCPartialCheckOut", "Checks out the selected files from revision control that are not currently locked.\n\nLocked Files:\n{0}"), CheckedOutUsersText); }), TAttribute<FSlateIcon>::CreateLambda([this]() { return FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), CheckedOutUsers.Num() == 0 ? "RevisionControl.Actions.CheckOut" : "RevisionControl.Locked"); }), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCCheckOut)), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCCheckOut()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCCheckOut()); }) )
403   Вызывает AddAsyncMenuEntry(Section, "SCCSyncAndCheckOut", LOCTEXT("SCCSyncAndCheckOut", "Sync And Check Out"), TAttribute<FText>::CreateLambda([this]() { if (IsStillScanning(CanExecuteSCCSyncAndCheckOut()) || CheckedOutUsers.Num() == 0) { return LOCTEXT("SCCSyncAndCheckOutTooltip", "Sync to latest and Check out the selected files from revision control."); } return FText::Format(LOCTEXT("SCCPartialSyncAndCheckOut", "Sync to latest and Checks out the selected files from revision control that are not currently locked.\n\nLocked Files:\n{0}"), CheckedOutUsersText); }), TAttribute<FSlateIcon>::CreateLambda([this]() { return FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), CheckedOutUsers.Num() == 0 ? "RevisionControl.Actions.SyncAndCheckOut" : "RevisionControl.Locked"); }), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut)), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCSyncAndCheckOut()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCSyncAndCheckOut()); }) )
427 Если (bUsesReadOnly)
429   Вызывает AddAsyncMenuEntry(Section, "SCCMakeWritable", LOCTEXT("SCCMakeWritable", "Make Writable"), LOCTEXT("SCCMakeWritableTooltip", "Remove read-only flag from all selected files."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.MakeWritable"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCMakeWritable)), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCMakeWritable()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCMakeWritable()); }) )
442 Вызывает AddAsyncMenuEntry(Section, "SCCOpenForAdd", LOCTEXT("SCCOpenForAdd", "Mark For Add"), LOCTEXT("SCCOpenForAddTooltip", "Adds the selected files to revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Add"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCOpenForAdd)), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCOpenForAdd()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCOpenForAdd()); }) )
454 Если (!bUsesSnapshots)
456   Вызывает AddAsyncMenuEntry(Section, "SCCCheckIn", LOCTEXT("SCCCheckIn", "Check In"), LOCTEXT("SCCCheckInTooltip", "Checks the selected files into revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Submit"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCCheckIn)), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCCheckIn()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCCheckIn()); }) )
469 Вызывает AddAsyncMenuEntry(Section, "SCCHistory", LOCTEXT("SCCHistory", "History"), LOCTEXT("SCCHistoryTooltip", "Displays the history of the selected files in revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.History"), FUIAction( FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCHistory), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCHistory()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCHistory()); }) )
481 Если (bUsesDiffAgainstDepot)
483   Вызывает AddAsyncMenuEntry(Section, "SCCDiffAgainstDepot", LOCTEXT("SCCDiffAgainstDepot", "Diff Against Depot"), LOCTEXT("SCCDiffAgainstDepotTooltip", "Look at differences between the local and remote version of the selected files."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Diff"), FUIAction( FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCDiffAgainstDepot()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCDiffAgainstDepot()); }) )
496 Вызывает AddAsyncMenuEntry(Section, "SCCRevert", LOCTEXT("SCCRevert", "Revert"), LOCTEXT("SCCRevertTooltip", "Reverts the selected files to their original state from revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Revert"), FUIAction( FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCRevert), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCRevert()); }) ), FIsAsyncProcessingActive::CreateLambda([this]() { return IsStillScanning(CanExecuteSCCRevert()); }) )
508 Вызывает Section.AddMenuEntry( "SCCRefresh", LOCTEXT("SCCRefresh", "Refresh"), LOCTEXT("SCCRefreshTooltip", "Updates the revision control status of the file."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Refresh"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FFileSourceControlContextMenuState::ExecuteSCCRefresh)), FCanExecuteAction() ) )
```

<a id="sym-167651"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530602

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 372 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530602()
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [this]
372 Возвращает IsActionEnabled(CanExecuteSCCSync())
```

<a id="sym-167652"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530702

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 374 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530702()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [this]
374 Возвращает IsStillScanning(CanExecuteSCCSync())
```

<a id="sym-167653"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530802

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 384 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530802()
```

Лямбда AST · строки 384–391

```
383 Захват лямбды — [this]
385 Если (IsStillScanning(CanExecuteSCCCheckOut()) || CheckedOutUsers.Num() == 0)
387   Возвращает LOCTEXT("SCCCheckOutTooltip", "Check out the selected files from revision control.")
390 Возвращает FText::Format(LOCTEXT("SCCPartialCheckOut", "Checks out the selected files from revision control that are not currently locked.\n\nLocked Files:\n{0}"), CheckedOutUsersText)
```

<a id="sym-167654"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530902

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 393 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530902()
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — [this]
394 Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), CheckedOutUsers.Num() == 0 ? "RevisionControl.Actions.CheckOut" : "RevisionControl.Locked")
```

<a id="sym-167655"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530a02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 398 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530a02()
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — [this]
398 Возвращает IsActionEnabled(CanExecuteSCCCheckOut())
```

<a id="sym-167656"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530b02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 400 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530b02()
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [this]
400 Возвращает IsStillScanning(CanExecuteSCCCheckOut())
```

<a id="sym-167657"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530c02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 407 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530c02()
```

Лямбда AST · строки 407–414

```
406 Захват лямбды — [this]
408 Если (IsStillScanning(CanExecuteSCCSyncAndCheckOut()) || CheckedOutUsers.Num() == 0)
410   Возвращает LOCTEXT("SCCSyncAndCheckOutTooltip", "Sync to latest and Check out the selected files from revision control.")
413 Возвращает FText::Format(LOCTEXT("SCCPartialSyncAndCheckOut", "Sync to latest and Checks out the selected files from revision control that are not currently locked.\n\nLocked Files:\n{0}"), CheckedOutUsersText)
```

<a id="sym-167658"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530d02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 416 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530d02()
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [this]
417 Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), CheckedOutUsers.Num() == 0 ? "RevisionControl.Actions.SyncAndCheckOut" : "RevisionControl.Locked")
```

<a id="sym-167659"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530e02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 421 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530e02()
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [this]
421 Возвращает IsActionEnabled(CanExecuteSCCSyncAndCheckOut())
```

<a id="sym-167660"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530f02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 423 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e530f02()
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Возвращает IsStillScanning(CanExecuteSCCSyncAndCheckOut())
```

<a id="sym-167661"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531002

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 436 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531002()
```

Лямбда AST · строки 436–436

```
436 Захват лямбды — [this]
436 Возвращает IsActionEnabled(CanExecuteSCCMakeWritable())
```

<a id="sym-167662"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531102

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 438 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531102()
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — [this]
438 Возвращает IsStillScanning(CanExecuteSCCMakeWritable())
```

<a id="sym-167663"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531202

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 449 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531202()
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [this]
449 Возвращает IsActionEnabled(CanExecuteSCCOpenForAdd())
```

<a id="sym-167664"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531302

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 451 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531302()
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — [this]
451 Возвращает IsStillScanning(CanExecuteSCCOpenForAdd())
```

<a id="sym-167665"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531402

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 463 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531402()
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — [this]
463 Возвращает IsActionEnabled(CanExecuteSCCCheckIn())
```

<a id="sym-167666"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531502

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 465 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531502()
```

Лямбда AST · строки 465–465

```
465 Захват лямбды — [this]
465 Возвращает IsStillScanning(CanExecuteSCCCheckIn())
```

<a id="sym-167667"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531602

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 476 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531602()
```

Лямбда AST · строки 476–476

```
476 Захват лямбды — [this]
476 Возвращает IsActionEnabled(CanExecuteSCCHistory())
```

<a id="sym-167668"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531702

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 478 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531702()
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — [this]
478 Возвращает IsStillScanning(CanExecuteSCCHistory())
```

<a id="sym-167669"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531802

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 490 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531802()
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [this]
490 Возвращает IsActionEnabled(CanExecuteSCCDiffAgainstDepot())
```

<a id="sym-167670"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531902

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 492 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531902()
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — [this]
492 Возвращает IsStillScanning(CanExecuteSCCDiffAgainstDepot())
```

<a id="sym-167671"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531a02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 503 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531a02()
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — [this]
503 Возвращает IsActionEnabled(CanExecuteSCCRevert())
```

<a id="sym-167672"></a>

## FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531b02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 505 · function

```
FFileSourceControlContextMenuState::FillSourceControlSubMenu::__anon7a8e5e531b02()
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [this]
505 Возвращает IsStillScanning(CanExecuteSCCRevert())
```

<a id="sym-167673"></a>

## FFileSourceControlContextMenuState::ExecutionCheck

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 520 · function

```
FExecuteAction FFileSourceControlContextMenuState::ExecutionCheck(FExecuteAction && InAction) const
```

AST · строки 520–540

```
522 Возвращает FExecuteAction::CreateLambda([this, Action = MoveTemp(InAction)]() { if (SelectedFiles.Num() > 10) // Todo: Make this into a user option, or different values per operation type { FText Message = FText::Format(LOCTEXT("SCCLargeOperationWarningMessage", "You are about to perform this operation on a large amount of files ({0}), are you sure you want to continue?\n\nUnreal Editor may become unresponsive."), SelectedFiles.Num()); FText Title = LOCTEXT("SCCLargeOperationWarningTitle", "Continue Operation?"); EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, Title); if (Result != EAppReturnType::Yes) { return; } } FScopedSlowTask SlowTask(0, LOCTEXT("SCCOperationSlowTaskLabel", "Performing Revision Control Operation")); SlowTask.MakeDialogDelayed(0.25f); Action.Execute(); })
```

<a id="sym-167674"></a>

## FFileSourceControlContextMenuState::ExecutionCheck::__anon7a8e5e531c02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 523 · function

```
FFileSourceControlContextMenuState::ExecutionCheck::__anon7a8e5e531c02()
```

Лямбда AST · строки 523–539

```
522 Захват лямбды — [this, Action = MoveTemp(InAction)]
524 Если (SelectedFiles.Num() > 10)
526   Объявляет — FText Message = FText::Format(LOCTEXT("SCCLargeOperationWarningMessage", "You are about to perform this operation on a large amount of files ({0}), are you sure you want to continue?\n\nUnreal Editor may become unresponsive."), SelectedFiles.Num());
527   Объявляет — FText Title = LOCTEXT("SCCLargeOperationWarningTitle", "Continue Operation?");
528   Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, Title);
530   Если (Result != EAppReturnType::Yes)
532     Завершает вызов без значения
536 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("SCCOperationSlowTaskLabel", "Performing Revision Control Operation"));
537 Вызывает SlowTask.MakeDialogDelayed(0.25f)
538 Вызывает Action.Execute()
```

<a id="sym-167675"></a>

## FFileSourceControlContextMenuState::ExecuteSCCCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 542 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCCheckOut() const
```

Передаёт управление USourceControlHelpers::CheckOutFiles с аргументами SelectedFiles, /*bSilent*/true. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает USourceControlHelpers::CheckOutFiles(SelectedFiles, /*bSilent*/true)
```

<a id="sym-167676"></a>

## FFileSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 547 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut() const
```

AST · строки 547–551

```
549 Вызывает ExecuteSCCSync()
550 Вызывает ExecuteSCCCheckOut()
```

<a id="sym-167677"></a>

## FFileSourceControlContextMenuState::ExecuteSCCMakeWritable

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 553 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCMakeWritable() const
```

AST · строки 553–563

```
555 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
556 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistsModule = FUncontrolledChangelistsModule::Get();
558 Перебор — for (const FString& SelectedFile : SelectedFiles)
560   Вызывает PlatformFile.SetReadOnly(*SelectedFile, false)
561   Вызывает UncontrolledChangelistsModule.OnMakeWritable(SelectedFile)
```

<a id="sym-167678"></a>

## FFileSourceControlContextMenuState::ExecuteSCCOpenForAdd

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 565 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCOpenForAdd() const
```

AST · строки 565–586

```
567 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
569 Объявляет — TArray<FString> FilesToAdd;
570 Перебор — for (const FString& SelectedFile : SelectedFiles)
572   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(SelectedFile, EStateCacheUsage::Use);
573   Если (SourceControlState.IsValid() && !SourceControlState->IsSourceControlled())
575     Если (FPaths::FileExists(SelectedFile))
577       Вызывает FilesToAdd.Add(SelectedFile)
582 Если (FilesToAdd.Num() > 0)
584   Вызывает USourceControlHelpers::MarkFilesForAdd(FilesToAdd, /*bSilent*/true)
```

<a id="sym-167679"></a>

## FFileSourceControlContextMenuState::ExecuteSCCCheckIn

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 588 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCCheckIn() const
```

AST · строки 588–597

```
590 Объявляет — FCheckinResultInfo ResultInfo;
591 Вызывает FSourceControlWindows::PromptForCheckin(ResultInfo, TArray<FString>(), TArray<FString>(), SelectedFiles, /*bUseSourceControlStateCache*/true)
593 Если (ResultInfo.Result == ECommandResult::Failed)
595   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SCC_Checkin_Failed", "Check-in failed."))
```

<a id="sym-167680"></a>

## FFileSourceControlContextMenuState::ExecuteSCCHistory

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 599 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCHistory() const
```

Передаёт управление FSourceControlWindows::DisplayRevisionHistory с аргументами SelectedFiles. Сам вызов записан как отдельная инструкция.

AST · строки 599–602

```
601 Вызывает FSourceControlWindows::DisplayRevisionHistory(SelectedFiles)
```

<a id="sym-167681"></a>

## FFileSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 604 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot() const
```

Передаёт управление FSourceControlWindows::DiffAgainstWorkspace с аргументами SelectedFiles[0]. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает FSourceControlWindows::DiffAgainstWorkspace(SelectedFiles[0])
```

<a id="sym-167682"></a>

## FFileSourceControlContextMenuState::ExecuteSCCRevert

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 609 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCRevert() const
```

Передаёт управление USourceControlHelpers::RevertFiles с аргументами SelectedFiles, /*bSilent*/true. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает USourceControlHelpers::RevertFiles(SelectedFiles, /*bSilent*/true)
```

<a id="sym-167683"></a>

## FFileSourceControlContextMenuState::ExecuteSCCSync

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 614 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCSync() const
```

AST · строки 614–620

```
616 Если (USourceControlHelpers::SyncFiles(SelectedFiles, /*bSilent*/true))
618   Вызывает ISourceControlModule::Get().GetProvider().Execute(ISourceControlOperation::Create<FUpdateStatus>(), SelectedFiles)
```

<a id="sym-167684"></a>

## FFileSourceControlContextMenuState::ExecuteSCCRefresh

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 622 · function

```
void FFileSourceControlContextMenuState::ExecuteSCCRefresh() const
```

AST · строки 622–628

```
624 Объявляет — TSharedPtr<FUpdateStatus, ESPMode::ThreadSafe> Operation = ISourceControlOperation::Create<FUpdateStatus>();
625 Вызывает Operation->SetForceUpdate(true)
627 Вызывает ISourceControlModule::Get().GetProvider().Execute(Operation.ToSharedRef(), SelectedFiles, EConcurrency::Asynchronous)
```

<a id="sym-167685"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 630 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCCheckOut() const
```

AST · строки 630–633

```
632 Возвращает bCanExecuteSCCCheckOut
```

<a id="sym-167686"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 635 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut() const
```

AST · строки 635–638

```
637 Возвращает bCanExecuteSCCSyncAndCheckOut
```

<a id="sym-167687"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCMakeWritable

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 640 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCMakeWritable() const
```

AST · строки 640–643

```
642 Возвращает bCanExecuteSCCMakeWritable
```

<a id="sym-167688"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCOpenForAdd

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 645 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCOpenForAdd() const
```

AST · строки 645–648

```
647 Возвращает bCanExecuteSCCOpenForAdd
```

<a id="sym-167689"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCCheckIn

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 650 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCCheckIn() const
```

AST · строки 650–653

```
652 Возвращает bCanExecuteSCCCheckIn
```

<a id="sym-167690"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCHistory

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 655 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCHistory() const
```

AST · строки 655–658

```
657 Возвращает bCanExecuteSCCHistory
```

<a id="sym-167691"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 660 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot() const
```

AST · строки 660–663

```
662 Возвращает bCanExecuteSCCHistory
```

<a id="sym-167692"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCRevert

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 665 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCRevert() const
```

AST · строки 665–668

```
667 Возвращает bCanExecuteSCCRevert
```

<a id="sym-167693"></a>

## FFileSourceControlContextMenuState::CanExecuteSCCSync

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 670 · function

```
bool FFileSourceControlContextMenuState::CanExecuteSCCSync() const
```

AST · строки 670–673

```
672 Возвращает bCanExecuteSCCSync
```

<a id="sym-167694"></a>

## FFileSourceControlContextMenuState::IsActionEnabled

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 675 · function

```
bool FFileSourceControlContextMenuState::IsActionEnabled(bool bEnabled) const
```

AST · строки 675–678

```
677 Возвращает bEnabled && !IsStillScanning(bEnabled)
```

<a id="sym-167695"></a>

## FFileSourceControlContextMenuState::IsStillScanning

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 680 · function

```
bool FFileSourceControlContextMenuState::IsStillScanning(bool bEnabled) const
```

AST · строки 680–686

```
685 Возвращает AsyncState != EAsyncState::Idle && (bContainsFolders ? !bEnabled : true)
```

<a id="sym-167696"></a>

## FFileSourceControlContextMenuState::TrySetAsyncState

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 688 · function

```
bool FFileSourceControlContextMenuState::TrySetAsyncState(EAsyncState FromState,EAsyncState ToState)
```

Возвращает результат AsyncState.compare_exchange_strong с аргументами FromState, ToState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает AsyncState.compare_exchange_strong(FromState, ToState)
```

<a id="sym-167697"></a>

## FFileSourceControlContextMenuState::NextAsyncState

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 693 · function

```
void FFileSourceControlContextMenuState::NextAsyncState()
```

AST · строки 693–733

```
695 Выбор ветви — switch (AsyncState)
697   Ветка EAsyncState::None
698     Если (TrySetAsyncState(EAsyncState::None, EAsyncState::TryCacheCanExecute))
700       Вызывает Async(EAsyncExecution::TaskGraphMainThread, [this, This = AsShared()]() { TryCacheCanExecuteVars(SelectedFiles, &PathsWithUnknownState); NextAsyncState(); })
707     Выходит из ближайшего цикла или switch — break;
708   Ветка EAsyncState::TryCacheCanExecute
709     Если (PathsWithUnknownState.Num() == 0)
712       Вызывает TrySetAsyncState(EAsyncState::TryCacheCanExecute, EAsyncState::Idle)
714     Иначе
714       Если (TrySetAsyncState(EAsyncState::TryCacheCanExecute, EAsyncState::SCCUpdate))
717         Объявляет — FSourceControlOperationRef Operation = ISourceControlOperation::Create<FUpdateStatus>();
718         Записывает в SCCOperation значение Operation
720         Объявляет — ECommandResult::Type Result = ISourceControlModule::Get().GetProvider().Execute(Operation, PathsWithUnknownState, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FFileSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler));
723         Если (Result != ECommandResult::Succeeded)
725           Записывает в AsyncState значение EAsyncState::Error
728     Выходит из ближайшего цикла или switch — break;
729   Ветка EAsyncState::SCCUpdate
730     Вызывает TrySetAsyncState(EAsyncState::SCCUpdate, EAsyncState::Idle)
731     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-167698"></a>

## FFileSourceControlContextMenuState::NextAsyncState::__anon7a8e5e531d02

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 701 · function

```
FFileSourceControlContextMenuState::NextAsyncState::__anon7a8e5e531d02()
```

Лямбда AST · строки 701–705

```
700 Захват лямбды — [this, This = AsShared()]
702 Вызывает TryCacheCanExecuteVars(SelectedFiles, &PathsWithUnknownState)
704 Вызывает NextAsyncState()
```

<a id="sym-167699"></a>

## FFileSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 735 · function

```
void FFileSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler(const FSourceControlOperationRef & InOperation,ECommandResult::Type Result)
```

AST · строки 735–744

```
737 Объявляет — EAsyncState ExpectedState = EAsyncState::SCCUpdate;
738 Если (Result == ECommandResult::Succeeded)
740   Вызывает TryCacheCanExecuteVars(PathsWithUnknownState, nullptr)
743 Вызывает NextAsyncState()
```

<a id="sym-167700"></a>

## FFileSourceControlContextMenuState::TryCacheCanExecuteVars

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.cpp, строка 746 · function

```
void FFileSourceControlContextMenuState::TryCacheCanExecuteVars(const TArray<FString> & InSelectedPaths,TArray<FString> * OptionalPathsWithUnknownState)
```

AST · строки 746–830

```
748 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
749 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
751 Объявляет — const bool bUsesCheckout = SourceControlProvider.UsesCheckout();
752 Объявляет — const bool bUsesFileRevisions = SourceControlProvider.UsesFileRevisions();
755 Объявляет — TArray<FSourceControlStateRef> SelectedStates;
756 Если (SourceControlProvider.GetState(InSelectedPaths, SelectedStates, EStateCacheUsage::Use) == ECommandResult::Succeeded)
758   Перебор — for (const FSourceControlStateRef& SourceControlState : SelectedStates)
760     Если (AsyncState == EAsyncState::Cancelled)
761       Завершает вызов без значения
763     Если (SourceControlState->IsUnknown())
765       Если (OptionalPathsWithUnknownState != nullptr)
767         Вызывает OptionalPathsWithUnknownState->Add(SourceControlState->GetFilename())
769       Переходит к следующей итерации — continue;
772     Объявляет — bool bCanSyncCurrentItem = false;
773     Объявляет — const bool bIsReadOnly = PlatformFile.IsReadOnly(*SourceControlState->GetFilename());
775     Если (bUsesFileRevisions)
777       Если (!SourceControlState->IsCurrent())
779         Записывает в bCanExecuteSCCSync значение bCanSyncCurrentItem = true
782       Если (SourceControlState->CanCheckIn())
784         Записывает в bCanExecuteSCCCheckIn значение true
788     Если (bUsesCheckout)
790       Если (SourceControlState->CanCheckout())
792         Записывает в bCanExecuteSCCCheckOut значение true
794       Иначе
796         Объявляет — FString CheckedOutOther;
797         Если (!bContainsFolders && SourceControlState->IsCheckedOutOther(&CheckedOutOther))
799           Вызывает CheckedOutUsers.Add(FString::Printf(TEXT("%s checked out by %s"), *SourceControlState->GetFilename(), *CheckedOutOther))
801         Иначе
801           Если (bCanSyncCurrentItem)
803             Записывает в bCanExecuteSCCSyncAndCheckOut значение true
807       Если (bIsReadOnly)
809         Записывает в bCanExecuteSCCMakeWritable значение true
813     Если (!SourceControlState->IsSourceControlled())
815       Записывает в bCanExecuteSCCOpenForAdd значение SourceControlState->CanAdd()
817     Иначе
819       Записывает в bCanExecuteSCCHistory значение !SourceControlState->IsAdded()
822     Если (SourceControlState->CanRevert())
824       Записывает в bCanExecuteSCCRevert значение true
829 Записывает в CheckedOutUsersText значение FText::FromString(FString::Join(CheckedOutUsers, TEXT("\n")))
```

<a id="sym-167701"></a>

## FFileSourceControlContextMenu::~FFileSourceControlContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.h, строка 16 · prototype

```
FFileSourceControlContextMenu::~FFileSourceControlContextMenu()
```

[Разбор связанной реализации](symbols-0168.md#sym-167642)

<a id="sym-167702"></a>

## FFileSourceControlContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Private/FileSourceControlContextMenu.h, строка 19 · prototype

```
void FFileSourceControlContextMenu::MakeContextMenu(FToolMenuSection & InSection,const UContentBrowserDataMenuContext_FileMenu * InFileMenuContext,const UContentBrowserDataMenuContext_FolderMenu * InFolderMenuContext)
```

[Разбор связанной реализации](symbols-0168.md#sym-167643)

Комментарий исходника

```
Makes the context menu widget
```

<a id="sym-167703"></a>

## ContentBrowserFileData::CreateFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 23 · prototype

```
FContentBrowserItemData ContentBrowserFileData::CreateFolderItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FDirectoryActions> InDirectoryActions)
```

[Разбор связанной реализации](symbols-0168.md#sym-167388)

<a id="sym-167704"></a>

## ContentBrowserFileData::CreateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 25 · prototype

```
FContentBrowserItemData ContentBrowserFileData::CreateFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FFileActions> InFileActions)
```

[Разбор связанной реализации](symbols-0168.md#sym-167389)

<a id="sym-167705"></a>

## ContentBrowserFileData::GetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 27 · prototype

```
TSharedPtr<const FContentBrowserFolderItemDataPayload> ContentBrowserFileData::GetFolderItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167390)

<a id="sym-167706"></a>

## ContentBrowserFileData::GetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 29 · prototype

```
TSharedPtr<const FContentBrowserFileItemDataPayload> ContentBrowserFileData::GetFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167391)

<a id="sym-167707"></a>

## ContentBrowserFileData::EnumerateFolderItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 31 · prototype

```
void ContentBrowserFileData::EnumerateFolderItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserFolderItemDataPayload> &)> InFolderPayloadCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167392)

<a id="sym-167708"></a>

## ContentBrowserFileData::EnumerateFileItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 33 · prototype

```
void ContentBrowserFileData::EnumerateFileItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserFileItemDataPayload> &)> InFilePayloadCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167393)

<a id="sym-167709"></a>

## ContentBrowserFileData::EnumerateItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 35 · prototype

```
void ContentBrowserFileData::EnumerateItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserFileItemDataPayload> &)> InFilePayloadCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167394)

<a id="sym-167710"></a>

## ContentBrowserFileData::SetOptionalErrorMessage

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 37 · prototype

```
void ContentBrowserFileData::SetOptionalErrorMessage(FText * OutErrorMsg,FText InErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167395)

<a id="sym-167711"></a>

## ContentBrowserFileData::MakeUniqueFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 39 · prototype

```
void ContentBrowserFileData::MakeUniqueFilename(FString & InOutFilename)
```

[Разбор связанной реализации](symbols-0168.md#sym-167396)

<a id="sym-167712"></a>

## ContentBrowserFileData::CanModifyDirectory

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 41 · prototype

```
bool ContentBrowserFileData::CanModifyDirectory(const FString & InFilename,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167401)

<a id="sym-167713"></a>

## ContentBrowserFileData::CanModifyFile

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 43 · prototype

```
bool ContentBrowserFileData::CanModifyFile(const FString & InFilename,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167402)

<a id="sym-167714"></a>

## ContentBrowserFileData::CanModifyItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 45 · prototype

```
bool ContentBrowserFileData::CanModifyItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167403)

<a id="sym-167715"></a>

## ContentBrowserFileData::CanModifyFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 47 · prototype

```
bool ContentBrowserFileData::CanModifyFolderItem(const FContentBrowserFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167404)

<a id="sym-167716"></a>

## ContentBrowserFileData::CanModifyFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 49 · prototype

```
bool ContentBrowserFileData::CanModifyFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167405)

<a id="sym-167717"></a>

## ContentBrowserFileData::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 51 · prototype

```
bool ContentBrowserFileData::CanEditItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167406)

<a id="sym-167718"></a>

## ContentBrowserFileData::CanEditFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 53 · prototype

```
bool ContentBrowserFileData::CanEditFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167407)

<a id="sym-167719"></a>

## ContentBrowserFileData::EditItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 55 · prototype

```
bool ContentBrowserFileData::EditItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167408)

<a id="sym-167720"></a>

## ContentBrowserFileData::EditFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 57 · prototype

```
bool ContentBrowserFileData::EditFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167410)

<a id="sym-167721"></a>

## ContentBrowserFileData::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 59 · prototype

```
bool ContentBrowserFileData::CanPreviewItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167411)

<a id="sym-167722"></a>

## ContentBrowserFileData::CanPreviewFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 61 · prototype

```
bool ContentBrowserFileData::CanPreviewFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167412)

<a id="sym-167723"></a>

## ContentBrowserFileData::PreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 63 · prototype

```
bool ContentBrowserFileData::PreviewItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167413)

<a id="sym-167724"></a>

## ContentBrowserFileData::PreviewFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 65 · prototype

```
bool ContentBrowserFileData::PreviewFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167415)

<a id="sym-167725"></a>

## ContentBrowserFileData::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 67 · prototype

```
bool ContentBrowserFileData::CanDuplicateItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167416)

<a id="sym-167726"></a>

## ContentBrowserFileData::CanDuplicateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 69 · prototype

```
bool ContentBrowserFileData::CanDuplicateFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167417)

<a id="sym-167727"></a>

## ContentBrowserFileData::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 71 · prototype

```
bool ContentBrowserFileData::DuplicateItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,TSharedPtr<const FContentBrowserFileItemDataPayload_Duplication> & OutNewItemPayload)
```

[Разбор связанной реализации](symbols-0168.md#sym-167418)

<a id="sym-167728"></a>

## ContentBrowserFileData::DuplicateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 73 · prototype

```
bool ContentBrowserFileData::DuplicateFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,TSharedPtr<const FContentBrowserFileItemDataPayload_Duplication> & OutNewItemPayload)
```

[Разбор связанной реализации](symbols-0168.md#sym-167419)

<a id="sym-167729"></a>

## ContentBrowserFileData::DuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 75 · prototype

```
bool ContentBrowserFileData::DuplicateItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TArray<TSharedRef<const FContentBrowserFileItemDataPayload>> & OutNewFilePayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167420)

<a id="sym-167730"></a>

## ContentBrowserFileData::DuplicateFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 77 · prototype

```
bool ContentBrowserFileData::DuplicateFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads,TArray<TSharedRef<const FContentBrowserFileItemDataPayload>> & OutNewFilePayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167422)

<a id="sym-167731"></a>

## ContentBrowserFileData::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 79 · prototype

```
bool ContentBrowserFileData::CanDeleteItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167423)

<a id="sym-167732"></a>

## ContentBrowserFileData::CanDeleteFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 81 · prototype

```
bool ContentBrowserFileData::CanDeleteFolderItem(const FContentBrowserFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167424)

<a id="sym-167733"></a>

## ContentBrowserFileData::CanDeleteFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 83 · prototype

```
bool ContentBrowserFileData::CanDeleteFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167425)

<a id="sym-167734"></a>

## ContentBrowserFileData::DeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 85 · prototype

```
bool ContentBrowserFileData::DeleteItems(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167426)

<a id="sym-167735"></a>

## ContentBrowserFileData::DeleteFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 87 · prototype

```
bool ContentBrowserFileData::DeleteFolderItems(TArrayView<const TSharedRef<const FContentBrowserFolderItemDataPayload>> InFolderPayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167429)

<a id="sym-167736"></a>

## ContentBrowserFileData::DeleteFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 89 · prototype

```
bool ContentBrowserFileData::DeleteFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads)
```

[Разбор связанной реализации](symbols-0168.md#sym-167430)

<a id="sym-167737"></a>

## ContentBrowserFileData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 91 · prototype

```
bool ContentBrowserFileData::CanRenameItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167431)

<a id="sym-167738"></a>

## ContentBrowserFileData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 92 · prototype

```
bool ContentBrowserFileData::CanRenameItem(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167432)

<a id="sym-167739"></a>

## ContentBrowserFileData::CanRenameFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 94 · prototype

```
bool ContentBrowserFileData::CanRenameFolderItem(const FContentBrowserFolderItemDataPayload & InFolderPayload,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167434)

<a id="sym-167740"></a>

## ContentBrowserFileData::CanRenameFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 96 · prototype

```
bool ContentBrowserFileData::CanRenameFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167435)

<a id="sym-167741"></a>

## ContentBrowserFileData::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 98 · prototype

```
bool ContentBrowserFileData::RenameItem(const FFileConfigData & InConfig,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString & InNewName,FName & OutNewInternalPath,FString & OutNewFilename)
```

[Разбор связанной реализации](symbols-0168.md#sym-167436)

<a id="sym-167742"></a>

## ContentBrowserFileData::RenameFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 100 · prototype

```
bool ContentBrowserFileData::RenameFolderItem(const FFileConfigData & InConfig,const FContentBrowserFolderItemDataPayload & InFolderPayload,const FString & InNewName,FName & OutNewInternalPath,FString & OutNewFilename)
```

[Разбор связанной реализации](symbols-0168.md#sym-167437)

<a id="sym-167743"></a>

## ContentBrowserFileData::RenameFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 102 · prototype

```
bool ContentBrowserFileData::RenameFileItem(const FContentBrowserFileItemDataPayload & InFilePayload,const FString & InNewName,FName & OutNewInternalPath,FString & OutNewFilename)
```

[Разбор связанной реализации](symbols-0168.md#sym-167438)

<a id="sym-167744"></a>

## ContentBrowserFileData::CopyItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 104 · prototype

```
bool ContentBrowserFileData::CopyItems(const FFileConfigData & InConfig,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FString & InDestDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167439)

<a id="sym-167745"></a>

## ContentBrowserFileData::CopyFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 106 · prototype

```
bool ContentBrowserFileData::CopyFolderItems(const FFileConfigData & InConfig,TArrayView<const TSharedRef<const FContentBrowserFolderItemDataPayload>> InFolderPayloads,const FString & InDestDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167442)

<a id="sym-167746"></a>

## ContentBrowserFileData::CopyFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 108 · prototype

```
bool ContentBrowserFileData::CopyFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads,const FString & InDestDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167443)

<a id="sym-167747"></a>

## ContentBrowserFileData::MoveItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 110 · prototype

```
bool ContentBrowserFileData::MoveItems(const FFileConfigData & InConfig,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FString & InDestDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167444)

<a id="sym-167748"></a>

## ContentBrowserFileData::MoveFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 112 · prototype

```
bool ContentBrowserFileData::MoveFolderItems(const FFileConfigData & InConfig,TArrayView<const TSharedRef<const FContentBrowserFolderItemDataPayload>> InFolderPayloads,const FString & InDestDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167447)

<a id="sym-167749"></a>

## ContentBrowserFileData::MoveFileItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 114 · prototype

```
bool ContentBrowserFileData::MoveFileItems(TArrayView<const TSharedRef<const FContentBrowserFileItemDataPayload>> InFilePayloads,const FString & InDestDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167448)

<a id="sym-167750"></a>

## ContentBrowserFileData::UpdateItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 116 · prototype

```
bool ContentBrowserFileData::UpdateItemThumbnail(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0168.md#sym-167449)

<a id="sym-167751"></a>

## ContentBrowserFileData::UpdateFileItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 118 · prototype

```
bool ContentBrowserFileData::UpdateFileItemThumbnail(const FContentBrowserFileItemDataPayload & InFilePayload,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0168.md#sym-167450)

<a id="sym-167752"></a>

## ContentBrowserFileData::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 120 · prototype

```
bool ContentBrowserFileData::GetItemPhysicalPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167451)

<a id="sym-167753"></a>

## ContentBrowserFileData::GetFolderItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 122 · prototype

```
bool ContentBrowserFileData::GetFolderItemPhysicalPath(const FContentBrowserFolderItemDataPayload & InFolderPayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167452)

<a id="sym-167754"></a>

## ContentBrowserFileData::GetFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 124 · prototype

```
bool ContentBrowserFileData::GetFileItemPhysicalPath(const FContentBrowserFileItemDataPayload & InFilePayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167453)

<a id="sym-167755"></a>

## ContentBrowserFileData::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 126 · prototype

```
bool ContentBrowserFileData::GetItemAttribute(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167454)

<a id="sym-167756"></a>

## ContentBrowserFileData::GetFolderItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 128 · prototype

```
bool ContentBrowserFileData::GetFolderItemAttribute(const FContentBrowserFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167455)

<a id="sym-167757"></a>

## ContentBrowserFileData::GetFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 130 · prototype

```
bool ContentBrowserFileData::GetFileItemAttribute(const FContentBrowserFileItemDataPayload & InFilePayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167456)

<a id="sym-167758"></a>

## ContentBrowserFileData::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 132 · prototype

```
bool ContentBrowserFileData::GetItemAttributes(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167457)

<a id="sym-167759"></a>

## ContentBrowserFileData::GetFolderItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 134 · prototype

```
bool ContentBrowserFileData::GetFolderItemAttributes(const FContentBrowserFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167458)

<a id="sym-167760"></a>

## ContentBrowserFileData::GetFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 136 · prototype

```
bool ContentBrowserFileData::GetFileItemAttributes(const FContentBrowserFileItemDataPayload & InFilePayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167459)

<a id="sym-167761"></a>

## ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 141 · prototype

```
UE_API bool ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter(const FName InFilePath,const FString & InFilename,const FContentBrowserDataFilter & InFilter,const bool bIsFile)
```

[Разбор связанной реализации](symbols-0168.md#sym-167460)

<a id="sym-167762"></a>

## ContentBrowserFileData::FDefaultFileActions::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataCore.h, строка 142 · prototype

```
UE_API bool ContentBrowserFileData::FDefaultFileActions::GetItemAttribute(const FName InFilePath,const FString & InFilename,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167461)

<a id="sym-167763"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 16 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanCreate,const FName,const FString &,FText *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanCreate,const FName,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167764"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 25 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_TwoParams(bool,FConfigureCreation,FString &,FStructOnScope &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FConfigureCreation,FString &,FStructOnScope &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-167765"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 28 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCreate,const FName,const FString &,const FStructOnScope &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCreate,const FName,const FString &,const FStructOnScope &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167766"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 31 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanDelete,const FName,const FString &,FText *)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanDelete,const FName,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167767"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 34 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams(bool,FCanRename,const FName,const FString &,const FString *,FText *)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanRename,const FName,const FString &,const FString *,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-167768"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 37 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams(bool,FCanCopy,const FName,const FString &,const FString &,FText *)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanCopy,const FName,const FString &,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-167769"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 40 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams(bool,FCanMove,const FName,const FString &,const FString &,FText *)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanMove,const FName,const FString &,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-167770"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FiveParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 43 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FiveParams(bool,FGetAttribute,const FName,const FString &,const bool,const FName,FContentBrowserItemDataAttributeValue &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetAttribute,const FName,const FString &,const bool,const FName,FContentBrowserItemDataAttributeValue &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-167771"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 46 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_FourParams(bool,FGetAttributes,const FName,const FString &,const bool,FContentBrowserItemDataAttributeValues &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetAttributes,const FName,const FString &,const bool,FContentBrowserItemDataAttributeValues &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-167772"></a>

## ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 49 · prototype

```
ContentBrowserFileData::FCommonActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FPassesFilter,const FName,const FString &,const FContentBrowserDataFilter &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPassesFilter,const FName,const FString &,const FContentBrowserDataFilter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167773"></a>

## ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 75 · prototype

```
ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanEdit,const FName,const FString &,FText *)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanEdit,const FName,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167774"></a>

## ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 78 · prototype

```
ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_TwoParams(bool,FEdit,const FName,const FString &)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FEdit,const FName,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-167775"></a>

## ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 81 · prototype

```
ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanPreview,const FName,const FString &,FText *)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanPreview,const FName,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167776"></a>

## ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 84 · prototype

```
ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_TwoParams(bool,FPreview,const FName,const FString &)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPreview,const FName,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-167777"></a>

## ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 87 · prototype

```
ContentBrowserFileData::FFileActions::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanDuplicate,const FName,const FString &,FText *)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanDuplicate,const FName,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-167778"></a>

## ContentBrowserFileData::FFileConfigData::SetDirectoryActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 94 · prototype

```
UE_API void ContentBrowserFileData::FFileConfigData::SetDirectoryActions(const FDirectoryActions & InDirectoryActions)
```

[Разбор связанной реализации](symbols-0168.md#sym-167462)

<a id="sym-167779"></a>

## ContentBrowserFileData::FFileConfigData::GetDirectoryActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 96 · prototype

```
UE_API TSharedPtr<const FDirectoryActions> ContentBrowserFileData::FFileConfigData::GetDirectoryActions()
```

[Разбор связанной реализации](symbols-0168.md#sym-167463)

<a id="sym-167780"></a>

## ContentBrowserFileData::FFileConfigData::RegisterFileActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 98 · prototype

```
UE_API void ContentBrowserFileData::FFileConfigData::RegisterFileActions(const FFileActions & InFileActions)
```

[Разбор связанной реализации](symbols-0168.md#sym-167464)

<a id="sym-167781"></a>

## ContentBrowserFileData::FFileConfigData::FindFileActionsForExtension

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 100 · prototype

```
UE_API TSharedPtr<const FFileActions> ContentBrowserFileData::FFileConfigData::FindFileActionsForExtension(FStringView InTypeExtension) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167465)

<a id="sym-167782"></a>

## ContentBrowserFileData::FFileConfigData::FindFileActionsForFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 101 · prototype

```
UE_API TSharedPtr<const FFileActions> ContentBrowserFileData::FFileConfigData::FindFileActionsForFilename(FStringView InFilename) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167466)

<a id="sym-167783"></a>

## ContentBrowserFileData::FFileConfigData::EnumerateFileActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 103 · prototype

```
UE_API void ContentBrowserFileData::FFileConfigData::EnumerateFileActions(TFunctionRef<bool (TSharedRef<const FFileActions>)> InCallback) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167467)

<a id="sym-167784"></a>

## ContentBrowserFileData::FFileConfigData::GetDiscoveryDescription

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 105 · prototype

```
UE_API FText ContentBrowserFileData::FFileConfigData::GetDiscoveryDescription() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167468)

<a id="sym-167785"></a>

## FContentBrowserFolderItemDataPayload::FContentBrowserFolderItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 117 · function

```
FContentBrowserFolderItemDataPayload::FContentBrowserFolderItemDataPayload(const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FDirectoryActions> InDirectoryActions)
```

AST · строки 117–122

```
118 Инициализирует — : InternalPath(InInternalPath) , Filename(InFilename) , DirectoryActions(MoveTemp(InDirectoryActions))
121 Пустое тело функции.
```

<a id="sym-167786"></a>

## FContentBrowserFolderItemDataPayload::GetInternalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 124 · function

```
FName FContentBrowserFolderItemDataPayload::GetInternalPath() const
```

AST · строки 124–127

```
126 Возвращает InternalPath
```

<a id="sym-167787"></a>

## FContentBrowserFolderItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 129 · function

```
const FString & FContentBrowserFolderItemDataPayload::GetFilename() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Filename
```

<a id="sym-167788"></a>

## FContentBrowserFolderItemDataPayload::GetDirectoryActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 134 · function

```
TSharedPtr<const ContentBrowserFileData::FDirectoryActions> FContentBrowserFolderItemDataPayload::GetDirectoryActions() const
```

Возвращает результат DirectoryActions.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает DirectoryActions.Pin()
```

<a id="sym-167789"></a>

## FContentBrowserFileItemDataPayload::FContentBrowserFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 150 · function

```
FContentBrowserFileItemDataPayload::FContentBrowserFileItemDataPayload(const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FFileActions> InFileActions)
```

AST · строки 150–155

```
151 Инициализирует — : InternalPath(InInternalPath) , Filename(InFilename) , FileActions(MoveTemp(InFileActions))
154 Пустое тело функции.
```

<a id="sym-167790"></a>

## FContentBrowserFileItemDataPayload::GetInternalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 157 · function

```
FName FContentBrowserFileItemDataPayload::GetInternalPath() const
```

AST · строки 157–160

```
159 Возвращает InternalPath
```

<a id="sym-167791"></a>

## FContentBrowserFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 162 · function

```
const FString & FContentBrowserFileItemDataPayload::GetFilename() const
```

Границы Ctags · строки 162–165

```
164 Возвращает Filename
```

<a id="sym-167792"></a>

## FContentBrowserFileItemDataPayload::GetFileActions

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 167 · function

```
TSharedPtr<const ContentBrowserFileData::FFileActions> FContentBrowserFileItemDataPayload::GetFileActions() const
```

Возвращает результат FileActions.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает FileActions.Pin()
```

<a id="sym-167793"></a>

## FContentBrowserFileItemDataPayload_Duplication::FContentBrowserFileItemDataPayload_Duplication

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 183 · function

```
FContentBrowserFileItemDataPayload_Duplication::FContentBrowserFileItemDataPayload_Duplication(const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FFileActions> InFileActions,const FString & InSourceFilename)
```

AST · строки 183–187

```
184 Инициализирует — : FContentBrowserFileItemDataPayload(InInternalPath, InFilename, MoveTemp(InFileActions)) , SourceFilename(InSourceFilename)
186 Пустое тело функции.
```

<a id="sym-167794"></a>

## FContentBrowserFileItemDataPayload_Duplication::GetSourceFilename

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 189 · function

```
const FString & FContentBrowserFileItemDataPayload_Duplication::GetSourceFilename() const
```

Границы Ctags · строки 189–192

```
191 Возвращает SourceFilename
```

<a id="sym-167795"></a>

## FContentBrowserFileItemDataPayload_Creation::FContentBrowserFileItemDataPayload_Creation

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 203 · function

```
FContentBrowserFileItemDataPayload_Creation::FContentBrowserFileItemDataPayload_Creation(const FName InInternalPath,const FString & InFilename,TWeakPtr<const ContentBrowserFileData::FFileActions> InFileActions,FStructOnScope && InCreationConfig)
```

AST · строки 203–207

```
204 Инициализирует — : FContentBrowserFileItemDataPayload(InInternalPath, InFilename, MoveTemp(InFileActions)) , CreationConfig(MoveTemp(InCreationConfig))
206 Пустое тело функции.
```

<a id="sym-167796"></a>

## FContentBrowserFileItemDataPayload_Creation::GetCreationConfig

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataPayload.h, строка 209 · function

```
const FStructOnScope & FContentBrowserFileItemDataPayload_Creation::GetCreationConfig() const
```

Границы Ctags · строки 209–212

```
211 Возвращает CreationConfig
```

<a id="sym-167797"></a>

## UContentBrowserFileDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 38 · prototype

```
UE_API void UContentBrowserFileDataSource::Initialize(const ContentBrowserFileData::FFileConfigData & InConfig,const bool InAutoRegister=true)
```

[Разбор связанной реализации](symbols-0168.md#sym-167512)

<a id="sym-167798"></a>

## UContentBrowserFileDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 40 · prototype

```
UE_API void UContentBrowserFileDataSource::Shutdown()
```

[Разбор связанной реализации](symbols-0168.md#sym-167515)

<a id="sym-167799"></a>

## UContentBrowserFileDataSource::AddFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 42 · prototype

```
UE_API void UContentBrowserFileDataSource::AddFileMount(const FName InFileMountPath,const FString & InFileMountDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167516)

<a id="sym-167800"></a>

## UContentBrowserFileDataSource::RemoveFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 44 · prototype

```
UE_API void UContentBrowserFileDataSource::RemoveFileMount(const FName InFileMountPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167517)

<a id="sym-167801"></a>

## UContentBrowserFileDataSource::HasFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 46 · prototype

```
UE_API bool UContentBrowserFileDataSource::HasFileMount(const FName InFileMountPath) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167518)

<a id="sym-167802"></a>

## UContentBrowserFileDataSource::Tick

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 48 · prototype

```
UE_API void UContentBrowserFileDataSource::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0168.md#sym-167519)

<a id="sym-167803"></a>

## UContentBrowserFileDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 50 · prototype

```
UE_API void UContentBrowserFileDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167521)

<a id="sym-167804"></a>

## UContentBrowserFileDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 52 · prototype

```
UE_API void UContentBrowserFileDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167523)

<a id="sym-167805"></a>

## UContentBrowserFileDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 54 · prototype

```
UE_API void UContentBrowserFileDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167537)

<a id="sym-167806"></a>

## UContentBrowserFileDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 56 · prototype

```
UE_API void UContentBrowserFileDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167538)

<a id="sym-167807"></a>

## UContentBrowserFileDataSource::CanCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 58 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanCreateFolder(const FName InPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167539)

<a id="sym-167808"></a>

## UContentBrowserFileDataSource::CreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 60 · prototype

```
UE_API bool UContentBrowserFileDataSource::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167540)

<a id="sym-167809"></a>

## UContentBrowserFileDataSource::IsDiscoveringItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 62 · prototype

```
UE_API bool UContentBrowserFileDataSource::IsDiscoveringItems(FText * OutStatus=nullptr)
```

[Разбор связанной реализации](symbols-0168.md#sym-167542)

<a id="sym-167810"></a>

## UContentBrowserFileDataSource::PrioritizeSearchPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 64 · prototype

```
UE_API bool UContentBrowserFileDataSource::PrioritizeSearchPath(const FName InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167543)

<a id="sym-167811"></a>

## UContentBrowserFileDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 66 · prototype

```
UE_API bool UContentBrowserFileDataSource::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & InContentsFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167544)

<a id="sym-167812"></a>

## UContentBrowserFileDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 68 · prototype

```
UE_API bool UContentBrowserFileDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167545)

<a id="sym-167813"></a>

## UContentBrowserFileDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 70 · prototype

```
UE_API bool UContentBrowserFileDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167548)

<a id="sym-167814"></a>

## UContentBrowserFileDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 72 · prototype

```
UE_API bool UContentBrowserFileDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0168.md#sym-167549)

<a id="sym-167815"></a>

## UContentBrowserFileDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 74 · prototype

```
UE_API bool UContentBrowserFileDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167550)

<a id="sym-167816"></a>

## UContentBrowserFileDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 76 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167551)

<a id="sym-167817"></a>

## UContentBrowserFileDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 78 · prototype

```
UE_API bool UContentBrowserFileDataSource::EditItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167552)

<a id="sym-167818"></a>

## UContentBrowserFileDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 80 · prototype

```
UE_API bool UContentBrowserFileDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167553)

<a id="sym-167819"></a>

## UContentBrowserFileDataSource::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 82 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167554)

<a id="sym-167820"></a>

## UContentBrowserFileDataSource::PreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 84 · prototype

```
UE_API bool UContentBrowserFileDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167555)

<a id="sym-167821"></a>

## UContentBrowserFileDataSource::BulkPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 86 · prototype

```
UE_API bool UContentBrowserFileDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167556)

<a id="sym-167822"></a>

## UContentBrowserFileDataSource::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 88 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanDuplicateItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167557)

<a id="sym-167823"></a>

## UContentBrowserFileDataSource::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 90 · prototype

```
UE_API bool UContentBrowserFileDataSource::DuplicateItem(const FContentBrowserItemData & InItem,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167558)

<a id="sym-167824"></a>

## UContentBrowserFileDataSource::BulkDuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 92 · prototype

```
UE_API bool UContentBrowserFileDataSource::BulkDuplicateItems(TArrayView<const FContentBrowserItemData> InItems,TArray<FContentBrowserItemData> & OutNewItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167559)

<a id="sym-167825"></a>

## UContentBrowserFileDataSource::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 94 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanDeleteItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167560)

<a id="sym-167826"></a>

## UContentBrowserFileDataSource::DeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 96 · prototype

```
UE_API bool UContentBrowserFileDataSource::DeleteItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167561)

<a id="sym-167827"></a>

## UContentBrowserFileDataSource::BulkDeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 98 · prototype

```
UE_API bool UContentBrowserFileDataSource::BulkDeleteItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0168.md#sym-167562)

<a id="sym-167828"></a>

## UContentBrowserFileDataSource::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 100 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanRenameItem(const FContentBrowserItemData & InItem,const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167563)

<a id="sym-167829"></a>

## UContentBrowserFileDataSource::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 102 · prototype

```
UE_API bool UContentBrowserFileDataSource::RenameItem(const FContentBrowserItemData & InItem,const FString & InNewName,FContentBrowserItemData & OutNewItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167564)

<a id="sym-167830"></a>

## UContentBrowserFileDataSource::CanCopyItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 104 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanCopyItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167565)

<a id="sym-167831"></a>

## UContentBrowserFileDataSource::CopyItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 106 · prototype

```
UE_API bool UContentBrowserFileDataSource::CopyItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167566)

<a id="sym-167832"></a>

## UContentBrowserFileDataSource::BulkCopyItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 108 · prototype

```
UE_API bool UContentBrowserFileDataSource::BulkCopyItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167567)

<a id="sym-167833"></a>

## UContentBrowserFileDataSource::CanMoveItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 110 · prototype

```
UE_API bool UContentBrowserFileDataSource::CanMoveItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167568)

<a id="sym-167834"></a>

## UContentBrowserFileDataSource::MoveItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 112 · prototype

```
UE_API bool UContentBrowserFileDataSource::MoveItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167569)

<a id="sym-167835"></a>

## UContentBrowserFileDataSource::BulkMoveItems

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 114 · prototype

```
UE_API bool UContentBrowserFileDataSource::BulkMoveItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167570)

<a id="sym-167836"></a>

## UContentBrowserFileDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 116 · prototype

```
UE_API bool UContentBrowserFileDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0168.md#sym-167571)

<a id="sym-167837"></a>

## UContentBrowserFileDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 118 · prototype

```
UE_API void UContentBrowserFileDataSource::BuildRootPathVirtualTree()
```

[Разбор связанной реализации](symbols-0168.md#sym-167520)

<a id="sym-167838"></a>

## UContentBrowserFileDataSource::CreateFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 141 · prototype

```
UE_API FContentBrowserItemData UContentBrowserFileDataSource::CreateFolderItem(const FName InInternalPath,const FString & InFilename)
```

[Разбор связанной реализации](symbols-0168.md#sym-167572)

<a id="sym-167839"></a>

## UContentBrowserFileDataSource::CreateFileItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 143 · prototype

```
UE_API FContentBrowserItemData UContentBrowserFileDataSource::CreateFileItem(const FName InInternalPath,const FString & InFilename)
```

[Разбор связанной реализации](symbols-0168.md#sym-167573)

<a id="sym-167840"></a>

## UContentBrowserFileDataSource::CreateItemFromDiscovered

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 145 · prototype

```
UE_API FContentBrowserItemData UContentBrowserFileDataSource::CreateItemFromDiscovered(const FName InInternalPath,const FDiscoveredItem & InDiscoveredItem)
```

[Разбор связанной реализации](symbols-0168.md#sym-167574)

<a id="sym-167841"></a>

## UContentBrowserFileDataSource::GetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 147 · prototype

```
UE_API TSharedPtr<const FContentBrowserFolderItemDataPayload> UContentBrowserFileDataSource::GetFolderItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167575)

<a id="sym-167842"></a>

## UContentBrowserFileDataSource::GetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 149 · prototype

```
UE_API TSharedPtr<const FContentBrowserFileItemDataPayload> UContentBrowserFileDataSource::GetFileItemPayload(const FContentBrowserItemData & InItem) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167576)

<a id="sym-167843"></a>

## UContentBrowserFileDataSource::HideFolderIfEmpty

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 151 · prototype

```
UE_API bool UContentBrowserFileDataSource::HideFolderIfEmpty(const IContentBrowserHideFolderIfEmptyFilter & HideFolderIfEmptyFilter,FName Path,FStringView PathString) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167577)

<a id="sym-167844"></a>

## UContentBrowserFileDataSource::IsKnownFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 153 · prototype

```
UE_API bool UContentBrowserFileDataSource::IsKnownFileMount(const FName InMountPath,FString * OutDiskPath=nullptr) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167578)

<a id="sym-167845"></a>

## UContentBrowserFileDataSource::IsRootFileMount

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 155 · prototype

```
UE_API bool UContentBrowserFileDataSource::IsRootFileMount(const FName InMountPath,FString * OutDiskPath=nullptr) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167579)

<a id="sym-167846"></a>

## UContentBrowserFileDataSource::AddDiscoveredItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 157 · prototype

```
UE_API void UContentBrowserFileDataSource::AddDiscoveredItem(FDiscoveredItem::EType InItemType,const FString & InMountPath,const FString & InDiskPath,const bool bIsRootPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167580)

<a id="sym-167847"></a>

## UContentBrowserFileDataSource::AddDiscoveredItemImpl

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 158 · prototype

```
UE_API void UContentBrowserFileDataSource::AddDiscoveredItemImpl(FDiscoveredItem::EType InItemType,const FString & InMountPath,const FString & InDiskPath,const FName InChildMountPathName,const bool bIsRootPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167581)

<a id="sym-167848"></a>

## UContentBrowserFileDataSource::RemoveDiscoveredItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 160 · prototype

```
UE_API void UContentBrowserFileDataSource::RemoveDiscoveredItem(const FString & InMountPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167582)

<a id="sym-167849"></a>

## UContentBrowserFileDataSource::RemoveDiscoveredItem

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 161 · prototype

```
UE_API void UContentBrowserFileDataSource::RemoveDiscoveredItem(const FName InMountPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167583)

<a id="sym-167850"></a>

## UContentBrowserFileDataSource::RemoveDiscoveredItemImpl

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 162 · prototype

```
UE_API void UContentBrowserFileDataSource::RemoveDiscoveredItemImpl(const FName InMountPath,const bool bParentIsOrphan)
```

[Разбор связанной реализации](symbols-0168.md#sym-167584)

<a id="sym-167851"></a>

## UContentBrowserFileDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 164 · prototype

```
UE_API void UContentBrowserFileDataSource::OnPathPopulated(const FName InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167585)

<a id="sym-167852"></a>

## UContentBrowserFileDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 165 · prototype

```
UE_API void UContentBrowserFileDataSource::OnPathPopulated(const FStringView InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167586)

<a id="sym-167853"></a>

## UContentBrowserFileDataSource::OnAlwaysShowPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 167 · prototype

```
UE_API void UContentBrowserFileDataSource::OnAlwaysShowPath(const FName InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167587)

<a id="sym-167854"></a>

## UContentBrowserFileDataSource::OnAlwaysShowPath

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 168 · prototype

```
UE_API void UContentBrowserFileDataSource::OnAlwaysShowPath(const FStringView InPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167588)

<a id="sym-167855"></a>

## UContentBrowserFileDataSource::OnDirectoryChanged

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 171 · prototype

```
UE_API void UContentBrowserFileDataSource::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges,const FString InFileMountPath,const FString InFileMountDiskPath)
```

[Разбор связанной реализации](symbols-0168.md#sym-167589)

Комментарий исходника

```
Called when a file in a watched directory changes on disk
```

<a id="sym-167856"></a>

## UContentBrowserFileDataSource::PopulateAddNewContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 173 · prototype

```
UE_API void UContentBrowserFileDataSource::PopulateAddNewContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0168.md#sym-167590)

<a id="sym-167857"></a>

## UContentBrowserFileDataSource::OnNewFileRequested

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 175 · prototype

```
UE_API void UContentBrowserFileDataSource::OnNewFileRequested(const FName InDestFolderPath,const FString InDestFolder,TSharedRef<const ContentBrowserFileData::FFileActions> InFileActions,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation InOnBeginItemCreation)
```

[Разбор связанной реализации](symbols-0168.md#sym-167593)

<a id="sym-167858"></a>

## UContentBrowserFileDataSource::OnValidateItemName

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 177 · prototype

```
UE_API bool UContentBrowserFileDataSource::OnValidateItemName(const FContentBrowserItemData & InItem,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167594)

<a id="sym-167859"></a>

## UContentBrowserFileDataSource::OnFinalizeCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 179 · prototype

```
UE_API FContentBrowserItemData UContentBrowserFileDataSource::OnFinalizeCreateFolder(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167595)

<a id="sym-167860"></a>

## UContentBrowserFileDataSource::OnFinalizeCreateFile

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 181 · prototype

```
UE_API FContentBrowserItemData UContentBrowserFileDataSource::OnFinalizeCreateFile(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167597)

<a id="sym-167861"></a>

## UContentBrowserFileDataSource::OnFinalizeDuplicateFile

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 183 · prototype

```
UE_API FContentBrowserItemData UContentBrowserFileDataSource::OnFinalizeDuplicateFile(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0168.md#sym-167599)

<a id="sym-167862"></a>

## UContentBrowserFileDataSource::PassesFilters

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 185 · prototype

```
UE_API bool UContentBrowserFileDataSource::PassesFilters(const FName InPath,const int32 InFolderDepthChecked,const FContentBrowserCompiledFileDataFilter & InFileDataFilter) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167547)

<a id="sym-167863"></a>

## UContentBrowserFileDataSource::PassesFilters

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/Public/ContentBrowserFileDataSource.h, строка 186 · prototype

```
UE_API bool UContentBrowserFileDataSource::PassesFilters(const FStringView InPath,const FDiscoveredItem & InDiscoveredItem,const int32 InFolderDepthChecked,const FContentBrowserCompiledFileDataFilter & InFileDataFilter)
```

[Разбор связанной реализации](symbols-0168.md#sym-167546)

<a id="sym-167864"></a>

## UCryptoKeysCommandlet::Main

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Classes/CryptoKeysCommandlet.h, строка 19 · prototype

```
UE_API int32 UCryptoKeysCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0168.md#sym-167876)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-167865"></a>

## UCryptoKeysSettings::UCryptoKeysSettings

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Classes/CryptoKeysSettings.h, строка 38 · prototype

```
UE_API UCryptoKeysSettings::UCryptoKeysSettings()
```

[Разбор связанной реализации](symbols-0168.md#sym-167884)

<a id="sym-167866"></a>

## UCryptoKeysSettings::PostEditChangeProperty

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Classes/CryptoKeysSettings.h, строка 41 · prototype

```
UE_API void UCryptoKeysSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0168.md#sym-167885)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-167867"></a>

## UCryptoKeysSettings::IsEncryptionEnabled

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Classes/CryptoKeysSettings.h, строка 44 · function

```
bool UCryptoKeysSettings::IsEncryptionEnabled() const
```

AST · строки 44–47

```
46 Возвращает EncryptionKey.Len() > 0 && (bEncryptAllAssetFiles || bEncryptPakIndex || bEncryptPakIniFiles || bEncryptUAssetFiles)
```

<a id="sym-167868"></a>

## UCryptoKeysSettings::IsSigningEnabled

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Classes/CryptoKeysSettings.h, строка 49 · function

```
bool UCryptoKeysSettings::IsSigningEnabled() const
```

AST · строки 49–52

```
51 Возвращает bEnablePakSigning && SigningModulus.Len() > 0 && SigningPrivateExponent.Len() > 0 && SigningPublicExponent.Len() > 0
```

<a id="sym-167869"></a>

## FCryptoKeysModule::StartupModule

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeys.cpp, строка 20 · function

```
void FCryptoKeysModule::StartupModule()
```

AST · строки 20–28

```
22 Вызывает RegisterSettings()
24 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Вызывает PropertyModule.RegisterCustomClassLayout(UCryptoKeysSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCryptoKeysSettingsDetails::MakeInstance))
27 Вызывает IModularFeatures::Get().RegisterModularFeature(PROJECT_BUILD_MUTATOR_FEATURE, &ProjectBuildMutator)
```

<a id="sym-167870"></a>

## FCryptoKeysModule::ShutdownModule

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeys.cpp, строка 30 · function

```
void FCryptoKeysModule::ShutdownModule()
```

AST · строки 30–41

```
32 Если (UObjectInitialized())
34   Вызывает UnregisterSettings()
36   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
37   Вызывает PropertyModule.UnregisterCustomClassLayout(UCryptoKeysSettings::StaticClass()->GetFName())
39   Вызывает IModularFeatures::Get().UnregisterModularFeature(PROJECT_BUILD_MUTATOR_FEATURE, &ProjectBuildMutator)
```

<a id="sym-167871"></a>

## FCryptoKeysModule::RegisterSettings

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeys.cpp, строка 43 · function

```
void FCryptoKeysModule::RegisterSettings()
```

AST · строки 43–52

```
45 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
47   Вызывает SettingsModule->RegisterSettings("Project", "Project", "Encryption", LOCTEXT("CryptoSettingsName", "Encryption"), LOCTEXT("CryptoSettingsDescription", "Configure the project encryption keys"), GetMutableDefault<UCryptoKeysSettings>())
```

<a id="sym-167872"></a>

## FCryptoKeysModule::UnregisterSettings

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeys.cpp, строка 54 · function

```
void FCryptoKeysModule::UnregisterSettings()
```

AST · строки 54–60

```
56 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
58   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "Encryption")
```

<a id="sym-167873"></a>

## CryptoKeys::GenerateEncryptionKey

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeys.cpp, строка 69 · function

```
void CryptoKeys::GenerateEncryptionKey(FString & OutBase64Key)
```

Передаёт управление CryptoKeysHelpers::GenerateEncryptionKey с аргументами OutBase64Key. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает CryptoKeysHelpers::GenerateEncryptionKey(OutBase64Key)
```

<a id="sym-167874"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysCommandlet.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCryptoKeysCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-167875"></a>

## UCryptoKeysCommandlet::UCryptoKeysCommandlet

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysCommandlet.cpp, строка 11 · function

```
UCryptoKeysCommandlet::UCryptoKeysCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-167876"></a>

## UCryptoKeysCommandlet::Main

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysCommandlet.cpp, строка 17 · function

```
int32 UCryptoKeysCommandlet::Main(const FString & InParams)
```

AST · строки 17–67

```
19 Объявляет — bool bUpdateAllKeys = FParse::Param(*InParams, TEXT("updateallkeys"));
20 Объявляет — bool bUpdateEncryptionKey = bUpdateAllKeys || FParse::Param(*InParams, TEXT("updateencryptionkey"));
21 Объявляет — bool bUpdateSigningKey = bUpdateAllKeys || FParse::Param(*InParams, TEXT("updatesigningkey"));
22 Объявляет — bool bTestSigningKeyGeneration = FParse::Param(*InParams, TEXT("testsigningkeygen"));
24 Если (bUpdateEncryptionKey || bUpdateSigningKey)
26   Объявляет — UCryptoKeysSettings* Settings = GetMutableDefault<UCryptoKeysSettings>();
27   Объявляет — bool Result;
29   Если (bUpdateEncryptionKey)
31     Записывает в Result значение CryptoKeysHelpers::GenerateEncryptionKey(Settings->EncryptionKey)
32     Вызывает check(Result)
35   Если (bUpdateSigningKey)
37     Записывает в Result значение CryptoKeysHelpers::GenerateSigningKey(Settings->SigningPublicExponent, Settings->SigningPrivateExponent, Settings->SigningModulus)
38     Вызывает check(Result)
41   Вызывает Settings->TryUpdateDefaultConfigFile()
44 Если (bTestSigningKeyGeneration)
46   Объявляет — TArray<FString> PublicExponents, PrivateExponents, Moduli;
48   Объявляет — static const int32 NumLoops = INT32_MAX;
49   Цикл — for (int32 LoopCount = 0; LoopCount < NumLoops; ++LoopCount)
51     Вызывает UE_LOGF(LogCryptoKeysCommandlet, Display, "Key generation test [%i/%i]", LoopCount + 1, NumLoops)
52     Объявляет — FString PublicExponent, PrivateExponent, Modulus;
53     Объявляет — bool bResult = CryptoKeysHelpers::GenerateSigningKey(PublicExponent, PrivateExponent, Modulus);
54     Вызывает check(bResult)
56     Вызывает check(!PublicExponents.Contains(PublicExponent))
57     Вызывает check(!PrivateExponents.Contains(PrivateExponent))
58     Вызывает check(!Moduli.Contains(Modulus))
60     Вызывает PublicExponents.Add(PublicExponent)
61     Вызывает PrivateExponents.Add(PrivateExponent)
62     Вызывает Moduli.Add(Modulus)
66 Возвращает 0
```

<a id="sym-167877"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysHelpers.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCryptoKeys,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-167878"></a>

## CryptoKeysHelpers::GenerateEncryptionKey

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysHelpers.cpp, строка 14 · function

```
bool CryptoKeysHelpers::GenerateEncryptionKey(FString & OutEncryptionKey)
```

AST · строки 14–26

```
16 Объявляет — bool bResult = false;
18 Объявляет — TArray<uint8> NewEncryptionKey;
19 Если (CryptoKeysOpenSSL::GenerateNewEncryptionKey(NewEncryptionKey))
21   Записывает в OutEncryptionKey значение FBase64::Encode(NewEncryptionKey)
22   Записывает в bResult значение true
25 Возвращает bResult
```

<a id="sym-167879"></a>

## CryptoKeysHelpers::GenerateSigningKey

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysHelpers.cpp, строка 28 · function

```
bool CryptoKeysHelpers::GenerateSigningKey(FString & OutPublicExponent,FString & OutPrivateExponent,FString & OutModulus,int32 NumKeyBits)
```

AST · строки 28–42

```
30 Объявляет — bool bResult = false;
32 Объявляет — TArray<uint8> PublicExponent, PrivateExponent, Modulus;
33 Если (CryptoKeysOpenSSL::GenerateNewSigningKey(PublicExponent, PrivateExponent, Modulus, NumKeyBits))
35   Записывает в OutPublicExponent значение FBase64::Encode(PublicExponent)
36   Записывает в OutPrivateExponent значение FBase64::Encode(PrivateExponent)
37   Записывает в OutModulus значение FBase64::Encode(Modulus)
38   Записывает в bResult значение true
41 Возвращает bResult
```

<a id="sym-167880"></a>

## CryptoKeysHelpers::GenerateEncryptionKey

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysHelpers.h, строка 16 · prototype

```
bool CryptoKeysHelpers::GenerateEncryptionKey(FString & OutEncryptionKey)
```

[Разбор связанной реализации](symbols-0168.md#sym-167878)

Комментарий исходника

```
Generates a new AES key
@param OutEncryptionKey - Assigned the base64 encoded representation of the new key
@returns true if key generation succeeded, false otherwise
```

<a id="sym-167881"></a>

## CryptoKeysHelpers::GenerateSigningKey

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysHelpers.h, строка 26 · prototype

```
bool CryptoKeysHelpers::GenerateSigningKey(FString & OutPublicExponent,FString & OutPrivateExponent,FString & OutModulus,int32 NumKeyBits=4096)
```

[Разбор связанной реализации](symbols-0168.md#sym-167879)

Комментарий исходника

```
Generates a new RSA signing key
@param OutPublicExponent 	- Assigned the base64 encoded representation of the RSA public exponent
@param OutPrivateExponent 	- Assigned the base64 encoded representation of the RSA private exponent
@param OutModulus		 Assigned the base64 encoded representation of the RSA modulus
@param InNumKeyBits 		- How many bits to use for the RSA key
@returns true if key generation succeeded, false otherwise
```

<a id="sym-167882"></a>

## FCryptoKeysProjectBuildMutatorFeature::RequiresProjectBuild

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysProjectBuildMutatorFeature.cpp, строка 7 · function

```
bool FCryptoKeysProjectBuildMutatorFeature::RequiresProjectBuild(const FName & InPlatformInfoName,FText & OutReason) const
```

AST · строки 7–16

```
9 Объявляет — UCryptoKeysSettings* Settings = GetMutableDefault<UCryptoKeysSettings>();
10 Если (Settings->IsEncryptionEnabled() || Settings->IsSigningEnabled())
12   Записывает в OutReason значение LOCTEXT("BuildMutator_BuildRequired", "encryption/signing enabled")
13   Возвращает true
15 Возвращает false
```

<a id="sym-167883"></a>

## FCryptoKeysProjectBuildMutatorFeature::RequiresProjectBuild

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysProjectBuildMutatorFeature.h, строка 10 · prototype

```
bool FCryptoKeysProjectBuildMutatorFeature::RequiresProjectBuild(const FName & InPlatformInfoName,FText & OutReason) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167882)

<a id="sym-167884"></a>

## UCryptoKeysSettings::UCryptoKeysSettings

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettings.cpp, строка 11 · function

```
UCryptoKeysSettings::UCryptoKeysSettings()
```

AST · строки 11–45

```
14 Объявляет — UProjectPackagingSettings* ProjectPackagingSettings = GetMutableDefault<UProjectPackagingSettings>();
15 Если (ProjectPackagingSettings)
17   Записывает в bEncryptPakIniFiles значение ProjectPackagingSettings->bEncryptIniFiles_DEPRECATED
18   Записывает в bEncryptPakIndex значение ProjectPackagingSettings->bEncryptPakIndex_DEPRECATED
20   Если (GConfig->IsReadyForUse())
22     Объявляет — FConfigFile EncryptionConfig;
23     Вызывает FConfigContext::ReadIntoLocalFile(EncryptionConfig).Load(TEXT("Encryption"))
25     Объявляет — FString OldEncryptionKey;
26     Если (EncryptionConfig.GetString(TEXT("Core.Encryption"), TEXT("aes.key"), OldEncryptionKey))
28       Записывает в EncryptionKey значение FBase64::Encode(OldEncryptionKey)
31     Объявляет — FString OldSigningModulus, OldSigningPublicExponent, OldSigningPrivateExponent;
33     Записывает в bEnablePakSigning значение EncryptionConfig.GetString(TEXT("Core.Encryption"), TEXT("rsa.privateexp"), OldSigningPrivateExponent) && EncryptionConfig.GetString(TEXT("Core.Encryption"), TEXT("rsa.publicexp"), OldSigningPublicExponent) && EncryptionConfig.GetString(TEXT("Core.Encryption"), TEXT("rsa.modulus"), OldSigningModulus)
37     Если (bEnablePakSigning)
39       Записывает в SigningModulus значение FBase64::Encode(OldSigningModulus)
40       Записывает в SigningPublicExponent значение FBase64::Encode(OldSigningPublicExponent)
41       Записывает в SigningPrivateExponent значение FBase64::Encode(OldSigningPrivateExponent)
```

<a id="sym-167885"></a>

## UCryptoKeysSettings::PostEditChangeProperty

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettings.cpp, строка 47 · function

```
void UCryptoKeysSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 47–69

```
49 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetName() == TEXT("SecondaryEncryptionKeys"))
51   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
53     Объявляет — int32 Index = PropertyChangedEvent.GetArrayIndex(TEXT("SecondaryEncryptionKeys"));
54     Вызывает CryptoKeysHelpers::GenerateEncryptionKey(SecondaryEncryptionKeys[Index].Key)
56     Объявляет — int32 Number = 1;
57     Объявляет — FString NewName = FString::Printf(TEXT("New Encryption Key %d"), Number++);
58     Цикл с условием — while (SecondaryEncryptionKeys.FindByPredicate([NewName](const FCryptoEncryptionKey& Key) { return Key.Name == NewName; }) != nullptr)
60       Записывает в NewName значение FString::Printf(TEXT("New Encryption Key %d"), Number++)
63     Записывает в SecondaryEncryptionKeys[Index].Name значение NewName
64     Записывает в SecondaryEncryptionKeys[Index].Guid значение FGuid::NewGuid()
68 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-167886"></a>

## UCryptoKeysSettings::PostEditChangeProperty::__anond6d925ad0102

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettings.cpp, строка 58 · function

```
UCryptoKeysSettings::PostEditChangeProperty::__anond6d925ad0102(const FCryptoEncryptionKey& Key)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [NewName]
58 Возвращает Key.Name == NewName
```

<a id="sym-167887"></a>

## FCryptoKeysSettingsDetails::MakeInstance

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FCryptoKeysSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCryptoKeysSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FCryptoKeysSettingsDetails)
```

<a id="sym-167888"></a>

## FCryptoKeysSettingsDetails::CustomizeDetails

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.cpp, строка 18 · function

```
void FCryptoKeysSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–111

```
20 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
21 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
22 Вызывает check(ObjectsBeingCustomized.Num() == 1)
23 Объявляет — TWeakObjectPtr<UCryptoKeysSettings> Settings = Cast<UCryptoKeysSettings>(ObjectsBeingCustomized[0].Get());
25 Объявляет — IDetailCategoryBuilder& EncryptionCategory = DetailBuilder.EditCategory("Encryption");
27 Операция — EncryptionCategory.AddCustomRow(LOCTEXT("EncryptionKeyGenerator", "EncryptionKeyGenerator")) .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("GenerateEncryptionKey", "Generate New Encryption Key")) .ToolTipText(LOCTEXT("GenerateEncryptionKey_Tooltip", "Generates a new encryption key")) .OnClicked_Lambda([this, Settings]() { if (Settings.IsValid() && CryptoKeysHelpers::GenerateEncryptionKey(Settings->EncryptionKey)) { Settings->TryUpdateDefaultConfigFile(); } else { // toast? } return(FReply::Handled()); }) ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ClearEncryptionKey", "Clear Encryption Key")) .ToolTipText(LOCTEXT("ClearEncryptionKey_Tooltip", "Clears the current encryption key")) .OnClicked_Lambda([this, Settings]() { Settings->EncryptionKey = TEXT(""); Settings->TryUpdateDefaultConfigFile(); return(FReply::Handled()); }) ] ]
68 Объявляет — IDetailCategoryBuilder& SigningCategory = DetailBuilder.EditCategory("Signing");
70 Операция — SigningCategory.AddCustomRow(LOCTEXT("SigningKeyGenerator", "SigningKeyGenerator")) .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("GenerateSigningKey", "Generate New Signing Keys")) .ToolTipText(LOCTEXT("GenerateSigningKey_Tooltip", "Generates a new signing key")) .OnClicked_Lambda([this, Settings]() { if (Settings.IsValid() && CryptoKeysHelpers::GenerateSigningKey(Settings->SigningPublicExponent, Settings->SigningPrivateExponent, Settings->SigningModulus)) { Settings->TryUpdateDefaultConfigFile(); } else { // toast? } return(FReply::Handled()); }) ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ClearSigningKey", "Clear Signing Key")) .ToolTipText(LOCTEXT("ClearSigningKey_Tooltip", "Clears the current signing key")) .OnClicked_Lambda([this, Settings]() { Settings->SigningModulus = TEXT(""); Settings->SigningPublicExponent = TEXT(""); Settings->SigningPrivateExponent = TEXT(""); Settings->TryUpdateDefaultConfigFile(); return(FReply::Handled()); }) ] ]
```

<a id="sym-167889"></a>

## FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330102

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.cpp, строка 39 · function

```
FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330102()
```

Лямбда AST · строки 39–50

```
38 Захват лямбды — [this, Settings]
40 Если (Settings.IsValid() && CryptoKeysHelpers::GenerateEncryptionKey(Settings->EncryptionKey))
42   Вызывает Settings->TryUpdateDefaultConfigFile()
44 Иначе
49 Возвращает (FReply::Handled())
```

<a id="sym-167890"></a>

## FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330202

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.cpp, строка 60 · function

```
FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330202()
```

Лямбда AST · строки 60–64

```
59 Захват лямбды — [this, Settings]
61 Записывает в Settings->EncryptionKey значение TEXT("")
62 Вызывает Settings->TryUpdateDefaultConfigFile()
63 Возвращает (FReply::Handled())
```

<a id="sym-167891"></a>

## FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330302

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.cpp, строка 82 · function

```
FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330302()
```

Лямбда AST · строки 82–92

```
81 Захват лямбды — [this, Settings]
83 Если (Settings.IsValid() && CryptoKeysHelpers::GenerateSigningKey(Settings->SigningPublicExponent, Settings->SigningPrivateExponent, Settings->SigningModulus))
85   Вызывает Settings->TryUpdateDefaultConfigFile()
87 Иначе
91 Возвращает (FReply::Handled())
```

<a id="sym-167892"></a>

## FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330402

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.cpp, строка 102 · function

```
FCryptoKeysSettingsDetails::CustomizeDetails::__anonc3e960330402()
```

Лямбда AST · строки 102–108

```
101 Захват лямбды — [this, Settings]
103 Записывает в Settings->SigningModulus значение TEXT("")
104 Записывает в Settings->SigningPublicExponent значение TEXT("")
105 Записывает в Settings->SigningPrivateExponent значение TEXT("")
106 Вызывает Settings->TryUpdateDefaultConfigFile()
107 Возвращает (FReply::Handled())
```

<a id="sym-167893"></a>

## FCryptoKeysSettingsDetails::MakeInstance

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.h, строка 11 · prototype

```
TSharedRef<IDetailCustomization> FCryptoKeysSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0168.md#sym-167887)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-167894"></a>

## FCryptoKeysSettingsDetails::CustomizeDetails

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Private/CryptoKeysSettingsDetails.h, строка 14 · prototype

```
void FCryptoKeysSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0168.md#sym-167888)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-167895"></a>

## CryptoKeys::GenerateEncryptionKey

Plugins/Editor/CryptoKeys/Source/CryptoKeys/Public/CryptoKeys.h, строка 11 · prototype

```
void CryptoKeys::GenerateEncryptionKey(FString & OutBase64Key)
```

[Разбор связанной реализации](symbols-0168.md#sym-167873)

<a id="sym-167896"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/Private/CryptoKeysOpenSSL.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCryptoKeys,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-167897"></a>

## CryptoKeysOpenSSL::GenerateNewEncryptionKey

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/Private/CryptoKeysOpenSSL.cpp, строка 29 · function

```
bool CryptoKeysOpenSSL::GenerateNewEncryptionKey(TArray<uint8> & OutKey)
```

AST · строки 29–39

```
31 Вызывает OutKey.Empty(32)
32 Вызывает OutKey.AddUninitialized(32)
33 Объявляет — bool bResult = !!RAND_bytes(&OutKey[0], 32);
34 Если (!bResult)
36   Вызывает OutKey.Empty()
38 Возвращает bResult
```

<a id="sym-167898"></a>

## CryptoKeysOpenSSL::BigNumToArray

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/Private/CryptoKeysOpenSSL.cpp, строка 41 · function

```
void CryptoKeysOpenSSL::BigNumToArray(const BIGNUM * InNum,TArray<uint8> & OutBytes,int32 InKeySize)
```

AST · строки 41–49

```
43 Объявляет — int32 NumBytes = BN_num_bytes(InNum);
44 Вызывает check(NumBytes <= InKeySize)
45 Вызывает OutBytes.SetNumZeroed(NumBytes)
47 Вызывает BN_bn2bin(InNum, OutBytes.GetData())
48 Вызывает Algo::Reverse(OutBytes)
```

<a id="sym-167899"></a>

## CryptoKeysOpenSSL::GenerateNewSigningKey

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/Private/CryptoKeysOpenSSL.cpp, строка 51 · function

```
bool CryptoKeysOpenSSL::GenerateNewSigningKey(TArray<uint8> & OutPublicExponent,TArray<uint8> & OutPrivateExponent,TArray<uint8> & OutModulus,int32 InNumKeyBits)
```

AST · строки 51–78

```
53 Объявляет — int32 KeySize = InNumKeyBits;
54 Объявляет — int32 KeySizeInBytes = InNumKeyBits / 8;
56 Объявляет — RSA* RSAKey = RSA_new();
57 Объявляет — BIGNUM* E = BN_new();
58 Вызывает BN_set_word(E, RSA_F4)
59 Вызывает RSA_generate_key_ex(RSAKey, KeySize, E, nullptr)
61 Ветка препроцессора — #if USE_LEGACY_OPENSSL
62   Объявляет — const BIGNUM* PublicModulus = RSAKey->n;
63   Объявляет — const BIGNUM* PublicExponent = RSAKey->e;
64   Объявляет — const BIGNUM* PrivateExponent = RSAKey->d;
65   Ветка препроцессора — #else
66     Объявляет — const BIGNUM* PublicModulus = RSA_get0_n(RSAKey);
67     Объявляет — const BIGNUM* PublicExponent = RSA_get0_e(RSAKey);
68     Объявляет — const BIGNUM* PrivateExponent = RSA_get0_d(RSAKey);
71 Вызывает BigNumToArray(PublicModulus, OutModulus, KeySizeInBytes)
72 Вызывает BigNumToArray(PublicExponent, OutPublicExponent, KeySizeInBytes)
73 Вызывает BigNumToArray(PrivateExponent, OutPrivateExponent, KeySizeInBytes)
75 Вызывает RSA_free(RSAKey)
77 Возвращает true
```

<a id="sym-167900"></a>

## CryptoKeysOpenSSL::GenerateNewEncryptionKey

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/Public/CryptoKeysOpenSSL.h, строка 8 · prototype

```
bool CryptoKeysOpenSSL::GenerateNewEncryptionKey(TArray<uint8> & OutKey)
```

[Разбор связанной реализации](symbols-0168.md#sym-167897)

<a id="sym-167901"></a>

## CryptoKeysOpenSSL::GenerateNewSigningKey

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/Public/CryptoKeysOpenSSL.h, строка 9 · prototype

```
bool CryptoKeysOpenSSL::GenerateNewSigningKey(TArray<uint8> & OutPublicExponent,TArray<uint8> & OutPrivateExponent,TArray<uint8> & OutModulus,int32 InNumKeyBits=2048)
```

[Разбор связанной реализации](symbols-0168.md#sym-167899)

<a id="sym-167902"></a>

## FCurveEditorToolCommands::RegisterCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolCommands.cpp, строка 7 · function

```
void FCurveEditorToolCommands::RegisterCommands()
```

AST · строки 7–22

```
10 Вызывает UI_COMMAND(SetFocusPlaybackTime, "Focus Playback Time", "Focuses the Curve Editor on the current Playback Time without changing zoom level.", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(SetFocusPlaybackRange, "Focus Playback Range", "Focuses the Curve Editor on the current Playback Range with zoom based on visible curves.", EUserInterfaceActionType::Button, FInputChord(EKeys::A))
12 Вызывает UI_COMMAND(SetFocusSelectionRange, "Focus Selection Range", "Focuses the Curve Editor on the current Selection Range with zoom based on visible curves.", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(SetKeysInSelectionRange, "Select Keys in Selection Range", "Selects all keys within the current Selection Range (or Playback Range if no selection range is set).", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ActivateTransformTool, "Transform", "The Transform tool allows translation, scale and rotation of selected keys.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control, EKeys::T))
19 Вызывает UI_COMMAND(ActivateRetimeTool, "Retime", "The Retime tool allows you to define a one dimensional lattice to non-uniformly rescale key times.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control, EKeys::E))
20 Вызывает UI_COMMAND(ActivateMultiScaleTool, "Multi Scale", "The Multi Select tool allows fast scaling of multiple curves from unique pivots.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control, EKeys::M))
21 Вызывает UI_COMMAND(ActivateLatticeTool, "Lattice", "The Lattice tool allows fast editing of keys using a grid.", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Control, EKeys::L))
```

<a id="sym-167903"></a>

## FCurveEditorToolCommands::FCurveEditorToolCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolCommands.h, строка 14 · function

```
FCurveEditorToolCommands::FCurveEditorToolCommands()
```

AST · строки 14–23

```
15 Инициализирует — : TCommands<FCurveEditorToolCommands> ( TEXT("CurveEditorTools"), NSLOCTEXT("Contexts", "CurveEditorTools", "Curve Editor Tools"), NAME_None, FAppStyle::GetAppStyleSetName() )
22 Пустое тело функции.
```

<a id="sym-167904"></a>

## FCurveEditorToolCommands::RegisterCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolCommands.h, строка 35 · prototype

```
void FCurveEditorToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0168.md#sym-167902)

<a id="sym-167905"></a>

## FCurveEditorToolsModule::StartupModule

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 21 · prototype

```
void FCurveEditorToolsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface
```

<a id="sym-167906"></a>

## FCurveEditorToolsModule::ShutdownModule

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 22 · prototype

```
void FCurveEditorToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0168.md#sym-167918)

<a id="sym-167907"></a>

## FCurveEditorToolsModule::CreateFocusExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 26 · prototype

```
TSharedRef<ICurveEditorExtension> FCurveEditorToolsModule::CreateFocusExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167919)

<a id="sym-167908"></a>

## FCurveEditorToolsModule::CreateTweenExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 27 · prototype

```
TSharedRef<ICurveEditorExtension> FCurveEditorToolsModule::CreateTweenExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167920)

<a id="sym-167909"></a>

## FCurveEditorToolsModule::CreateTransformToolExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 28 · prototype

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateTransformToolExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167921)

<a id="sym-167910"></a>

## FCurveEditorToolsModule::CreateRetimeToolExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 29 · prototype

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateRetimeToolExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167922)

<a id="sym-167911"></a>

## FCurveEditorToolsModule::CreateMultiScaleToolExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 30 · prototype

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateMultiScaleToolExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167923)

<a id="sym-167912"></a>

## FCurveEditorToolsModule::CreateLatticeToolExtensions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 31 · prototype

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateLatticeToolExtensions(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167924)

<a id="sym-167913"></a>

## FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 34 · prototype

```
TSharedRef<FExtender> FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu(const TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0168.md#sym-167915)

<a id="sym-167914"></a>

## IMPLEMENT_MODULE

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 47 · function

```
IMPLEMENT_MODULE(FCurveEditorToolsModule,CurveEditorTools)
```

Границы Ctags · строки 47–68

```
51 Вызывает FCurveEditorToolCommands::Register()
53 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::Get().LoadModuleChecked<ICurveEditorModule>("CurveEditor");
56 Записывает в FocusExtensionsHandle значение CurveEditorModule.RegisterEditorExtension(FOnCreateCurveEditorExtension::CreateStatic(&FCurveEditorToolsModule::CreateFocusExtension))
57 Записывает в TweenExtensionHandle значение CurveEditorModule.RegisterEditorExtension(FOnCreateCurveEditorExtension::CreateStatic(&FCurveEditorToolsModule::CreateTweenExtension))
60 Записывает в TransformToolHandle значение CurveEditorModule.RegisterToolExtension(FOnCreateCurveEditorToolExtension::CreateStatic(&FCurveEditorToolsModule::CreateTransformToolExtension))
61 Записывает в RetimeToolHandle значение CurveEditorModule.RegisterToolExtension(FOnCreateCurveEditorToolExtension::CreateStatic(&FCurveEditorToolsModule::CreateRetimeToolExtension))
62 Записывает в MultiScaleToolHandle значение CurveEditorModule.RegisterToolExtension(FOnCreateCurveEditorToolExtension::CreateStatic(&FCurveEditorToolsModule::CreateMultiScaleToolExtension))
63 Записывает в LatticeToolHandle значение CurveEditorModule.RegisterToolExtension(FOnCreateCurveEditorToolExtension::CreateStatic(&FCurveEditorToolsModule::CreateLatticeToolExtensions))
65 Объявляет — auto ToolbarExtender = ICurveEditorModule::FCurveEditorMenuExtender::CreateRaw(this, &FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu);
66 Объявляет — auto& MenuExtenders = CurveEditorModule.GetAllToolBarMenuExtenders();
67 Вызывает MenuExtenders.Add(ToolbarExtender)
```

<a id="sym-167915"></a>

## FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 70 · function

```
TSharedRef<FExtender> FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 70–94

```
72 Операция — struct Local { static void FillToolbarTools(FMenuBuilder& ToolbarBuilder) { ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateTransformTool); ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateRetimeTool); ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateMultiScaleTool); ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateLatticeTool); } static void FillToolbarFraming(FMenuBuilder& ToolbarBuilder) { ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().SetFocusPlaybackTime); ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().SetFocusPlaybackRange); } }
89 Объявляет — const TSharedRef<FExtender> Extender = MakeShared<FExtender>();
90 Вызывает Extender->AddMenuExtension("Tools", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateStatic(&Local::FillToolbarTools))
91 Вызывает Extender->AddMenuExtension("Framing", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateStatic(&Local::FillToolbarFraming))
93 Возвращает Extender
```

<a id="sym-167916"></a>

## FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu::Local::FillToolbarTools

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 74 · function

```
void FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu::Local::FillToolbarTools(FMenuBuilder & ToolbarBuilder)
```

AST · строки 74–80

```
76 Вызывает ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateTransformTool)
77 Вызывает ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateRetimeTool)
78 Вызывает ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateMultiScaleTool)
79 Вызывает ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().ActivateLatticeTool)
```

<a id="sym-167917"></a>

## FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu::Local::FillToolbarFraming

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 82 · function

```
void FCurveEditorToolsModule::ExtendCurveEditorToolbarMenu::Local::FillToolbarFraming(FMenuBuilder & ToolbarBuilder)
```

AST · строки 82–86

```
84 Вызывает ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().SetFocusPlaybackTime)
85 Вызывает ToolbarBuilder.AddMenuEntry(FCurveEditorToolCommands::Get().SetFocusPlaybackRange)
```

<a id="sym-167918"></a>

## FCurveEditorToolsModule::ShutdownModule

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 95 · function

```
void FCurveEditorToolsModule::ShutdownModule()
```

AST · строки 95–110

```
97 Объявляет — ICurveEditorModule& CurveEditorModule = FModuleManager::Get().LoadModuleChecked<ICurveEditorModule>("CurveEditor");
100 Вызывает CurveEditorModule.UnregisterEditorExtension(FocusExtensionsHandle)
101 Вызывает CurveEditorModule.UnregisterEditorExtension(TweenExtensionHandle)
104 Вызывает CurveEditorModule.UnregisterToolExtension(TransformToolHandle)
105 Вызывает CurveEditorModule.UnregisterToolExtension(RetimeToolHandle)
106 Вызывает CurveEditorModule.UnregisterToolExtension(MultiScaleToolHandle)
107 Вызывает CurveEditorModule.UnregisterToolExtension(LatticeToolHandle)
109 Вызывает FCurveEditorToolCommands::Unregister()
```

<a id="sym-167919"></a>

## FCurveEditorToolsModule::CreateFocusExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 112 · function

```
TSharedRef<ICurveEditorExtension> FCurveEditorToolsModule::CreateFocusExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 112–115

```
114 Возвращает MakeShared<FCurveEditorFocusExtension>(InCurveEditor)
```

<a id="sym-167920"></a>

## FCurveEditorToolsModule::CreateTweenExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 117 · function

```
TSharedRef<ICurveEditorExtension> FCurveEditorToolsModule::CreateTweenExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 117–120

```
119 Возвращает MakeShared<UE::CurveEditorTools::FTweenEditorExtension>(InCurveEditor)
```

<a id="sym-167921"></a>

## FCurveEditorToolsModule::CreateTransformToolExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 122 · function

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateTransformToolExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 122–125

```
124 Возвращает MakeUnique<FCurveEditorTransformTool>(InCurveEditor)
```

<a id="sym-167922"></a>

## FCurveEditorToolsModule::CreateRetimeToolExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 127 · function

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateRetimeToolExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 127–130

```
129 Возвращает MakeUnique<UE::CurveEditorTools::FCurveEditorRetimeTool>(InCurveEditor)
```

<a id="sym-167923"></a>

## FCurveEditorToolsModule::CreateMultiScaleToolExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 132 · function

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateMultiScaleToolExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 132–135

```
134 Возвращает MakeUnique<FCurveEditorMultiScaleTool>(InCurveEditor)
```

<a id="sym-167924"></a>

## FCurveEditorToolsModule::CreateLatticeToolExtensions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/CurveEditorToolsModule.cpp, строка 137 · function

```
TUniquePtr<ICurveEditorToolExtension> FCurveEditorToolsModule::CreateLatticeToolExtensions(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 137–140

```
139 Возвращает MakeUnique<UE::CurveEditorTools::FCurveEditorLatticeTool>(InCurveEditor)
```

<a id="sym-167925"></a>

## FCurveEditorFocusExtension::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.cpp, строка 12 · function

```
void FCurveEditorFocusExtension::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

AST · строки 12–29

```
15 Объявляет — FCanExecuteAction CanFocus = FCanExecuteAction::CreateSP(this, &FCurveEditorFocusExtension::CanUseFocusExtensions);
16 Объявляет — FExecuteAction FocusPlaybackTime = FExecuteAction::CreateSP(this, &FCurveEditorFocusExtension::FocusPlaybackTime);
17 Объявляет — FExecuteAction FocusPlaybackRange = FExecuteAction::CreateSP(this, &FCurveEditorFocusExtension::FocusPlaybackRange);
18 Объявляет — FExecuteAction FocusSelectionRange = FExecuteAction::CreateSP(this, &FCurveEditorFocusExtension::FocusSelectionRange);
20 Вызывает CommandBindings->MapAction(FCurveEditorToolCommands::Get().SetFocusPlaybackTime, FocusPlaybackTime, CanFocus)
21 Вызывает CommandBindings->MapAction(FCurveEditorToolCommands::Get().SetFocusPlaybackRange, FocusPlaybackRange, CanFocus)
22 Вызывает CommandBindings->MapAction(FCurveEditorToolCommands::Get().SetFocusSelectionRange, FocusSelectionRange, CanFocus)
24 Объявляет — FExecuteAction SelectKeysInSelectionRangeAction = FExecuteAction::CreateSP( this, &FCurveEditorFocusExtension::SelectKeysInSelectionRange);
26 Вызывает CommandBindings->MapAction( FCurveEditorToolCommands::Get().SetKeysInSelectionRange, SelectKeysInSelectionRangeAction, CanFocus)
```

<a id="sym-167926"></a>

## FCurveEditorFocusExtension::FocusPlaybackRange

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.cpp, строка 31 · function

```
void FCurveEditorFocusExtension::FocusPlaybackRange()
```

AST · строки 31–62

```
35 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
36 Если (CurveEditor)
38   Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
39   Если (TimeSliderController)
41     Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderController->GetPlayRange();
45     Вызывает CurveEditor->ZoomToFit(EAxisList::Type::Y)
48     Объявляет — FFrameNumber InFrame = TimeSliderController->GetPlayRange().GetLowerBoundValue();
49     Объявляет — FFrameNumber OutFrame = TimeSliderController->GetPlayRange().GetUpperBoundValue();
51     Объявляет — double InTime = InFrame / TimeSliderController->GetTickResolution();
52     Объявляет — double OutTime = OutFrame / TimeSliderController->GetTickResolution();
55     Объявляет — double Padding = (OutTime - InTime) * 0.05;
56     Обновляет InTime операцией -= с Padding
57     Обновляет OutTime операцией += с Padding
59     Вызывает CurveEditor->GetBounds().SetInputBounds(InTime, OutTime)
```

<a id="sym-167927"></a>

## FCurveEditorFocusExtension::FocusSelectionRange

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.cpp, строка 64 · function

```
void FCurveEditorFocusExtension::FocusSelectionRange()
```

AST · строки 64–92

```
66 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
67 Если (CurveEditor)
69   Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
70   Если (TimeSliderController)
72     Объявляет — TRange<FFrameNumber> Range = TimeSliderController->GetSelectionRange();
73     Если (Range.IsEmpty())
75       Записывает в Range значение TimeSliderController->GetPlayRange()
78     Вызывает CurveEditor->ZoomToFit(EAxisList::Type::Y)
80     Объявляет — FFrameNumber InFrame = Range.GetLowerBoundValue();
81     Объявляет — FFrameNumber OutFrame = Range.GetUpperBoundValue();
82     Объявляет — double InTime = InFrame / TimeSliderController->GetTickResolution();
83     Объявляет — double OutTime = OutFrame / TimeSliderController->GetTickResolution();
85     Объявляет — double Padding = (OutTime - InTime) * 0.05;
86     Обновляет InTime операцией -= с Padding
87     Обновляет OutTime операцией += с Padding
89     Вызывает CurveEditor->GetBounds().SetInputBounds(InTime, OutTime)
```

<a id="sym-167928"></a>

## FCurveEditorFocusExtension::FocusPlaybackTime

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.cpp, строка 94 · function

```
void FCurveEditorFocusExtension::FocusPlaybackTime()
```

AST · строки 94–138

```
98 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
99 Если (CurveEditor)
101   Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
102   Если (TimeSliderController)
104     Объявляет — double InTime, OutTime;
105     Вызывает CurveEditor->GetBounds().GetInputBounds(InTime, OutTime)
108     Объявляет — double ViewRange = OutTime - InTime;
110     Объявляет — const FFrameTime ScrubFrameTime = TimeSliderController->GetScrubPosition();
113     Объявляет — FAnimatedRange ClampRange = TimeSliderController->GetClampRange();
116     Объявляет — double PlaybackPosition = ScrubFrameTime / TimeSliderController->GetTickResolution();
117     Записывает в InTime значение PlaybackPosition - (ViewRange / 2.0)
120     Если (InTime < ClampRange.GetLowerBoundValue())
122       Записывает в InTime значение ClampRange.GetLowerBoundValue()
123       Записывает в OutTime значение InTime + ViewRange
125     Иначе
127       Записывает в OutTime значение PlaybackPosition + (ViewRange / 2.0)
128       Если (OutTime > ClampRange.GetUpperBoundValue())
130         Записывает в OutTime значение ClampRange.GetUpperBoundValue()
131         Записывает в InTime значение OutTime - ViewRange
135     Вызывает CurveEditor->GetBounds().SetInputBounds(InTime, OutTime)
```

<a id="sym-167929"></a>

## FCurveEditorFocusExtension::SelectKeysInSelectionRange

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.cpp, строка 140 · function

```
void FCurveEditorFocusExtension::SelectKeysInSelectionRange()
```

AST · строки 140–197

```
142 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
143 Если (!CurveEditor)
145   Завершает вызов без значения
148 Объявляет — TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
150 Если (!TimeSliderController)
152   Завершает вызов без значения
156 Объявляет — TRange<FFrameNumber> FrameRange = TimeSliderController->GetSelectionRange();
157 Если (FrameRange.IsEmpty())
159   Записывает в FrameRange значение TimeSliderController->GetPlayRange()
161 Если (FrameRange.IsEmpty())
163   Завершает вызов без значения
166 Объявляет — FFrameRate TickResolution = TimeSliderController->GetTickResolution();
167 Объявляет — double InTime = FrameRange.GetLowerBoundValue() / TickResolution;
168 Объявляет — double OutTime = FrameRange.GetUpperBoundValue() / TickResolution;
171 Объявляет — TMap<FCurveModelID, TArray<FKeyHandle>> KeysPerCurve;
172 Перебор — for (FCurveModelID ID : CurveEditor->GetEditedCurves())
174   Если (FCurveModel* Curve = CurveEditor->FindCurve(ID))
176     Объявляет — TArray<FKeyHandle> KeyHandles;
177     Вызывает Curve->GetKeys(InTime, OutTime, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), KeyHandles)
180     Если (KeyHandles.Num() > 0)
182       Вызывает KeysPerCurve.Add(ID, MoveTemp(KeyHandles))
188 Если (KeysPerCurve.Num() > 0)
190   Объявляет — FCurveEditorSelection& Selection = CurveEditor->GetSelection();
191   Вызывает Selection.Clear()
192   Перебор — for (auto& Pair : KeysPerCurve)
194     Вызывает Selection.Add(Pair.Key, ECurvePointType::Key, Pair.Value)
```

<a id="sym-167930"></a>

## FCurveEditorFocusExtension::CanUseFocusExtensions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.cpp, строка 199 · function

```
bool FCurveEditorFocusExtension::CanUseFocusExtensions() const
```

AST · строки 199–208

```
201 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
202 Если (CurveEditor)
204   Возвращает CurveEditor->GetTimeSliderController().IsValid()
207 Возвращает false
```

<a id="sym-167931"></a>

## FCurveEditorFocusExtension::FCurveEditorFocusExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 12 · function

```
FCurveEditorFocusExtension::FCurveEditorFocusExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 12–15

```
13 Инициализирует — : WeakCurveEditor(InCurveEditor)
14 Пустое тело функции.
```

<a id="sym-167932"></a>

## FCurveEditorFocusExtension::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 18 · prototype

```
void FCurveEditorFocusExtension::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

[Разбор связанной реализации](symbols-0168.md#sym-167925)

Комментарий исходника

```
ICurveEditorExtension Interface
```

<a id="sym-167933"></a>

## FCurveEditorFocusExtension::FocusPlaybackRange

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 23 · prototype

```
void FCurveEditorFocusExtension::FocusPlaybackRange()
```

[Разбор связанной реализации](symbols-0168.md#sym-167926)

Комментарий исходника

```
Focuses the curve editor around the current Playback Range of the linked Time Controller.
```

<a id="sym-167934"></a>

## FCurveEditorFocusExtension::FocusSelectionRange

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 25 · prototype

```
void FCurveEditorFocusExtension::FocusSelectionRange()
```

[Разбор связанной реализации](symbols-0168.md#sym-167927)

Комментарий исходника

```
Focuses the curve editor around the current Selection Range of the linked Time Controller (falls back to Playback Range if empty).
```

<a id="sym-167935"></a>

## FCurveEditorFocusExtension::SelectKeysInSelectionRange

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 27 · prototype

```
void FCurveEditorFocusExtension::SelectKeysInSelectionRange()
```

[Разбор связанной реализации](symbols-0168.md#sym-167929)

Комментарий исходника

```
Selects all keys within the current Selection Range (or Playback Range if no selection range is set).
```

<a id="sym-167936"></a>

## FCurveEditorFocusExtension::FocusPlaybackTime

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 29 · prototype

```
void FCurveEditorFocusExtension::FocusPlaybackTime()
```

[Разбор связанной реализации](symbols-0168.md#sym-167928)

Комментарий исходника

```
Focuses the curve editor around the current Playback Time of the linked Time Controller without changing zoom level.
```

<a id="sym-167937"></a>

## FCurveEditorFocusExtension::CanUseFocusExtensions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/CurveEditorFocusExtension.h, строка 32 · prototype

```
bool FCurveEditorFocusExtension::CanUseFocusExtensions() const
```

[Разбор связанной реализации](symbols-0168.md#sym-167930)

Комментарий исходника

```
Checks to see if the Curve Editor has a valid Time Controller to use these focus extensions on.
```

<a id="sym-167938"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::TContextAwareTweeningModel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 28 · prototype

```
UE::CurveEditorTools::TContextAwareTweeningModel::TContextAwareTweeningModel(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167944)

<a id="sym-167939"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::SetScaleMode

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 31 · prototype

```
void UE::CurveEditorTools::TContextAwareTweeningModel::SetScaleMode(TweeningUtilsEditor::ETweenScaleMode InMode)
```

[Разбор связанной реализации](symbols-0168.md#sym-167945)

Комментарий исходника

```
~ Begin FTweenModel Interface
```

<a id="sym-167940"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::StartBlendOperation

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 32 · prototype

```
void UE::CurveEditorTools::TContextAwareTweeningModel::StartBlendOperation()
```

[Разбор связанной реализации](symbols-0168.md#sym-167946)

<a id="sym-167941"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::StopBlendOperation

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 33 · prototype

```
void UE::CurveEditorTools::TContextAwareTweeningModel::StopBlendOperation()
```

[Разбор связанной реализации](symbols-0168.md#sym-167948)

<a id="sym-167942"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::BlendValues

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 34 · prototype

```
void UE::CurveEditorTools::TContextAwareTweeningModel::BlendValues(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0168.md#sym-167950)

<a id="sym-167943"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::AccessCurrentModel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 48 · prototype

```
requires std::is_invocable_v<TCallback,TweeningUtilsEditor::FTweenModel &> void UE::CurveEditorTools::TContextAwareTweeningModel::AccessCurrentModel(TCallback && InCallback)
```

[Разбор связанной реализации](symbols-0168.md#sym-167952)

<a id="sym-167944"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::TContextAwareTweeningModel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 56 · function

```
UE::CurveEditorTools::TContextAwareTweeningModel::TContextAwareTweeningModel(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

AST · строки 56–60

```
57 Инициализирует — : CurveEditor(InWeakCurveEditor) , SelectionBasedModel(InWeakCurveEditor) , NoKeySelectionModel(MakeShared<TKeyInsertingTweenModel<BlendFunction>>(InWeakCurveEditor))
60 Пустое тело функции.
```

<a id="sym-167945"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::SetScaleMode

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 63 · function

```
void UE::CurveEditorTools::TContextAwareTweeningModel::SetScaleMode(TweeningUtilsEditor::ETweenScaleMode InMode)
```

AST · строки 63–71

```
65 Вызывает Super::SetScaleMode(InMode)
66 Вызывает SelectionBasedModel.SetScaleMode(InMode)
67 Если (NoKeySelectionModel)
69   Вызывает NoKeySelectionModel->SetScaleMode(InMode)
```

<a id="sym-167946"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::StartBlendOperation

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 74 · function

```
void UE::CurveEditorTools::TContextAwareTweeningModel::StartBlendOperation()
```

AST · строки 74–80

```
76 Вызывает AccessCurrentModel([this](FTweenModel& Model) { Model.StartBlendOperation(); })
```

<a id="sym-167947"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::StartBlendOperation::__anonb6b5e71a0102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 77 · function

```
UE::CurveEditorTools::TContextAwareTweeningModel::StartBlendOperation::__anonb6b5e71a0102(FTweenModel& Model)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Вызывает Model.StartBlendOperation()
```

<a id="sym-167948"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::StopBlendOperation

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 83 · function

```
void UE::CurveEditorTools::TContextAwareTweeningModel::StopBlendOperation()
```

AST · строки 83–89

```
85 Вызывает AccessCurrentModel([](FTweenModel& Model) { Model.StopBlendOperation(); })
```

<a id="sym-167949"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::StopBlendOperation::__anonb6b5e71a0202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 86 · function

```
UE::CurveEditorTools::TContextAwareTweeningModel::StopBlendOperation::__anonb6b5e71a0202(FTweenModel& Model)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Вызывает Model.StopBlendOperation()
```

<a id="sym-167950"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::BlendValues

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 92 · function

```
void UE::CurveEditorTools::TContextAwareTweeningModel::BlendValues(float InNormalizedValue)
```

AST · строки 92–98

```
94 Вызывает AccessCurrentModel([InNormalizedValue](FTweenModel& Model) { Model.BlendValues(InNormalizedValue); })
```

<a id="sym-167951"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::BlendValues::__anonb6b5e71a0302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 95 · function

```
UE::CurveEditorTools::TContextAwareTweeningModel::BlendValues::__anonb6b5e71a0302(FTweenModel& Model)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [InNormalizedValue]
96 Вызывает Model.BlendValues(InNormalizedValue)
```

<a id="sym-167952"></a>

## UE::CurveEditorTools::TContextAwareTweeningModel::AccessCurrentModel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/ContextAwareTweeningModel.h, строка 102 · function

```
requires std::is_invocable_v<TCallback,TweeningUtilsEditor::FTweenModel &> void UE::CurveEditorTools::TContextAwareTweeningModel::AccessCurrentModel(TCallback && InCallback)
```

AST · строки 102–112

```
104 Если (SelectionBasedModel.HasAnythingToBlend())
106   Вызывает InCallback(SelectionBasedModel)
108 Иначе
108   Если (NoKeySelectionModel)
110     Вызывает InCallback(*NoKeySelectionModel.Get())
```

<a id="sym-167953"></a>

## UE::CurveEditorTools::TweenDetail::MakeTweenModels

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/CurveEditorTweenModels.cpp, строка 13 · function

```
TArray<TweeningUtilsEditor::FTweenModelUIEntry> UE::CurveEditorTools::TweenDetail::MakeTweenModels(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 13–47

```
15 Объявляет — using namespace TweeningUtilsEditor;
17 Объявляет — TArray<FTweenModelUIEntry> Result;
18 Объявляет — const auto AddCurveTweenable = [&InCurveEditor, &Result]<EBlendFunction TBlendFunction> { using FModel = TEditorTweenModel<TContextAwareTweeningModel<TBlendFunction>>; TUniquePtr<FModel> TweenModel = MakeUnique<FModel>( InCurveEditor, // TTransactionalTweenModelProxy InCurveEditor, // TTangentFlatteningTweenProxy InCurveEditor // FContextAwareTweeningModel ); Result.Emplace(MoveTemp(TweenModel), FTweenModelDisplayInfo(TBlendFunction)); };
28 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "You probably want to add the new tween function here.");
31 Вызывает AddCurveTweenable.template operator()<EBlendFunction::BlendNeighbor>()
32 Вызывает AddCurveTweenable.template operator()<EBlendFunction::PushPull>()
33 Вызывает AddCurveTweenable.template operator()<EBlendFunction::BlendEase>()
34 Вызывает AddCurveTweenable.template operator()<EBlendFunction::BlendRelative>()
35 Вызывает Result.Emplace( MakeUnique<TEditorTweenModel<FCurveTimeOffsetTweenModel>>( InCurveEditor, // TTransactionalTweenModelProxy InCurveEditor, // TTangentFlatteningTweenProxy InCurveEditor // FCurveTimeOffsetTweenModel ), FTweenModelDisplayInfo(EBlendFunction::TimeOffset) )
43 Вызывает AddCurveTweenable.template operator()<EBlendFunction::SmoothRough>()
44 Вызывает AddCurveTweenable.template operator()<EBlendFunction::ControlsToTween>()
46 Возвращает Result
```

<a id="sym-167954"></a>

## UE::CurveEditorTools::FCurveEditorTweenModels::FCurveEditorTweenModels

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/CurveEditorTweenModels.cpp, строка 50 · function

```
UE::CurveEditorTools::FCurveEditorTweenModels::FCurveEditorTweenModels(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 50–52

```
51 Инициализирует — : FTweenModelArray(TweenDetail::MakeTweenModels(InCurveEditor))
52 Пустое тело функции.
```

<a id="sym-167955"></a>

## UE::CurveEditorTools::FCurveEditorTweenModels::FCurveEditorTweenModels

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/CurveEditorTweenModels.h, строка 16 · prototype

```
UE::CurveEditorTools::FCurveEditorTweenModels::FCurveEditorTweenModels(const TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167954)

<a id="sym-167956"></a>

## UE::CurveEditorTools::TKeyInsertingTweenModel::TKeyInsertingTweenModel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/KeyInsertingTweenModel.h, строка 19 · function

```
UE::CurveEditorTools::TKeyInsertingTweenModel::TKeyInsertingTweenModel(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

AST · строки 19–19

```
19 Инициализирует — : Super(MoveTemp(InWeakCurveEditor))
19 Пустое тело функции.
```

<a id="sym-167957"></a>

## UE::CurveEditorTools::TKeyInsertingTweenModel::StartBlendOperation

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/KeyInsertingTweenModel.h, строка 22 · prototype

```
void UE::CurveEditorTools::TKeyInsertingTweenModel::StartBlendOperation()
```

[Разбор связанной реализации](symbols-0168.md#sym-167958)

Комментарий исходника

```
~ Begin FTweenModel
```

<a id="sym-167958"></a>

## UE::CurveEditorTools::TKeyInsertingTweenModel::StartBlendOperation

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/KeyInsertingTweenModel.h, строка 30 · function

```
void UE::CurveEditorTools::TKeyInsertingTweenModel::StartBlendOperation()
```

AST · строки 30–84

```
32 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = this->WeakCurveEditor.Pin();
33 Если (!ensure(CurveEditor))
35   Завершает вызов без значения
39 Объявляет — const TSharedPtr<ITimeSliderController> TimeSliderController = CurveEditor->GetTimeSliderController();
40 Если (!TimeSliderController)
42   Завершает вызов без значения
45 Объявляет — const double ScrubTime = TimeSliderController->GetTickResolution().AsSeconds(TimeSliderController->GetScrubPosition());
46 Перебор — for (const TTuple<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Pair : CurveEditor->GetTreeSelection())
48   Если (Pair.Value == ECurveEditorTreeSelectionState::None)
50     Переходит к следующей итерации — continue;
53   Объявляет — const FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(Pair.Key);
54   Перебор — for (const FCurveModelID& CurveModelID : TreeItem.GetCurves())
56     Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(CurveModelID);
57     Если (!CurveModel)
59       Завершает вызов без значения
62     Объявляет — double ValueAtScrubTime;
63     Если (!CurveModel->Evaluate(ScrubTime, ValueAtScrubTime))
65       Переходит к следующей итерации — continue;
69     Объявляет — FKeyAttributes KeyAttributes;
70     Объявляет — const TPair<ERichCurveInterpMode, ERichCurveTangentMode> Modes = CurveModel->GetInterpolationMode(ScrubTime, RCIM_Cubic, RCTM_SmartAuto);
71     Вызывает KeyAttributes.SetInterpMode(Modes.Key)
72     Вызывает KeyAttributes.SetTangentMode(Modes.Value)
74     Объявляет — const TOptional<FKeyHandle> KeyHandle = CurveModel->AddKey({ ScrubTime, ValueAtScrubTime }, KeyAttributes);
75     Если (!KeyHandle)
77       Переходит к следующей итерации — continue;
81     Вызывает this->ContiguousKeySelection.Append(*CurveEditor, CurveModelID, { *KeyHandle })
```

<a id="sym-167959"></a>

## UE::CurveEditorTools::FTweenEditorExtension::FTweenEditorExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.cpp, строка 15 · function

```
UE::CurveEditorTools::FTweenEditorExtension::FTweenEditorExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 15–18

```
16 Инициализирует — : WeakCurveEditor(InCurveEditor) , TweenModelContainer(MakeShared<FCurveEditorTweenModels>(InCurveEditor))
18 Пустое тело функции.
```

<a id="sym-167960"></a>

## UE::CurveEditorTools::FTweenEditorExtension::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.cpp, строка 20 · function

```
void UE::CurveEditorTools::FTweenEditorExtension::BindCommands(TSharedRef<FUICommandList> InCommandList)
```

Передаёт управление InitControllers с аргументами InCommandList. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает InitControllers(InCommandList)
```

<a id="sym-167961"></a>

## UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.cpp, строка 25 · function

```
TSharedPtr<FExtender> UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 25–58

```
27 Объявляет — using namespace TweeningUtilsEditor;
28 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
30 Вызывает Extender->AddToolBarExtension("Adjustment", EExtensionHook::After, InCommandList, FToolBarExtensionDelegate::CreateLambda( [this, WeakCommandList = InCommandList.ToWeakPtr()](FToolBarBuilder& ToolbarBuilder) { const TSharedPtr<FUICommandList> CommandListPin = WeakCommandList.Pin(); if (ensure(CommandListPin) && InitControllers(CommandListPin.ToSharedRef())) { // Visually move the slider widget when the user uses the U+LMB button command to indirectly move the mouse TAttribute<TOptional<float>> OverrideSliderPosition = TAttribute<TOptional<float>>::CreateLambda([this]() { return TweenControllers->GetCurrentSliderPosition(); }); ToolbarBuilder.BeginStyleOverride(TEXT("CurveEditorTweenToolbar")); // Forces min sizes for combo button ToolbarBuilder.BeginSection("Tween"); TweenControllers->ToolbarController.AddToToolbar(ToolbarBuilder, { .OverrideSliderPositionAttr = MoveTemp(OverrideSliderPosition), .FunctionSelectResizeParams = CurveEditor::MakeResizeParams(TEXT("Tween.FunctionSelect")), .SliderResizeParams = CurveEditor::MakeResizeParams(TEXT("Tween.Slider")), .OvershootResizeParams = CurveEditor::MakeResizeParams(TEXT("Tween.Overshoot")) }); ToolbarBuilder.EndSection(); ToolbarBuilder.EndStyleOverride(); } }))
57 Возвращает Extender
```

<a id="sym-167962"></a>

## UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender::__anon5ece77b50102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.cpp, строка 32 · function

```
UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender::__anon5ece77b50102(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 32–55

```
31 Захват лямбды — [this, WeakCommandList = InCommandList.ToWeakPtr()]
33 Объявляет — const TSharedPtr<FUICommandList> CommandListPin = WeakCommandList.Pin();
34 Если (ensure(CommandListPin) && InitControllers(CommandListPin.ToSharedRef()))
37   Объявляет — TAttribute<TOptional<float>> OverrideSliderPosition = TAttribute<TOptional<float>>::CreateLambda([this]() { return TweenControllers->GetCurrentSliderPosition(); });
43   Вызывает ToolbarBuilder.BeginStyleOverride(TEXT("CurveEditorTweenToolbar"))
44   Вызывает ToolbarBuilder.BeginSection("Tween")
45   Вызывает TweenControllers->ToolbarController.AddToToolbar(ToolbarBuilder, { .OverrideSliderPositionAttr = MoveTemp(OverrideSliderPosition), .FunctionSelectResizeParams = CurveEditor::MakeResizeParams(TEXT("Tween.FunctionSelect")), .SliderResizeParams = CurveEditor::MakeResizeParams(TEXT("Tween.Slider")), .OvershootResizeParams = CurveEditor::MakeResizeParams(TEXT("Tween.Overshoot")) })
52   Вызывает ToolbarBuilder.EndSection()
53   Вызывает ToolbarBuilder.EndStyleOverride()
```

<a id="sym-167963"></a>

## UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender::__anon5ece77b50102::__anon5ece77b50202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.cpp, строка 39 · function

```
UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender::__anon5ece77b50102::__anon5ece77b50202()
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this]
40 Возвращает TweenControllers->GetCurrentSliderPosition()
```

<a id="sym-167964"></a>

## UE::CurveEditorTools::FTweenEditorExtension::InitControllers

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.cpp, строка 60 · function

```
bool UE::CurveEditorTools::FTweenEditorExtension::InitControllers(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 60–73

```
62 Если (TweenControllers)
64   Возвращает true
67 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin(); ensure(CurveEditorPin))
69   Вызывает TweenControllers.Emplace(InCommandList, TweenModelContainer, TEXT("CurveEditorTween"))
70   Возвращает true
72 Возвращает false
```

<a id="sym-167965"></a>

## UE::CurveEditorTools::FTweenEditorExtension::FTweenEditorExtension

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.h, строка 22 · prototype

```
UE::CurveEditorTools::FTweenEditorExtension::FTweenEditorExtension(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167959)

<a id="sym-167966"></a>

## UE::CurveEditorTools::FTweenEditorExtension::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.h, строка 25 · prototype

```
void UE::CurveEditorTools::FTweenEditorExtension::BindCommands(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0168.md#sym-167960)

Комментарий исходника

```
~ Begin ICurveEditorExtension Interface
```

<a id="sym-167967"></a>

## UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.h, строка 26 · prototype

```
TSharedPtr<FExtender> UE::CurveEditorTools::FTweenEditorExtension::MakeToolbarExtender(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0168.md#sym-167961)

<a id="sym-167968"></a>

## UE::CurveEditorTools::FTweenEditorExtension::InitControllers

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Extensions/Tweening/TweenEditorExtension.h, строка 41 · prototype

```
bool UE::CurveEditorTools::FTweenEditorExtension::InitControllers(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0168.md#sym-167964)

Комментарий исходника

```
Makes sure that ToolbarController is created.
```

<a id="sym-167969"></a>

## UCurveEditorFFTFilter::UCurveEditorFFTFilter

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Filters/CurveEditorFFTFilter.cpp, строка 9 · function

```
UCurveEditorFFTFilter::UCurveEditorFFTFilter()
```

AST · строки 9–15

```
11 Записывает в CutoffFrequency значение 0.8f
12 Записывает в Order значение 4
13 Записывает в Type значение ECurveEditorFFTFilterType::Lowpass
14 Записывает в Response значение ECurveEditorFFTFilterClass::Chebyshev
```

<a id="sym-167970"></a>

## UCurveEditorFFTFilter::ApplyFilter_Impl

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Filters/CurveEditorFFTFilter.cpp, строка 17 · function

```
void UCurveEditorFFTFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

AST · строки 17–180

```
19 Объявляет — const FFrameRate DisplayRate = InCurveEditor->GetTimeSliderController() ? InCurveEditor->GetTimeSliderController()->GetDisplayRate() : FFrameRate();
20 Объявляет — const FFrameRate TickResolution = InCurveEditor->GetTimeSliderController() ? InCurveEditor->GetTimeSliderController()->GetTickResolution() : FFrameRate();
27 Объявляет — UCurveEditorBakeFilter* BakeFilter = UCurveEditorBakeFilter::StaticClass()->GetDefaultObject<UCurveEditorBakeFilter>();
28 Вызывает BakeFilter->InitializeFilter(InCurveEditor)
31 Объявляет — FFrameNumber OriginalBakeInterval = BakeFilter->BakeInterval;
32 Объявляет — float OriginalBakeIntervalInSeconds = BakeFilter->BakeIntervalInSeconds;
34 Объявляет — TArray<FKeyHandle> OriginalKeyHandles;
35 Объявляет — TArray<FKeyPosition> SelectedKeyPositions;
37 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : InKeysToOperateOn)
39   Объявляет — FCurveModel* CurveModel = InCurveEditor->FindCurve(Pair.Key);
40   Вызывает check(CurveModel)
42   Вызывает OriginalKeyHandles.Reset(Pair.Value.Num())
43   Вызывает OriginalKeyHandles.Append(Pair.Value.AsArray().GetData(), Pair.Value.Num())
46   Вызывает SelectedKeyPositions.SetNumUninitialized(OriginalKeyHandles.Num())
47   Вызывает CurveModel->GetKeyPositions(OriginalKeyHandles, SelectedKeyPositions)
50   Объявляет — double MinKey = TNumericLimits<double>::Max(), MaxKey = TNumericLimits<double>::Lowest();
51   Перебор — for (FKeyPosition Key : SelectedKeyPositions)
53     Записывает в MinKey значение FMath::Min(Key.InputValue, MinKey)
54     Записывает в MaxKey значение FMath::Max(Key.InputValue, MaxKey)
58   Вызывает OriginalKeyHandles.Reset()
59   Вызывает CurveModel->GetKeys(MinKey, MaxKey, TNumericLimits<double>::Lowest(), TNumericLimits<double>::Max(), OriginalKeyHandles)
62   Если (OriginalKeyHandles.Num() < 3)
64     Переходит к следующей итерации — continue;
68   Объявляет — double IntervalAsSeconds = (MaxKey - MinKey) / (2 * OriginalKeyHandles.Num());
69   Записывает в BakeFilter->BakeIntervalInSeconds значение IntervalAsSeconds
70   Записывает в BakeFilter->BakeInterval значение (IntervalAsSeconds * TickResolution).FloorToFrame()
73   Объявляет — TArray<FKeyPosition> OriginalKeyPositions;
74   Объявляет — TArray<FKeyAttributes> OriginalKeyAttributes;
75   Вызывает OriginalKeyPositions.SetNumUninitialized(OriginalKeyHandles.Num())
76   Вызывает OriginalKeyAttributes.SetNumUninitialized(OriginalKeyHandles.Num())
77   Вызывает CurveModel->GetKeyPositions(OriginalKeyHandles, OriginalKeyPositions)
78   Вызывает CurveModel->GetKeyAttributes(OriginalKeyHandles, OriginalKeyAttributes)
81   Объявляет — TArray<FKeyHandle> BakedKeyHandles;
82   Вызывает BakeFilter->ApplyFilter(InCurveEditor, Pair.Key, MakeArrayView(OriginalKeyHandles.GetData(), OriginalKeyHandles.Num()), BakedKeyHandles)
84   Объявляет — TArray<FKeyPosition> BakedKeyPositions;
85   Вызывает BakedKeyPositions.SetNumUninitialized(BakedKeyHandles.Num())
86   Вызывает CurveModel->GetKeyPositions(BakedKeyHandles, BakedKeyPositions)
89   Объявляет — TArray<TPair < FKeyHandle, FKeyPosition>> KeyAndPosition;
90   Вызывает KeyAndPosition.SetNumUninitialized(BakedKeyHandles.Num())
91   Объявляет — int32 Index = 0;
92   Цикл — for (; Index < BakedKeyHandles.Num(); ++Index)
94     Записывает в KeyAndPosition[Index] значение TPair<FKeyHandle, FKeyPosition>(BakedKeyHandles[Index], BakedKeyPositions[Index])
97   Вызывает Algo::Sort(KeyAndPosition, [](const TPair < FKeyHandle, FKeyPosition> LHS, const TPair < FKeyHandle, FKeyPosition> RHS) { return LHS.Value.InputValue < RHS.Value.InputValue; })
102   Цикл — for (Index = 0; Index < KeyAndPosition.Num(); ++Index)
104     Записывает в BakedKeyHandles[Index] значение KeyAndPosition[Index].Key
105     Записывает в BakedKeyPositions[Index] значение KeyAndPosition[Index].Value
110   Объявляет — TArray<float> FFTSamples;
111   Вызывает FFTSamples.Reserve(BakedKeyPositions.Num())
113   Объявляет — double MinValue = TNumericLimits<double>::Max(), MaxValue = TNumericLimits<double>::Lowest();
114   Перебор — for (const FKeyPosition& Position : BakedKeyPositions)
117     Вызывает FFTSamples.Add((float)Position.OutputValue)
118     Записывает в MinValue значение FMath::Min(Position.OutputValue, MinValue)
119     Записывает в MaxValue значение FMath::Max(Position.OutputValue, MaxValue)
123   Объявляет — double ValueOffset = MinValue + ((MaxValue - MinValue) / 2.0);
124   Перебор — for (float& Sample : FFTSamples)
126     Обновляет Sample операцией -= с ValueOffset
130   Объявляет — Audio::FPassiveFilterParams Params;
131   Записывает в Params.Type значение (Type == ECurveEditorFFTFilterType::Highpass) ? Audio::FPassiveFilterParams::EType::Highpass : Audio::FPassiveFilterParams::EType::Lowpass
132   Записывает в Params.Class значение (Response == ECurveEditorFFTFilterClass::Butterworth) ? Audio::FPassiveFilterParams::EClass::Butterworth : Audio::FPassiveFilterParams::EClass::Chebyshev
133   Записывает в Params.NormalizedCutoffFrequency значение CutoffFrequency
134   Записывает в Params.Order значение Order
135   Записывает в Params.bScaleByOffset значение false
138   Вызывает Audio::Filter(FFTSamples, Params)
142   Цикл — for (int32 KeyHandleIndex = 0; KeyHandleIndex < BakedKeyHandles.Num(); KeyHandleIndex++)
144     Если (!FMath::IsNaN(FFTSamples[KeyHandleIndex]))
146       Записывает в BakedKeyPositions[KeyHandleIndex].OutputValue значение FFTSamples[KeyHandleIndex] + ValueOffset
151   Вызывает CurveModel->SetKeyPositions(BakedKeyHandles, BakedKeyPositions)
154   Перебор — for (FKeyPosition& KeyPosition : OriginalKeyPositions)
156     Объявляет — double Sample;
157     Вызывает CurveModel->Evaluate(KeyPosition.InputValue, Sample)
160     Записывает в KeyPosition.OutputValue значение Sample
164   Вызывает CurveModel->RemoveKeys(BakedKeyHandles, 0.0)
166   Объявляет — FKeyHandleSet& SelectedHandleSet = OutKeysToSelect.Add(Pair.Key);
167   Цикл — for(int32 KeyIndex = 0; KeyIndex < OriginalKeyPositions.Num(); KeyIndex++)
169     Объявляет — TOptional<FKeyHandle> Handle = CurveModel->AddKey(OriginalKeyPositions[KeyIndex], OriginalKeyAttributes[KeyIndex]);
170     Если (Handle.IsSet())
172       Вызывает SelectedHandleSet.Add(Handle.GetValue(), ECurvePointType::Key)
178 Записывает в BakeFilter->BakeInterval значение OriginalBakeInterval
179 Записывает в BakeFilter->BakeIntervalInSeconds значение OriginalBakeIntervalInSeconds
```

<a id="sym-167971"></a>

## UCurveEditorFFTFilter::ApplyFilter_Impl::__anon997b71b90102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Filters/CurveEditorFFTFilter.cpp, строка 98 · function

```
UCurveEditorFFTFilter::ApplyFilter_Impl::__anon997b71b90102(const TPair < FKeyHandle, FKeyPosition> LHS, const TPair < FKeyHandle, FKeyPosition> RHS)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает LHS.Value.InputValue < RHS.Value.InputValue
```

<a id="sym-167972"></a>

## UCurveEditorFFTFilter::ApplyFilter_Impl

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Filters/CurveEditorFFTFilter.h, строка 31 · prototype

```
void UCurveEditorFFTFilter::ApplyFilter_Impl(TSharedRef<FCurveEditor> InCurveEditor,const TMap<FCurveModelID,FKeyHandleSet> & InKeysToOperateOn,TMap<FCurveModelID,FKeyHandleSet> & OutKeysToSelect)
```

[Разбор связанной реализации](symbols-0168.md#sym-167970)

<a id="sym-167973"></a>

## UCurveEditorFFTFilter::UCurveEditorFFTFilter

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Filters/CurveEditorFFTFilter.h, строка 33 · prototype

```
UCurveEditorFFTFilter::UCurveEditorFFTFilter()
```

[Разбор связанной реализации](symbols-0168.md#sym-167969)

<a id="sym-167974"></a>

## UE::CurveEditorTools::FCurvePointSnapper::MakeSnapper

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.cpp, строка 12 · function

```
TOptional<FCurvePointSnapper> UE::CurveEditorTools::FCurvePointSnapper::MakeSnapper(FCurveEditor & InCurveEditor,const FCurveModelID & InCurveModelId)
```

AST · строки 12–26

```
14 Если (InCurveEditor.GetSelection().GetAll().IsEmpty())
16   Возвращает {}
19 Объявляет — const SCurveEditorView* View = InCurveEditor.FindFirstInteractiveView(InCurveModelId);
20 Если (!View)
22   Возвращает {}
25 Возвращает FCurvePointSnapper(View->GetCurveSpace(InCurveModelId), InCurveEditor.GetCurveSnapMetrics(InCurveModelId))
```

<a id="sym-167975"></a>

## UE::CurveEditorTools::FCurvePointSnapper::SnapPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.cpp, строка 28 · function

```
FVector2D UE::CurveEditorTools::FCurvePointSnapper::SnapPoint(const FVector2D & InCurveSpacePoint,EKeyMoveMode InDragMode) const
```

AST · строки 28–38

```
31 Возвращает FVector2D { // If moving only up & down, then it would be weird if the keys snapped in x direction. EnumHasAnyFlags(InDragMode, EKeyMoveMode::IgnoreX) ? InCurveSpacePoint.X : SnapMetrics.SnapInputSeconds(InCurveSpacePoint.X), // If moving only left & right, then it would be weird if the keys snapped in y direction. EnumHasAnyFlags(InDragMode, EKeyMoveMode::IgnoreY) ? InCurveSpacePoint.Y : SnapMetrics.SnapOutput(InCurveSpacePoint.Y) }
```

<a id="sym-167976"></a>

## UE::CurveEditorTools::FCurvePointSnapper::SnapKey

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.cpp, строка 40 · function

```
FKeyPosition UE::CurveEditorTools::FCurvePointSnapper::SnapKey(const FKeyPosition & InKeyPosition,EKeyMoveMode InDragMode) const
```

AST · строки 40–44

```
42 Объявляет — const FVector2D Point = SnapPoint({ InKeyPosition.InputValue, InKeyPosition.OutputValue }, InDragMode);
43 Возвращает { Point.X, Point.Y }
```

<a id="sym-167977"></a>

## UE::CurveEditorTools::FCurvePointSnapper::MakeSnapper

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.h, строка 22 · prototype

```
TOptional<FCurvePointSnapper> UE::CurveEditorTools::FCurvePointSnapper::MakeSnapper(FCurveEditor & InCurveEditor,const FCurveModelID & InCurveModelId)
```

[Разбор связанной реализации](symbols-0168.md#sym-167974)

Комментарий исходника

```
@return Unset if there's no curve view from which to get the FCurveEditorScreenSpace transform.
```

<a id="sym-167978"></a>

## UE::CurveEditorTools::FCurvePointSnapper::SnapPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.h, строка 25 · prototype

```
FVector2D UE::CurveEditorTools::FCurvePointSnapper::SnapPoint(const FVector2D & InCurveSpacePoint,EKeyMoveMode InDragMode=EKeyMoveMode::Unrestricted) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167975)

Комментарий исходника

```
Snaps the point as per the snapping settings
```

<a id="sym-167979"></a>

## UE::CurveEditorTools::FCurvePointSnapper::SnapKey

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.h, строка 28 · prototype

```
FKeyPosition UE::CurveEditorTools::FCurvePointSnapper::SnapKey(const FKeyPosition & InKeyPosition,EKeyMoveMode InDragMode=EKeyMoveMode::Unrestricted) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167976)

Комментарий исходника

```
Snaps the key as per the snapping settings
```

<a id="sym-167980"></a>

## UE::CurveEditorTools::FCurvePointSnapper::FCurvePointSnapper

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurvePointSnapper.h, строка 32 · function

```
UE::CurveEditorTools::FCurvePointSnapper::FCurvePointSnapper(const FCurveEditorScreenSpace & InCurveSpace,const FCurveSnapMetrics & InMetrics)
```

AST · строки 32–34

```
33 Инициализирует — : CurveSpace(InCurveSpace), SnapMetrics(InMetrics)
34 Пустое тело функции.
```

<a id="sym-167981"></a>

## UE::CurveEditorTools::FCurveViewRebuildListener::FCurveViewRebuildListener

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurveViewRebuildListener.cpp, строка 10 · function

```
UE::CurveEditorTools::FCurveViewRebuildListener::FCurveViewRebuildListener(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 10–18

```
11 Инициализирует — : WeakCurveEditor(InCurveEditor)
13 Объявляет — const TSharedPtr<SCurveEditorPanel> Panel = InCurveEditor->GetPanel();
14 Если (ensure(Panel))
16   Вызывает Panel->OnPostRebuildCurveViews().AddRaw(this, &FCurveViewRebuildListener::BroadcastOnCurveModified)
```

<a id="sym-167982"></a>

## UE::CurveEditorTools::FCurveViewRebuildListener::~FCurveViewRebuildListener

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurveViewRebuildListener.cpp, строка 20 · function

```
UE::CurveEditorTools::FCurveViewRebuildListener::~FCurveViewRebuildListener()
```

AST · строки 20–28

```
22 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
23 Объявляет — const TSharedPtr<SCurveEditorPanel> Panel = CurveEditorPin ? CurveEditorPin->GetPanel() : nullptr;
24 Если (Panel)
26   Вызывает Panel->OnPostRebuildCurveViews().RemoveAll(this)
```

<a id="sym-167983"></a>

## UE::CurveEditorTools::FCurveViewRebuildListener::FCurveViewRebuildListener

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurveViewRebuildListener.h, строка 22 · prototype

```
UE::CurveEditorTools::FCurveViewRebuildListener::FCurveViewRebuildListener(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-0168.md#sym-167981)

<a id="sym-167984"></a>

## UE::CurveEditorTools::FCurveViewRebuildListener::~FCurveViewRebuildListener

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurveViewRebuildListener.h, строка 23 · prototype

```
UE::CurveEditorTools::FCurveViewRebuildListener::~FCurveViewRebuildListener()
```

[Разбор связанной реализации](symbols-0168.md#sym-167982)

<a id="sym-167985"></a>

## UE::CurveEditorTools::FCurveViewRebuildListener::OnCurveViewRebuilt

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurveViewRebuildListener.h, строка 25 · function

```
FSimpleMulticastDelegate & UE::CurveEditorTools::FCurveViewRebuildListener::OnCurveViewRebuilt()
```

Границы Ctags · строки 25–25

```
25 Возвращает OnCurveModifiedDelegate
```

<a id="sym-167986"></a>

## UE::CurveEditorTools::FCurveViewRebuildListener::BroadcastOnCurveModified

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/CurveViewRebuildListener.h, строка 35 · function

```
void UE::CurveEditorTools::FCurveViewRebuildListener::BroadcastOnCurveModified() const
```

Передаёт управление OnCurveModifiedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает OnCurveModifiedDelegate.Broadcast()
```

<a id="sym-167987"></a>

## UE::CurveEditorTools::CrossProductSign

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.cpp, строка 9 · function

```
double UE::CurveEditorTools::CrossProductSign(const FVector2D & Point,const FVector2D & Vertex1,const FVector2D & Vertex2)
```

AST · строки 9–14

```
11 Объявляет — const FVector2D Vertex1ToPoint = Point - Vertex1;
12 Объявляет — const FVector2D Vertex1ToVertex2 = Vertex2 - Vertex1;
13 Возвращает FVector2D::CrossProduct(Vertex1ToPoint, Vertex1ToVertex2)
```

<a id="sym-167988"></a>

## UE::CurveEditorTools::IsPointInTriangle

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.cpp, строка 16 · function

```
bool UE::CurveEditorTools::IsPointInTriangle(const FVector2D & Point,const FVector2D & Vertex1,const FVector2D & Vertex2,const FVector2D & Vertex3)
```

AST · строки 16–29

```
21 Объявляет — const double Sign_1_2 = CrossProductSign(Point, Vertex1, Vertex2);
22 Объявляет — const double Sign_2_3 = CrossProductSign(Point, Vertex2, Vertex3);
23 Объявляет — const double Sign_3_1 = CrossProductSign(Point, Vertex3, Vertex1);
26 Объявляет — const bool bHasPositive = Sign_1_2 > 0.0 || Sign_2_3 > 0.0 || Sign_3_1 > 0.0;
27 Объявляет — const bool bHasNegative = Sign_1_2 < 0.0 || Sign_2_3 < 0.0 || Sign_3_1 < 0.0;
28 Возвращает !(bHasPositive && bHasNegative)
```

<a id="sym-167989"></a>

## UE::CurveEditorTools::InsetQuadBy

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.cpp, строка 31 · function

```
void UE::CurveEditorTools::InsetQuadBy(FVector2D & A,FVector2D & B,FVector2D & C,FVector2D & D,float InsetAmount)
```

AST · строки 31–50

```
34 Объявляет — const FVector2D AB = (B - A).GetSafeNormal();
35 Объявляет — const FVector2D BC = (C - B).GetSafeNormal();
36 Объявляет — const FVector2D CD = (D - C).GetSafeNormal();
37 Объявляет — const FVector2D DA = (A - D).GetSafeNormal();
40 Объявляет — const FVector2D InwardAB = FVector2D(-AB.Y, AB.X);
41 Объявляет — const FVector2D InwardBC = FVector2D(-BC.Y, BC.X);
42 Объявляет — const FVector2D InwardCD = FVector2D(-CD.Y, CD.X);
43 Объявляет — const FVector2D InwardDA = FVector2D(-DA.Y, DA.X);
46 Записывает в A значение A + -InsetAmount * (InwardDA + InwardAB).GetSafeNormal()
47 Записывает в B значение B + -InsetAmount * (InwardAB + InwardBC).GetSafeNormal()
48 Записывает в C значение C + -InsetAmount * (InwardBC + InwardCD).GetSafeNormal()
49 Записывает в D значение D + -InsetAmount * (InwardCD + InwardDA).GetSafeNormal()
```

<a id="sym-167990"></a>

## UE::CurveEditorTools::TransformRectBetweenSpaces

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.cpp, строка 52 · function

```
FTransform2d UE::CurveEditorTools::TransformRectBetweenSpaces(const FVector2D & InMinSource,const FVector2D & InMaxSource,const FVector2D & InMinTarget,const FVector2D & InMaxTarget)
```

AST · строки 52–66

```
57 Объявляет — const FVector2D DeltaLattice = InMaxSource - InMinSource;
58 Объявляет — const FVector2D DeltaCurveSpace = InMaxTarget - InMinTarget;
59 Объявляет — const FTransform2d ToCurveSpace = Concatenate( -InMinSource, // Translate absolute to origin FScale2d(FVector2D(1., 1.) / DeltaLattice), // Normalize to [0,1] range FScale2d(DeltaCurveSpace), // Rescale to curve space InMinTarget // Translate to curve space offset );
65 Возвращает ToCurveSpace
```

<a id="sym-167991"></a>

## UE::CurveEditorTools::TransformAbsoluteToCurveSpace

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.cpp, строка 68 · function

```
FVector2D UE::CurveEditorTools::TransformAbsoluteToCurveSpace(const FTransform2d & InAbsToCurveSpace,const FVector2D & InPoint)
```

AST · строки 68–77

```
70 Объявляет — double M00, M01, M10, M11;
71 Вызывает InAbsToCurveSpace.GetMatrix().GetMatrix(M00, M01, M10, M11)
73 Объявляет — FVector2D CurveSpacePosition = InPoint - InAbsToCurveSpace.GetTranslation();
74 Обновляет CurveSpacePosition.X операцией /= с M00
75 Обновляет CurveSpacePosition.Y операцией /= с M11
76 Возвращает CurveSpacePosition
```

<a id="sym-167992"></a>

## UE::CurveEditorTools::TransformCurveSpaceToAbsolute

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.cpp, строка 79 · function

```
FVector2D UE::CurveEditorTools::TransformCurveSpaceToAbsolute(const FTransform2d & InAbsToCurveSpace,const FVector2D & InPoint)
```

AST · строки 79–84

```
81 Объявляет — double M00, M01, M10, M11;
82 Вызывает InAbsToCurveSpace.GetMatrix().GetMatrix(M00, M01, M10, M11)
83 Возвращает FVector2D(M00, M11) * InPoint + InAbsToCurveSpace.GetTranslation()
```

<a id="sym-167993"></a>

## UE::CurveEditorTools::IsPointInTriangle

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.h, строка 11 · prototype

```
bool UE::CurveEditorTools::IsPointInTriangle(const FVector2D & Point,const FVector2D & Vertex1,const FVector2D & Vertex2,const FVector2D & Vertex3)
```

[Разбор связанной реализации](symbols-0168.md#sym-167988)

Комментарий исходника

```
@return Whether Point is in the triangle spanned by the input vertices.
```

<a id="sym-167994"></a>

## UE::CurveEditorTools::InsetQuadBy

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.h, строка 13 · prototype

```
void UE::CurveEditorTools::InsetQuadBy(FVector2D & A,FVector2D & B,FVector2D & C,FVector2D & D,float InsetAmount)
```

[Разбор связанной реализации](symbols-0168.md#sym-167989)

Комментарий исходника

```
@return Makes a smaller quad in the same shape but with the edges moved inside by InsetAmount.
```

<a id="sym-167995"></a>

## UE::CurveEditorTools::TransformRectBetweenSpaces

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.h, строка 23 · prototype

```
FTransform2d UE::CurveEditorTools::TransformRectBetweenSpaces(const FVector2D & InMinSource,const FVector2D & InMaxSource,const FVector2D & InMinTarget,const FVector2D & InMaxTarget)
```

[Разбор связанной реализации](symbols-0168.md#sym-167990)

Комментарий исходника

```
Computes the transform for transforming a rectangle from source space to another target space.

@param InMinSource The bottom left corner of the rectangle in absolute space
@param InMaxSource The top right corner of the rectangle in absolute space
@param InMinTarget The equivalent bottom left corner in curve space
@param InMaxTarget The equivalent top right corner in curve space
```

<a id="sym-167996"></a>

## UE::CurveEditorTools::TransformAbsoluteToCurveSpace

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.h, строка 38 · prototype

```
FVector2D UE::CurveEditorTools::TransformAbsoluteToCurveSpace(const FTransform2d & InAbsToCurveSpace,const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0168.md#sym-167991)

Комментарий исходника

```
Transforms a point from absolute key space to a SCurveEditorView's curve space.

Absolute key space are the literal FKeyPosition::InputValue and OutputValue.
Curve space are the axis values the SCurveEditorView displays the keys at (e.g. in Normalized the max value is displayed at curve space value 1.0).

@param InAbsToCurveSpace Result of SCurveEditorView::GetViewToCurveTransform
@param InPoint The point in absolute space to transform
@return The point in curve space
```

<a id="sym-167997"></a>

## UE::CurveEditorTools::TransformCurveSpaceToAbsolute

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Misc/VectorMathUtils.h, строка 49 · prototype

```
FVector2D UE::CurveEditorTools::TransformCurveSpaceToAbsolute(const FTransform2d & InAbsToCurveSpace,const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0168.md#sym-167992)

Комментарий исходника

```
Transforms a point from SCurveEditorView's curve space to absolute key space.

Absolute key space are the literal FKeyPosition::InputValue and OutputValue.
Curve space are the axis values the SCurveEditorView displays the keys at (e.g. in Normalized the max value is displayed at curve space value 1.0).

@param InAbsToCurveSpace Result of SCurveEditorView::GetViewToCurveTransform
@param InPoint The point in curve space to transform
@return The point in absolute space
```

<a id="sym-167998"></a>

## FCurveEditorMultiScaleWidget::GetAnchorFlagsForMousePosition

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 29 · function

```
EMultiScaleAnchorFlags FCurveEditorMultiScaleWidget::GetAnchorFlagsForMousePosition(const FGeometry & InWidgetGeometry,float InXDelta,float InYDelta,const FVector2D & InMouseScreenPosition) const
```

AST · строки 29–47

```
31 Объявляет — EMultiScaleAnchorFlags OutFlags = EMultiScaleAnchorFlags::None;
33 Объявляет — FGeometry XSliderGeometry, YSliderGeometry, XSidebarGeometry, YSidebarGeometry;
34 Вызывает GetXSliderGeometry(InWidgetGeometry, InXDelta, XSliderGeometry)
35 Вызывает GetYSliderGeometry(InWidgetGeometry, InYDelta, YSliderGeometry)
37 Если (XSliderGeometry.IsUnderLocation(InMouseScreenPosition))
39   Обновляет OutFlags операцией |= с EMultiScaleAnchorFlags::XSlider
41 Если (YSliderGeometry.IsUnderLocation(InMouseScreenPosition))
43   Обновляет OutFlags операцией |= с EMultiScaleAnchorFlags::YSlider
46 Возвращает OutFlags
```

<a id="sym-167999"></a>

## FCurveEditorMultiScaleWidget::GetXSidebarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 49 · function

```
void FCurveEditorMultiScaleWidget::GetXSidebarGeometry(const FGeometry & InWidgetGeometry,const FGeometry & InViewGeometry,bool bInSelected,FGeometry & OutSidebar) const
```

AST · строки 49–56

```
51 Объявляет — const float ViewExtent = InViewGeometry.GetLocalSize().X + 10.f;
52 Объявляет — const FVector2D SidebarSize = FVector2D(bInSelected ? ViewExtent : InWidgetGeometry.GetLocalSize().X, CurveEditorMultiScaleTool::SliderWidth + 2.f * CurveEditorMultiScaleTool::SliderPadding);
53 Объявляет — FVector2D SidebarOffset = FVector2D(bInSelected ? -Position.X - 5.f : (InWidgetGeometry.GetLocalSize().X * 0.5f) - (SidebarSize.X * 0.5f), InWidgetGeometry.GetLocalSize().Y + CurveEditorMultiScaleTool::SliderWidth - CurveEditorMultiScaleTool::SliderPadding);
55 Записывает в OutSidebar значение InWidgetGeometry.MakeChild(SidebarSize, FSlateLayoutTransform(SidebarOffset))
```

<a id="sym-168000"></a>

## FCurveEditorMultiScaleWidget::GetYSidebarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 58 · function

```
void FCurveEditorMultiScaleWidget::GetYSidebarGeometry(const FGeometry & InWidgetGeometry,const FGeometry & InViewGeometry,bool bInSelected,FGeometry & OutSidebar) const
```

AST · строки 58–65

```
60 Объявляет — const float ViewExtent = InViewGeometry.GetLocalSize().Y + 10.f;
61 Объявляет — const FVector2D SidebarSize = FVector2D(CurveEditorMultiScaleTool::SliderWidth + 2.f * CurveEditorMultiScaleTool::SliderPadding, bInSelected ? ViewExtent : InWidgetGeometry.GetLocalSize().Y);
62 Объявляет — const FVector2D SidebarOffset = FVector2D(InWidgetGeometry.GetLocalSize().X + CurveEditorMultiScaleTool::SliderWidth - CurveEditorMultiScaleTool::SliderPadding, bInSelected ? -Position.Y - 5.f : (InWidgetGeometry.GetLocalSize().Y * 0.5f) - (SidebarSize.Y * 0.5f));
64 Записывает в OutSidebar значение InWidgetGeometry.MakeChild(SidebarSize, FSlateLayoutTransform(SidebarOffset))
```

