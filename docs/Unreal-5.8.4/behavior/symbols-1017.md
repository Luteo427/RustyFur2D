# Записи 1016001–1017000

[По модулям](README.md) · [Предыдущий том](symbols-1016.md) · [Следующий том](symbols-1018.md)

<a id="sym-1016001"></a>

## FContentBrowserSingleton::DeleteCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1503 · function

```
void FContentBrowserSingleton::DeleteCustomTextFilterByLabel(const FText & FilterLabel)
```

AST · строки 1503–1514

```
1505 Если (!HasPrimaryContentBrowser())
1507   Вызывает ChooseNewPrimaryBrowser()
1510 Если (PrimaryContentBrowser.IsValid())
1512   Вызывает PrimaryContentBrowser.Pin()->DeleteCustomTextFilterByLabel(FilterLabel)
```

<a id="sym-1016002"></a>

## FContentBrowserSingleton::ModifyCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1516 · function

```
void FContentBrowserSingleton::ModifyCustomTextFilterByLabel(const FCustomTextFilterData & NewFilterData,const FText & FilterLabel)
```

AST · строки 1516–1527

```
1518 Если (!HasPrimaryContentBrowser())
1520   Вызывает ChooseNewPrimaryBrowser()
1523 Если (PrimaryContentBrowser.IsValid())
1525   Вызывает PrimaryContentBrowser.Pin()->ModifyCustomTextFilterByLabel(NewFilterData, FilterLabel)
```

<a id="sym-1016003"></a>

## FContentBrowserSingleton::IsAssetViewDoneFiltering

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1534 · function

```
bool FContentBrowserSingleton::IsAssetViewDoneFiltering()
```

AST · строки 1534–1549

```
1536 Объявляет — bool isDoneFiltering = false;
1538 Если (!HasPrimaryContentBrowser())
1540   Вызывает ChooseNewPrimaryBrowser()
1543 Если (PrimaryContentBrowser.IsValid())
1545   Записывает в isDoneFiltering значение PrimaryContentBrowser.Pin()->IsAssetViewDoneFiltering()
1548 Возвращает isDoneFiltering
```

<a id="sym-1016004"></a>

## FContentBrowserSingleton::SetSearchText

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1556 · function

```
void FContentBrowserSingleton::SetSearchText(const FText & NewText)
```

AST · строки 1556–1571

```
1558 Если (!HasPrimaryContentBrowser())
1560   Вызывает ChooseNewPrimaryBrowser()
1563 Если (PrimaryContentBrowser.IsValid())
1565   Если (TSharedPtr<SContentBrowser> PrimaryContentBrowserPinned = PrimaryContentBrowser.Pin())
1567     Вызывает PrimaryContentBrowserPinned->SetSearchText(NewText)
1568     Вызывает PrimaryContentBrowserPinned->OnSearchBoxCommitted(NewText, ETextCommit::Type::Default)
```

<a id="sym-1016005"></a>

## FContentBrowserSingleton::ToggleFolderFavorite

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1573 · function

```
void FContentBrowserSingleton::ToggleFolderFavorite(const TArray<FString> & FolderPaths)
```

AST · строки 1573–1584

```
1575 Если (!HasPrimaryContentBrowser())
1577   Вызывает ChooseNewPrimaryBrowser()
1580 Если (PrimaryContentBrowser.IsValid())
1582   Вызывает PrimaryContentBrowser.Pin()->ToggleFolderFavorite(FolderPaths)
```

<a id="sym-1016006"></a>

## FContentBrowserSingleton::ForEachFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1586 · function

```
void FContentBrowserSingleton::ForEachFavoriteFolder(TFunctionRef<void (const FContentBrowserItemPath &)> InDelegate)
```

AST · строки 1586–1595

```
1588 Если (const UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get())
1590   Перебор — for (const FContentBrowserFavoriteItem& Item : FavoriteSettings->FavoriteItems)
1592     Вызывает InDelegate(FContentBrowserItemPath(Item.Path, EContentBrowserPathType::Internal))
```

<a id="sym-1016007"></a>

## FContentBrowserSingleton::SetFilterLayout

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1597 · function

```
void FContentBrowserSingleton::SetFilterLayout(const EFilterBarLayout InFilterBarLayout)
```

AST · строки 1597–1608

```
1599 Если (!HasPrimaryContentBrowser())
1601   Вызывает ChooseNewPrimaryBrowser()
1604 Если (PrimaryContentBrowser.IsValid())
1606   Вызывает PrimaryContentBrowser.Pin()->SetFilterLayout(InFilterBarLayout)
```

<a id="sym-1016008"></a>

## FContentBrowserSingleton::GetFilterLayout

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1610 · function

```
EFilterBarLayout FContentBrowserSingleton::GetFilterLayout()
```

AST · строки 1610–1625

```
1612 Объявляет — EFilterBarLayout FilterBarLayout = EFilterBarLayout::Vertical;
1614 Если (!HasPrimaryContentBrowser())
1616   Вызывает ChooseNewPrimaryBrowser()
1619 Если (PrimaryContentBrowser.IsValid())
1621   Записывает в FilterBarLayout значение PrimaryContentBrowser.Pin()->GetFilterLayout()
1624 Возвращает FilterBarLayout
```

<a id="sym-1016009"></a>

## FContentBrowserSingleton::GetActiveFilterContainer

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1627 · function

```
TSharedPtr<SWidget> FContentBrowserSingleton::GetActiveFilterContainer()
```

AST · строки 1627–1640

```
1629 Если (!HasPrimaryContentBrowser())
1631   Вызывает ChooseNewPrimaryBrowser()
1634 Если (PrimaryContentBrowser.IsValid())
1636   Возвращает PrimaryContentBrowser.Pin()->GetActiveFilterContainer()
1639 Возвращает nullptr
```

<a id="sym-1016010"></a>

## FContentBrowserSingleton::RegisterContentSourceFactory

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1642 · function

```
void FContentBrowserSingleton::RegisterContentSourceFactory(const FName & InContentSourceName,const FContentSourceFactory & InContentSourceFactory)
```

AST · строки 1642–1646

```
1644 Вызывает ContentSourceFactories.Emplace(InContentSourceName, InContentSourceFactory)
1645 Вызывает ContentSourceFactoriesChangedEvent.Broadcast()
```

<a id="sym-1016011"></a>

## FContentBrowserSingleton::UnregisterContentSourceFactory

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1648 · function

```
void FContentBrowserSingleton::UnregisterContentSourceFactory(const FName & InContentSourceName)
```

AST · строки 1648–1652

```
1650 Вызывает ContentSourceFactories.Remove(InContentSourceName)
1651 Вызывает ContentSourceFactoriesChangedEvent.Broadcast()
```

<a id="sym-1016012"></a>

## FContentBrowserSingleton::ForEachContentSourceFactory

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1654 · function

```
void FContentBrowserSingleton::ForEachContentSourceFactory(const TFunctionRef<void (const FName &,const FContentSourceFactory &)> & InFunction)
```

AST · строки 1654–1660

```
1656 Перебор — for(const TPair<FName, FContentSourceFactory>& Pair : ContentSourceFactories)
1658   Вызывает InFunction(Pair.Key, Pair.Value)
```

<a id="sym-1016013"></a>

## FContentBrowserSingleton::OnContentSourceFactoriesChanged

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.cpp, строка 1662 · function

```
IContentBrowserSingleton::FOnContentSourceFactoriesChanged & FContentBrowserSingleton::OnContentSourceFactoriesChanged()
```

Границы Ctags · строки 1662–1665

```
1664 Возвращает ContentSourceFactoriesChangedEvent
```

<a id="sym-1016014"></a>

## FContentBrowserPluginSettings::FContentBrowserPluginSettings

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 55 · function

```
FContentBrowserPluginSettings::FContentBrowserPluginSettings()
```

AST · строки 55–57

```
56 Инициализирует — : RootFolderSortPriority(0.f)
57 Пустое тело функции.
```

<a id="sym-1016015"></a>

## FContentBrowserSingleton::FContentBrowserSingleton

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 73 · prototype

```
FContentBrowserSingleton::FContentBrowserSingleton()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015919)

Комментарий исходника

```
Constructor, Destructor
```

<a id="sym-1016016"></a>

## FContentBrowserSingleton::~FContentBrowserSingleton

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 74 · prototype

```
FContentBrowserSingleton::~FContentBrowserSingleton()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015920)

<a id="sym-1016017"></a>

## FContentBrowserSingleton::CreateContentBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 77 · prototype

```
TSharedRef<SWidget> FContentBrowserSingleton::CreateContentBrowser(const FName InstanceName,TSharedPtr<SDockTab> ContainingTab,const FContentBrowserConfig * ContentBrowserConfig)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015967)

Комментарий исходника

```
IContentBrowserSingleton interface
```

<a id="sym-1016018"></a>

## FContentBrowserSingleton::CreateAssetPicker

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 78 · prototype

```
TSharedRef<SWidget> FContentBrowserSingleton::CreateAssetPicker(const FAssetPickerConfig & AssetPickerConfig)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015921)

<a id="sym-1016019"></a>

## FContentBrowserSingleton::GetAssetPickerSearchBox

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 79 · prototype

```
TSharedPtr<SWidget> FContentBrowserSingleton::GetAssetPickerSearchBox(const TSharedRef<SWidget> & AssetPickerWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015922)

<a id="sym-1016020"></a>

## FContentBrowserSingleton::CreatePathPicker

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 80 · prototype

```
TSharedRef<SWidget> FContentBrowserSingleton::CreatePathPicker(const FPathPickerConfig & PathPickerConfig)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015923)

<a id="sym-1016021"></a>

## FContentBrowserSingleton::CreateCollectionPicker

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 81 · prototype

```
TSharedRef<SWidget> FContentBrowserSingleton::CreateCollectionPicker(const FCollectionPickerConfig & CollectionPickerConfig)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015924)

<a id="sym-1016022"></a>

## FContentBrowserSingleton::CreateContentBrowserDrawer

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 82 · prototype

```
TSharedRef<SWidget> FContentBrowserSingleton::CreateContentBrowserDrawer(const FContentBrowserConfig & ContentBrowserConfig,TFunction<TSharedPtr<SDockTab> ()> InOnGetTabForDrawer)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015925)

<a id="sym-1016023"></a>

## FContentBrowserSingleton::CreateOpenAssetDialog

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 83 · prototype

```
void FContentBrowserSingleton::CreateOpenAssetDialog(const FOpenAssetDialogConfig & OpenAssetConfig,const FOnAssetsChosenForOpen & OnAssetsChosenForOpen,const FOnAssetDialogCancelled & OnAssetDialogCancelled)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015926)

<a id="sym-1016024"></a>

## FContentBrowserSingleton::CreateModalOpenAssetDialog

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 84 · prototype

```
TArray<FAssetData> FContentBrowserSingleton::CreateModalOpenAssetDialog(const FOpenAssetDialogConfig & InConfig)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015927)

<a id="sym-1016025"></a>

## FContentBrowserSingleton::CreateSaveAssetDialog

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 85 · prototype

```
void FContentBrowserSingleton::CreateSaveAssetDialog(const FSaveAssetDialogConfig & SaveAssetConfig,const FOnObjectPathChosenForSave & OnAssetNameChosenForSave,const FOnAssetDialogCancelled & OnAssetDialogCancelled)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015929)

<a id="sym-1016026"></a>

## FContentBrowserSingleton::CreateModalSaveAssetDialog

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 86 · prototype

```
FString FContentBrowserSingleton::CreateModalSaveAssetDialog(const FSaveAssetDialogConfig & SaveAssetConfig)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015930)

<a id="sym-1016027"></a>

## FContentBrowserSingleton::HasPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 87 · prototype

```
bool FContentBrowserSingleton::HasPrimaryContentBrowser() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015932)

<a id="sym-1016028"></a>

## FContentBrowserSingleton::SetPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 88 · prototype

```
bool FContentBrowserSingleton::SetPrimaryContentBrowser(FName InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015933)

<a id="sym-1016029"></a>

## FContentBrowserSingleton::FocusPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 89 · prototype

```
void FContentBrowserSingleton::FocusPrimaryContentBrowser(bool bFocusSearch)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015934)

<a id="sym-1016030"></a>

## FContentBrowserSingleton::FocusContentBrowserSearchField

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 90 · prototype

```
void FContentBrowserSingleton::FocusContentBrowserSearchField(TSharedPtr<SWidget> ContentBrowserWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015935)

<a id="sym-1016031"></a>

## FContentBrowserSingleton::CreateNewAsset

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 91 · prototype

```
void FContentBrowserSingleton::CreateNewAsset(const FString & DefaultAssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015936)

<a id="sym-1016032"></a>

## FContentBrowserSingleton::SyncBrowserToAssets

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 92 · prototype

```
void FContentBrowserSingleton::SyncBrowserToAssets(const TArray<struct FAssetData> & AssetDataList,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015939)

<a id="sym-1016033"></a>

## FContentBrowserSingleton::SyncBrowserToAssets

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 93 · prototype

```
void FContentBrowserSingleton::SyncBrowserToAssets(const TArray<UObject * > & AssetList,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015941)

<a id="sym-1016034"></a>

## FContentBrowserSingleton::SyncBrowserToFolders

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 94 · prototype

```
void FContentBrowserSingleton::SyncBrowserToFolders(const TArray<FString> & FolderList,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015942)

<a id="sym-1016035"></a>

## FContentBrowserSingleton::SyncBrowserToCollections

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 95 · prototype

```
void FContentBrowserSingleton::SyncBrowserToCollections(const TArray<FCollectionRef> & CollectionsToSync,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015943)

<a id="sym-1016036"></a>

## FContentBrowserSingleton::SyncBrowserToItems

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 96 · prototype

```
void FContentBrowserSingleton::SyncBrowserToItems(const TArray<FContentBrowserItem> & ItemsToSync,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015944)

<a id="sym-1016037"></a>

## FContentBrowserSingleton::SyncBrowserTo

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 97 · prototype

```
void FContentBrowserSingleton::SyncBrowserTo(const FContentBrowserSelection & ItemSelection,bool bAllowLockedBrowsers=false,bool bFocusContentBrowser=true,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015945)

<a id="sym-1016038"></a>

## FContentBrowserSingleton::GetSelectedAssets

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 98 · prototype

```
void FContentBrowserSingleton::GetSelectedAssets(TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015946)

<a id="sym-1016039"></a>

## FContentBrowserSingleton::GetAllSelectedAssets

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 99 · prototype

```
void FContentBrowserSingleton::GetAllSelectedAssets(TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015947)

<a id="sym-1016040"></a>

## FContentBrowserSingleton::GetSelectedFolders

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 100 · prototype

```
void FContentBrowserSingleton::GetSelectedFolders(TArray<FString> & SelectedFolders)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015948)

<a id="sym-1016041"></a>

## FContentBrowserSingleton::GetSelectedPathViewFolders

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 101 · prototype

```
void FContentBrowserSingleton::GetSelectedPathViewFolders(TArray<FString> & SelectedFolders)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015949)

<a id="sym-1016042"></a>

## FContentBrowserSingleton::GetCurrentPath

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 103 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FString FContentBrowserSingleton::GetCurrentPath(const EContentBrowserPathType PathType)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015950)

<a id="sym-1016043"></a>

## FContentBrowserSingleton::GetCurrentPath

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 105 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FContentBrowserItemPath FContentBrowserSingleton::GetCurrentPath()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015951)

<a id="sym-1016044"></a>

## FContentBrowserSingleton::CaptureThumbnailFromViewport

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 106 · prototype

```
void FContentBrowserSingleton::CaptureThumbnailFromViewport(FViewport * InViewport,TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015952)

<a id="sym-1016045"></a>

## FContentBrowserSingleton::SetSelectedPaths

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 107 · prototype

```
void FContentBrowserSingleton::SetSelectedPaths(const TArray<FString> & FolderPaths,bool bNeedsRefresh=false,bool bPathsAreVirtual=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015975)

<a id="sym-1016046"></a>

## FContentBrowserSingleton::ForceShowPluginContent

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 108 · prototype

```
void FContentBrowserSingleton::ForceShowPluginContent(bool bEnginePlugin)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015976)

<a id="sym-1016047"></a>

## FContentBrowserSingleton::GetInitialPathToSaveAsset

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 109 · prototype

```
FContentBrowserItemPath FContentBrowserSingleton::GetInitialPathToSaveAsset(const FContentBrowserItemPath & InPath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015998)

<a id="sym-1016048"></a>

## FContentBrowserSingleton::SaveContentBrowserSettings

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 110 · prototype

```
void FContentBrowserSingleton::SaveContentBrowserSettings(TSharedPtr<SWidget> ContentBrowserWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015977)

<a id="sym-1016049"></a>

## FContentBrowserSingleton::ExecuteRename

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 111 · prototype

```
void FContentBrowserSingleton::ExecuteRename(TSharedPtr<SWidget> PickerWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015978)

<a id="sym-1016050"></a>

## FContentBrowserSingleton::ExecuteAddFolder

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 112 · prototype

```
void FContentBrowserSingleton::ExecuteAddFolder(TSharedPtr<SWidget> PathPickerWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015979)

<a id="sym-1016051"></a>

## FContentBrowserSingleton::RefreshPathView

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 113 · prototype

```
void FContentBrowserSingleton::RefreshPathView(TSharedPtr<SWidget> PathPickerWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015980)

<a id="sym-1016052"></a>

## FContentBrowserSingleton::IsShowingPrivateContent

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 114 · prototype

```
bool FContentBrowserSingleton::IsShowingPrivateContent(const FStringView VirtualFolderPath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015981)

<a id="sym-1016053"></a>

## FContentBrowserSingleton::IsFolderShowPrivateContentToggleable

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 115 · prototype

```
bool FContentBrowserSingleton::IsFolderShowPrivateContentToggleable(const FStringView VirtualFolderPath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015983)

<a id="sym-1016054"></a>

## FContentBrowserSingleton::GetShowPrivateContentPermissionList

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 116 · prototype

```
const TSharedPtr<FPathPermissionList> & FContentBrowserSingleton::GetShowPrivateContentPermissionList()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015984)

<a id="sym-1016055"></a>

## FContentBrowserSingleton::GetShowEpicInternalContentPermissionList

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 117 · prototype

```
const TSharedPtr<FPathPermissionList> & FContentBrowserSingleton::GetShowEpicInternalContentPermissionList()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015985)

<a id="sym-1016056"></a>

## FContentBrowserSingleton::SetPrivateContentPermissionListDirty

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 118 · prototype

```
void FContentBrowserSingleton::SetPrivateContentPermissionListDirty()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015986)

<a id="sym-1016057"></a>

## FContentBrowserSingleton::RegisterIsFolderShowPrivateContentToggleableDelegate

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 119 · prototype

```
void FContentBrowserSingleton::RegisterIsFolderShowPrivateContentToggleableDelegate(FIsFolderShowPrivateContentToggleableDelegate InIsFolderShowPrivateContentToggleableDelegate)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015987)

<a id="sym-1016058"></a>

## FContentBrowserSingleton::UnregisterIsFolderShowPrivateContentToggleableDelegate

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 120 · prototype

```
void FContentBrowserSingleton::UnregisterIsFolderShowPrivateContentToggleableDelegate()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015988)

<a id="sym-1016059"></a>

## FContentBrowserSingleton::RegisterOnFavoritesChangedHandler

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 121 · prototype

```
FDelegateHandle FContentBrowserSingleton::RegisterOnFavoritesChangedHandler(FOnFavoritesChanged::FDelegate InOnFavoritesChanged)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015989)

<a id="sym-1016060"></a>

## FContentBrowserSingleton::RegisterOnFavoritesChangedHandler

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 123 · prototype

```
FDelegateHandle FContentBrowserSingleton::RegisterOnFavoritesChangedHandler(FSimpleDelegate OnFavoritesChanged)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015990)

<a id="sym-1016061"></a>

## FContentBrowserSingleton::UnregisterOnFavoritesChangedDelegate

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 124 · prototype

```
void FContentBrowserSingleton::UnregisterOnFavoritesChangedDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015992)

<a id="sym-1016062"></a>

## FContentBrowserSingleton::RefreshFavoritesPathView

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 125 · prototype

```
void FContentBrowserSingleton::RefreshFavoritesPathView()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015993)

<a id="sym-1016063"></a>

## FContentBrowserSingleton::GetAliasesForPath

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 126 · prototype

```
TArray<FString> FContentBrowserSingleton::GetAliasesForPath(const FSoftObjectPath & InPath) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015999)

<a id="sym-1016064"></a>

## FContentBrowserSingleton::AddCustomTextFilter

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 127 · prototype

```
void FContentBrowserSingleton::AddCustomTextFilter(const FCustomTextFilterData & FilterData,bool bApplyFilter)
```

[Разбор связанной реализации](symbols-1016.md#sym-1016000)

<a id="sym-1016065"></a>

## FContentBrowserSingleton::DeleteCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 128 · prototype

```
void FContentBrowserSingleton::DeleteCustomTextFilterByLabel(const FText & FilterLabel)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016001)

<a id="sym-1016066"></a>

## FContentBrowserSingleton::ModifyCustomTextFilterByLabel

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 129 · prototype

```
void FContentBrowserSingleton::ModifyCustomTextFilterByLabel(const FCustomTextFilterData & NewFilterData,const FText & FilterLabel)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016002)

<a id="sym-1016067"></a>

## FContentBrowserSingleton::IsAssetViewDoneFiltering

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 130 · prototype

```
bool FContentBrowserSingleton::IsAssetViewDoneFiltering()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016003)

<a id="sym-1016068"></a>

## FContentBrowserSingleton::SetSearchText

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 131 · prototype

```
void FContentBrowserSingleton::SetSearchText(const FText & NewText)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016004)

<a id="sym-1016069"></a>

## FContentBrowserSingleton::ToggleFolderFavorite

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 132 · prototype

```
void FContentBrowserSingleton::ToggleFolderFavorite(const TArray<FString> & FolderPaths)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016005)

<a id="sym-1016070"></a>

## FContentBrowserSingleton::ForEachFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 133 · prototype

```
void FContentBrowserSingleton::ForEachFavoriteFolder(TFunctionRef<void (const FContentBrowserItemPath &)> InDelegate)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016006)

<a id="sym-1016071"></a>

## FContentBrowserSingleton::SetFilterLayout

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 134 · prototype

```
void FContentBrowserSingleton::SetFilterLayout(EFilterBarLayout InFilterBarLayout)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016007)

<a id="sym-1016072"></a>

## FContentBrowserSingleton::GetActiveFilterContainer

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 135 · prototype

```
TSharedPtr<SWidget> FContentBrowserSingleton::GetActiveFilterContainer()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016009)

<a id="sym-1016073"></a>

## FContentBrowserSingleton::GetFilterLayout

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 136 · prototype

```
EFilterBarLayout FContentBrowserSingleton::GetFilterLayout()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016008)

<a id="sym-1016074"></a>

## FContentBrowserSingleton::DockContentBrowserDrawer

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 137 · prototype

```
void FContentBrowserSingleton::DockContentBrowserDrawer()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015965)

<a id="sym-1016075"></a>

## FContentBrowserSingleton::RegisterContentSourceFactory

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 138 · prototype

```
void FContentBrowserSingleton::RegisterContentSourceFactory(const FName & InContentSourceName,const FContentSourceFactory & InContentSourceFactory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016010)

<a id="sym-1016076"></a>

## FContentBrowserSingleton::UnregisterContentSourceFactory

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 139 · prototype

```
void FContentBrowserSingleton::UnregisterContentSourceFactory(const FName & InContentSourceName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016011)

<a id="sym-1016077"></a>

## FContentBrowserSingleton::ForEachContentSourceFactory

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 140 · prototype

```
void FContentBrowserSingleton::ForEachContentSourceFactory(const TFunctionRef<void (const FName &,const FContentSourceFactory &)> & InFunction)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016012)

<a id="sym-1016078"></a>

## FContentBrowserSingleton::OnContentSourceFactoriesChanged

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 141 · prototype

```
FOnContentSourceFactoriesChanged & FContentBrowserSingleton::OnContentSourceFactoriesChanged()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016013)

<a id="sym-1016079"></a>

## FContentBrowserSingleton::BroadcastFavoritesChanged

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 144 · prototype

```
void FContentBrowserSingleton::BroadcastFavoritesChanged(const FContentBrowserItemPath & ChangedItem,bool bAdded) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015994)

Комментарий исходника

```
Broadcast that the favorites have changed.
```

<a id="sym-1016080"></a>

## FContentBrowserSingleton::Get

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 147 · prototype

```
FContentBrowserSingleton & FContentBrowserSingleton::Get()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015954)

Комментарий исходника

```
Gets the content browser singleton as a FContentBrowserSingleton
```

<a id="sym-1016081"></a>

## FContentBrowserSingleton::SetPrimaryContentBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 150 · prototype

```
void FContentBrowserSingleton::SetPrimaryContentBrowser(const TSharedRef<SContentBrowser> & NewPrimaryBrowser)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015955)

Комментарий исходника

```
Sets the current primary content browser.
```

<a id="sym-1016082"></a>

## FContentBrowserSingleton::ContentBrowserClosed

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 153 · prototype

```
void FContentBrowserSingleton::ContentBrowserClosed(const TSharedRef<SContentBrowser> & ClosedBrowser)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015956)

Комментарий исходника

```
Notifies the singleton that a browser was closed
```

<a id="sym-1016083"></a>

## FContentBrowserSingleton::GetPluginSettings

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 156 · prototype

```
const FContentBrowserPluginSettings & FContentBrowserSingleton::GetPluginSettings(FName PluginName) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015957)

Комментарий исходника

```
Gets the settings for the plugin with the specified name
```

<a id="sym-1016084"></a>

## FContentBrowserSingleton::OpenEditFavoriteItemWindow

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 159 · prototype

```
void FContentBrowserSingleton::OpenEditFavoriteItemWindow(const FContentBrowserFavoriteItem & InItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015959)

Комментарий исходника

```
Opens window to edit a favorite item and close old one if any
```

<a id="sym-1016085"></a>

## FContentBrowserSingleton::OnFavoriteItemEdited

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 163 · prototype

```
void FContentBrowserSingleton::OnFavoriteItemEdited(const FContentBrowserFavoriteItem & InItem,bool bInAnyChanges)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015961)

Комментарий исходника

```
Callback for when favorite item has been edited
```

<a id="sym-1016086"></a>

## FContentBrowserSingleton::FindContentBrowserToSync

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 166 · prototype

```
TSharedPtr<SContentBrowser> FContentBrowserSingleton::FindContentBrowserToSync(bool bAllowLockedBrowsers,const FName & InstanceName=FName (),bool bNewSpawnBrowser=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015937)

Комментарий исходника

```
Util to get or create the content browser that should be used by the various Sync functions
```

<a id="sym-1016087"></a>

## FContentBrowserSingleton::SharedCreateAssetDialogWindow

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 169 · prototype

```
void FContentBrowserSingleton::SharedCreateAssetDialogWindow(const TSharedRef<class SAssetDialog> & AssetDialog,const FSharedAssetDialogConfig & InConfig,bool bModal) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015962)

Комментарий исходника

```
Shared code to open an asset dialog window with a config
```

<a id="sym-1016088"></a>

## FContentBrowserSingleton::OnEditorLoadSelectedAssetsIfNeeded

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 174 · prototype

```
void FContentBrowserSingleton::OnEditorLoadSelectedAssetsIfNeeded()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015953)

Комментарий исходника

```
Delegate handlers
```

<a id="sym-1016089"></a>

## FContentBrowserSingleton::ChooseNewPrimaryBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 177 · prototype

```
void FContentBrowserSingleton::ChooseNewPrimaryBrowser()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015963)

Комментарий исходника

```
Sets the primary content browser to the next valid browser in the list of all browsers
```

<a id="sym-1016090"></a>

## FContentBrowserSingleton::FocusContentBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 180 · prototype

```
void FContentBrowserSingleton::FocusContentBrowser(const TSharedPtr<SContentBrowser> & BrowserToFocus)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015964)

Комментарий исходника

```
Gives focus to the specified content browser
```

<a id="sym-1016091"></a>

## FContentBrowserSingleton::SummonNewBrowser

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 183 · prototype

```
FName FContentBrowserSingleton::SummonNewBrowser(bool bAllowLockedBrowsers=false,TSharedPtr<FTabManager> SpecificTabManager=nullptr)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015966)

Комментарий исходника

```
Summons a new content browser
```

<a id="sym-1016092"></a>

## FContentBrowserSingleton::SpawnContentBrowserTab

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 186 · prototype

```
TSharedRef<SDockTab> FContentBrowserSingleton::SpawnContentBrowserTab(const FSpawnTabArgs & SpawnTabArgs,int32 BrowserIdx)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015968)

Комментарий исходника

```
Handler for a request to spawn a new content browser tab
```

<a id="sym-1016093"></a>

## FContentBrowserSingleton::GetContentBrowserTabLabel

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 189 · prototype

```
FText FContentBrowserSingleton::GetContentBrowserTabLabel(int32 BrowserIdx)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015974)

Комментарий исходника

```
Handler for a request to spawn a new content browser tab
```

<a id="sym-1016094"></a>

## FContentBrowserSingleton::IsLocked

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 192 · prototype

```
bool FContentBrowserSingleton::IsLocked(const FName & InstanceName) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015972)

Комментарий исходника

```
Returns true if this content browser is locked (can be used even when closed)
```

<a id="sym-1016095"></a>

## FContentBrowserSingleton::GetContentBrowserLabelWithIndex

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 195 · prototype

```
FText FContentBrowserSingleton::GetContentBrowserLabelWithIndex(int32 BrowserIdx)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015973)

Комментарий исходника

```
Returns a localized name for the tab/menu entry with index
```

<a id="sym-1016096"></a>

## FContentBrowserSingleton::PopulateConfigValues

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 198 · prototype

```
void FContentBrowserSingleton::PopulateConfigValues()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015995)

Комментарий исходника

```
Populates properties that come from ini files
```

<a id="sym-1016097"></a>

## FContentBrowserSingleton::GetContentBrowserSubMenu

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 201 · prototype

```
void FContentBrowserSingleton::GetContentBrowserSubMenu(UToolMenu * Menu,TSharedRef<FWorkspaceItem> ContentBrowserGroup)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015996)

Комментарий исходника

```
Creates the Content Browser submenu in the Level Editor Toolbar Add menu
```

<a id="sym-1016098"></a>

## FContentBrowserSingleton::ExtendContentBrowserTabContextMenu

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 203 · prototype

```
void FContentBrowserSingleton::ExtendContentBrowserTabContextMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015969)

<a id="sym-1016099"></a>

## FContentBrowserSingleton::RebuildPrivateContentStateCache

Source/Editor/ContentBrowser/Private/ContentBrowserSingleton.h, строка 206 · prototype

```
void FContentBrowserSingleton::RebuildPrivateContentStateCache()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015982)

Комментарий исходника

```
Rebuilds the private content state cache based off of the currently registered Invariant Path permission list
```

<a id="sym-1016100"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::Get

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.cpp, строка 16 · function

```
FContentBrowserStyle & UE::ContentBrowser::Private::FContentBrowserStyle::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static FContentBrowserStyle Instance;
19 Возвращает Instance
```

<a id="sym-1016101"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::GetStyleSetName

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.cpp, строка 22 · function

```
const FName & UE::ContentBrowser::Private::FContentBrowserStyle::GetStyleSetName() const
```

Границы Ctags · строки 22–25

```
24 Возвращает StyleName
```

<a id="sym-1016102"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::FContentBrowserStyle

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.cpp, строка 27 · function

```
UE::ContentBrowser::Private::FContentBrowserStyle::FContentBrowserStyle()
```

AST · строки 27–457

```
28 Инициализирует — : FSlateStyleSet(StyleName)
30 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
34 Объявляет — const ISlateStyle* ParentStyle = GetParentStyle();
36 Записывает в DefaultForeground значение ParentStyle->GetSlateColor("DefaultForeground")
37 Записывает в InvertedForeground значение ParentStyle->GetSlateColor("InvertedForeground")
38 Записывает в SelectionColor значение ParentStyle->GetSlateColor("SelectionColor")
39 Записывает в SelectionColor_Pressed значение ParentStyle->GetSlateColor("SelectionColor_Pressed")
41 Записывает в NormalText значение ParentStyle->GetWidgetStyle<FTextBlockStyle>("NormalText")
42 Записывает в Button значение ParentStyle->GetWidgetStyle<FButtonStyle>("Button")
45 Вызывает SetContentRoot( FPaths::EngineContentDir() / TEXT("Editor/Slate") )
46 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
52 Вызывает Set("ContentBrowser.TabIcon", new IMAGE_BRUSH_SVG("Starship/Common/ContentBrowser", CoreStyleConstants::Icon16x16))
53 Вызывает Set("ContentBrowser.PrivateContentEdit", new IMAGE_BRUSH("Icons/hiererchy_16x", CoreStyleConstants::Icon16x16))
56 Вызывает Set("ContentBrowser.SourceTitleFont", DEFAULT_FONT("Regular", 12))
58 Вызывает Set("ContentBrowser.SourceTreeItemFont", FStarshipCoreStyle::GetCoreStyle().GetFontStyle("NormalFont"))
59 Вызывает Set("ContentBrowser.SourceTreeRootItemFont", FStarshipCoreStyle::GetCoreStyle().GetFontStyle("NormalFont"))
61 Вызывает Set("ContentBrowser.BreadcrumbPathPickerFolder", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-closed", CoreStyleConstants::Icon16x16))
63 Вызывает Set("ContentBrowser.AssetTreeFolderClosed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-closed", CoreStyleConstants::Icon16x16))
64 Вызывает Set("ContentBrowser.AssetTreeFolderOpen", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-open", CoreStyleConstants::Icon16x16))
66 Вызывает Set("ContentBrowser.AssetTreeFolderClosedVirtual", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-virtual-closed", CoreStyleConstants::Icon16x16))
67 Вызывает Set("ContentBrowser.AssetTreeFolderOpenVirtual", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-virtual-open", CoreStyleConstants::Icon16x16))
68 Вызывает Set("ContentBrowser.AssetTreeFolderOpenDeveloper", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-developer-open", CoreStyleConstants::Icon16x16))
69 Вызывает Set("ContentBrowser.AssetTreeFolderClosedDeveloper", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-developer", CoreStyleConstants::Icon16x16))
70 Вызывает Set("ContentBrowser.AssetTreeFolderOpenCode", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-code-open", CoreStyleConstants::Icon16x16))
71 Вызывает Set("ContentBrowser.AssetTreeFolderClosedCode", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-code", CoreStyleConstants::Icon16x16))
72 Вызывает Set("ContentBrowser.AssetTreeFolderOpenPluginRoot", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-pluginroot-open", CoreStyleConstants::Icon16x16))
73 Вызывает Set("ContentBrowser.AssetTreeFolderClosedPluginRoot", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-pluginroot", CoreStyleConstants::Icon16x16))
75 Вызывает Set("ContentBrowser.DefaultFolderColor", FStyleColors::AccentFolder)
77 Объявляет — FSlateBrush* AssetTreeHeaderBrush = nullptr;
78 Объявляет — FSlateBrush* VerticalFilterViewHeaderBrush = nullptr;
79 Объявляет — FSlateBrush* VerticalFilterViewBodyBrush = nullptr;
81 Объявляет — FSlateBrush* AssetTreeBodyBrush = nullptr;
83 Если (Editor::ContentBrowser::IsNewStyleEnabled())
85   Записывает в AssetTreeHeaderBrush значение new FSlateColorBrush(FStyleColors::Panel)
86   Записывает в VerticalFilterViewHeaderBrush значение new FSlateColorBrush(FStyleColors::Panel)
87   Записывает в VerticalFilterViewBodyBrush значение new FSlateColorBrush(FStyleColors::Panel)
88   Записывает в AssetTreeBodyBrush значение new FSlateColorBrush(FStyleColors::Recessed)
90 Иначе
92   Записывает в AssetTreeHeaderBrush значение new FSlateColorBrush(FStyleColors::Header)
93   Записывает в VerticalFilterViewHeaderBrush значение new FSlateColorBrush(FStyleColors::Header)
94   Записывает в VerticalFilterViewBodyBrush значение new FSlateColorBrush(FStyleColors::Header)
95   Записывает в AssetTreeBodyBrush значение new FSlateColorBrush(FStyleColors::Recessed)
98 Вызывает Set("ContentBrowser.AssetTreeHeaderBrush", AssetTreeHeaderBrush)
99 Вызывает Set("ContentBrowser.AssetTreeBodyBrush", AssetTreeBodyBrush)
101 Объявляет — FExpandableAreaStyle AssetTreeExpandableAreaStyle = FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FExpandableAreaStyle>("ExpandableArea");
103 Вызывает Set("ContentBrowser.AssetTreeExpandableArea", AssetTreeExpandableAreaStyle)
106 Вызывает Set("ContentBrowser.AssetListViewNameFont", DEFAULT_FONT("Regular", 12))
107 Вызывает Set("ContentBrowser.AssetListViewNameFontDirty", DEFAULT_FONT("Bold", 12))
108 Вызывает Set("ContentBrowser.AssetListViewClassFont", DEFAULT_FONT("Light", 10))
111 Вызывает Set("ContentBrowser.NoneButton", FButtonStyle(Button) .SetNormal(FSlateNoResource()) .SetHovered(BOX_BRUSH("Common/Selection", 8.0f / 32.0f, SelectionColor)) .SetPressed(BOX_BRUSH("Common/Selection", 8.0f / 32.0f, SelectionColor_Pressed)) )
117 Вызывает Set("ContentBrowser.NoneButtonText", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 12)) .SetColorAndOpacity(FLinearColor::White) )
124 Вызывает Set("ContentBrowser.AssetTileViewNameFont", DEFAULT_FONT("Regular", 9))
125 Вызывает Set("ContentBrowser.AssetTileViewNameFontSmall", DEFAULT_FONT("VeryLight", 8))
126 Вызывает Set("ContentBrowser.AssetTileViewNameFontVerySmall", DEFAULT_FONT("VeryLight", 7))
127 Вызывает Set("ContentBrowser.AssetTileViewNameFontDirty", FStyleFonts::Get().SmallBold)
129 Вызывает Set("ContentBrowser.AssetListView.ColumnListTableRow", FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed)) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Background)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)) .SetSelectorFocusedBrush(BORDER_BRUSH("Common/Selector", FMargin(4.0f / 16.0f), FStyleColors::Select)) .SetActiveBrush(IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, FStyleColors::Select)) .SetActiveHoveredBrush(IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, FStyleColors::Select)) .SetInactiveBrush(IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, FStyleColors::SelectInactive)) .SetInactiveHoveredBrush(IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, FStyleColors::SelectInactive)) .SetTextColor(DefaultForeground) .SetSelectedTextColor(InvertedForeground) )
144 Вызывает Set("ContentBrowser.AssetListView.TileTableRow", FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetEvenRowBackgroundHoveredBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundHoveredBrush(FSlateNoResource()) .SetSelectorFocusedBrush(FSlateNoResource()) .SetActiveBrush(FSlateNoResource()) .SetActiveHoveredBrush(FSlateNoResource()) .SetInactiveBrush(FSlateNoResource()) .SetInactiveHoveredBrush(FSlateNoResource()) .SetTextColor(DefaultForeground) .SetSelectedTextColor(DefaultForeground) )
159 Вызывает Set("ContentBrowser.TileViewTooltip.ToolTipBorder", new FSlateColorBrush(FLinearColor::Black))
160 Вызывает Set("ContentBrowser.TileViewTooltip.NonContentBorder", new BOX_BRUSH("Docking/TabContentArea", FMargin(4.0f / 16.0f)))
161 Вызывает Set("ContentBrowser.TileViewTooltip.ContentBorder", new FSlateColorBrush(FStyleColors::Panel))
162 Вызывает Set("ContentBrowser.TileViewTooltip.PillBorder", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 10.0f, FStyleColors::White, 1.0f))
163 Вызывает Set("ContentBrowser.TileViewTooltip.UnsupportedAssetPillBorder", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 10.0f, FStyleColors::Warning, 1.0f))
164 Вызывает Set("ContentBrowser.TileViewTooltip.NameFont", DEFAULT_FONT("Regular", 12))
165 Вызывает Set("ContentBrowser.TileViewTooltip.AssetUserDescriptionFont", DEFAULT_FONT("Regular", 12))
168 Вызывает Set("ContentBrowser.SortUp", new IMAGE_BRUSH("Common/SortUpArrow", CoreStyleConstants::Icon8x4))
169 Вызывает Set("ContentBrowser.SortDown", new IMAGE_BRUSH("Common/SortDownArrow", CoreStyleConstants::Icon8x4))
172 Вызывает Set("ContentBrowser.FilterImage", new IMAGE_BRUSH_SVG("Starship/CoreWidgets/FilterBar/FilterColorSegment", FVector2D(8, 22)))
173 Вызывает Set("ContentBrowser.FilterBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 3.0f))
175 Вызывает Set("ContentBrowser.FilterButton", FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FCheckBoxStyle>("FilterBar.FilterButton"))
176 Вызывает Set("ContentBrowser.FilterToolBar", FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FToolBarStyle>("FilterBar.FilterToolBar"))
179 Вызывает Set("ContentBrowser.Sources.Paths", new IMAGE_BRUSH("ContentBrowser/Sources_Paths_16x", CoreStyleConstants::Icon16x16))
180 Вызывает Set("ContentBrowser.Sources.Collections", new IMAGE_BRUSH("ContentBrowser/Sources_Collections_Standard_16x", CoreStyleConstants::Icon16x16))
181 Вызывает Set("ContentBrowser.Sources.Collections.Compact", new IMAGE_BRUSH("ContentBrowser/Sources_Collections_Compact_16x", CoreStyleConstants::Icon16x16))
184 Вызывает Set("ContentBrowser.AssetTagBackground", new FSlateRoundedBoxBrush(FStyleColors::White, 2.0f))
187 Вызывает Set("ContentBrowser.AssetTagButton", FCheckBoxStyle() .SetUncheckedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f))) .SetUncheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUncheckedPressedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUndeterminedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f))) .SetUndeterminedHoveredImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUndeterminedPressedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f))) .SetCheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedPressedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat", FVector2D(14.0f, 28.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetPadding(0.0f) )
200 Вызывает Set("ContentBrowser.AssetTagNamePadding", FMargin(4.0f))
201 Вызывает Set("ContentBrowser.AssetTagCountPadding", FMargin(4.0f))
204 Вызывает Set("ContentBrowser.AssetTagButton.Compact", FCheckBoxStyle() .SetUncheckedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f))) .SetUncheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUncheckedPressedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUndeterminedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f))) .SetUndeterminedHoveredImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUndeterminedPressedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f))) .SetCheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedPressedImage(IMAGE_BRUSH("ContentBrowser/AssetTagCheckbox_Flat_Compact", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetPadding(0.0f) )
217 Вызывает Set("ContentBrowser.AssetTagNamePadding.Compact", FMargin(2.0f))
218 Вызывает Set("ContentBrowser.AssetTagCountPadding.Compact", FMargin(2.0f))
221 Вызывает Set("ContentBrowser.PrimitiveCustom", new IMAGE_BRUSH("ContentBrowser/ThumbnailCustom", CoreStyleConstants::Icon32x32))
222 Вызывает Set("ContentBrowser.PrimitiveSphere", new IMAGE_BRUSH("ContentBrowser/ThumbnailSphere", CoreStyleConstants::Icon32x32))
223 Вызывает Set("ContentBrowser.PrimitiveCube", new IMAGE_BRUSH("ContentBrowser/ThumbnailCube", CoreStyleConstants::Icon32x32))
224 Вызывает Set("ContentBrowser.PrimitivePlane", new IMAGE_BRUSH("ContentBrowser/ThumbnailPlane", CoreStyleConstants::Icon32x32))
225 Вызывает Set("ContentBrowser.PrimitiveCylinder", new IMAGE_BRUSH("ContentBrowser/ThumbnailCylinder", CoreStyleConstants::Icon32x32))
226 Вызывает Set("ContentBrowser.ResetPrimitiveToDefault", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Undo", CoreStyleConstants::Icon20x20))
228 Вызывает Set("ContentBrowser.TopBar.Font", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 11)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f)) .SetHighlightColor(FLinearColor(1.0f, 1.0f, 1.0f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
235 Вызывает Set("ContentBrowser.ClassFont", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 7)))
239 Вызывает Set("ContentBrowser.AddContent", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/ContentPack", CoreStyleConstants::Icon20x20))
240 Вызывает Set("ContentBrowser.ImportPackage", new IMAGE_BRUSH("Icons/icon_Import_40x", CoreStyleConstants::Icon25x25))
243 Вызывает Set("ContentBrowser.AssetActions", new CORE_IMAGE_BRUSH("Icons/icon_tab_Tools_16x", CoreStyleConstants::Icon16x16))
244 Вызывает Set("ContentBrowser.AssetActions.Edit", new IMAGE_BRUSH("Icons/Edit/icon_Edit_16x", CoreStyleConstants::Icon16x16))
245 Вызывает Set("ContentBrowser.AssetActions.Delete", new IMAGE_BRUSH("Icons/icon_delete_16px", CoreStyleConstants::Icon16x16, FLinearColor(0.4f, 0.5f, 0.7f, 1.0f)))
246 Вызывает Set("ContentBrowser.AssetActions.Rename", new IMAGE_BRUSH("Icons/Icon_Asset_Rename_16x", CoreStyleConstants::Icon16x16))
247 Вызывает Set("ContentBrowser.AssetActions.Duplicate", new IMAGE_BRUSH("Icons/Edit/icon_Edit_Duplicate_16x", CoreStyleConstants::Icon16x16))
248 Вызывает Set("ContentBrowser.AssetActions.OpenSourceLocation", new IMAGE_BRUSH("Icons/icon_Asset_Open_Source_Location_16x", CoreStyleConstants::Icon16x16))
249 Вызывает Set("ContentBrowser.AssetActions.OpenInExternalEditor", new IMAGE_BRUSH("Icons/icon_Asset_Open_In_External_Editor_16x", CoreStyleConstants::Icon16x16))
250 Вызывает Set("ContentBrowser.AssetActions.PublicAssetToggle", new IMAGE_BRUSH("Icons/hiererchy_16x", CoreStyleConstants::Icon16x16))
251 Вызывает Set("ContentBrowser.AssetActions.ReimportAsset", new IMAGE_BRUSH("Icons/icon_TextureEd_Reimport_40x", CoreStyleConstants::Icon16x16))
252 Вызывает Set("ContentBrowser.AssetActions.GoToCodeForAsset", new IMAGE_BRUSH("GameProjectDialog/feature_code_32x", CoreStyleConstants::Icon16x16))
253 Вызывает Set("ContentBrowser.AssetActions.FindAssetInWorld", new IMAGE_BRUSH("/Icons/icon_Genericfinder_16x", CoreStyleConstants::Icon16x16))
254 Вызывает Set("ContentBrowser.AssetActions.CreateThumbnail", new IMAGE_BRUSH("Icons/icon_Asset_Create_Thumbnail_16x", CoreStyleConstants::Icon16x16))
255 Вызывает Set("ContentBrowser.AssetActions.DeleteThumbnail", new IMAGE_BRUSH("Icons/icon_Asset_Delete_Thumbnail_16x", CoreStyleConstants::Icon16x16))
256 Вызывает Set("ContentBrowser.AssetActions.GenericFind", new IMAGE_BRUSH("Icons/icon_Genericfinder_16x", CoreStyleConstants::Icon16x16))
257 Вызывает Set("ContentBrowser.AssetLocalization", new IMAGE_BRUSH("Icons/icon_localization_16x", CoreStyleConstants::Icon16x16))
258 Вызывает Set("ContentBrowser.AssetActions.VolumeTexture", new IMAGE_BRUSH_SVG("Starship/AssetActions/volume-texture", CoreStyleConstants::Icon16x16))
259 Вызывает Set("ContentBrowser.AssetActions.RemoveVertexColors", new IMAGE_BRUSH_SVG("Starship/AssetActions/remove-vertex-colors", CoreStyleConstants::Icon16x16))
262 Вызывает Set("ContentBrowser.AssetViewCopyObjectPath", new IMAGE_BRUSH_SVG("../../Slate/Starship/Common/Copy", CoreStyleConstants::Icon16x16))
263 Вызывает Set("ContentBrowser.AssetViewCopyPackageName", new IMAGE_BRUSH_SVG("../../Slate/Starship/Common/Copy", CoreStyleConstants::Icon16x16))
266 Вызывает Set("ContentBrowser.ThumbnailShadow", new BOX_BRUSH("ContentBrowser/ThumbnailShadow", FMargin(4.0f / 64.0f)))
270 Вызывает Set("ContentBrowser.ColumnViewAssetIcon", new IMAGE_BRUSH("Icons/doc_16x", CoreStyleConstants::Icon16x16))
271 Вызывает Set("ContentBrowser.FileImage", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file", CoreStyleConstants::Icon16x16))
273 Вызывает Set("ContentBrowser.ColumnViewFolderIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-closed", CoreStyleConstants::Icon16x16))
274 Вызывает Set("ContentBrowser.ColumnViewDeveloperFolderIcon", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder-developer", CoreStyleConstants::Icon16x16))
276 Вызывает Set("ContentBrowser.ListViewFolderIcon", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/folder", FVector2D(64, 64)))
277 Вызывает Set("ContentBrowser.ListViewVirtualFolderIcon", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/FolderLargeVirtual", FVector2D(64, 64)))
278 Вызывает Set("ContentBrowser.ListViewVirtualFolderShadow", new IMAGE_BRUSH("Starship/ContentBrowser/FolderLargeVirtualShadow", FVector2D(256, 256)))
279 Вызывает Set("ContentBrowser.ListViewDeveloperFolderIcon", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/FolderLargeDeveloper", FVector2D(64, 64)))
280 Вызывает Set("ContentBrowser.ListViewCodeFolderIcon", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/FolderLargeCode", FVector2D(64, 64)))
281 Вызывает Set("ContentBrowser.ListViewPluginFolderIcon", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/FolderLargePlugin", FVector2D(64, 64)))
283 Вызывает Set("ContentBrowser.AssetTileItem.FolderAreaHoveredBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f))
284 Вызывает Set("ContentBrowser.AssetTileItem.FolderAreaSelectedBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f))
285 Вызывает Set("ContentBrowser.AssetTileItem.FolderAreaSelectedHoverBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f))
286 Вызывает Set("ContentBrowser.AssetTileItem.ThumbnailAreaBackground", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.0f))
287 Вызывает Set("ContentBrowser.AssetTileItem.NameAreaBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, FVector4(0.0f, 0.0f, 4.0f, 4.0f)))
288 Вызывает Set("ContentBrowser.AssetTileItem.NameAreaHoverBackground", new FSlateRoundedBoxBrush(FStyleColors::Hover, FVector4(0.0f, 0.0f, 4.0f, 4.0f)))
289 Вызывает Set("ContentBrowser.AssetTileItem.NameAreaSelectedBackground", new FSlateRoundedBoxBrush(FStyleColors::Primary, FVector4(0.0f, 0.0f, 4.0f, 4.0f)))
290 Вызывает Set("ContentBrowser.AssetTileItem.NameAreaSelectedHoverBackground", new FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, FVector4(0.0f, 0.0f, 4.0f, 4.0f)))
293 Объявляет — FLinearColor TransparentPrimary = FStyleColors::Primary.GetSpecifiedColor();
294 Записывает в TransparentPrimary.A значение 0.0f
295 Вызывает Set("ContentBrowser.AssetTileItem.SelectedBorder", new FSlateRoundedBoxBrush(TransparentPrimary, 4.0f, FStyleColors::Primary, 1.0f))
297 Объявляет — FLinearColor TransparentPrimaryHover = FStyleColors::PrimaryHover.GetSpecifiedColor();
298 Записывает в TransparentPrimaryHover.A значение 0.0f
299 Вызывает Set("ContentBrowser.AssetTileItem.SelectedHoverBorder", new FSlateRoundedBoxBrush(TransparentPrimaryHover, 4.0f, FStyleColors::PrimaryHover, 1.0f))
301 Объявляет — FLinearColor TransparentHover = FStyleColors::Hover.GetSpecifiedColor();
302 Записывает в TransparentHover.A значение 0.0f
303 Вызывает Set("ContentBrowser.AssetTileItem.HoverBorder", new FSlateRoundedBoxBrush(TransparentHover, 4.0f, FStyleColors::Hover, 1.0f))
306 Вызывает Set("ContentBrowser.AssetTileItem.DropShadow", new BOX_BRUSH("Starship/ContentBrowser/drop-shadow", FMargin(4.0f / 64.0f)))
307 Вызывает Set("ContentBrowser.FolderItem.DropShadow", new IMAGE_BRUSH("Starship/ContentBrowser/folder-drop-shadow", FVector2D(256, 256)))
309 Вызывает Set("ContentBrowser.ShowSourcesView", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/file-tree", CoreStyleConstants::Icon16x16))
310 Вызывает Set("ContentBrowser.HideSourcesView", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/file-tree-open", CoreStyleConstants::Icon16x16))
312 Вызывает Set("ContentBrowser.DirectoryUp", new IMAGE_BRUSH("Icons/icon_folder_up_16x", CoreStyleConstants::Icon16x16))
313 Вызывает Set("ContentBrowser.PathPickerButton", new IMAGE_BRUSH("Icons/ellipsis_12x", CoreStyleConstants::Icon12x12, FLinearColor::Black))
315 Вызывает Set("ContentBrowser.ContentDirty", new IMAGE_BRUSH("ContentBrowser/ContentDirty", CoreStyleConstants::Icon16x16))
316 Вызывает Set("ContentBrowser.AssetDragDropTooltipBackground", new BOX_BRUSH("Old/Menu_Background", FMargin(8.0f / 64.0f)))
317 Вызывает Set("ContentBrowser.CollectionTreeDragDropBorder", new BOX_BRUSH("Old/Window/ViewportDebugBorder", 0.8f))
318 Вызывает Set("ContentBrowser.PopupMessageIcon.Check", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle-solid", CoreStyleConstants::Icon16x16, FStyleColors::AccentGreen))
319 Вызывает Set("ContentBrowser.PopupMessageIcon.Info", new CORE_IMAGE_BRUSH_SVG("Starship/Common/info-circle-solid", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
320 Вызывает Set("ContentBrowser.NewFolderIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-plus", CoreStyleConstants::Icon16x16))
321 Вызывает Set("ContentBrowser.ShowInExplorer", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/show-in-explorer", CoreStyleConstants::Icon16x16))
322 Вызывает Set("ContentBrowser.ReferenceViewer", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/reference-viewer", CoreStyleConstants::Icon16x16))
323 Вызывает Set("ContentBrowser.SizeMap", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/size-map", CoreStyleConstants::Icon16x16))
324 Вызывает Set("ContentBrowser.Collections", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/collections", CoreStyleConstants::Icon16x16))
325 Вызывает Set("ContentBrowser.Migrate", new IMAGE_BRUSH_SVG("Starship/ContentBrowser/migrate", CoreStyleConstants::Icon16x16))
326 Вызывает Set("ContentBrowser.Local", new IMAGE_BRUSH("ContentBrowser/Content_Local_12x", CoreStyleConstants::Icon12x12))
327 Вызывает Set("ContentBrowser.Local.Small", new IMAGE_BRUSH("ContentBrowser/Content_Local_16x", CoreStyleConstants::Icon16x16))
328 Вызывает Set("ContentBrowser.Local.Large", new IMAGE_BRUSH("ContentBrowser/Content_Local_64x", CoreStyleConstants::Icon64x64))
329 Вызывает Set("ContentBrowser.Shared", new IMAGE_BRUSH("ContentBrowser/Content_Shared_12x", CoreStyleConstants::Icon12x12))
330 Вызывает Set("ContentBrowser.Shared.Small", new IMAGE_BRUSH("ContentBrowser/Content_Shared_16x", CoreStyleConstants::Icon16x16))
331 Вызывает Set("ContentBrowser.Shared.Large", new IMAGE_BRUSH("ContentBrowser/Content_Shared_64x", CoreStyleConstants::Icon64x64))
332 Вызывает Set("ContentBrowser.Private", new IMAGE_BRUSH("ContentBrowser/Content_Private_12x", CoreStyleConstants::Icon12x12))
333 Вызывает Set("ContentBrowser.Private.Small", new IMAGE_BRUSH("ContentBrowser/Content_Private_16x", CoreStyleConstants::Icon16x16))
334 Вызывает Set("ContentBrowser.Private.Large", new IMAGE_BRUSH("ContentBrowser/Content_Private_64x", CoreStyleConstants::Icon64x64))
335 Вызывает Set("ContentBrowser.CollectionStatus", new IMAGE_BRUSH("/Icons/CollectionStatus_8x", CoreStyleConstants::Icon8x8))
338 Вызывает Set("ContentBrowser.SaveAllCurrentFolder", new IMAGE_BRUSH_SVG("Starship/Common/SaveCurrent", CoreStyleConstants::Icon16x16))
339 Вызывает Set("ContentBrowser.ResaveAllCurrentFolder", new IMAGE_BRUSH_SVG("Starship/Common/SaveCurrent", CoreStyleConstants::Icon16x16))
341 Объявляет — const FSplitterStyle ContentBrowserSplitterStyle = FSplitterStyle() .SetHandleNormalBrush(FSlateColorBrush(FStyleColors::Recessed)) .SetHandleHighlightBrush(FSlateColorBrush(FStyleColors::Transparent));
346 Вызывает Set("ContentBrowser.Splitter", ContentBrowserSplitterStyle)
348 Объявляет — FToolBarStyle ContentBrowserToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
350 Вызывает ContentBrowserToolBarStyle.SetSeparatorBrush(FSlateNoResource())
351 Вызывает ContentBrowserToolBarStyle.SetSeparatorPadding(FMargin(4.0f, 0.0f))
353 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
356   Вызывает ContentBrowserToolBarStyle.SetSeparatorThickness(0.0f)
357   Вызывает ContentBrowserToolBarStyle.SetSeparatorPadding(FMargin(0.0f, 0.0f))
359   Вызывает ContentBrowserToolBarStyle.SetBlockPadding(FMargin(2.0f, 0.0f))
361   Вызывает ContentBrowserToolBarStyle.SetAllowWrapButton(false)
362   Вызывает ContentBrowserToolBarStyle.SetIconSize(FVector2D(16.0f, 16.0f))
363   Вызывает ContentBrowserToolBarStyle.SetBackgroundPadding(FMargin(4.0f, 2.0f, 4.0f, 2.0f))
364   Вызывает ContentBrowserToolBarStyle.SetAllowWrappingDefault(false)
366 Иначе
368   Вызывает ContentBrowserToolBarStyle.SetBackgroundPadding(FMargin(4.0f, 2.0f, 0.0f, 2.0f))
371 Вызывает Set("ContentBrowser.ToolBar", ContentBrowserToolBarStyle)
373 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
375   Объявляет — FButtonStyle ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
377   Объявляет — constexpr int32 HorizontalButtonPadding = 2;
379   Объявляет — FMargin ButtonPadding = ContentBrowserToolBarStyle.ButtonPadding;
380   Записывает в ButtonPadding.Left значение HorizontalButtonPadding
381   Записывает в ButtonPadding.Right значение HorizontalButtonPadding
383   Вызывает ContentBrowserToolBarStyle.SetButtonPadding(ButtonPadding)
385   Вызывает ContentBrowserToolBarStyle.SetButtonStyle(ButtonStyle)
389 Вызывает Set("ContentBrowser.ToolBar.Buttons", ContentBrowserToolBarStyle)
391 Вызывает Set("ContentBrowser.AddNewMenu.Separator", new FSlateColorBrush(FStyleColors::White25))
392 Вызывает Set("ContentBrowser.AddNewMenu.Separator.Padding", FAppStyle::Get().GetMargin("Menu.Separator.Padding"))
394 Вызывает Set("ContentBrowser.AddNewMenu.Label", FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Menu.Label"))
395 Вызывает Set("ContentBrowser.AddNewMenu.Heading", FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Menu.Heading"))
396 Вызывает Set("ContentBrowser.AddNewMenu.Heading.Padding", FAppStyle::Get().GetMargin("Menu.Heading.Padding"))
397 Вызывает Set("ContentBrowser.AddNewMenu.Keybinding", FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Menu.Keybinding"))
399 Вызывает Set("ContentBrowser.AddNewMenu.SubMenuIndicator", new CORE_IMAGE_BRUSH_SVG("Starship/Common/chevron-right", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
401 Вызывает Set("ContentBrowser.AddNewMenu.Button", FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Menu.Button"))
402 Вызывает Set("ContentBrowser.AddNewMenu.CheckBox", FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Menu.CheckBox"))
404 Объявляет — FMargin MenuBlockPadding = FAppStyle::Get().GetMargin("Menu.Block.Padding");
405 Объявляет — FMargin IndentedMenuBlockPadding = FAppStyle::Get().GetMargin("Menu.Block.IndentedPadding");
407 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
409   Записывает в MenuBlockPadding.Left значение 0.0f
410   Записывает в IndentedMenuBlockPadding.Left значение 0.0f
413 Вызывает Set("ContentBrowser.AddNewMenu.Block.Padding", MenuBlockPadding)
414 Вызывает Set("ContentBrowser.AddNewMenu.Block.IndentedPadding", IndentedMenuBlockPadding)
416 Записывает в MenuBlockPadding.Left значение -100.0f
417 Записывает в IndentedMenuBlockPadding.Left значение -150.0f
419 Вызывает Set("ContentBrowser.AssetViewOptions.Block.Padding", MenuBlockPadding)
420 Вызывает Set("ContentBrowser.AssetViewOptions.Block.IndentedPadding", IndentedMenuBlockPadding)
424 Объявляет — static const FVector2D DefaultIconSize = CoreStyleConstants::Icon24x24;
425 Объявляет — static constexpr float DefaultButtonSize = 56.0f;
427 Объявляет — FToolBarStyle ContentBrowserSourceBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("FVerticalToolBar");
429 Вызывает ContentBrowserSourceBarStyle.SetIconSize(DefaultIconSize)
430 Вызывает ContentBrowserSourceBarStyle.SetUniformBlockWidth(DefaultButtonSize)
431 Вызывает ContentBrowserSourceBarStyle.SetUniformBlockHeight(DefaultButtonSize)
432 Вызывает ContentBrowserSourceBarStyle.SetButtonPadding(FMargin(0.0f, 2.0f))
433 Вызывает ContentBrowserSourceBarStyle.ButtonStyle.SetNormalPadding(FMargin(0.0f))
434 Вызывает ContentBrowserSourceBarStyle.ButtonStyle.SetPressedPadding(FMargin(0.0f))
435 Вызывает ContentBrowserSourceBarStyle.SetBackgroundPadding(FMargin(4.0f))
437 Вызывает Set("ContentBrowser.SourceBar", ContentBrowserSourceBarStyle)
438 Вызывает Set("ContentBrowser.Sources.PanelIcon.Opened", new CORE_IMAGE_BRUSH_SVG("Starship/Common/SidePanelLeft", DefaultIconSize))
439 Вызывает Set("ContentBrowser.Sources.PanelIcon.Closed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/SidePanelLeftClosed", DefaultIconSize))
440 Вызывает Set("ContentBrowser.Sources.ProjectIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-closed", DefaultIconSize))
441 Вызывает Set("ContentBrowser.Sources.CreateIcon", new IMAGE_BRUSH_SVG("Starship/Common/PlaceActors", DefaultIconSize))
446 Объявляет — static constexpr float FilterViewHorizontalPadding = 10.0f;
447 Объявляет — static constexpr float FilterViewVerticalHeaderPadding = FilterViewHorizontalPadding - 6.0f;
449 Вызывает Set("ContentBrowser.VerticalFilterViewHeaderBrush", VerticalFilterViewHeaderBrush)
450 Вызывает Set("ContentBrowser.VerticalFilterViewHeaderPadding", FMargin(FilterViewHorizontalPadding, FilterViewVerticalHeaderPadding))
451 Вызывает Set("ContentBrowser.VerticalFilterViewHeaderTextHeight", CoreStyleConstants::Icon24x24.Y)
453 Вызывает Set("ContentBrowser.VerticalFilterViewBodyBrush", VerticalFilterViewBodyBrush)
456 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1016103"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::~FContentBrowserStyle

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.cpp, строка 459 · function

```
UE::ContentBrowser::Private::FContentBrowserStyle::~FContentBrowserStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1016104"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.h, строка 11 · function

```
bool UE::Editor::ContentBrowser::IsNewStyleEnabled()
```

AST · строки 11–24

```
13 Объявляет — static bool bIsNewStyleEnabled = false;
14 Вызывает UE_CALL_ONCE([&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"))) { ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration.")); bIsNewStyleEnabled = CVar->GetBool(); } })
23 Возвращает bIsNewStyleEnabled
```

<a id="sym-1016105"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled::__anond05482390102

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.h, строка 15 · function

```
UE::Editor::ContentBrowser::IsNewStyleEnabled::__anond05482390102()
```

Лямбда AST · строки 15–21

```
14 Захват лямбды — [&]
16 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")))
18   Вызывает ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration."))
19   Записывает в bIsNewStyleEnabled значение CVar->GetBool()
```

<a id="sym-1016106"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::Get

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.h, строка 33 · prototype

```
FContentBrowserStyle & UE::ContentBrowser::Private::FContentBrowserStyle::Get()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016100)

<a id="sym-1016107"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::GetStyleSetName

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.h, строка 35 · prototype

```
const FName & UE::ContentBrowser::Private::FContentBrowserStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016101)

<a id="sym-1016108"></a>

## UE::ContentBrowser::Private::FContentBrowserStyle::FContentBrowserStyle

Source/Editor/ContentBrowser/Private/ContentBrowserStyle.h, строка 38 · prototype

```
UE::ContentBrowser::Private::FContentBrowserStyle::FContentBrowserStyle()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016102)

<a id="sym-1016109"></a>

## ContentBrowserUtils::ConvertVirtualPathToInvariantPathString

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 88 · function

```
FString ContentBrowserUtils::ConvertVirtualPathToInvariantPathString(const FString & VirtualPath)
```

AST · строки 88–93

```
90 Объявляет — FName ConvertedPath;
91 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(FName(VirtualPath), ConvertedPath)
92 Возвращает ConvertedPath.ToString()
```

<a id="sym-1016110"></a>

## ContentBrowserUtils::VirtualPathPassesBlockLists

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 95 · function

```
bool ContentBrowserUtils::VirtualPathPassesBlockLists(const FContentBrowserItem & Item,const SPathView & PathViewForFiltering)
```

AST · строки 95–135

```
97 Вызывает check(Item.GetInternalPath().IsNone())
99 Объявляет — bool bPasses = false;
101 Перебор — for (const FContentBrowserItemData& ItemData : Item.GetInternalItems())
103   Объявляет — UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource();
104   Если (!ItemDataSource)
106     Переходит к следующей итерации — continue;
109   Объявляет — auto OnSubPath = [&PathViewForFiltering, &bPasses](FName VirtualSubPath, FName InternalPath) { if (InternalPath.IsNone()) { // Keep enumerating, this path only exist virtually e.g. /All/Plugins return true; } const FNameBuilder InternalPathBuilder(InternalPath); if (ContentBrowserDataUtils::PathPassesAttributeFilter(InternalPathBuilder, 0, PathViewForFiltering.GetContentBrowserItemAttributeFilter()) && PathViewForFiltering.InternalPathPassesBlockLists(InternalPathBuilder)) { bPasses = true; // Stop enumerating return false; } return true; };
127   Вызывает ItemDataSource->GetRootPathVirtualTree().EnumerateSubPaths(Item.GetVirtualPath(), OnSubPath, /*bRecurse*/ true)
129   Если (bPasses)
131     Выходит из ближайшего цикла или switch — break;
134 Возвращает bPasses
```

<a id="sym-1016111"></a>

## ContentBrowserUtils::VirtualPathPassesBlockLists::__anon51d05b140102

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 110 · function

```
ContentBrowserUtils::VirtualPathPassesBlockLists::__anon51d05b140102(FName VirtualSubPath, FName InternalPath)
```

Лямбда AST · строки 110–126

```
109 Захват лямбды — [&PathViewForFiltering, &bPasses]
111 Если (InternalPath.IsNone())
114   Возвращает true
117 Объявляет — const FNameBuilder InternalPathBuilder(InternalPath);
118 Если (ContentBrowserDataUtils::PathPassesAttributeFilter(InternalPathBuilder, 0, PathViewForFiltering.GetContentBrowserItemAttributeFilter()) && PathViewForFiltering.InternalPathPassesBlockLists(InternalPathBuilder))
121   Записывает в bPasses значение true
123   Возвращает false
125 Возвращает true
```

<a id="sym-1016112"></a>

## SContentBrowserPopup::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 141 · function

```
SContentBrowserPopup::SLATE_BEGIN_ARGS(SContentBrowserPopup)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1016113"></a>

## SContentBrowserPopup::SLATE_ATTRIBUTE

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 143 · function

```
SContentBrowserPopup::SLATE_ATTRIBUTE(FText,Message)
```

Границы Ctags · строки 143–184

```
152 Записывает в Message значение InArgs._Message
153 Записывает в MessageType значение InArgs._MessageType
155 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10.f) .OnMouseButtonDown(this, &SContentBrowserPopup::OnBorderClicked) .BorderBackgroundColor(this, &SContentBrowserPopup::GetBorderBackgroundColor) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(this, &SContentBrowserPopup::GetDisplayMessageIconBrush) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._Message) .WrapTextAt(450) ] ] ]
```

<a id="sym-1016114"></a>

## SContentBrowserPopup::GetDisplayMessageIconBrush

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 187 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const FSlateBrush * SContentBrowserPopup::GetDisplayMessageIconBrush() const
```

AST · строки 187–212

```
189 Объявляет — FName BrushName = FName(TEXT(""));
190 Выбор ветви — switch (MessageType)
192   Ветка ContentBrowserUtils::EDisplayMessageType::Successful
193     Записывает в BrushName значение FName(TEXT("ContentBrowser.PopupMessageIcon.Check"))
194     Выходит из ближайшего цикла или switch — break;
196   Ветка ContentBrowserUtils::EDisplayMessageType::Info
197     Записывает в BrushName значение FName(TEXT("ContentBrowser.PopupMessageIcon.Info"))
198     Выходит из ближайшего цикла или switch — break;
200   Ветка ContentBrowserUtils::EDisplayMessageType::Warning
201     Записывает в BrushName значение FName(TEXT("Icons.Warning.Solid"))
202     Выходит из ближайшего цикла или switch — break;
204   Ветка ContentBrowserUtils::EDisplayMessageType::Error
205     Записывает в BrushName значение FName(TEXT("Icons.Error.Solid"))
206     Выходит из ближайшего цикла или switch — break;
208   Ветка default
209     Выходит из ближайшего цикла или switch — break;
211 Возвращает UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetBrush(BrushName)
```

<a id="sym-1016115"></a>

## SContentBrowserPopup::DisplayMessage

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 214 · function

```
void SContentBrowserPopup::DisplayMessage(const FText & Message,const FSlateRect & ScreenAnchor,TSharedRef<SWidget> ParentContent,ContentBrowserUtils::EDisplayMessageType InMessageType)
```

AST · строки 214–234

```
216 Объявляет — TSharedRef<SContentBrowserPopup> PopupContent = SNew(SContentBrowserPopup) .Message(Message) .MessageType(InMessageType);
220 Объявляет — const FVector2D ScreenLocation = FVector2D(ScreenAnchor.Left, ScreenAnchor.Top);
221 Объявляет — const bool bFocusImmediately = true;
222 Объявляет — const FVector2D SummonLocationSize = ScreenAnchor.GetSize();
224 Объявляет — TSharedPtr<IMenu> Menu = FSlateApplication::Get().PushMenu( ParentContent, FWidgetPath(), PopupContent, ScreenLocation, FPopupTransitionEffect( FPopupTransitionEffect::TopMenu ), bFocusImmediately, SummonLocationSize);
233 Вызывает PopupContent->SetMenu(Menu)
```

<a id="sym-1016116"></a>

## SContentBrowserPopup::SetMenu

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 237 · function

```
void SContentBrowserPopup::SetMenu(const TSharedPtr<IMenu> & InMenu)
```

Выполняет присваивание Menu из InMenu. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в Menu значение InMenu
```

<a id="sym-1016117"></a>

## SContentBrowserPopup::OnBorderClicked

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 242 · function

```
FReply SContentBrowserPopup::OnBorderClicked(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 242–250

```
244 Если (Menu.IsValid())
246   Вызывает Menu.Pin()->Dismiss()
249 Возвращает FReply::Handled()
```

<a id="sym-1016118"></a>

## SContentBrowserPopup::GetBorderBackgroundColor

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 252 · function

```
FSlateColor SContentBrowserPopup::GetBorderBackgroundColor() const
```

AST · строки 252–255

```
254 Возвращает IsHovered() ? FLinearColor(0.5, 0.5, 0.5, 1) : FLinearColor::White
```

<a id="sym-1016119"></a>

## SContentBrowserConfirmPopup::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 267 · function

```
SContentBrowserConfirmPopup::SLATE_BEGIN_ARGS(SContentBrowserConfirmPopup)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1016120"></a>

## SContentBrowserConfirmPopup::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 270 · function

```
SContentBrowserConfirmPopup::SLATE_ARGUMENT(FText,Prompt)
```

Границы Ctags · строки 270–334

```
289 Записывает в OnYesClicked значение InArgs._OnYesClicked
290 Записывает в OnNoClicked значение InArgs._OnNoClicked
292 Операция — ChildSlot [ SNew(SBorder) . BorderImage(FAppStyle::GetBrush("Menu.Background")) . Padding(10.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 5.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(InArgs._Prompt) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SUniformGridPanel) .SlotPadding(3.f) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Center) .Text(InArgs._YesText) .OnClicked( this, &SContentBrowserConfirmPopup::YesClicked ) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Center) .Text(InArgs._NoText) .OnClicked( this, &SContentBrowserConfirmPopup::NoClicked ) ] ] ] ]
```

<a id="sym-1016121"></a>

## SContentBrowserConfirmPopup::OpenPopup

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 338 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SContentBrowserConfirmPopup::OpenPopup(const TSharedRef<SWidget> & ParentContent)
```

AST · строки 338–348

```
341 Записывает в Menu значение FSlateApplication::Get().PushMenu( ParentContent, FWidgetPath(), SharedThis(this), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TopMenu ) )
```

<a id="sym-1016122"></a>

## SContentBrowserConfirmPopup::YesClicked

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 352 · function

```
FReply SContentBrowserConfirmPopup::YesClicked()
```

AST · строки 352–365

```
354 Если ( OnYesClicked.IsBound() )
356   Вызывает OnYesClicked.Execute()
359 Если (Menu.IsValid())
361   Вызывает Menu.Pin()->Dismiss()
364 Возвращает FReply::Handled()
```

<a id="sym-1016123"></a>

## SContentBrowserConfirmPopup::NoClicked

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 368 · function

```
FReply SContentBrowserConfirmPopup::NoClicked()
```

AST · строки 368–381

```
370 Если ( OnNoClicked.IsBound() )
372   Вызывает OnNoClicked.Execute()
375 Если (Menu.IsValid())
377   Вызывает Menu.Pin()->Dismiss()
380 Возвращает FReply::Handled()
```

<a id="sym-1016124"></a>

## ContentBrowserUtils::DisplayMessage

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 392 · function

```
void ContentBrowserUtils::DisplayMessage(const FText & Message,const FSlateRect & ScreenAnchor,const TSharedRef<SWidget> & ParentContent,EDisplayMessageType InMessageType)
```

Передаёт управление SContentBrowserPopup::DisplayMessage с аргументами Message, ScreenAnchor, ParentContent, InMessageType. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает SContentBrowserPopup::DisplayMessage(Message, ScreenAnchor, ParentContent, InMessageType)
```

<a id="sym-1016125"></a>

## ContentBrowserUtils::DisplayConfirmationPopup

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 397 · function

```
void ContentBrowserUtils::DisplayConfirmationPopup(const FText & Message,const FText & YesString,const FText & NoString,const TSharedRef<SWidget> & ParentContent,const FOnClicked & OnYesClicked,const FOnClicked & OnNoClicked)
```

AST · строки 397–408

```
399 Объявляет — TSharedRef<SContentBrowserConfirmPopup> Popup = SNew(SContentBrowserConfirmPopup) .Prompt(Message) .YesText(YesString) .NoText(NoString) .OnYesClicked( OnYesClicked ) .OnNoClicked( OnNoClicked );
407 Вызывает Popup->OpenPopup(ParentContent)
```

<a id="sym-1016126"></a>

## ContentBrowserUtils::DisplayConfirmationDialog

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 410 · function

```
bool ContentBrowserUtils::DisplayConfirmationDialog(const FText & InTitle,const FText & InMessage)
```

AST · строки 410–413

```
412 Возвращает FMessageDialog::Open(EAppMsgType::YesNo, InMessage, InTitle) == EAppReturnType::Type::Yes
```

<a id="sym-1016127"></a>

## ContentBrowserUtils::GetItemReferencesText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 415 · function

```
FString ContentBrowserUtils::GetItemReferencesText(const TArray<FContentBrowserItem> & Items)
```

AST · строки 415–433

```
417 Объявляет — TArray<FContentBrowserItem> SortedItems = Items;
418 Вызывает SortedItems.Sort([](const FContentBrowserItem& One, const FContentBrowserItem& Two) { return One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0; })
423 Объявляет — FString Result;
424 Перебор — for (const FContentBrowserItem& Item : SortedItems)
426   Если (ensure(!Item.IsFolder()))
428     Вызывает Item.AppendItemReference(Result)
432 Возвращает Result
```

<a id="sym-1016128"></a>

## ContentBrowserUtils::GetItemReferencesText::__anon51d05b140202

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 419 · function

```
ContentBrowserUtils::GetItemReferencesText::__anon51d05b140202(const FContentBrowserItem& One, const FContentBrowserItem& Two)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — []
420 Возвращает One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0
```

<a id="sym-1016129"></a>

## ContentBrowserUtils::GetItemObjectPathText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 435 · function

```
FString ContentBrowserUtils::GetItemObjectPathText(const TArray<FContentBrowserItem> & Items)
```

AST · строки 435–453

```
437 Объявляет — TArray<FContentBrowserItem> SortedItems = Items;
438 Вызывает SortedItems.Sort([](const FContentBrowserItem& One, const FContentBrowserItem& Two) { return One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0; })
443 Объявляет — FString Result;
444 Перебор — for (const FContentBrowserItem& Item : SortedItems)
446   Если (ensure(!Item.IsFolder()))
448     Вызывает Item.AppendItemObjectPath(Result)
452 Возвращает Result
```

<a id="sym-1016130"></a>

## ContentBrowserUtils::GetItemObjectPathText::__anon51d05b140302

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 439 · function

```
ContentBrowserUtils::GetItemObjectPathText::__anon51d05b140302(const FContentBrowserItem& One, const FContentBrowserItem& Two)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — []
440 Возвращает One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0
```

<a id="sym-1016131"></a>

## ContentBrowserUtils::GetItemPackageNameText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 455 · function

```
FString ContentBrowserUtils::GetItemPackageNameText(const TArray<FContentBrowserItem> & Items)
```

AST · строки 455–473

```
457 Объявляет — TArray<FContentBrowserItem> SortedItems = Items;
458 Вызывает SortedItems.Sort([](const FContentBrowserItem& One, const FContentBrowserItem& Two) { return One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0; })
463 Объявляет — FString Result;
464 Перебор — for (const FContentBrowserItem& Item : SortedItems)
466   Если (ensure(!Item.IsFolder()))
468     Вызывает Item.AppendItemPackageName(Result)
472 Возвращает Result
```

<a id="sym-1016132"></a>

## ContentBrowserUtils::GetItemPackageNameText::__anon51d05b140402

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 459 · function

```
ContentBrowserUtils::GetItemPackageNameText::__anon51d05b140402(const FContentBrowserItem& One, const FContentBrowserItem& Two)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — []
460 Возвращает One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0
```

<a id="sym-1016133"></a>

## ContentBrowserUtils::GetFolderReferencesText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 475 · function

```
FString ContentBrowserUtils::GetFolderReferencesText(const TArray<FContentBrowserItem> & Folders)
```

AST · строки 475–502

```
477 Объявляет — TArray<FContentBrowserItem> SortedItems = Folders;
478 Вызывает SortedItems.Sort([](const FContentBrowserItem& One, const FContentBrowserItem& Two) { return One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0; })
483 Объявляет — TStringBuilder<2048> Result;
484 Перебор — for (const FContentBrowserItem& Item : SortedItems)
486   Если (ensure(Item.IsFolder()))
488     Объявляет — FName PackagePath;
489     Если (Item.Legacy_TryGetPackagePath(PackagePath))
491       Если (Result.Len() > 0)
493         Операция — Result << LINE_TERMINATOR
496       Операция — Result << PackagePath
501 Возвращает Result.ToString()
```

<a id="sym-1016134"></a>

## ContentBrowserUtils::GetFolderReferencesText::__anon51d05b140502

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 479 · function

```
ContentBrowserUtils::GetFolderReferencesText::__anon51d05b140502(const FContentBrowserItem& One, const FContentBrowserItem& Two)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — []
480 Возвращает One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0
```

<a id="sym-1016135"></a>

## ContentBrowserUtils::CopyItemReferencesToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 504 · function

```
void ContentBrowserUtils::CopyItemReferencesToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

AST · строки 504–511

```
506 Объявляет — FString Text = GetItemReferencesText(ItemsToCopy);
507 Если (!Text.IsEmpty())
509   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Text)
```

<a id="sym-1016136"></a>

## ContentBrowserUtils::CopyItemObjectPathToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 513 · function

```
void ContentBrowserUtils::CopyItemObjectPathToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

AST · строки 513–520

```
515 Объявляет — FString Text = GetItemObjectPathText(ItemsToCopy);
516 Если (!Text.IsEmpty())
518   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Text)
```

<a id="sym-1016137"></a>

## ContentBrowserUtils::CopyItemPackageNameToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 522 · function

```
void ContentBrowserUtils::CopyItemPackageNameToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

AST · строки 522–529

```
524 Объявляет — FString Text = GetItemPackageNameText(ItemsToCopy);
525 Если (!Text.IsEmpty())
527   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Text)
```

<a id="sym-1016138"></a>

## ContentBrowserUtils::CopyFolderReferencesToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 531 · function

```
void ContentBrowserUtils::CopyFolderReferencesToClipboard(const TArray<FContentBrowserItem> & FoldersToCopy)
```

AST · строки 531–538

```
533 Объявляет — FString Text = GetFolderReferencesText(FoldersToCopy);
534 Если (!Text.IsEmpty())
536   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Text)
```

<a id="sym-1016139"></a>

## ContentBrowserUtils::CopyFilePathsToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 540 · function

```
void ContentBrowserUtils::CopyFilePathsToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

AST · строки 540–572

```
542 Объявляет — TArray<FContentBrowserItem> SortedItems = ItemsToCopy;
543 Вызывает SortedItems.Sort([](const FContentBrowserItem& One, const FContentBrowserItem& Two) { return One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0; })
548 Объявляет — FString ClipboardText;
549 Перебор — for (const FContentBrowserItem& Item : SortedItems)
551   Если (ClipboardText.Len() > 0)
553     Обновляет ClipboardText операцией += с LINE_TERMINATOR
556   Объявляет — FString ItemFilename;
557   Если (Item.GetItemPhysicalPath(ItemFilename) && FPaths::FileExists(ItemFilename))
559     Записывает в ItemFilename значение FPaths::ConvertRelativePathToFull(ItemFilename)
560     Вызывает FPaths::MakePlatformFilename(ItemFilename)
561     Обновляет ClipboardText операцией += с ItemFilename
563   Иначе
567     Обновляет ClipboardText операцией += с FString::Printf(TEXT("%s: No file on disk"), *Item.GetDisplayName().ToString())
571 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-1016140"></a>

## ContentBrowserUtils::CopyFilePathsToClipboard::__anon51d05b140602

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 544 · function

```
ContentBrowserUtils::CopyFilePathsToClipboard::__anon51d05b140602(const FContentBrowserItem& One, const FContentBrowserItem& Two)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — []
545 Возвращает One.GetVirtualPath().Compare(Two.GetVirtualPath()) < 0
```

<a id="sym-1016141"></a>

## ContentBrowserUtils::IsItemDeveloperContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 574 · function

```
bool ContentBrowserUtils::IsItemDeveloperContent(const FContentBrowserItem & InItem)
```

AST · строки 574–578

```
576 Объявляет — const FContentBrowserItemDataAttributeValue IsDeveloperAttributeValue = InItem.GetItemAttribute(ContentBrowserItemAttributes::ItemIsDeveloperContent);
577 Возвращает IsDeveloperAttributeValue.IsValid() && IsDeveloperAttributeValue.GetValue<bool>()
```

<a id="sym-1016142"></a>

## ContentBrowserUtils::IsItemLocalizedContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 580 · function

```
bool ContentBrowserUtils::IsItemLocalizedContent(const FContentBrowserItem & InItem)
```

AST · строки 580–584

```
582 Объявляет — const FContentBrowserItemDataAttributeValue IsLocalizedAttributeValue = InItem.GetItemAttribute(ContentBrowserItemAttributes::ItemIsLocalizedContent);
583 Возвращает IsLocalizedAttributeValue.IsValid() && IsLocalizedAttributeValue.GetValue<bool>()
```

<a id="sym-1016143"></a>

## ContentBrowserUtils::IsItemEngineContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 586 · function

```
bool ContentBrowserUtils::IsItemEngineContent(const FContentBrowserItem & InItem)
```

AST · строки 586–590

```
588 Объявляет — const FContentBrowserItemDataAttributeValue IsEngineAttributeValue = InItem.GetItemAttribute(ContentBrowserItemAttributes::ItemIsEngineContent);
589 Возвращает IsEngineAttributeValue.IsValid() && IsEngineAttributeValue.GetValue<bool>()
```

<a id="sym-1016144"></a>

## ContentBrowserUtils::IsItemProjectContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 592 · function

```
bool ContentBrowserUtils::IsItemProjectContent(const FContentBrowserItem & InItem)
```

AST · строки 592–596

```
594 Объявляет — const FContentBrowserItemDataAttributeValue IsProjectAttributeValue = InItem.GetItemAttribute(ContentBrowserItemAttributes::ItemIsProjectContent);
595 Возвращает IsProjectAttributeValue.IsValid() && IsProjectAttributeValue.GetValue<bool>()
```

<a id="sym-1016145"></a>

## ContentBrowserUtils::IsItemPluginContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 598 · function

```
bool ContentBrowserUtils::IsItemPluginContent(const FContentBrowserItem & InItem)
```

AST · строки 598–602

```
600 Объявляет — const FContentBrowserItemDataAttributeValue IsPluginAttributeValue = InItem.GetItemAttribute(ContentBrowserItemAttributes::ItemIsPluginContent);
601 Возвращает IsPluginAttributeValue.IsValid() && IsPluginAttributeValue.GetValue<bool>()
```

<a id="sym-1016146"></a>

## ContentBrowserUtils::IsItemPluginRootFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 604 · function

```
bool ContentBrowserUtils::IsItemPluginRootFolder(const FContentBrowserItem & InItem)
```

AST · строки 604–622

```
606 Если (!InItem.IsFolder())
608   Возвращает false
610 Объявляет — FName InternalPath = InItem.GetInternalPath();
611 Если (InternalPath.IsNone())
613   Возвращает false
615 Объявляет — FNameBuilder PathBuffer(InternalPath);
616 Объявляет — FStringView Path = PathBuffer.ToView();
617 Если (int32 Index = 0; Path.RightChop(1).FindChar('/', Index) && Index != INDEX_NONE)
619   Возвращает false
621 Возвращает IsItemPluginContent(InItem)
```

<a id="sym-1016147"></a>

## ContentBrowserUtils::TryGetFolderBrushAndShadowName

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 624 · function

```
bool ContentBrowserUtils::TryGetFolderBrushAndShadowName(const FContentBrowserItem & InFolder,FName & OutBrushName,FName & OutShadowBrushName)
```

AST · строки 624–670

```
626 Если (!InFolder.IsValid() || !InFolder.IsFolder())
628   Возвращает false
631 Записывает в OutShadowBrushName значение TEXT("ContentBrowser.FolderItem.DropShadow")
633 Объявляет — FContentBrowserItemDataAttributeValue FolderBrushAttribute = InFolder.GetItemAttribute(ContentBrowserItemAttributes::ItemListViewFolderBrush);
634 Если (FolderBrushAttribute.IsValid())
636   Записывает в OutBrushName значение FolderBrushAttribute.GetValueName()
638 Иначе
640   Объявляет — const bool bDeveloperFolder = IsItemDeveloperContent(InFolder);
641   Объявляет — const bool bCodeFolder = EnumHasAnyFlags(InFolder.GetItemCategory(), EContentBrowserItemFlags::Category_Class);
642   Объявляет — const FContentBrowserItemDataAttributeValue VirtualAttributeValue = InFolder.GetItemAttribute(ContentBrowserItemAttributes::ItemIsCustomVirtualFolder);
643   Объявляет — const bool bVirtualFolder = VirtualAttributeValue.IsValid() && VirtualAttributeValue.GetValue<bool>();
644   Объявляет — const bool bPluginFolder = IsItemPluginRootFolder(InFolder);
646   Если (bDeveloperFolder)
648     Записывает в OutBrushName значение TEXT("ContentBrowser.ListViewDeveloperFolderIcon")
650   Иначе
650     Если (bCodeFolder)
652       Записывает в OutBrushName значение TEXT("ContentBrowser.ListViewCodeFolderIcon")
654     Иначе
654       Если (bVirtualFolder && ShouldShowCustomVirtualFolderIcon())
656         Записывает в OutBrushName значение TEXT("ContentBrowser.ListViewVirtualFolderIcon")
657         Записывает в OutShadowBrushName значение TEXT("ContentBrowser.ListViewVirtualFolderShadow")
659       Иначе
659         Если (bPluginFolder && ShouldShowPluginFolderIcon())
661           Записывает в OutBrushName значение TEXT("ContentBrowser.ListViewPluginFolderIcon")
663         Иначе
665           Записывает в OutBrushName значение TEXT("ContentBrowser.ListViewFolderIcon")
669 Возвращает true
```

<a id="sym-1016148"></a>

## ContentBrowserUtils::TryGetFolderBrushAndShadowNameSmall

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 672 · function

```
bool ContentBrowserUtils::TryGetFolderBrushAndShadowNameSmall(const FContentBrowserItem & InFolder,FName & OutBrushName,FName & OutShadowBrushName)
```

AST · строки 672–718

```
674 Если (!InFolder.IsValid() || !InFolder.IsFolder())
676   Возвращает false
679 Записывает в OutShadowBrushName значение TEXT("ContentBrowser.FolderItem.DropShadow")
681 Объявляет — FContentBrowserItemDataAttributeValue FolderBrushAttribute = InFolder.GetItemAttribute(ContentBrowserItemAttributes::ItemAssetTreeFolderClosedBrush);
682 Если (FolderBrushAttribute.IsValid())
684   Записывает в OutBrushName значение FolderBrushAttribute.GetValueName()
686 Иначе
688   Объявляет — const bool bDeveloperFolder = IsItemDeveloperContent(InFolder);
689   Объявляет — const bool bCodeFolder = EnumHasAnyFlags(InFolder.GetItemCategory(), EContentBrowserItemFlags::Category_Class);
690   Объявляет — const FContentBrowserItemDataAttributeValue VirtualAttributeValue = InFolder.GetItemAttribute(ContentBrowserItemAttributes::ItemIsCustomVirtualFolder);
691   Объявляет — const bool bVirtualFolder = VirtualAttributeValue.IsValid() && VirtualAttributeValue.GetValue<bool>();
692   Объявляет — const bool bPluginFolder = IsItemPluginRootFolder(InFolder);
694   Если (bDeveloperFolder)
696     Записывает в OutBrushName значение TEXT("ContentBrowser.AssetTreeFolderClosedDeveloper")
698   Иначе
698     Если (bCodeFolder)
700       Записывает в OutBrushName значение TEXT("ContentBrowser.AssetTreeFolderClosedCode")
702     Иначе
702       Если (bVirtualFolder && ShouldShowCustomVirtualFolderIcon())
704         Записывает в OutBrushName значение TEXT("ContentBrowser.AssetTreeFolderClosedVirtual")
705         Записывает в OutShadowBrushName значение TEXT("ContentBrowser.ListViewVirtualFolderShadow")
707       Иначе
707         Если (bPluginFolder && ShouldShowPluginFolderIcon())
709           Записывает в OutBrushName значение TEXT("ContentBrowser.AssetTreeFolderClosedPluginRoot")
711         Иначе
713           Записывает в OutBrushName значение TEXT("ContentBrowser.AssetTreeFolderClosed")
717 Возвращает true
```

<a id="sym-1016149"></a>

## ContentBrowserUtils::IsCollectionPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 720 · function

```
bool ContentBrowserUtils::IsCollectionPath(const FString & InPath,TSharedPtr<ICollectionContainer> * OutCollectionContainer,FName * OutCollectionName,ECollectionShareType::Type * OutCollectionShareType)
```

AST · строки 720–750

```
722 Объявляет — static const FString CollectionsRootPrefix = TEXT("/Collections/");
723 Если (InPath.StartsWith(CollectionsRootPrefix))
725   Объявляет — TArray<FString> PathParts;
726   Вызывает InPath.ParseIntoArray(PathParts, TEXT("/"))
727   Вызывает check(PathParts.Num() > 3)
730   Если (OutCollectionContainer)
732     Записывает в *OutCollectionContainer значение FCollectionManagerModule::GetModule().Get().FindCollectionContainer(FName(PathParts[1], FNAME_Find))
736   Если (OutCollectionShareType)
738     Записывает в *OutCollectionShareType значение ECollectionShareType::FromString(*PathParts[2])
742   Если (OutCollectionName)
744     Записывает в *OutCollectionName значение FName(*PathParts[3])
747   Возвращает true
749 Возвращает false
```

<a id="sym-1016150"></a>

## ContentBrowserUtils::CountPathTypes

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 752 · function

```
void ContentBrowserUtils::CountPathTypes(const TArray<FString> & InPaths,int32 & OutNumAssetPaths,int32 & OutNumClassPaths)
```

AST · строки 752–770

```
754 Объявляет — static const FString ClassesRootPrefix = TEXT("/Classes_");
756 Записывает в OutNumAssetPaths значение 0
757 Записывает в OutNumClassPaths значение 0
759 Перебор — for(const FString& Path : InPaths)
761   Если (Path.StartsWith(ClassesRootPrefix))
763     Операция — ++OutNumClassPaths
765   Иначе
767     Операция — ++OutNumAssetPaths
```

<a id="sym-1016151"></a>

## ContentBrowserUtils::CountPathTypes

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 772 · function

```
void ContentBrowserUtils::CountPathTypes(const TArray<FName> & InPaths,int32 & OutNumAssetPaths,int32 & OutNumClassPaths)
```

AST · строки 772–790

```
774 Объявляет — static const FString ClassesRootPrefix = TEXT("/Classes_");
776 Записывает в OutNumAssetPaths значение 0
777 Записывает в OutNumClassPaths значение 0
779 Перебор — for(const FName& Path : InPaths)
781   Если (Path.ToString().StartsWith(ClassesRootPrefix))
783     Операция — ++OutNumClassPaths
785   Иначе
787     Операция — ++OutNumAssetPaths
```

<a id="sym-1016152"></a>

## ContentBrowserUtils::CountItemTypes

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 792 · function

```
void ContentBrowserUtils::CountItemTypes(const TArray<FAssetData> & InItems,int32 & OutNumAssetItems,int32 & OutNumClassItems)
```

AST · строки 792–809

```
794 Записывает в OutNumAssetItems значение 0
795 Записывает в OutNumClassItems значение 0
797 Объявляет — const FTopLevelAssetPath ClassPath(TEXT("/Script/CoreUObject"), TEXT("Class"));
798 Перебор — for(const FAssetData& Item : InItems)
800   Если (Item.AssetClassPath == ClassPath)
802     Операция — ++OutNumClassItems
804   Иначе
806     Операция — ++OutNumAssetItems
```

<a id="sym-1016153"></a>

## ContentBrowserUtils::GetExploreFolderText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 811 · function

```
FText ContentBrowserUtils::GetExploreFolderText()
```

AST · строки 811–816

```
813 Объявляет — FFormatNamedArguments Args;
814 Вызывает Args.Add(TEXT("FileManagerName"), FPlatformMisc::GetFileManagerName())
815 Возвращает FText::Format(NSLOCTEXT("GenericPlatform", "ShowInFileManager", "Show in {FileManagerName}"), Args)
```

<a id="sym-1016154"></a>

## ContentBrowserUtils::ExploreFolders

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 818 · function

```
void ContentBrowserUtils::ExploreFolders(const TArray<FContentBrowserItem> & InItems,const TSharedRef<SWidget> & InParentContent)
```

AST · строки 818–854

```
820 Объявляет — TArray<FString> ExploreItems;
822 Перебор — for (const FContentBrowserItem& SelectedItem : InItems)
824   Объявляет — FString ItemFilename;
825   Если (SelectedItem.GetItemPhysicalPath(ItemFilename))
827     Объявляет — const bool bExists = SelectedItem.IsFile() ? FPaths::FileExists(ItemFilename) : FPaths::DirectoryExists(ItemFilename);
828     Если (bExists)
830       Вызывает ExploreItems.Add(IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ItemFilename))
835 Объявляет — const int32 BatchSize = 10;
836 Объявляет — const FText FileManagerName = FPlatformMisc::GetFileManagerName();
837 Объявляет — const bool bHasMultipleBatches = ExploreItems.Num() > BatchSize;
838 Цикл — for (int32 i = 0; i < ExploreItems.Num(); ++i)
840   Объявляет — bool bIsBatchBoundary = (i % BatchSize) == 0;
841   Если (bHasMultipleBatches && bIsBatchBoundary)
843     Объявляет — int32 RemainingCount = ExploreItems.Num() - i;
844     Объявляет — int32 NextCount = FMath::Min(BatchSize, RemainingCount);
845     Объявляет — FText Prompt = FText::Format(LOCTEXT("ExecuteExploreConfirm", "Show {0} {0}|plural(one=item,other=items) in {1}?\nThere {2}|plural(one=is,other=are) {2} remaining."), NextCount, FileManagerName, RemainingCount);
846     Если (FMessageDialog::Open(EAppMsgType::YesNo, Prompt) != EAppReturnType::Yes)
848       Завершает вызов без значения
852   Вызывает FPlatformProcess::ExploreFolder(*ExploreItems[i])
```

<a id="sym-1016155"></a>

## ContentBrowserUtils::CanExploreFolders

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 856 · function

```
bool ContentBrowserUtils::CanExploreFolders(const TArray<FContentBrowserItem> & InItems)
```

AST · строки 856–872

```
858 Перебор — for (const FContentBrowserItem& SelectedItem : InItems)
860   Объявляет — FString ItemFilename;
861   Если (SelectedItem.GetItemPhysicalPath(ItemFilename))
863     Объявляет — const bool bExists = SelectedItem.IsFile() ? FPaths::FileExists(ItemFilename) : FPaths::DirectoryExists(ItemFilename);
864     Если (bExists)
866       Возвращает true
871 Возвращает false
```

<a id="sym-1016156"></a>

## ContentBrowserUtils::ConvertLegacySelectionToItems

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 874 · function

```
TArray<FContentBrowserItem> ContentBrowserUtils::ConvertLegacySelectionToItems(TArrayView<const FAssetData> InAssets,TArrayView<const FString> InFolders)
```

AST · строки 874–955

```
876 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
878 Объявляет — TArray<FContentBrowserItem> Items;
879 Вызывает Items.Reserve(InAssets.Num() + InFolders.Num())
881 Если (!InAssets.IsEmpty())
883   Объявляет — const TSharedRef<FPathPermissionList>& FolderPermissions = FAssetToolsModule::GetModule().Get().GetFolderPermissionList();
885   Объявляет — TArray<FName> VirtualPaths;
886   Вызывает VirtualPaths.Reserve(InAssets.Num())
888   Объявляет — auto AppendVirtualPath = [&VirtualPaths](FName VirtualPath) { VirtualPaths.Add(VirtualPath); return true; };
894   Перебор — for (const FAssetData& AssetData : InAssets)
896     Если (FolderPermissions->PassesStartsWithFilter(AssetData.GetObjectPathString()))
898       Объявляет — const int32 PreviousNumVirtualPaths = VirtualPaths.Num();
899       Вызывает ContentBrowserData->Legacy_TryConvertAssetDataToVirtualPaths(AssetData, /*UseFolderPaths*/false, AppendVirtualPath)
900       Если (VirtualPaths.Num() > PreviousNumVirtualPaths)
903         Переходит к следующей итерации — continue;
907     Объявляет — TArray<FContentBrowserItemPath> Aliases = ContentBrowserData->GetAliasesForPath(*AssetData.GetObjectPathString());
908     Перебор — for (const FContentBrowserItemPath& Alias : Aliases)
910       Если (FolderPermissions->PassesStartsWithFilter(Alias.GetInternalPathName()))
912         Вызывает VirtualPaths.Add(Alias.GetVirtualPathName())
913         Выходит из ближайшего цикла или switch — break;
918   Перебор — for (const FName& VirtualPath : VirtualPaths)
920     Объявляет — FContentBrowserItem ItemToSync = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFiles);
921     Если (ItemToSync.IsValid())
923       Вызывает Items.Add(MoveTemp(ItemToSync))
928 Если (!InFolders.IsEmpty())
930   Объявляет — TArray<FName> VirtualPaths;
931   Вызывает VirtualPaths.Reserve(InFolders.Num())
933   Объявляет — auto AppendVirtualPath = [&VirtualPaths](FName VirtualPath) { VirtualPaths.Add(VirtualPath); return true; };
939   Перебор — for (const FString& Folder : InFolders)
941     Вызывает ContentBrowserData->Legacy_TryConvertPackagePathToVirtualPaths(*Folder, AppendVirtualPath)
944   Перебор — for (const FName& VirtualPath : VirtualPaths)
946     Объявляет — FContentBrowserItem ItemToSync = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFolders);
947     Если (ItemToSync.IsValid())
949       Вызывает Items.Add(MoveTemp(ItemToSync))
954 Возвращает Items
```

<a id="sym-1016157"></a>

## ContentBrowserUtils::ConvertLegacySelectionToItems::__anon51d05b140702

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 889 · function

```
ContentBrowserUtils::ConvertLegacySelectionToItems::__anon51d05b140702(FName VirtualPath)
```

Лямбда AST · строки 889–892

```
888 Захват лямбды — [&VirtualPaths]
890 Вызывает VirtualPaths.Add(VirtualPath)
891 Возвращает true
```

<a id="sym-1016158"></a>

## ContentBrowserUtils::ConvertLegacySelectionToItems::__anon51d05b140802

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 934 · function

```
ContentBrowserUtils::ConvertLegacySelectionToItems::__anon51d05b140802(FName VirtualPath)
```

Лямбда AST · строки 934–937

```
933 Захват лямбды — [&VirtualPaths]
935 Вызывает VirtualPaths.Add(VirtualPath)
936 Возвращает true
```

<a id="sym-1016159"></a>

## ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 957 · function

```
void ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter(const FARFilter & InAssetFilter,const TSharedPtr<FPathPermissionList> & InAssetClassPermissionList,const TSharedPtr<FPathPermissionList> & InFolderPermissionList,FContentBrowserDataFilter & OutDataFilter)
```

AST с фрагментами · строки 957–997

```
959 Если (InAssetFilter.SoftObjectPaths.Num() > 0 || InAssetFilter.TagsAndValues.Num() > 0 || InAssetFilter.bIncludeOnlyOnDiskAssets)
961   Объявляет — FContentBrowserDataObjectFilter& ObjectFilter = OutDataFilter.ExtraFilters.FindOrAddFilter<FContentBrowserDataObjectFilter>();
962   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: Modify this API to also use FSoftObjectPath with deprecation ObjectFilter.ObjectNamesToInclude = UE::SoftObjectPath::Private::ConvertSoftObjectPaths(InAssetFilter.SoftObjectPaths);
965   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ObjectFilter.TagsAndValuesToInclude = InAssetFilter.TagsAndValues;
967   Записывает в ObjectFilter.bOnDiskObjectsOnly значение InAssetFilter.bIncludeOnlyOnDiskAssets
970 Если (InAssetFilter.PackageNames.Num() > 0 || InAssetFilter.PackagePaths.Num() > 0 || (InFolderPermissionList && InFolderPermissionList->HasFiltering()))
972   Объявляет — FContentBrowserDataPackageFilter& PackageFilter = OutDataFilter.ExtraFilters.FindOrAddFilter<FContentBrowserDataPackageFilter>();
973   Записывает в PackageFilter.PackageNamesToInclude значение InAssetFilter.PackageNames
974   Записывает в PackageFilter.PackagePathsToInclude значение InAssetFilter.PackagePaths
975   Записывает в PackageFilter.bRecursivePackagePathsToInclude значение InAssetFilter.bRecursivePaths
976   Записывает в PackageFilter.PathPermissionList значение InFolderPermissionList
979 Если (InAssetFilter.ClassPaths.Num() > 0 || (InAssetClassPermissionList && InAssetClassPermissionList->HasFiltering()))
981   Объявляет — FContentBrowserDataClassFilter& ClassFilter = OutDataFilter.ExtraFilters.FindOrAddFilter<FContentBrowserDataClassFilter>();
982   Перебор — for (FTopLevelAssetPath ClassPathName : InAssetFilter.ClassPaths)
984     Вызывает ClassFilter.ClassNamesToInclude.Add(ClassPathName.ToString())
986   Записывает в ClassFilter.bRecursiveClassNamesToInclude значение InAssetFilter.bRecursiveClasses
987   Если (InAssetFilter.bRecursiveClasses)
989     Перебор — for (FTopLevelAssetPath ClassPathName : InAssetFilter.RecursiveClassPathsExclusionSet)
991       Вызывает ClassFilter.ClassNamesToExclude.Add(ClassPathName.ToString())
993     Записывает в ClassFilter.bRecursiveClassNamesToExclude значение false
995   Записывает в ClassFilter.ClassPermissionList значение InAssetClassPermissionList
```

<a id="sym-1016160"></a>

## ContentBrowserUtils::GetCombinedFolderPermissionList

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 999 · function

```
TSharedPtr<FPathPermissionList> ContentBrowserUtils::GetCombinedFolderPermissionList(const TSharedPtr<FPathPermissionList> & FolderPermissionList,const TSharedPtr<FPathPermissionList> & WritableFolderPermissionList)
```

AST · строки 999–1025

```
1001 Объявляет — TSharedPtr<FPathPermissionList> CombinedFolderPermissionList;
1003 Объявляет — const bool bHidingFolders = FolderPermissionList && FolderPermissionList->HasFiltering();
1004 Объявляет — const bool bHidingReadOnlyFolders = WritableFolderPermissionList && WritableFolderPermissionList->HasFiltering();
1005 Если (bHidingFolders || bHidingReadOnlyFolders)
1007   Записывает в CombinedFolderPermissionList значение MakeShared<FPathPermissionList>()
1009   Если (bHidingReadOnlyFolders && bHidingFolders)
1011     Объявляет — FPathPermissionList IntersectedFilter = FolderPermissionList->CombinePathFilters(*WritableFolderPermissionList.Get());
1012     Вызывает CombinedFolderPermissionList->Append(IntersectedFilter)
1014   Иначе
1014     Если (bHidingReadOnlyFolders)
1016       Вызывает CombinedFolderPermissionList->Append(*WritableFolderPermissionList)
1018     Иначе
1018       Если (bHidingFolders)
1020         Вызывает CombinedFolderPermissionList->Append(*FolderPermissionList)
1024 Возвращает CombinedFolderPermissionList
```

<a id="sym-1016161"></a>

## ContentBrowserUtils::CanDeleteFromAssetView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1027 · function

```
bool ContentBrowserUtils::CanDeleteFromAssetView(TWeakPtr<SAssetView> AssetView,FText * OutErrorMsg)
```

AST · строки 1027–1041

```
1029 Если (TSharedPtr<SAssetView> AssetViewPin = AssetView.Pin())
1031   Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetViewPin->GetSelectedItems();
1033   Объявляет — bool bCanDelete = false;
1034   Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
1036     Обновляет bCanDelete операцией |= с SelectedItem.CanDelete(OutErrorMsg)
1038   Возвращает bCanDelete
1040 Возвращает false
```

<a id="sym-1016162"></a>

## ContentBrowserUtils::CanRenameFromAssetView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1043 · function

```
bool ContentBrowserUtils::CanRenameFromAssetView(TWeakPtr<SAssetView> AssetView,FText * OutErrorMsg)
```

AST · строки 1043–1051

```
1045 Если (TSharedPtr<SAssetView> AssetViewPin = AssetView.Pin())
1047   Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetViewPin->GetSelectedItems();
1048   Возвращает SelectedItems.Num() == 1 && SelectedItems[0].CanRename(nullptr, OutErrorMsg) && !AssetViewPin->IsThumbnailEditMode()
1050 Возвращает false
```

<a id="sym-1016163"></a>

## ContentBrowserUtils::CanDeleteFromPathView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1053 · function

```
bool ContentBrowserUtils::CanDeleteFromPathView(TWeakPtr<SPathView> PathView,FText * OutErrorMsg)
```

AST · строки 1053–1067

```
1055 Если (TSharedPtr<SPathView> PathViewPin = PathView.Pin())
1057   Объявляет — const TArray<FContentBrowserItem> SelectedItems = PathViewPin->GetSelectedFolderItems();
1059   Объявляет — bool bCanDelete = false;
1060   Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
1062     Обновляет bCanDelete операцией |= с SelectedItem.CanDelete(OutErrorMsg)
1064   Возвращает bCanDelete
1066 Возвращает false
```

<a id="sym-1016164"></a>

## ContentBrowserUtils::CanRenameFromPathView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1069 · function

```
bool ContentBrowserUtils::CanRenameFromPathView(TWeakPtr<SPathView> PathView,FText * OutErrorMsg)
```

AST · строки 1069–1077

```
1071 Если (TSharedPtr<SPathView> PathViewPin = PathView.Pin())
1073   Объявляет — const TArray<FContentBrowserItem> SelectedItems = PathViewPin->GetSelectedFolderItems();
1074   Возвращает SelectedItems.Num() == 1 && SelectedItems[0].CanRename(nullptr, OutErrorMsg)
1076 Возвращает false
```

<a id="sym-1016165"></a>

## ContentBrowserUtils::GetInvariantPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1079 · function

```
FName ContentBrowserUtils::GetInvariantPath(const FContentBrowserItemPath & ItemPath)
```

AST · строки 1079–1096

```
1081 Если (!ItemPath.HasInternalPath())
1083   Объявляет — FName InvariantPath;
1084   Объявляет — const EContentBrowserPathType AssetPathType = IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(ItemPath.GetVirtualPathName(), InvariantPath);
1085   Если (AssetPathType == EContentBrowserPathType::Virtual)
1087     Возвращает InvariantPath
1089   Иначе
1091     Возвращает NAME_None
1095 Возвращает ItemPath.GetInternalPathName()
```

<a id="sym-1016166"></a>

## ContentBrowserUtils::GetIsFolderVisibleFlags

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1098 · function

```
EContentBrowserIsFolderVisibleFlags ContentBrowserUtils::GetIsFolderVisibleFlags(const bool bDisplayEmpty)
```

AST с фрагментами · строки 1098–1103

```
1100 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EContentBrowserIsFolderVisibleFlags::Default | (bDisplayEmpty ? EContentBrowserIsFolderVisibleFlags::None : EContentBrowserIsFolderVisibleFlags::HideEmptyFolders);
1102 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1016167"></a>

## ContentBrowserUtils::IsFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1105 · function

```
bool ContentBrowserUtils::IsFavoriteFolder(const FString & FolderPath)
```

AST · строки 1105–1108

```
1107 Возвращает IsFavoriteFolder(FContentBrowserItemPath(FolderPath, EContentBrowserPathType::Virtual))
```

<a id="sym-1016168"></a>

## ContentBrowserUtils::IsFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1110 · function

```
bool ContentBrowserUtils::IsFavoriteFolder(const FContentBrowserItemPath & FolderPath)
```

AST · строки 1110–1126

```
1112 Объявляет — const FName InvariantPath = ContentBrowserUtils::GetInvariantPath(FolderPath);
1113 Если (!InvariantPath.IsNone())
1115   Если (const UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get())
1117     Объявляет — const FContentBrowserFavoriteItem Favorite { .Path = InvariantPath.ToString() };
1121     Возвращает FavoriteSettings->FavoriteItems.Contains(Favorite)
1125 Возвращает false
```

<a id="sym-1016169"></a>

## ContentBrowserUtils::AddFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1128 · function

```
void ContentBrowserUtils::AddFavoriteFolder(const FString & FolderPath,bool bFlushConfig)
```

AST · строки 1128–1131

```
1130 Вызывает AddFavoriteFolder(FContentBrowserItemPath(FolderPath, EContentBrowserPathType::Virtual))
```

<a id="sym-1016170"></a>

## ContentBrowserUtils::AddFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1133 · function

```
void ContentBrowserUtils::AddFavoriteFolder(const FContentBrowserItemPath & FolderPath)
```

AST · строки 1133–1137

```
1136 Вызывает InsertFavoriteFolder(FolderPath, FContentBrowserItemPath(), EItemDropZone::OntoItem)
```

<a id="sym-1016171"></a>

## ContentBrowserUtils::InsertFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1139 · function

```
void ContentBrowserUtils::InsertFavoriteFolder(const FContentBrowserItemPath & InFolderPath,const FContentBrowserItemPath & InFolderContext,EItemDropZone InPositionContext)
```

AST · строки 1139–1206

```
1141 Объявляет — const FName InvariantPath = ContentBrowserUtils::GetInvariantPath(InFolderPath);
1142 Если (InvariantPath.IsNone())
1144   Завершает вызов без значения
1147 Объявляет — const FName TargetFolderPath = ContentBrowserUtils::GetInvariantPath(InFolderContext);
1148 Объявляет — const FString TargetFolder = TargetFolderPath.ToString();
1151 Если (InvariantPath == TargetFolderPath)
1153   Завершает вызов без значения
1156 Объявляет — UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get();
1157 Если (!FavoriteSettings)
1159   Завершает вызов без значения
1162 Объявляет — FContentBrowserFavoriteItem FavoriteItem { .Path = InvariantPath.ToString() };
1166 Объявляет — const int32 CurrentIndex = FavoriteSettings->FavoriteItems.Find(FavoriteItem);
1169 Если (CurrentIndex != INDEX_NONE)
1171   Завершает вызов без значения
1174 Объявляет — int32 TargetIndex = INDEX_NONE;
1175 Если (!TargetFolderPath.IsNone())
1177   Объявляет — const FContentBrowserFavoriteItem TargetItem { .Path = TargetFolder };
1182   Записывает в TargetIndex значение FavoriteSettings->FavoriteItems.Find(TargetItem)
1185   Если (TargetIndex == INDEX_NONE)
1187     Завершает вызов без значения
1192 Если (TargetIndex == INDEX_NONE)
1194   Вызывает FavoriteSettings->FavoriteItems.Add(FavoriteItem)
1196 Иначе
1198   Вызывает FavoriteSettings->FavoriteItems.Insert( FavoriteItem, InPositionContext == EItemDropZone::AboveItem ? TargetIndex : TargetIndex + 1 )
1204 Вызывает FavoriteSettings->SaveConfig()
1205 Вызывает FContentBrowserSingleton::Get().BroadcastFavoritesChanged(InFolderPath, /** Added */true)
```

<a id="sym-1016172"></a>

## ContentBrowserUtils::MoveFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1208 · function

```
void ContentBrowserUtils::MoveFavoriteFolder(const FContentBrowserItemPath & InFolderPath,const FContentBrowserItemPath & InFolderContext,EItemDropZone InPositionContext)
```

AST · строки 1208–1284

```
1210 Объявляет — const FName InvariantPath = ContentBrowserUtils::GetInvariantPath(InFolderPath);
1211 Если (InvariantPath.IsNone())
1213   Завершает вызов без значения
1216 Объявляет — const FName TargetFolderPath = ContentBrowserUtils::GetInvariantPath(InFolderContext);
1217 Объявляет — const FString TargetFolder = TargetFolderPath.ToString();
1220 Если (InvariantPath == TargetFolderPath)
1222   Завершает вызов без значения
1225 Объявляет — UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get();
1226 Если (!FavoriteSettings)
1228   Завершает вызов без значения
1231 Объявляет — FContentBrowserFavoriteItem FavoriteItem { .Path = InvariantPath.ToString() };
1235 Объявляет — const int32 CurrentIndex = FavoriteSettings->FavoriteItems.Find(FavoriteItem);
1238 Если (CurrentIndex == INDEX_NONE)
1240   Завершает вызов без значения
1243 Объявляет — int32 TargetIndex = INDEX_NONE;
1244 Если (!TargetFolderPath.IsNone())
1246   Объявляет — const FContentBrowserFavoriteItem TargetItem { .Path = TargetFolder };
1251   Записывает в TargetIndex значение FavoriteSettings->FavoriteItems.Find(TargetItem)
1254   Если (TargetIndex == INDEX_NONE)
1256     Завершает вызов без значения
1261 Записывает в FavoriteItem значение FavoriteSettings->FavoriteItems[CurrentIndex]
1262 Вызывает FavoriteSettings->FavoriteItems.RemoveAt(CurrentIndex, EAllowShrinking::No)
1265 Если (TargetIndex == INDEX_NONE)
1267   Вызывает FavoriteSettings->FavoriteItems.Add(FavoriteItem)
1269 Иначе
1271   Если (TargetIndex > CurrentIndex)
1273     Обновляет TargetIndex операцией -= с 1
1276   Вызывает FavoriteSettings->FavoriteItems.Insert( FavoriteItem, InPositionContext == EItemDropZone::AboveItem ? TargetIndex : TargetIndex + 1 )
1282 Вызывает FavoriteSettings->SaveConfig()
1283 Вызывает FContentBrowserSingleton::Get().BroadcastFavoritesChanged(InFolderPath, /** Added */false)
```

<a id="sym-1016173"></a>

## ContentBrowserUtils::FindFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1286 · function

```
FContentBrowserFavoriteItem * ContentBrowserUtils::FindFavoriteFolder(const FContentBrowserItemPath & InFolderPath)
```

AST · строки 1286–1306

```
1288 Объявляет — const FName InvariantPath = ContentBrowserUtils::GetInvariantPath(InFolderPath);
1289 Если (InvariantPath.IsNone())
1291   Возвращает nullptr
1294 Объявляет — UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get();
1295 Если (!FavoriteSettings)
1297   Возвращает nullptr
1300 Возвращает FavoriteSettings->FavoriteItems.FindByPredicate( [Path = InvariantPath.ToString()](const FContentBrowserFavoriteItem& InItem) { return InItem.Path.Equals(Path); } )
```

<a id="sym-1016174"></a>

## ContentBrowserUtils::FindFavoriteFolder::__anon51d05b140902

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1302 · function

```
ContentBrowserUtils::FindFavoriteFolder::__anon51d05b140902(const FContentBrowserFavoriteItem& InItem)
```

Лямбда AST · строки 1302–1304

```
1301 Захват лямбды — [Path = InvariantPath.ToString()]
1303 Возвращает InItem.Path.Equals(Path)
```

<a id="sym-1016175"></a>

## ContentBrowserUtils::RemoveFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1308 · function

```
void ContentBrowserUtils::RemoveFavoriteFolder(const FContentBrowserItemPath & FolderPath)
```

AST · строки 1308–1332

```
1310 Объявляет — const FName InvariantPath = ContentBrowserUtils::GetInvariantPath(FolderPath);
1311 Если (InvariantPath.IsNone())
1313   Завершает вызов без значения
1316 Объявляет — UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get();
1317 Если (!FavoriteSettings)
1319   Завершает вызов без значения
1322 Объявляет — const FContentBrowserFavoriteItem FavoriteItem { .Path = InvariantPath.ToString() };
1327 Если (FavoriteSettings->FavoriteItems.Remove(FavoriteItem) > 0)
1329   Вызывает FavoriteSettings->SaveConfig()
1330   Вызывает FContentBrowserSingleton::Get().BroadcastFavoritesChanged(FolderPath, false)
```

<a id="sym-1016176"></a>

## ContentBrowserUtils::RemoveFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1334 · function

```
void ContentBrowserUtils::RemoveFavoriteFolder(const FString & FolderPath,bool bFlushConfig)
```

AST · строки 1334–1337

```
1336 Вызывает RemoveFavoriteFolder(FContentBrowserItemPath(FolderPath, EContentBrowserPathType::Virtual))
```

<a id="sym-1016177"></a>

## ContentBrowserUtils::GetFavoriteFolders

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1339 · function

```
TArray<FString> ContentBrowserUtils::GetFavoriteFolders()
```

AST · строки 1339–1351

```
1341 Объявляет — TArray<FString> FavoriteFolders;
1342 Если (const UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get())
1344   Вызывает FavoriteFolders.Reserve(FavoriteSettings->FavoriteItems.Num())
1345   Перебор — for (const FContentBrowserFavoriteItem& FavoriteItem : FavoriteSettings->FavoriteItems)
1347     Вызывает FavoriteFolders.Emplace(FavoriteItem.Path)
1350 Возвращает FavoriteFolders
```

<a id="sym-1016178"></a>

## ContentBrowserUtils::AddShowPrivateContentFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1353 · function

```
void ContentBrowserUtils::AddShowPrivateContentFolder(const FStringView VirtualFolderPath,const FName Owner)
```

AST · строки 1353–1370

```
1355 Объявляет — FContentBrowserSingleton& ContentBrowserSingleton = FContentBrowserSingleton::Get();
1357 Если (!ContentBrowserSingleton.IsFolderShowPrivateContentToggleable(VirtualFolderPath))
1359   Завершает вызов без значения
1362 Объявляет — FName InvariantPath;
1363 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(VirtualFolderPath, InvariantPath)
1365 Объявляет — const TSharedPtr<FPathPermissionList>& ShowPrivateContentPermissionList = ContentBrowserSingleton.GetShowPrivateContentPermissionList();
1367 Вызывает ShowPrivateContentPermissionList->AddAllowListItem(Owner, InvariantPath)
1369 Вызывает ContentBrowserSingleton.SetPrivateContentPermissionListDirty()
```

<a id="sym-1016179"></a>

## ContentBrowserUtils::RemoveShowPrivateContentFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1372 · function

```
void ContentBrowserUtils::RemoveShowPrivateContentFolder(const FStringView VirtualFolderPath,const FName Owner)
```

AST · строки 1372–1389

```
1374 Объявляет — FContentBrowserSingleton& ContentBrowserSingleton = FContentBrowserSingleton::Get();
1376 Если (!ContentBrowserSingleton.IsFolderShowPrivateContentToggleable(VirtualFolderPath))
1378   Завершает вызов без значения
1381 Объявляет — FName InvariantPath;
1382 Вызывает IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(VirtualFolderPath, InvariantPath)
1384 Объявляет — const TSharedPtr<FPathPermissionList>& ShowPrivateContentPermissionList = ContentBrowserSingleton.GetShowPrivateContentPermissionList();
1386 Вызывает ShowPrivateContentPermissionList->RemoveAllowListItem(Owner, InvariantPath)
1388 Вызывает ContentBrowserSingleton.SetPrivateContentPermissionListDirty()
```

<a id="sym-1016180"></a>

## ContentBrowserUtils::ShouldShowCustomVirtualFolderIcon

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1396 · function

```
bool ContentBrowserUtils::ShouldShowCustomVirtualFolderIcon()
```

Возвращает результат CVarShowCustomVirtualFolderIcon->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает CVarShowCustomVirtualFolderIcon->GetBool()
```

<a id="sym-1016181"></a>

## ContentBrowserUtils::ShouldShowPluginFolderIcon

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1406 · function

```
bool ContentBrowserUtils::ShouldShowPluginFolderIcon()
```

Возвращает результат CVarShowPluginFolderIcon->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1409

```
1408 Возвращает CVarShowPluginFolderIcon->GetBool()
```

<a id="sym-1016182"></a>

## ContentBrowserUtils::ShouldShowRedirectors

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1411 · function

```
bool ContentBrowserUtils::ShouldShowRedirectors(TSharedPtr<SFilterList> Filters)
```

AST · строки 1411–1422

```
1413 Если (Filters.IsValid())
1415   Объявляет — TSharedPtr<FFrontendFilter> ShowRedirectorsFilter = Filters->GetFrontendFilter(TEXT("ShowRedirectorsBackend"));
1416   Если (ShowRedirectorsFilter.IsValid())
1418     Возвращает Filters->IsFrontendFilterActive(ShowRedirectorsFilter)
1421 Возвращает false
```

<a id="sym-1016183"></a>

## ContentBrowserUtils::GetContentBrowserConfig

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1424 · function

```
FContentBrowserInstanceConfig * ContentBrowserUtils::GetContentBrowserConfig(FName InstanceName)
```

AST · строки 1424–1438

```
1426 Если (InstanceName.IsNone())
1428   Возвращает nullptr
1431 Объявляет — FContentBrowserInstanceConfig* Config = UContentBrowserConfig::Get()->Instances.Find(InstanceName);
1432 Если (Config == nullptr)
1434   Возвращает nullptr
1437 Возвращает Config
```

<a id="sym-1016184"></a>

## ContentBrowserUtils::GetPathViewConfig

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1440 · function

```
FPathViewConfig * ContentBrowserUtils::GetPathViewConfig(FName InstanceName)
```

AST · строки 1440–1454

```
1442 Если (InstanceName.IsNone())
1444   Возвращает nullptr
1447 Объявляет — FContentBrowserInstanceConfig* Config = UContentBrowserConfig::Get()->Instances.Find(InstanceName);
1448 Если (Config == nullptr)
1450   Возвращает nullptr
1453 Возвращает &Config->PathView
```

<a id="sym-1016185"></a>

## ContentBrowserUtils::GetContentBrowserItemAttributeFilter

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1456 · function

```
EContentBrowserItemAttributeFilter ContentBrowserUtils::GetContentBrowserItemAttributeFilter(FName InstanceName)
```

AST · строки 1456–1478

```
1458 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1459 Объявляет — bool bDisplayEngineContent = ContentBrowserSettings->GetDisplayEngineFolder();
1460 Объявляет — bool bDisplayPluginContent = ContentBrowserSettings->GetDisplayPluginFolders();
1461 Объявляет — bool bDisplayDevelopersContent = ContentBrowserSettings->GetDisplayDevelopersFolder();
1462 Объявляет — bool bDisplayL10NContent = ContentBrowserSettings->GetDisplayL10NFolder();
1465 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig(InstanceName))
1467   Записывает в bDisplayEngineContent значение EditorConfig->bShowEngineContent
1468   Записывает в bDisplayPluginContent значение EditorConfig->bShowPluginContent
1469   Записывает в bDisplayDevelopersContent значение EditorConfig->bShowDeveloperContent
1470   Записывает в bDisplayL10NContent значение EditorConfig->bShowLocalizedContent
1473 Возвращает EContentBrowserItemAttributeFilter::IncludeProject | (bDisplayEngineContent ? EContentBrowserItemAttributeFilter::IncludeEngine : EContentBrowserItemAttributeFilter::IncludeNone) | (bDisplayPluginContent ? EContentBrowserItemAttributeFilter::IncludePlugins : EContentBrowserItemAttributeFilter::IncludeNone) | (bDisplayDevelopersContent ? EContentBrowserItemAttributeFilter::IncludeDeveloper : EContentBrowserItemAttributeFilter::IncludeNone) | (bDisplayL10NContent ? EContentBrowserItemAttributeFilter::IncludeLocalized : EContentBrowserItemAttributeFilter::IncludeNone)
```

<a id="sym-1016186"></a>

## ContentBrowserUtils::TryGetItemFromUserProvidedPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1480 · function

```
FContentBrowserItem ContentBrowserUtils::TryGetItemFromUserProvidedPath(FStringView RequestedPathView)
```

AST · строки 1480–1586

```
1483 Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(RequestedPathView))
1485   Вызывает RequestedPathView.LeftChopInline(1)
1488 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1489 Объявляет — FName RequestedPath(RequestedPathView);
1492 Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(RequestedPath, EContentBrowserItemTypeFilter::IncludeAll);
1493 Если (Item.IsValid())
1495   Возвращает Item
1498 Объявляет — auto ProjectVirtualPath = [](const FContentBrowserItem& Item) { return Item.GetVirtualPath(); };
1504 Объявляет — TArray<FContentBrowserItem> Items = ContentBrowserData->GetItemsAtUserProvidedPath(RequestedPathView, EContentBrowserItemTypeFilter::IncludeAll);
1506 Если (!Items.IsEmpty())
1508   Возвращает *Algo::MinElementBy(Items, ProjectVirtualPath, FNameLexicalLess())
1512 Объявляет — const IAssetTools& AssetTools = IAssetTools::Get();
1513 Объявляет — UE::Core::FVersePath VersePath;
1514 Если (AssetTools.ShowingContentVersePath())
1516   Вызывает UE::Core::FVersePath::TryMake(VersePath, FString(RequestedPathView))
1519 Если (VersePath.IsValid())
1522   Объявляет — FAssetData AssetData = AssetTools.FindAssetByVersePath(VersePath);
1523   Если (AssetData.IsValid())
1525     Объявляет — FNameBuilder NameBuilder;
1526     Вызывает AssetData.GetSoftObjectPath().ToString(NameBuilder)
1528     Объявляет — TArray<FContentBrowserItem> Items = ContentBrowserData->GetItemsAtUserProvidedPath(NameBuilder, EContentBrowserItemTypeFilter::IncludeFiles);
1530     Если (!Items.IsEmpty())
1532       Возвращает *Algo::MinElementBy(Items, ProjectVirtualPath, FNameLexicalLess())
1537   Вызывает IPluginManager::Get().EnumerateVersePathMountPoints(VersePath, [ContentBrowserData, &Item](FStringView MountedAssetPath, FStringView LeafPath) { FNameBuilder NameBuilder; NameBuilder.Append(MountedAssetPath); if (ensure(NameBuilder.Len() > 0 && NameBuilder.LastChar() == TEXT('/'))) { if (LeafPath.IsEmpty()) { // ContentBrowserData expects no trailing /. NameBuilder.RemoveSuffix(1); } else { NameBuilder.Append(LeafPath); } FName VirtualPath; ContentBrowserData->ConvertInternalPathToVirtual(NameBuilder, VirtualPath); Item = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFolders); } return !Item.IsValid(); })
1560   Если (Item.IsValid())
1562     Возвращает Item
1567 Вызывает FPathViews::IterateAncestors(RequestedPathView, [RequestedPathView, ContentBrowserData, &Item](FStringView InAncestor){ if (RequestedPathView == InAncestor) { return true; } FName AncestorName(InAncestor); Item = ContentBrowserData->GetItemAtPath(AncestorName, EContentBrowserItemTypeFilter::IncludeFolders); if (Item.IsValid()) { return false; } return true; })
1580 Если (Item.IsValid())
1582   Возвращает Item
1585 Возвращает FContentBrowserItem()
```

<a id="sym-1016187"></a>

## ContentBrowserUtils::TryGetItemFromUserProvidedPath::__anon51d05b140a02

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1499 · function

```
ContentBrowserUtils::TryGetItemFromUserProvidedPath::__anon51d05b140a02(const FContentBrowserItem& Item)
```

Лямбда AST · строки 1499–1501

```
1498 Захват лямбды — []
1500 Возвращает Item.GetVirtualPath()
```

<a id="sym-1016188"></a>

## ContentBrowserUtils::TryGetItemFromUserProvidedPath::__anon51d05b140b02

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1538 · function

```
ContentBrowserUtils::TryGetItemFromUserProvidedPath::__anon51d05b140b02(FStringView MountedAssetPath, FStringView LeafPath)
```

Лямбда AST · строки 1538–1558

```
1537 Захват лямбды — [ContentBrowserData, &Item]
1539 Объявляет — FNameBuilder NameBuilder;
1540 Вызывает NameBuilder.Append(MountedAssetPath)
1541 Если (ensure(NameBuilder.Len() > 0 && NameBuilder.LastChar() == TEXT('/')))
1543   Если (LeafPath.IsEmpty())
1546     Вызывает NameBuilder.RemoveSuffix(1)
1548   Иначе
1550     Вызывает NameBuilder.Append(LeafPath)
1553   Объявляет — FName VirtualPath;
1554   Вызывает ContentBrowserData->ConvertInternalPathToVirtual(NameBuilder, VirtualPath)
1555   Записывает в Item значение ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFolders)
1557 Возвращает !Item.IsValid()
```

<a id="sym-1016189"></a>

## ContentBrowserUtils::TryGetItemFromUserProvidedPath::__anon51d05b140c02

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1567 · function

```
ContentBrowserUtils::TryGetItemFromUserProvidedPath::__anon51d05b140c02(FStringView InAncestor)
```

Лямбда AST · строки 1567–1579

```
1567 Захват лямбды — [RequestedPathView, ContentBrowserData, &Item]
1568 Если (RequestedPathView == InAncestor)
1570   Возвращает true
1572 Объявляет — FName AncestorName(InAncestor);
1573 Записывает в Item значение ContentBrowserData->GetItemAtPath(AncestorName, EContentBrowserItemTypeFilter::IncludeFolders)
1574 Если (Item.IsValid())
1576   Возвращает false
1578 Возвращает true
```

<a id="sym-1016190"></a>

## ContentBrowserUtils::GetChildPathsFromUserProvidedPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1588 · function

```
TArray<FString> ContentBrowserUtils::GetChildPathsFromUserProvidedPath(FStringView RequestedPathView,EContentBrowserItemCategoryFilter ItemCategoryFilter,EContentBrowserItemAttributeFilter ItemAttributeFilter,const FName & ConfigInstanceName,const SPathView & PathViewForFiltering)
```

AST · строки 1588–1782

```
1591 Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(RequestedPathView))
1593   Вызывает RequestedPathView.LeftChopInline(1)
1596 Объявляет — UContentBrowserDataSubsystem* const ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1598 Объявляет — TArray<FContentBrowserItem> Items;
1599 Объявляет — enum class EUserProvidedPathType { None, VirtualPath, PackagePath, VersePath, } PathType = EUserProvidedPathType::None;
1607 Объявляет — FName RequestedPath(RequestedPathView);
1610 Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(RequestedPath, EContentBrowserItemTypeFilter::IncludeFolders);
1611 Если (Item.IsValid())
1613   Вызывает Items.Add(MoveTemp(Item))
1614   Записывает в PathType значение EUserProvidedPathType::VirtualPath
1616 Иначе
1619   Записывает в Items значение ContentBrowserData->GetItemsAtUserProvidedPath(RequestedPathView, EContentBrowserItemTypeFilter::IncludeFolders)
1621   Если (!Items.IsEmpty())
1624     Записывает в PathType значение EUserProvidedPathType::PackagePath
1626   Иначе
1628     Объявляет — const IAssetTools& AssetTools = IAssetTools::Get();
1629     Объявляет — UE::Core::FVersePath VersePath;
1630     Если (AssetTools.ShowingContentVersePath())
1632       Вызывает UE::Core::FVersePath::TryMake(VersePath, FString(RequestedPathView))
1635     Если (VersePath.IsValid())
1637       Вызывает IPluginManager::Get().EnumerateVersePathMountPoints(VersePath, [ContentBrowserData, &Items, &PathType](FStringView MountedAssetPath, FStringView LeafPath) { FNameBuilder NameBuilder; NameBuilder.Append(MountedAssetPath); if (ensure(NameBuilder.Len() > 0 && NameBuilder.LastChar() == TEXT('/'))) { if (LeafPath.IsEmpty()) { // ContentBrowserData expects no trailing /. NameBuilder.RemoveSuffix(1); } else { NameBuilder.Append(LeafPath); } FName VirtualPath; ContentBrowserData->ConvertInternalPathToVirtual(NameBuilder, VirtualPath); FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFolders); if (Item.IsValid()) { Items.Add(MoveTemp(Item)); PathType = EUserProvidedPathType::VersePath; } } return true; })
1669 Если (Items.IsEmpty())
1671   Возвращает {}
1674 Объявляет — const UContentBrowserSettings* const ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1675 Объявляет — bool bDisplayEmptyFolders = ContentBrowserSettings->DisplayEmptyFolders;
1677 Если (const FContentBrowserInstanceConfig* EditorConfig = GetConstInstanceConfig(ConfigInstanceName))
1679   Записывает в bDisplayEmptyFolders значение EditorConfig->bShowEmptyFolders
1682 Объявляет — const EContentBrowserIsFolderVisibleFlags IsFolderVisibleFlags = ContentBrowserUtils::GetIsFolderVisibleFlags(bDisplayEmptyFolders);
1684 Объявляет — FContentBrowserFolderContentsFilter FolderFilter;
1685 Если (bDisplayEmptyFolders)
1687   Записывает в FolderFilter.HideFolderIfEmptyFilter значение ContentBrowserData->CreateHideFolderIfEmptyFilter()
1689 Иначе
1691   Записывает в FolderFilter.ItemCategoryFilter значение ItemCategoryFilter
1694 Объявляет — FContentBrowserDataFilter SubItemsFilter;
1695 Записывает в SubItemsFilter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFolders
1696 Записывает в SubItemsFilter.bRecursivePaths значение false
1697 Записывает в SubItemsFilter.ItemCategoryFilter значение ItemCategoryFilter
1698 Записывает в SubItemsFilter.ItemAttributeFilter значение ItemAttributeFilter
1700 Объявляет — TArray<FString> Results;
1702 Перебор — for (const FContentBrowserItem& Item : Items)
1704   Объявляет — TArray<FContentBrowserItem> SubItems = ContentBrowserData->GetItemsUnderPath(Item.GetVirtualPath(), SubItemsFilter);
1706   Перебор — for (const FContentBrowserItem& SubItem : SubItems)
1709     Если (!SubItem.GetInternalPath().IsNone())
1711       Если (!PathViewForFiltering.InternalPathPassesBlockLists(FNameBuilder(SubItem.GetInternalPath())))
1713         Переходит к следующей итерации — continue;
1716     Иначе
1716       Если (!VirtualPathPassesBlockLists(SubItem, PathViewForFiltering))
1718         Переходит к следующей итерации — continue;
1721     Если (!ContentBrowserData->IsFolderVisible(SubItem.GetVirtualPath(), IsFolderVisibleFlags, FolderFilter))
1723       Переходит к следующей итерации — continue;
1726     Объявляет — FNameBuilder PathBuilder;
1727     Объявляет — UE::Core::FVersePath VersePath;
1728     Объявляет — FStringView PathView;
1731     Выбор ветви — switch (PathType)
1733       Ветка EUserProvidedPathType::VirtualPath
1734         Вызывает SubItem.GetVirtualPath().AppendString(PathBuilder)
1735         Записывает в PathView значение PathBuilder
1736         Выходит из ближайшего цикла или switch — break;
1737       Ветка EUserProvidedPathType::PackagePath
1739         Объявляет — FName PackagePath;
1740         Если (SubItem.Legacy_TryGetPackagePath(PackagePath))
1742           Вызывает PackagePath.AppendString(PathBuilder)
1743           Записывает в PathView значение PathBuilder
1744           Выходит из ближайшего цикла или switch — break;
1746         Переходит к следующей итерации — continue;
1748       Ветка EUserProvidedPathType::VersePath
1750         Объявляет — FName PackagePath;
1751         Если (SubItem.Legacy_TryGetPackagePath(PackagePath))
1753           Вызывает PackagePath.AppendString(PathBuilder)
1754           Записывает в VersePath значение FPackageName::LongPackagePathToVersePath(PathBuilder)
1755           Если (VersePath.IsValid())
1757             Записывает в PathView значение VersePath.AsStringView()
1758             Выходит из ближайшего цикла или switch — break;
1761         Переходит к следующей итерации — continue;
1763       Ветка default
1764         Вызывает checkNoEntry()
1765         Выходит из ближайшего цикла или switch — break;
1769     Если (PathView.StartsWith(RequestedPathView) && (RequestedPathView.EndsWith(TEXT('/')) || (PathView.Len() > RequestedPathView.Len() && PathView[RequestedPathView.Len()] == TEXT('/'))))
1772       Вызывает Results.Emplace(PathView)
1778 Вызывает Results.Sort()
1779 Вызывает Results.SetNum(Algo::Unique(Results))
1781 Возвращает Results
```

<a id="sym-1016191"></a>

## ContentBrowserUtils::GetChildPathsFromUserProvidedPath::__anon51d05b140d02

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1638 · function

```
ContentBrowserUtils::GetChildPathsFromUserProvidedPath::__anon51d05b140d02(FStringView MountedAssetPath, FStringView LeafPath)
```

Лямбда AST · строки 1638–1663

```
1637 Захват лямбды — [ContentBrowserData, &Items, &PathType]
1639 Объявляет — FNameBuilder NameBuilder;
1640 Вызывает NameBuilder.Append(MountedAssetPath)
1641 Если (ensure(NameBuilder.Len() > 0 && NameBuilder.LastChar() == TEXT('/')))
1643   Если (LeafPath.IsEmpty())
1646     Вызывает NameBuilder.RemoveSuffix(1)
1648   Иначе
1650     Вызывает NameBuilder.Append(LeafPath)
1653   Объявляет — FName VirtualPath;
1654   Вызывает ContentBrowserData->ConvertInternalPathToVirtual(NameBuilder, VirtualPath)
1655   Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFolders);
1656   Если (Item.IsValid())
1658     Вызывает Items.Add(MoveTemp(Item))
1659     Записывает в PathType значение EUserProvidedPathType::VersePath
1662 Возвращает true
```

<a id="sym-1016192"></a>

## ContentBrowserUtils::GetUserFacingPathFromVirtualPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1793 · function

```
FText ContentBrowserUtils::GetUserFacingPathFromVirtualPath(FName VirtualPath)
```

AST · строки 1793–1869

```
1795 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1796 Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeFolders);
1797 Если (Item.IsValid())
1799   Если (!bEditNavigationBarPathAsVirtualPath)
1801     Объявляет — FName PackagePath;
1802     Если (Item.Legacy_TryGetPackagePath(PackagePath))
1804       Если (IAssetTools::Get().ShowingContentVersePath())
1807         Объявляет — FNameBuilder PackagePathBuilder(PackagePath);
1808         Объявляет — FStringView PackagePathView(PackagePathBuilder);
1811         Объявляет — bool bHadClassesPrefix = false;
1812         Объявляет — const FStringView MountPointName = FPathViews::GetMountPointNameFromPath(PackagePathView, &bHadClassesPrefix);
1813         Если (!MountPointName.IsEmpty() && !bHadClassesPrefix)
1815           Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
1818           Объявляет — TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(MountPointName);
1819           Если (Plugin)
1822             Объявляет — UE::Core::FVersePath PluginVersePath;
1823             Если (UE::Core::FVersePath::TryMake(PluginVersePath, Plugin->GetVersePath()))
1826               Если (Algo::NoneOf(PluginManager.GetEnabledPluginsWithContent(), [&Plugin, &PluginVersePath](const TSharedPtr<IPlugin>& OtherPlugin) { if (Plugin == OtherPlugin) { return false; } UE::Core::FVersePath OtherPluginVersePath; if (!UE::Core::FVersePath::TryMake(OtherPluginVersePath, OtherPlugin->GetVersePath())) { return false; } return PluginVersePath == OtherPluginVersePath; }))
1842                 Объявляет — const int32 CharCount = MountPointName.Len() + 1;
1845                 Если (PackagePathView.Len() == CharCount)
1847                   Возвращает MoveTemp(PluginVersePath).AsText()
1851                 Объявляет — UE::Core::FVersePath VersePath;
1852                 Если (UE::Core::FVersePath::TryMake(VersePath, FPaths::Combine(PluginVersePath.AsStringView(), PackagePathView.RightChop(CharCount))))
1854                   Возвращает MoveTemp(VersePath).AsText()
1863       Возвращает FText::FromName(PackagePath)
1866   Возвращает FText::FromName(VirtualPath)
1868 Возвращает FText::GetEmpty()
```

<a id="sym-1016193"></a>

## ContentBrowserUtils::GetUserFacingPathFromVirtualPath::__anon51d05b140e02

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1827 · function

```
ContentBrowserUtils::GetUserFacingPathFromVirtualPath::__anon51d05b140e02(const TSharedPtr<IPlugin>& OtherPlugin)
```

Лямбда AST · строки 1827–1840

```
1826 Захват лямбды — [&Plugin, &PluginVersePath]
1828 Если (Plugin == OtherPlugin)
1830   Возвращает false
1833 Объявляет — UE::Core::FVersePath OtherPluginVersePath;
1834 Если (!UE::Core::FVersePath::TryMake(OtherPluginVersePath, OtherPlugin->GetVersePath()))
1836   Возвращает false
1839 Возвращает PluginVersePath == OtherPluginVersePath
```

<a id="sym-1016194"></a>

## ContentBrowserUtils::FormatCollectionCrumbData

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1871 · function

```
FString ContentBrowserUtils::FormatCollectionCrumbData(const ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 1871–1878

```
1873 Возвращает FString::Printf( TEXT("%s?%s?%s"), *CollectionContainer.GetCollectionSource()->GetName().ToString(), *Collection.Name.ToString(), *FString::FromInt(Collection.Type))
```

<a id="sym-1016195"></a>

## ContentBrowserUtils::UpdateNavigationBar

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1880 · function

```
void ContentBrowserUtils::UpdateNavigationBar(const TSharedPtr<SNavigationBar> & NavigationBar,const TSharedPtr<SAssetView> & AssetView,const TSharedPtr<SPathView> & PathView)
```

AST · строки 1880–1951

```
1882 Объявляет — const FAssetViewContentSources& ContentSources = AssetView->GetContentSources();
1884 Вызывает NavigationBar->ClearPaths()
1886 Если (ContentSources.HasVirtualPaths())
1888   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1890   Объявляет — TArray<FString> Crumbs;
1891   Вызывает ContentSources.GetVirtualPaths()[0].ToString().ParseIntoArray(Crumbs, TEXT("/"), true)
1893   Объявляет — FContentBrowserDataFilter SubItemsFilter;
1894   Записывает в SubItemsFilter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFolders
1895   Записывает в SubItemsFilter.bRecursivePaths значение false
1896   Записывает в SubItemsFilter.ItemCategoryFilter значение PathView->GetContentBrowserItemCategoryFilter()
1897   Записывает в SubItemsFilter.ItemAttributeFilter значение PathView->GetContentBrowserItemAttributeFilter()
1899   Объявляет — FString CrumbPath = TEXT("/");
1900   Перебор — for (const FString& Crumb : Crumbs)
1902     Обновляет CrumbPath операцией += с Crumb
1904     Объявляет — bool bHasSubItems = false;
1905     Вызывает ContentBrowserData->EnumerateItemsUnderPath(*CrumbPath, SubItemsFilter, [&bHasSubItems](FContentBrowserItemData&& InSubItem) { bHasSubItems = true; return false; })
1911     Объявляет — const FContentBrowserItem CrumbFolderItem = ContentBrowserData->GetItemAtPath(*CrumbPath, EContentBrowserItemTypeFilter::IncludeFolders);
1912     Вызывает NavigationBar->PushPath(CrumbFolderItem.IsValid() ? CrumbFolderItem.GetDisplayName() : FText::FromString(Crumb), CrumbPath, bHasSubItems)
1914     Обновляет CrumbPath операцией += с TEXT("/")
1917 Иначе
1917   Если (ContentSources.HasCollections())
1919     Объявляет — const FCollectionRef& Collection = ContentSources.GetCollections()[0];
1921     Объявляет — TArray<FCollectionNameType> CollectionPathItems;
1924     Цикл — for (TOptional<FCollectionNameType> CurrentCollection = FCollectionNameType(Collection.Name, Collection.Type); CurrentCollection.IsSet(); CurrentCollection = Collection.Container->GetParentCollection(CurrentCollection->Name, CurrentCollection->Type))
1928       Вызывает CollectionPathItems.Insert(CurrentCollection.GetValue(), 0)
1932     Перебор — for (const FCollectionNameType& CollectionPathItem : CollectionPathItems)
1934       Объявляет — const FString CrumbData = FormatCollectionCrumbData(*Collection.Container, CollectionPathItem);
1936       Объявляет — TArray<FCollectionNameType> ChildCollections;
1937       Вызывает Collection.Container->GetChildCollections(CollectionPathItem.Name, CollectionPathItem.Type, ChildCollections)
1938       Объявляет — const bool bHasChildren = ChildCollections.Num() > 0;
1940       Объявляет — FFormatNamedArguments Args;
1941       Вызывает Args.Add(TEXT("CollectionName"), FText::FromName(CollectionPathItem.Name))
1942       Объявляет — const FText DisplayName = FText::Format(LOCTEXT("CollectionPathIndicator", "{CollectionName} (Collection)"), Args);
1944       Вызывает NavigationBar->PushPath(DisplayName, CrumbData, bHasChildren)
1947   Иначе
1949     Вызывает NavigationBar->PushPath(LOCTEXT("AllAssets", "All Assets"), TEXT(""), true)
```

<a id="sym-1016196"></a>

## ContentBrowserUtils::UpdateNavigationBar::__anon51d05b140f02

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1906 · function

```
ContentBrowserUtils::UpdateNavigationBar::__anon51d05b140f02(FContentBrowserItemData&& InSubItem)
```

Лямбда AST · строки 1906–1909

```
1905 Захват лямбды — [&bHasSubItems]
1907 Записывает в bHasSubItems значение true
1908 Возвращает false
```

<a id="sym-1016197"></a>

## ContentBrowserUtils::FilterOrAliasItems

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1953 · function

```
TArray<FContentBrowserItem> ContentBrowserUtils::FilterOrAliasItems(TArrayView<const FContentBrowserItem> Items,const SPathView & PathViewForFiltering)
```

AST · строки 1953–1993

```
1955 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1956 Объявляет — const TSharedRef<FPathPermissionList>& FolderPermissions = FAssetToolsModule::GetModule().Get().GetFolderPermissionList();
1959 Объявляет — TArray<FContentBrowserItem> NewItems;
1960 Вызывает NewItems.Reserve(Items.Num())
1961 Перебор — for (const FContentBrowserItem& Item : Items)
1963   Если (Item.GetInternalPath().IsNone())
1965     Если (VirtualPathPassesBlockLists(Item, PathViewForFiltering))
1967       Вызывает NewItems.Add(Item)
1970   Иначе
1970     Если (FolderPermissions->PassesStartsWithFilter(Item.GetInternalPath()))
1972       Вызывает NewItems.Add(Item)
1974     Иначе
1976       Объявляет — TArray<FContentBrowserItemPath> Aliases = ContentBrowserData->GetAliasesForPath(Item.GetInternalPath());
1977       Перебор — for (const FContentBrowserItemPath& Alias : Aliases)
1979         Если (FolderPermissions->PassesStartsWithFilter(Alias.GetInternalPathName()))
1981           Объявляет — FContentBrowserItem AliasedItem = ContentBrowserData->GetItemAtPath(Alias.GetVirtualPathName(), EContentBrowserItemTypeFilter::IncludeFiles);
1982           Если (AliasedItem.IsValid())
1984             Вызывает NewItems.Add(MoveTemp(AliasedItem))
1985             Выходит из ближайшего цикла или switch — break;
1992 Возвращает NewItems
```

<a id="sym-1016198"></a>

## ContentBrowserUtils::GetConstInstanceConfig

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 1995 · function

```
const FContentBrowserInstanceConfig * ContentBrowserUtils::GetConstInstanceConfig(const FName & ForInstance)
```

AST · строки 1995–2010

```
1997 Если (ForInstance.IsNone())
1999   Возвращает nullptr
2002 Объявляет — UContentBrowserConfig* Config = UContentBrowserConfig::Get();
2003 Если (Config == nullptr)
2005   Возвращает nullptr
2008 Объявляет — const FContentBrowserInstanceConfig* InstanceConfig = Config->Instances.Find(ForInstance);
2009 Возвращает InstanceConfig
```

<a id="sym-1016199"></a>

## ContentBrowserUtils::GetChildItemsFromVirtualPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 2012 · function

```
TArray<FContentBrowserItem> ContentBrowserUtils::GetChildItemsFromVirtualPath(const FName & Path,EContentBrowserItemCategoryFilter ItemCategoryFilter,EContentBrowserItemAttributeFilter ItemAttributeFilter,const FName & ConfigInstanceName,const SPathView & PathViewForFiltering)
```

AST · строки 2012–2075

```
2020 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2022 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
2023 Объявляет — bool bDisplayEmpty = ContentBrowserSettings->DisplayEmptyFolders;
2025 Если (const FContentBrowserInstanceConfig* EditorConfig = GetConstInstanceConfig(ConfigInstanceName))
2027   Записывает в bDisplayEmpty значение EditorConfig->bShowEmptyFolders
2030 Объявляет — EContentBrowserIsFolderVisibleFlags FolderFlags = ContentBrowserUtils::GetIsFolderVisibleFlags(bDisplayEmpty);
2032 Объявляет — FContentBrowserFolderContentsFilter FolderFilter;
2033 Если (bDisplayEmpty)
2035   Записывает в FolderFilter.HideFolderIfEmptyFilter значение ContentBrowserData->CreateHideFolderIfEmptyFilter()
2037 Иначе
2039   Записывает в FolderFilter.ItemCategoryFilter значение ItemCategoryFilter
2042 Объявляет — FContentBrowserDataFilter SubItemsFilter;
2043 Записывает в SubItemsFilter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFolders
2044 Записывает в SubItemsFilter.bRecursivePaths значение false
2045 Записывает в SubItemsFilter.ItemCategoryFilter значение ItemCategoryFilter
2046 Записывает в SubItemsFilter.ItemAttributeFilter значение ItemAttributeFilter
2048 Объявляет — TArray<FContentBrowserItem> SubItems = ContentBrowserData->GetItemsUnderPath(Path, SubItemsFilter);
2050 Цикл — for (auto It = SubItems.CreateIterator(); It; ++It)
2052   Объявляет — const FContentBrowserItem& Item = *It;
2053   Если (!Item.GetInternalPath().IsNone())
2055     Если (!PathViewForFiltering.InternalPathPassesBlockLists(FNameBuilder(Item.GetInternalPath())))
2057       Вызывает It.RemoveCurrent()
2058       Переходит к следующей итерации — continue;
2061   Иначе
2061     Если (!VirtualPathPassesBlockLists(Item, PathViewForFiltering))
2063       Вызывает It.RemoveCurrent()
2064       Переходит к следующей итерации — continue;
2067   Если (!ContentBrowserData->IsFolderVisible(Item.GetVirtualPath(), FolderFlags, FolderFilter))
2069     Вызывает It.RemoveCurrent()
2070     Переходит к следующей итерации — continue;
2074 Возвращает SubItems
```

<a id="sym-1016200"></a>

## ContentBrowserUtils::GetFolderWidgetForNavigationBar

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.cpp, строка 2077 · function

```
TSharedPtr<SWidget> ContentBrowserUtils::GetFolderWidgetForNavigationBar(const FText & InFolderName,const FName & InFolderBrushName,const FLinearColor & InFolderColor)
```

AST · строки 2077–2112

```
2079 Объявляет — const FSlateBrush* FolderBrush = FAppStyle::GetBrush(InFolderBrushName);
2081 Если (FolderBrush != FAppStyle::GetDefaultBrush())
2083   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 6, 0)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FolderBrush) .ColorAndOpacity(InFolderColor) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(FMargin(2, 0, 6, 0)) .VAlign( VAlign_Center ) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Menu.Label")) .Text(InFolderName) ]
2111 Возвращает nullptr
```

<a id="sym-1016201"></a>

## ContentBrowserUtils::DisplayMessage

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 54 · prototype

```
void ContentBrowserUtils::DisplayMessage(const FText & Message,const FSlateRect & ScreenAnchor,const TSharedRef<SWidget> & ParentContent,EDisplayMessageType InMessageType)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016124)

Комментарий исходника

```
Displays a modeless message at the specified anchor. It is fine to specify a zero-size anchor, just use the top and left fields
```

<a id="sym-1016202"></a>

## ContentBrowserUtils::DisplayConfirmationPopup

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 57 · prototype

```
void ContentBrowserUtils::DisplayConfirmationPopup(const FText & Message,const FText & YesString,const FText & NoString,const TSharedRef<SWidget> & ParentContent,const FOnClicked & OnYesClicked,const FOnClicked & OnNoClicked=FOnClicked ())
```

[Разбор связанной реализации](symbols-1017.md#sym-1016125)

Комментарий исходника

```
Displays a modeless message asking yes or no type question
```

<a id="sym-1016203"></a>

## ContentBrowserUtils::DisplayConfirmationDialog

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 60 · prototype

```
bool ContentBrowserUtils::DisplayConfirmationDialog(const FText & InTitle,const FText & InMessage)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016126)

Комментарий исходника

```
Displays a modal dialog asking yes or no question (blocking)
```

<a id="sym-1016204"></a>

## ContentBrowserUtils::GetItemReferencesText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 63 · prototype

```
FString ContentBrowserUtils::GetItemReferencesText(const TArray<FContentBrowserItem> & Items)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016127)

Комментарий исходника

```
Returns references to the specified items
```

<a id="sym-1016205"></a>

## ContentBrowserUtils::GetItemObjectPathText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 66 · prototype

```
FString ContentBrowserUtils::GetItemObjectPathText(const TArray<FContentBrowserItem> & Items)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016129)

Комментарий исходника

```
Returns object path of the specified items
```

<a id="sym-1016206"></a>

## ContentBrowserUtils::GetItemPackageNameText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 69 · prototype

```
FString ContentBrowserUtils::GetItemPackageNameText(const TArray<FContentBrowserItem> & Items)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016131)

Комментарий исходника

```
Returns package name of the specified items
```

<a id="sym-1016207"></a>

## ContentBrowserUtils::GetFolderReferencesText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 72 · prototype

```
FString ContentBrowserUtils::GetFolderReferencesText(const TArray<FContentBrowserItem> & Folders)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016133)

Комментарий исходника

```
Returns references to the specified folders
```

<a id="sym-1016208"></a>

## ContentBrowserUtils::CopyItemReferencesToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 75 · prototype

```
void ContentBrowserUtils::CopyItemReferencesToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016135)

Комментарий исходника

```
Copies references to the specified items to the clipboard
```

<a id="sym-1016209"></a>

## ContentBrowserUtils::CopyItemObjectPathToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 78 · prototype

```
void ContentBrowserUtils::CopyItemObjectPathToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016136)

Комментарий исходника

```
Copies object path of the specified items to the clipboard
```

<a id="sym-1016210"></a>

## ContentBrowserUtils::CopyItemPackageNameToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 81 · prototype

```
void ContentBrowserUtils::CopyItemPackageNameToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016137)

Комментарий исходника

```
Copies package name of the specified items to the clipboard
```

<a id="sym-1016211"></a>

## ContentBrowserUtils::CopyFolderReferencesToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 84 · prototype

```
void ContentBrowserUtils::CopyFolderReferencesToClipboard(const TArray<FContentBrowserItem> & FoldersToCopy)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016138)

Комментарий исходника

```
Copies references to the specified folders to the clipboard
```

<a id="sym-1016212"></a>

## ContentBrowserUtils::CopyFilePathsToClipboard

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 87 · prototype

```
void ContentBrowserUtils::CopyFilePathsToClipboard(const TArray<FContentBrowserItem> & ItemsToCopy)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016139)

Комментарий исходника

```
Copies file paths on disk to the specified items to the clipboard
```

<a id="sym-1016213"></a>

## ContentBrowserUtils::IsItemDeveloperContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 90 · prototype

```
bool ContentBrowserUtils::IsItemDeveloperContent(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016141)

Комментарий исходника

```
Check whether the given item is considered to be developer content
```

<a id="sym-1016214"></a>

## ContentBrowserUtils::IsItemLocalizedContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 93 · prototype

```
bool ContentBrowserUtils::IsItemLocalizedContent(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016142)

Комментарий исходника

```
Check whether the given item is considered to be localized content
```

<a id="sym-1016215"></a>

## ContentBrowserUtils::IsItemEngineContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 96 · prototype

```
bool ContentBrowserUtils::IsItemEngineContent(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016143)

Комментарий исходника

```
Check whether the given item is considered to be engine content (including engine plugins)
```

<a id="sym-1016216"></a>

## ContentBrowserUtils::IsItemProjectContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 99 · prototype

```
bool ContentBrowserUtils::IsItemProjectContent(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016144)

Комментарий исходника

```
Check whether the given item is considered to be project content (including project plugins)
```

<a id="sym-1016217"></a>

## ContentBrowserUtils::IsItemPluginContent

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 102 · prototype

```
bool ContentBrowserUtils::IsItemPluginContent(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016145)

Комментарий исходника

```
Check whether the given item is considered to be plugin content (engine or project)
```

<a id="sym-1016218"></a>

## ContentBrowserUtils::IsItemPluginRootFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 105 · prototype

```
bool ContentBrowserUtils::IsItemPluginRootFolder(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016146)

Комментарий исходника

```
Check whether the given item is the root folder of a plugin
```

<a id="sym-1016219"></a>

## ContentBrowserUtils::TryGetFolderBrushAndShadowName

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 108 · prototype

```
bool ContentBrowserUtils::TryGetFolderBrushAndShadowName(const FContentBrowserItem & InFolder,FName & OutBrushName,FName & OutShadowBrushName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016147)

Комментарий исходника

```
Given a Folder, work out the BrushName and ShadowBrushName to use for it
```

<a id="sym-1016220"></a>

## ContentBrowserUtils::TryGetFolderBrushAndShadowNameSmall

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 111 · prototype

```
bool ContentBrowserUtils::TryGetFolderBrushAndShadowNameSmall(const FContentBrowserItem & InFolder,FName & OutBrushName,FName & OutShadowBrushName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016148)

Комментарий исходника

```
Given a Folder, work out the small version of the BrushName and ShadowBrushName to use for it
```

<a id="sym-1016221"></a>

## ContentBrowserUtils::IsCollectionPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 114 · prototype

```
bool ContentBrowserUtils::IsCollectionPath(const FString & InPath,TSharedPtr<ICollectionContainer> * OutCollectionContainer=nullptr,FName * OutCollectionName=nullptr,ECollectionShareType::Type * OutCollectionShareType=nullptr)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016149)

Комментарий исходника

```
Check to see whether the given path is rooted against a collection directory, optionally extracting the collection container, name and share type from the path
```

<a id="sym-1016222"></a>

## ContentBrowserUtils::CountPathTypes

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 117 · prototype

```
void ContentBrowserUtils::CountPathTypes(const TArray<FString> & InPaths,int32 & OutNumAssetPaths,int32 & OutNumClassPaths)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016150)

Комментарий исходника

```
Given an array of paths, work out how many are rooted against class roots, and how many are rooted against asset roots
```

<a id="sym-1016223"></a>

## ContentBrowserUtils::CountPathTypes

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 120 · prototype

```
void ContentBrowserUtils::CountPathTypes(const TArray<FName> & InPaths,int32 & OutNumAssetPaths,int32 & OutNumClassPaths)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016151)

Комментарий исходника

```
Given an array of paths, work out how many are rooted against class roots, and how many are rooted against asset roots
```

<a id="sym-1016224"></a>

## ContentBrowserUtils::CountItemTypes

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 123 · prototype

```
void ContentBrowserUtils::CountItemTypes(const TArray<FAssetData> & InItems,int32 & OutNumAssetItems,int32 & OutNumClassItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016152)

Комментарий исходника

```
Given an array of "asset" data, work out how many are assets, and how many are classes
```

<a id="sym-1016225"></a>

## ContentBrowserUtils::GetExploreFolderText

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 126 · prototype

```
FText ContentBrowserUtils::GetExploreFolderText()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016153)

Комментарий исходника

```
Gets the platform specific text for the "explore" command (FPlatformProcess::ExploreFolder)
```

<a id="sym-1016226"></a>

## ContentBrowserUtils::ExploreFolders

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 129 · prototype

```
void ContentBrowserUtils::ExploreFolders(const TArray<FContentBrowserItem> & InItems,const TSharedRef<SWidget> & InParentContent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016154)

Комментарий исходника

```
Perform a batched "explore" operation on the specified file and/or folder paths
```

<a id="sym-1016227"></a>

## ContentBrowserUtils::CanExploreFolders

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 132 · prototype

```
bool ContentBrowserUtils::CanExploreFolders(const TArray<FContentBrowserItem> & InItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016155)

Комментарий исходника

```
Returns if can perform a batched "explore" operation on the specified file and/or folder paths
```

<a id="sym-1016228"></a>

## ContentBrowserUtils::ConvertLegacySelectionToItems

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 135 · prototype

```
TArray<FContentBrowserItem> ContentBrowserUtils::ConvertLegacySelectionToItems(TArrayView<const FAssetData> InAssets,TArrayView<const FString> InFolders)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016156)

Комментарий исходника

```
Convert a legacy asset and path selection to their corresponding content browser data items
```

<a id="sym-1016229"></a>

## ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 138 · prototype

```
void ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter(const FARFilter & InAssetFilter,const TSharedPtr<FPathPermissionList> & InAssetClassPermissionList,const TSharedPtr<FPathPermissionList> & InFolderPermissionList,FContentBrowserDataFilter & OutDataFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016159)

Комментарий исходника

```
Append the asset registry filter and permission lists to the content browser data filter
```

<a id="sym-1016230"></a>

## ContentBrowserUtils::GetCombinedFolderPermissionList

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 141 · prototype

```
TSharedPtr<FPathPermissionList> ContentBrowserUtils::GetCombinedFolderPermissionList(const TSharedPtr<FPathPermissionList> & FolderPermissionList,const TSharedPtr<FPathPermissionList> & WritableFolderPermissionList)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016160)

Комментарий исходника

```
Combine folder filters into a new filter if either are active
```

<a id="sym-1016231"></a>

## ContentBrowserUtils::CanDeleteFromAssetView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 144 · prototype

```
bool ContentBrowserUtils::CanDeleteFromAssetView(TWeakPtr<SAssetView> AssetView,FText * OutErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016161)

Комментарий исходника

```
Shared logic to know if we can perform certain operation depending on which view it occurred, either PathView or AssetView
```

<a id="sym-1016232"></a>

## ContentBrowserUtils::CanRenameFromAssetView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 145 · prototype

```
bool ContentBrowserUtils::CanRenameFromAssetView(TWeakPtr<SAssetView> AssetView,FText * OutErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016162)

<a id="sym-1016233"></a>

## ContentBrowserUtils::CanDeleteFromPathView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 146 · prototype

```
bool ContentBrowserUtils::CanDeleteFromPathView(TWeakPtr<SPathView> PathView,FText * OutErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016163)

<a id="sym-1016234"></a>

## ContentBrowserUtils::CanRenameFromPathView

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 147 · prototype

```
bool ContentBrowserUtils::CanRenameFromPathView(TWeakPtr<SPathView> PathView,FText * OutErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016164)

<a id="sym-1016235"></a>

## ContentBrowserUtils::GetInvariantPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 150 · prototype

```
FName ContentBrowserUtils::GetInvariantPath(const FContentBrowserItemPath & ItemPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016165)

Комментарий исходника

```
Returns internal path if it has one, otherwise strips /All prefix from virtual path
```

<a id="sym-1016236"></a>

## ContentBrowserUtils::GetIsFolderVisibleFlags

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 153 · prototype

```
EContentBrowserIsFolderVisibleFlags ContentBrowserUtils::GetIsFolderVisibleFlags(const bool bDisplayEmpty)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016166)

Комментарий исходника

```
Get the set of flags to use with IsFolderVisible
```

<a id="sym-1016237"></a>

## ContentBrowserUtils::IsFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 157 · prototype

```
bool ContentBrowserUtils::IsFavoriteFolder(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016167)

Комментарий исходника

```
Returns if this folder has been marked as a favorite folder
```

<a id="sym-1016238"></a>

## ContentBrowserUtils::IsFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 158 · prototype

```
bool ContentBrowserUtils::IsFavoriteFolder(const FContentBrowserItemPath & FolderPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016168)

<a id="sym-1016239"></a>

## ContentBrowserUtils::AddFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 161 · prototype

```
void ContentBrowserUtils::AddFavoriteFolder(const FString & FolderPath,bool bFlushConfig=true)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016169)

<a id="sym-1016240"></a>

## ContentBrowserUtils::AddFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 162 · prototype

```
void ContentBrowserUtils::AddFavoriteFolder(const FContentBrowserItemPath & FolderPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016170)

<a id="sym-1016241"></a>

## ContentBrowserUtils::InsertFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 165 · prototype

```
void ContentBrowserUtils::InsertFavoriteFolder(const FContentBrowserItemPath & InFolderPath,const FContentBrowserItemPath & InFolderContext,EItemDropZone InPositionContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016171)

Комментарий исходника

```
Adds a new favorite folder at a specific position
```

<a id="sym-1016242"></a>

## ContentBrowserUtils::MoveFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 168 · prototype

```
void ContentBrowserUtils::MoveFavoriteFolder(const FContentBrowserItemPath & InFolderPath,const FContentBrowserItemPath & InFolderContext,EItemDropZone InPositionContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016172)

Комментарий исходника

```
Moves an existing favorite folder at a new position
```

<a id="sym-1016243"></a>

## ContentBrowserUtils::FindFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 171 · prototype

```
FContentBrowserFavoriteItem * ContentBrowserUtils::FindFavoriteFolder(const FContentBrowserItemPath & InFolderPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016173)

Комментарий исходника

```
Finds existing favorite item based on path
```

<a id="sym-1016244"></a>

## ContentBrowserUtils::RemoveFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 174 · prototype

```
void ContentBrowserUtils::RemoveFavoriteFolder(const FString & FolderPath,bool bFlushConfig=true)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016176)

<a id="sym-1016245"></a>

## ContentBrowserUtils::RemoveFavoriteFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 175 · prototype

```
void ContentBrowserUtils::RemoveFavoriteFolder(const FContentBrowserItemPath & FolderPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016175)

<a id="sym-1016246"></a>

## ContentBrowserUtils::GetFavoriteFolders

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 177 · prototype

```
TArray<FString> ContentBrowserUtils::GetFavoriteFolders()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016177)

<a id="sym-1016247"></a>

## ContentBrowserUtils::AddShowPrivateContentFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 180 · prototype

```
void ContentBrowserUtils::AddShowPrivateContentFolder(const FStringView VirtualFolderPath,const FName Owner)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016178)

Комментарий исходника

```
Adds FolderPath as a private content edit folder if it's allowed to be toggled as such
```

<a id="sym-1016248"></a>

## ContentBrowserUtils::RemoveShowPrivateContentFolder

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 183 · prototype

```
void ContentBrowserUtils::RemoveShowPrivateContentFolder(const FStringView VirtualFolderPath,const FName Owner)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016179)

Комментарий исходника

```
Removes FolderPath as a private content edit folder if it's allowed to be toggled as such
```

<a id="sym-1016249"></a>

## ContentBrowserUtils::ShouldShowCustomVirtualFolderIcon

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 186 · prototype

```
bool ContentBrowserUtils::ShouldShowCustomVirtualFolderIcon()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016180)

Комментарий исходника

```
Returns whether we should display icons for custom virtual folders in the content browser
```

<a id="sym-1016250"></a>

## ContentBrowserUtils::ShouldShowPluginFolderIcon

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 189 · prototype

```
bool ContentBrowserUtils::ShouldShowPluginFolderIcon()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016181)

Комментарий исходника

```
Returns whether we should display icons for plugins in the content browser
```

<a id="sym-1016251"></a>

## ContentBrowserUtils::ShouldShowRedirectors

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 192 · prototype

```
bool ContentBrowserUtils::ShouldShowRedirectors(TSharedPtr<SFilterList> Filters)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016182)

Комментарий исходника

```
Returns whether the content browser should be showing redirectors based on the current filter state or content browser settings
```

<a id="sym-1016252"></a>

## ContentBrowserUtils::GetContentBrowserConfig

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 198 · prototype

```
FContentBrowserInstanceConfig * ContentBrowserUtils::GetContentBrowserConfig(FName InstanceName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016183)

Комментарий исходника

```
Returns config settings for the given content browser name.
A name of none returns null.
```

<a id="sym-1016253"></a>

## ContentBrowserUtils::GetPathViewConfig

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 204 · prototype

```
FPathViewConfig * ContentBrowserUtils::GetPathViewConfig(FName InstanceName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016184)

Комментарий исходника

```
returns config settings for the path view for the given content browser name.
A name of none returns null.
```

<a id="sym-1016254"></a>

## ContentBrowserUtils::GetContentBrowserItemAttributeFilter

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 210 · prototype

```
EContentBrowserItemAttributeFilter ContentBrowserUtils::GetContentBrowserItemAttributeFilter(FName InstanceName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016185)

Комментарий исходника

```
Returns the attribute filter to use when retrieving conent browser data for the given instance.
An instance name of None gives global settings.
```

<a id="sym-1016255"></a>

## ContentBrowserUtils::TryGetItemFromUserProvidedPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 222 · prototype

```
FContentBrowserItem ContentBrowserUtils::TryGetItemFromUserProvidedPath(FStringView RequestedPathView)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016186)

Комментарий исходника

```
Try and find a valid content browser item from a path provided from user text input.
Examples of paths:
	- A full virtual folder or item path such as /All/Game/Maps /All/Game/Maps/Arena.Arena
 - An internal asset path such as /Game/Maps/Arena.Arena
 - An internal package name such as /Game/Maps/Arena 
	- An internal package path such as /Game/Maps
	- An 'export text' path / asset reference such as /Script/Engine.World'/Game/Maps/Arena.Arena'
 - A filesystem path to a uasset or umap file.
```

<a id="sym-1016256"></a>

## ContentBrowserUtils::GetChildPathsFromUserProvidedPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 225 · prototype

```
TArray<FString> ContentBrowserUtils::GetChildPathsFromUserProvidedPath(FStringView RequestedPathView,EContentBrowserItemCategoryFilter ItemCategoryFilter,EContentBrowserItemAttributeFilter ItemAttributeFilter,const FName & ConfigInstanceName,const SPathView & PathViewForFiltering)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016190)

Комментарий исходника

```
Finds the child paths that are children of the supplied path, while obeying the supplied filters.
```

<a id="sym-1016257"></a>

## ContentBrowserUtils::GetUserFacingPathFromVirtualPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 228 · prototype

```
FText ContentBrowserUtils::GetUserFacingPathFromVirtualPath(FName VirtualPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016192)

Комментарий исходника

```
Gets the actual path the user should edit when they start editing a virtual path in the navigation bar
```

<a id="sym-1016258"></a>

## ContentBrowserUtils::FormatCollectionCrumbData

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 230 · prototype

```
FString ContentBrowserUtils::FormatCollectionCrumbData(const ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016194)

<a id="sym-1016259"></a>

## ContentBrowserUtils::UpdateNavigationBar

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 233 · prototype

```
void ContentBrowserUtils::UpdateNavigationBar(const TSharedPtr<SNavigationBar> & NavigationBar,const TSharedPtr<SAssetView> & AssetView,const TSharedPtr<SPathView> & PathView)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016195)

Комментарий исходника

```
Updates a navigation bar based on the current state of an asset view and path view
```

<a id="sym-1016260"></a>

## ContentBrowserUtils::FilterOrAliasItems

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 236 · prototype

```
TArray<FContentBrowserItem> ContentBrowserUtils::FilterOrAliasItems(TArrayView<const FContentBrowserItem> Items,const SPathView & PathViewForFiltering)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016197)

Комментарий исходника

```
Filter a list of items based on permissions or find a valid alias.
```

<a id="sym-1016261"></a>

## ContentBrowserUtils::GetConstInstanceConfig

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 239 · prototype

```
const FContentBrowserInstanceConfig * ContentBrowserUtils::GetConstInstanceConfig(const FName & ForInstance)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016198)

Комментарий исходника

```
Retrieves a named config.
```

<a id="sym-1016262"></a>

## ContentBrowserUtils::GetChildItemsFromVirtualPath

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 242 · prototype

```
TArray<FContentBrowserItem> ContentBrowserUtils::GetChildItemsFromVirtualPath(const FName & Path,EContentBrowserItemCategoryFilter ItemCategoryFilter,EContentBrowserItemAttributeFilter ItemAttributeFilter,const FName & ConfigInstanceName,const SPathView & PathViewForFiltering)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016199)

Комментарий исходника

```
Finds the content items that are children of the supplied path, while obeying the supplied filters.
```

<a id="sym-1016263"></a>

## ContentBrowserUtils::GetFolderWidgetForNavigationBar

Source/Editor/ContentBrowser/Private/ContentBrowserUtils.h, строка 245 · prototype

```
TSharedPtr<SWidget> ContentBrowserUtils::GetFolderWidgetForNavigationBar(const FText & InFolderName,const FName & InFolderBrushName,const FLinearColor & InFolderColor)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016200)

Комментарий исходника

```
Creates a widget that represents a folder with the given name, brush, and color.
```

<a id="sym-1016264"></a>

## UE::Editor::ContentBrowser::SContentSource::Construct

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.cpp, строка 18 · function

```
void UE::Editor::ContentBrowser::SContentSource::Construct(const FArguments & InArgs)
```

AST · строки 18–29

```
20 Объявляет — using namespace UE::Editor::DataStorage;
22 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
23 Записывает в DataStorageUi значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
25 Операция — ChildSlot [ CreateWidget() ]
```

<a id="sym-1016265"></a>

## UE::Editor::ContentBrowser::SContentSource::SetContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.cpp, строка 31 · function

```
void UE::Editor::ContentBrowser::SContentSource::SetContentSource(const TSharedPtr<IContentSource> & InContentSource)
```

AST · строки 31–51

```
34 Если (ContentSource)
36   Вызывает ContentSource->OnContentSourceDisabled()
39 Записывает в ContentSource значение InContentSource
42 Если (ContentSource)
44   Вызывает ContentSource->OnContentSourceEnabled()
47 Операция — ChildSlot [ CreateWidget() ]
```

<a id="sym-1016266"></a>

## UE::Editor::ContentBrowser::SContentSource::CreateWidget

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.cpp, строка 53 · function

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::SContentSource::CreateWidget()
```

AST · строки 53–92

```
56 Если (!ContentSource)
58   Возвращает SNullWidget::NullWidget
61 Объявляет — using namespace UE::Editor::DataStorage;
64 Объявляет — IUiProvider::FWidgetConstructorPtr AssetViewWidgetConstructor;
66 Объявляет — auto AssignWidgetToColumn = [&AssetViewWidgetConstructor] (IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { AssetViewWidgetConstructor = MoveTemp(Constructor);; return false; };
72 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(Private::Purpose), FMetaDataView(), AssignWidgetToColumn)
74 Объявляет — TSharedPtr<SWidget> AssetViewWidget;
76 Если (AssetViewWidgetConstructor)
78   Объявляет — RowHandle WidgetRow = DataStorage->AddRow(DataStorage->FindTable(FName("Editor_WidgetTable")));
81   Вызывает DataStorage->AddColumn(WidgetRow, FContentSourceColumn{.ContentSource = ContentSource})
83   Записывает в AssetViewWidget значение DataStorageUi->ConstructWidget(WidgetRow, *AssetViewWidgetConstructor, FMetaDataView())
86 Если (!AssetViewWidget)
88   Возвращает SNullWidget::NullWidget
91 Возвращает AssetViewWidget.ToSharedRef()
```

<a id="sym-1016267"></a>

## UE::Editor::ContentBrowser::SContentSource::CreateWidget::__anon0c8a30570102

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.cpp, строка 67 · function

```
UE::Editor::ContentBrowser::SContentSource::CreateWidget::__anon0c8a30570102(IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [&AssetViewWidgetConstructor]
68 Записывает в AssetViewWidgetConstructor значение MoveTemp(Constructor)
68 Операция — ;
69 Возвращает false
```

<a id="sym-1016268"></a>

## UE::Editor::ContentBrowser::SContentSource::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.h, строка 20 · function

```
UE::Editor::ContentBrowser::SContentSource::SLATE_BEGIN_ARGS(SContentSource)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1016269"></a>

## UE::Editor::ContentBrowser::SContentSource::SLATE_END_ARGS

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.h, строка 22 · prototype

```
UE::Editor::ContentBrowser::SContentSource::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1016270"></a>

## UE::Editor::ContentBrowser::SContentSource::SetContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.h, строка 25 · prototype

```
void UE::Editor::ContentBrowser::SContentSource::SetContentSource(const TSharedPtr<IContentSource> & ContentSource)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016265)

<a id="sym-1016271"></a>

## UE::Editor::ContentBrowser::SContentSource::CreateWidget

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSource.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::SContentSource::CreateWidget()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016266)

<a id="sym-1016272"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 27 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102
```

Лямбда AST · строки 27–117

```
26 Захват лямбды — []
28 Объявляет — static const FName SourceBarMenuName("ContentBrowser.SourceBar");
29 Если (!ensureAlways(!UToolMenus::Get()->IsMenuRegistered(SourceBarMenuName)))
31   Завершает вызов без значения
34 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
35 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(SourceBarMenuName, NAME_None, EMultiBoxType::VerticalToolBar);
36 Вызывает ToolBar->SetStyleSet(&UE::ContentBrowser::Private::FContentBrowserStyle::Get())
37 Записывает в ToolBar->StyleName значение SourceBarMenuName
39 Вызывает ToolBar->AddSection("Sources") .AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentSourcesViewMenuContext* Context = InSection.FindContext<UContentSourcesViewMenuContext>()) { if (const TSharedPtr<SContentSourcesView> ContentSourceWidgetPin = Context->ContentSourcesWidget.Pin()) { // Legacy Content Source entry InSection.AddEntry( FToolMenuEntry::InitToolBarButton( FName("LegacyContentSource"), FUIAction( FExecuteAction::CreateLambda([Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { ContextContentSourceWidget->ActivateLegacyContentSource(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->IsLegacyContentSourceActive(); } return false; }), FIsActionButtonVisible::CreateLambda([Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->HasLegacyContentSource(); } return false; })), LOCTEXT("LegacyContentSourceName", "Project"), FText(), FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.Sources.ProjectIcon"), EUserInterfaceActionType::ToggleButton )); // Regular Content Sources auto MakeSourceEntry = [Context, &InSection](const TSharedRef<IContentSource>& ContentSource) { return InSection.AddEntry( FToolMenuEntry::InitToolBarButton( ContentSource->GetName(), FUIAction( FExecuteAction::CreateLambda([ContentSource, Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { ContextContentSourceWidget->ActivateContentSource(ContentSource); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([ContentSource, Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->IsContentSourceActive(ContentSource); } return false; })), ContentSource->GetDisplayName(), FText(), ContentSource->GetIcon(), EUserInterfaceActionType::ToggleButton )); }; ContentSourceWidgetPin->ForEachContentSource(MakeSourceEntry); } } }))
```

<a id="sym-1016273"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 42 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202(FToolMenuSection& InSection)
```

Лямбда AST · строки 42–116

```
41 Захват лямбды — []
43 Если (const UContentSourcesViewMenuContext* Context = InSection.FindContext<UContentSourcesViewMenuContext>())
45   Если (const TSharedPtr<SContentSourcesView> ContentSourceWidgetPin = Context->ContentSourcesWidget.Pin())
48     Вызывает InSection.AddEntry( FToolMenuEntry::InitToolBarButton( FName("LegacyContentSource"), FUIAction( FExecuteAction::CreateLambda([Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { ContextContentSourceWidget->ActivateLegacyContentSource(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->IsLegacyContentSourceActive(); } return false; }), FIsActionButtonVisible::CreateLambda([Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->HasLegacyContentSource(); } return false; })), LOCTEXT("LegacyContentSourceName", "Project"), FText(), FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.Sources.ProjectIcon"), EUserInterfaceActionType::ToggleButton ))
84     Объявляет — auto MakeSourceEntry = [Context, &InSection](const TSharedRef<IContentSource>& ContentSource) { return InSection.AddEntry( FToolMenuEntry::InitToolBarButton( ContentSource->GetName(), FUIAction( FExecuteAction::CreateLambda([ContentSource, Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { ContextContentSourceWidget->ActivateContentSource(ContentSource); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([ContentSource, Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->IsContentSourceActive(ContentSource); } return false; })), ContentSource->GetDisplayName(), FText(), ContentSource->GetIcon(), EUserInterfaceActionType::ToggleButton )); };
113     Вызывает ContentSourceWidgetPin->ForEachContentSource(MakeSourceEntry)
```

<a id="sym-1016274"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50302

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 53 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50302()
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [Context]
54 Если (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin())
56   Вызывает ContextContentSourceWidget->ActivateLegacyContentSource()
```

<a id="sym-1016275"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50402

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 61 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50402()
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — [Context]
62 Если (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin())
64   Возвращает ContextContentSourceWidget->IsLegacyContentSourceActive()
66 Возвращает false
```

<a id="sym-1016276"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50502

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 69 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50502()
```

Лямбда AST · строки 69–75

```
68 Захват лямбды — [Context]
70 Если (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin())
72   Возвращает ContextContentSourceWidget->HasLegacyContentSource()
74 Возвращает false
```

<a id="sym-1016277"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50602

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 85 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50602(const TSharedRef<IContentSource>& ContentSource)
```

Лямбда AST · строки 85–111

```
84 Захват лямбды — [Context, &InSection]
86 Возвращает InSection.AddEntry( FToolMenuEntry::InitToolBarButton( ContentSource->GetName(), FUIAction( FExecuteAction::CreateLambda([ContentSource, Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { ContextContentSourceWidget->ActivateContentSource(ContentSource); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([ContentSource, Context]() { if (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin()) { return ContextContentSourceWidget->IsContentSourceActive(ContentSource); } return false; })), ContentSource->GetDisplayName(), FText(), ContentSource->GetIcon(), EUserInterfaceActionType::ToggleButton ))
```

<a id="sym-1016278"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50602::__anon6f8f8dc50702

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 91 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50602::__anon6f8f8dc50702()
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [ContentSource, Context]
92 Если (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin())
94   Вызывает ContextContentSourceWidget->ActivateContentSource(ContentSource)
```

<a id="sym-1016279"></a>

## UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50602::__anon6f8f8dc50802

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 99 · function

```
UE::Editor::ContentBrowser::__anon6f8f8dc50102::__anon6f8f8dc50202::__anon6f8f8dc50602::__anon6f8f8dc50802()
```

Лямбда AST · строки 99–105

```
98 Захват лямбды — [ContentSource, Context]
100 Если (TSharedPtr<SContentSourcesView> ContextContentSourceWidget = Context->ContentSourcesWidget.Pin())
102   Возвращает ContextContentSourceWidget->IsContentSourceActive(ContentSource)
104 Возвращает false
```

<a id="sym-1016280"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::Construct

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 119 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::Construct(const FArguments & InArgs)
```

AST · строки 119–168

```
121 Записывает в LegacyContentSource значение InArgs._LegacyContentSource
122 Записывает в OnLegacyContentSourceEnabledEvent значение InArgs._OnLegacyContentSourceEnabled
123 Записывает в OnLegacyContentSourceDisabledEvent значение InArgs._OnLegacyContentSourceDisabled
125 Объявляет — constexpr float ContentSourceBarWidth = 64.0f;
127 Вызывает UpdateContentSourcesList()
128 Вызывает IContentBrowserSingleton::Get().OnContentSourceFactoriesChanged().AddSP(this, &SContentSourcesView::OnContentSourcesChanged)
130 Объявляет — TSharedRef<SWidget> LegacyContentSourceWidget = LegacyContentSource ? LegacyContentSource.ToSharedRef() : SNullWidget::NullWidget;
132 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f) .AutoWidth() [ SNew(SBorder) .Visibility_Lambda([]() { return bShowContentSourcesBar ? EVisibility::Visible : EVisibility::Collapsed; }) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SAssignNew(SourcesBarContainer, SBox) .WidthOverride(ContentSourceBarWidth) [ CreateSourceBar() ] ] ] + SHorizontalBox::Slot() [ SAssignNew(LegacyWidgetSwitcher, SWidgetSwitcher) +SWidgetSwitcher::Slot() [ LegacyContentSourceWidget ] +SWidgetSwitcher::Slot() [ SAssignNew(ContentSourceWidget, SContentSource) ] ] ]
167 Вызывает ChooseActiveContentSource()
```

<a id="sym-1016281"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::Construct::__anon6f8f8dc50902

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 141 · function

```
UE::Editor::ContentBrowser::SContentSourcesView::Construct::__anon6f8f8dc50902()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает bShowContentSourcesBar ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1016282"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ForEachContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 170 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::ForEachContentSource(const TFunctionRef<void (const TSharedRef<IContentSource> &)> & InFunctor)
```

AST · строки 170–176

```
172 Перебор — for (const TSharedRef<IContentSource>& ContentSource : ContentSources)
174   Вызывает InFunctor(ContentSource)
```

<a id="sym-1016283"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ActivateContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 178 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::ActivateContentSource(const TSharedRef<IContentSource> & InContentSource)
```

AST · строки 178–197

```
181 Если (ActiveContentSource == InContentSource)
183   Завершает вызов без значения
186 Записывает в ActiveContentSource значение InContentSource
189 Если (bIsLegacyContentSourceActive)
191   Записывает в bIsLegacyContentSourceActive значение false
192   Вызывает OnLegacyContentSourceDisabledEvent.ExecuteIfBound()
195 Вызывает LegacyWidgetSwitcher->SetActiveWidgetIndex(1)
196 Вызывает ContentSourceWidget->SetContentSource(ActiveContentSource)
```

<a id="sym-1016284"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::IsContentSourceActive

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 199 · function

```
bool UE::Editor::ContentBrowser::SContentSourcesView::IsContentSourceActive(const TSharedRef<IContentSource> & InContentSource) const
```

Результат определяет оператор == для левого операнда ActiveContentSource и правого операнда InContentSource.

AST · строки 199–202

```
201 Возвращает ActiveContentSource == InContentSource
```

<a id="sym-1016285"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::HasLegacyContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 204 · function

```
bool UE::Editor::ContentBrowser::SContentSourcesView::HasLegacyContentSource() const
```

Возвращает результат LegacyContentSource.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает LegacyContentSource.IsValid()
```

<a id="sym-1016286"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::IsLegacyContentSourceActive

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 209 · function

```
bool UE::Editor::ContentBrowser::SContentSourcesView::IsLegacyContentSourceActive() const
```

AST · строки 209–212

```
211 Возвращает HasLegacyContentSource() && bIsLegacyContentSourceActive
```

<a id="sym-1016287"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ActivateLegacyContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 214 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::ActivateLegacyContentSource()
```

AST · строки 214–228

```
217 Если (HasLegacyContentSource() && !IsLegacyContentSourceActive())
219   Записывает в bIsLegacyContentSourceActive значение true
220   Вызывает OnLegacyContentSourceEnabledEvent.ExecuteIfBound()
222   Вызывает LegacyWidgetSwitcher->SetActiveWidgetIndex(0)
223   Записывает в ActiveContentSource значение nullptr
226   Вызывает ContentSourceWidget->SetContentSource(ActiveContentSource)
```

<a id="sym-1016288"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ChooseActiveContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 230 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::ChooseActiveContentSource()
```

AST · строки 230–251

```
232 Записывает в ActiveContentSource значение nullptr
235 Если (HasLegacyContentSource())
237   Вызывает ActivateLegacyContentSource()
239 Иначе
239   Если (ContentSources.Num())
241     Вызывает ActivateContentSource(ContentSources[0])
244   Иначе
246     Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-1016289"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::CreateSourceBar

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 253 · function

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::SContentSourcesView::CreateSourceBar()
```

AST · строки 253–260

```
255 Объявляет — FToolMenuContext MenuContext;
256 Объявляет — UContentSourcesViewMenuContext* CommonContextObject = NewObject<UContentSourcesViewMenuContext>();
257 Записывает в CommonContextObject->ContentSourcesWidget значение SharedThis(this)
258 Вызывает MenuContext.AddObject(CommonContextObject)
259 Возвращает UToolMenus::Get()->GenerateWidget("ContentBrowser.SourceBar", MenuContext)
```

<a id="sym-1016290"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::OnContentSourcesChanged

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 262 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::OnContentSourcesChanged()
```

AST · строки 262–278

```
264 Вызывает UpdateContentSourcesList()
265 Вызывает SourcesBarContainer->SetContent(CreateSourceBar())
267 Если (ActiveContentSource)
270   Если (ContentSources.FindByPredicate([this](const TSharedPtr<IContentSource>& InContentSource) { return InContentSource->GetName() == ActiveContentSource->GetName(); }) == nullptr)
275     Вызывает ChooseActiveContentSource()
```

<a id="sym-1016291"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::OnContentSourcesChanged::__anon6f8f8dc50a02

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 271 · function

```
UE::Editor::ContentBrowser::SContentSourcesView::OnContentSourcesChanged::__anon6f8f8dc50a02(const TSharedPtr<IContentSource>& InContentSource)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [this]
272 Возвращает InContentSource->GetName() == ActiveContentSource->GetName()
```

<a id="sym-1016292"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::UpdateContentSourcesList

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 280 · function

```
void UE::Editor::ContentBrowser::SContentSourcesView::UpdateContentSourcesList()
```

AST · строки 280–288

```
282 Вызывает ContentSources.Empty()
283 Вызывает IContentBrowserSingleton::Get().ForEachContentSourceFactory([this] (const FName& Name, const IContentBrowserSingleton::FContentSourceFactory& Factory) { ContentSources.Add(Factory.Execute()); })
```

<a id="sym-1016293"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::UpdateContentSourcesList::__anon6f8f8dc50b02

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.cpp, строка 285 · function

```
UE::Editor::ContentBrowser::SContentSourcesView::UpdateContentSourcesList::__anon6f8f8dc50b02(const FName& Name, const IContentBrowserSingleton::FContentSourceFactory& Factory)
```

Лямбда AST · строки 285–287

```
283 Захват лямбды — [this]
286 Вызывает ContentSources.Add(Factory.Execute())
```

<a id="sym-1016294"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 40 · function

```
UE::Editor::ContentBrowser::SContentSourcesView::SLATE_BEGIN_ARGS(SContentSourcesView)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1016295"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 43 · prototype

```
UE::Editor::ContentBrowser::SContentSourcesView::SLATE_ARGUMENT(TSharedPtr<SLegacyContentSource>,LegacyContentSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A legacy content source can be used to displays the widgets of the old asset based content browser
```

<a id="sym-1016296"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ForEachContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 51 · prototype

```
void UE::Editor::ContentBrowser::SContentSourcesView::ForEachContentSource(const TFunctionRef<void (const TSharedRef<IContentSource> &)> & InFunctor)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016282)

<a id="sym-1016297"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ActivateContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 52 · prototype

```
void UE::Editor::ContentBrowser::SContentSourcesView::ActivateContentSource(const TSharedRef<IContentSource> & InContentSource)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016283)

<a id="sym-1016298"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::IsContentSourceActive

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 53 · prototype

```
bool UE::Editor::ContentBrowser::SContentSourcesView::IsContentSourceActive(const TSharedRef<IContentSource> & InContentSource) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016284)

<a id="sym-1016299"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::HasLegacyContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 56 · prototype

```
bool UE::Editor::ContentBrowser::SContentSourcesView::HasLegacyContentSource() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016285)

Комментарий исходника

```
Whether this widget currently supports showing the legacy content source
```

<a id="sym-1016300"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::IsLegacyContentSourceActive

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 59 · prototype

```
bool UE::Editor::ContentBrowser::SContentSourcesView::IsLegacyContentSourceActive() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016286)

Комментарий исходника

```
Whether the legacy content source is supported and currently active
```

<a id="sym-1016301"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ActivateLegacyContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 60 · prototype

```
void UE::Editor::ContentBrowser::SContentSourcesView::ActivateLegacyContentSource()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016287)

<a id="sym-1016302"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::ChooseActiveContentSource

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 63 · prototype

```
void UE::Editor::ContentBrowser::SContentSourcesView::ChooseActiveContentSource()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016288)

Комментарий исходника

```
Pick the first valid content source that is found
```

<a id="sym-1016303"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::CreateSourceBar

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 66 · prototype

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::SContentSourcesView::CreateSourceBar()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016289)

<a id="sym-1016304"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::OnContentSourcesChanged

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 67 · prototype

```
void UE::Editor::ContentBrowser::SContentSourcesView::OnContentSourcesChanged()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016290)

<a id="sym-1016305"></a>

## UE::Editor::ContentBrowser::SContentSourcesView::UpdateContentSourcesList

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SContentSourcesView.h, строка 68 · prototype

```
void UE::Editor::ContentBrowser::SContentSourcesView::UpdateContentSourcesList()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016292)

<a id="sym-1016306"></a>

## UE::Editor::ContentBrowser::SLegacyContentSource::Construct

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SLegacyContentSource.cpp, строка 7 · function

```
void UE::Editor::ContentBrowser::SLegacyContentSource::Construct(const FArguments & InArgs)
```

AST · строки 7–13

```
9 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-1016307"></a>

## UE::Editor::ContentBrowser::SLegacyContentSource::SetContent

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SLegacyContentSource.cpp, строка 15 · function

```
void UE::Editor::ContentBrowser::SLegacyContentSource::SetContent(const TSharedRef<SWidget> & InWidget)
```

AST · строки 15–21

```
17 Операция — ChildSlot [ InWidget ]
```

<a id="sym-1016308"></a>

## UE::Editor::ContentBrowser::SLegacyContentSource::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SLegacyContentSource.h, строка 17 · function

```
UE::Editor::ContentBrowser::SLegacyContentSource::SLATE_BEGIN_ARGS(SLegacyContentSource)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1016309"></a>

## UE::Editor::ContentBrowser::SLegacyContentSource::SLATE_END_ARGS

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SLegacyContentSource.h, строка 19 · prototype

```
UE::Editor::ContentBrowser::SLegacyContentSource::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1016310"></a>

## UE::Editor::ContentBrowser::SLegacyContentSource::SetContent

Source/Editor/ContentBrowser/Private/ContentSources/Widgets/SLegacyContentSource.h, строка 22 · prototype

```
void UE::Editor::ContentBrowser::SLegacyContentSource::SetContent(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016307)

<a id="sym-1016311"></a>

## DragDropHandlerUtilsPrivate::RetrieveFolderInformation

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 46 · function

```
void DragDropHandlerUtilsPrivate::RetrieveFolderInformation(const FContentBrowserItem & InFolder,FName & OutFolderBrushName,FName & OutFolderShadowName,FLinearColor & OutFolderOverrideColor)
```

AST · строки 46–74

```
49 Если (InFolder.IsValid() && InFolder.IsFolder())
51   Вызывает ContentBrowserUtils::TryGetFolderBrushAndShadowName(InFolder, OutFolderBrushName, OutFolderShadowName)
53   Объявляет — const bool bCollectionFolder = EnumHasAnyFlags(InFolder.GetItemCategory(), EContentBrowserItemFlags::Category_Collection);
54   Если (bCollectionFolder)
56     Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
57     Объявляет — FName CollectionName;
58     Объявляет — ECollectionShareType::Type CollectionFolderShareType = ECollectionShareType::CST_All;
59     Вызывает ContentBrowserUtils::IsCollectionPath(InFolder.GetVirtualPath().ToString(), &CollectionContainer, &CollectionName, &CollectionFolderShareType)
61     Если (TOptional<FLinearColor> Color = CollectionViewUtils::GetCustomColor(CollectionContainer.Get(), CollectionName, CollectionFolderShareType))
63       Записывает в OutFolderOverrideColor значение Color.GetValue()
66   Иначе
68     Если (TOptional<FLinearColor> Color = ContentBrowserUtils::GetPathColor(InFolder.GetInvariantPath().ToString()))
70       Записывает в OutFolderOverrideColor значение Color.GetValue()
```

<a id="sym-1016312"></a>

## DragDropHandler::CreateDragOperation

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 80 · function

```
TSharedPtr<FDragDropOperation> DragDropHandler::CreateDragOperation(TArrayView<const FContentBrowserItem> InItems)
```

AST · строки 80–128

```
82 Если (InItems.Num() == 0)
84   Возвращает nullptr
88 Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
89 Перебор — for (const FContentBrowserItem& Item : InItems)
91   Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = Item.GetInternalItems();
92   Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
94     Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
96       Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
97       Вызывает ItemsForSource.Add(ItemData)
103 Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
105   Если (TSharedPtr<FDragDropOperation> CustomDragOp = SourceAndItemsPair.Key->CreateCustomDragOperation(SourceAndItemsPair.Value))
107     Возвращает CustomDragOp
112 Объявляет — FName FolderBrushName = NAME_None;
113 Объявляет — FName FolderShadowBrushName = NAME_None;
114 Объявляет — FLinearColor FolderColor = ContentBrowserUtils::GetDefaultColor();
116 Если (InItems.Num() > 0)
118   Вызывает DragDropHandlerUtilsPrivate::RetrieveFolderInformation(InItems[0], FolderBrushName, FolderShadowBrushName, FolderColor)
121 Объявляет — FThumbnailOverrideParams FolderThumbnailOverrideParams;
122 Записывает в FolderThumbnailOverrideParams.FolderBrushName значение FolderBrushName
123 Записывает в FolderThumbnailOverrideParams.FolderShadowBrushName значение FolderShadowBrushName
124 Записывает в FolderThumbnailOverrideParams.FolderColorOverride значение FolderColor
126 Объявляет — TSharedRef<FContentBrowserDataDragDropOp> ContentBrowserDragAndDrop = FContentBrowserDataDragDropOp::New(InItems, FolderThumbnailOverrideParams);
127 Возвращает ContentBrowserDragAndDrop
```

<a id="sym-1016313"></a>

## DragDropHandler::HandleDragEventOverride

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 131 · function

```
bool DragDropHandler::HandleDragEventOverride(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent,FuncType Func)
```

AST · строки 131–146

```
133 Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = InItem.GetInternalItems();
134 Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
136   Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
138     Если (Invoke(Func, ItemDataSource, ItemData, InDragDropEvent))
140       Возвращает true
145 Возвращает false
```

<a id="sym-1016314"></a>

## DragDropHandler::ValidateGenericDragEvent

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 148 · function

```
bool DragDropHandler::ValidateGenericDragEvent(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

AST · строки 148–223

```
150 Если (!InItem.IsFolder())
152   Возвращает false
155 Если (TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = InDragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
157   Если (EnumHasAnyFlags(InItem.GetItemCategory(), EContentBrowserItemFlags::Category_Collection))
159     Вызывает ContentDragDropOp->SetToolTip(LOCTEXT("OnDragFoldersOverFolder_CannotDropOnCollectionFolder", "Cannot drop onto a collection folder. Drop onto the collection in the collection view instead."), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
161   Иначе
161     Если (ContentDragDropOp->GetDraggedItems().Num() == 1 && ContentDragDropOp->GetDraggedItems()[0].GetVirtualPath() == InItem.GetVirtualPath())
163       Вызывает ContentDragDropOp->SetToolTip(LOCTEXT("OnDragFoldersOverFolder_CannotSelfDrop", "Cannot move or copy a folder onto itself"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
165     Иначе
167       Объявляет — int32 NumDraggedItems = ContentDragDropOp->GetDraggedItems().Num();
168       Объявляет — int32 NumCanMoveOrCopy = 0;
169       Объявляет — bool bCanCopyOnce = false;
170       Объявляет — bool bCanMoveOnce = false;
171       Перебор — for (const FContentBrowserItem& DraggedItem : ContentDragDropOp->GetDraggedItems())
173         Объявляет — const bool bCanMove = DraggedItem.CanMove(InItem.GetVirtualPath());
174         Объявляет — const bool bCanCopy = DraggedItem.CanCopy(InItem.GetVirtualPath());
175         Обновляет bCanCopyOnce операцией |= с bCanCopy
176         Обновляет bCanMoveOnce операцией |= с bCanMove
177         Если (bCanMove || bCanCopy)
179           Операция — ++NumCanMoveOrCopy
183       Если (NumCanMoveOrCopy == 0)
185         Вызывает ContentDragDropOp->SetToolTip(LOCTEXT("OnDragFoldersOverFolder_CannotDrop", "Cannot move or copy to this folder"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
187       Иначе
189         Объявляет — FText MoveOrCopyString = FText::GetEmpty();
190         Если (bCanCopyOnce && bCanMoveOnce)
192           Записывает в MoveOrCopyString значение LOCTEXT("DragAndDropMoveOrCopy", "Move or copy")
194         Иначе
194           Если (bCanCopyOnce)
196             Записывает в MoveOrCopyString значение LOCTEXT("DragAndDropCopy", "Copy")
198           Иначе
200             Записывает в MoveOrCopyString значение LOCTEXT("DragAndDropMove", "Move")
203         Объявляет — const FText FirstItemText = ContentDragDropOp->GetDraggedItems()[0].GetDisplayName();
204         Объявляет — const FText MoveOrCopyText = (NumCanMoveOrCopy > 1) ? FText::Format(LOCTEXT("OnDragAssetsOverFolder_MultipleItems", "{0} '{1}' and {2} {2}|plural(one=other,other=others)"), MoveOrCopyString, FirstItemText, NumDraggedItems - 1) : FText::Format(LOCTEXT("OnDragAssetsOverFolder_SingularItems", "{0} '{1}'"), MoveOrCopyString, FirstItemText);
208         Если (NumCanMoveOrCopy < NumDraggedItems)
210           Вызывает ContentDragDropOp->SetToolTip(FText::Format(LOCTEXT("OnDragAssetsOverFolder_SomeInvalidItems", "{0}\n\n{1} {1}|plural(one=item,other=items) will be ignored as they cannot be moved or copied"), MoveOrCopyText, NumDraggedItems - NumCanMoveOrCopy), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OKWarn")))
212         Иначе
214           Вызывает ContentDragDropOp->SetToolTip(MoveOrCopyText, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
219   Возвращает true
222 Возвращает false
```

<a id="sym-1016315"></a>

## DragDropHandler::HandleDragEnterItem

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 225 · function

```
bool DragDropHandler::HandleDragEnterItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

AST · строки 225–235

```
228 Если (HandleDragEventOverride(InItem, InDragDropEvent, &UContentBrowserDataSource::HandleDragEnterItem))
230   Возвращает true
234 Возвращает ValidateGenericDragEvent(InItem, InDragDropEvent)
```

<a id="sym-1016316"></a>

## DragDropHandler::HandleDragOverItem

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 237 · function

```
bool DragDropHandler::HandleDragOverItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

AST · строки 237–247

```
240 Если (HandleDragEventOverride(InItem, InDragDropEvent, &UContentBrowserDataSource::HandleDragOverItem))
242   Возвращает true
246 Возвращает ValidateGenericDragEvent(InItem, InDragDropEvent)
```

<a id="sym-1016317"></a>

## DragDropHandler::HandleDragLeaveItem

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 249 · function

```
bool DragDropHandler::HandleDragLeaveItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

AST · строки 249–270

```
252 Если (HandleDragEventOverride(InItem, InDragDropEvent, &UContentBrowserDataSource::HandleDragLeaveItem))
254   Возвращает true
257 Если (!InItem.IsFolder())
259   Возвращает false
263 Если (TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = InDragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
265   Вызывает ContentDragDropOp->ResetToDefaultToolTip()
266   Возвращает true
269 Возвращает false
```

<a id="sym-1016318"></a>

## DragDropHandler::HandleDragDropMoveOrCopy

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 273 · function

```
void DragDropHandler::HandleDragDropMoveOrCopy(const FContentBrowserItem & InDropTargetItem,const TArray<FContentBrowserItem> & InDraggedItems,const TSharedPtr<SWidget> & InParentWidget,const FText InMoveOrCopyMsg,CanMoveOrCopyFuncType InCanMoveOrCopyFunc,BulkMoveOrCopyFuncType InBulkMoveOrCopyFunc)
```

AST · строки 273–321

```
275 Объявляет — const FName InDropTargetPath = InDropTargetItem.GetVirtualPath();
278 Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
279 Перебор — for (const FContentBrowserItem& DraggedItem : InDraggedItems)
281   Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = DraggedItem.GetInternalItems();
282   Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
284     Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
286       Объявляет — FText MoveOrCopyErrorMsg;
287       Если (Invoke(InCanMoveOrCopyFunc, *ItemDataSource, ItemData, InDropTargetPath, &MoveOrCopyErrorMsg))
289         Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
290         Вызывает ItemsForSource.Add(ItemData)
292       Иначе
294         Вызывает AssetViewUtils::ShowErrorNotifcation(MoveOrCopyErrorMsg)
301 Объявляет — int32 NumMovedOrCopiedItems = 0;
302 Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
304   Если (Invoke(InBulkMoveOrCopyFunc, *SourceAndItemsPair.Key, SourceAndItemsPair.Value, InDropTargetPath))
307     Обновляет NumMovedOrCopiedItems операцией += с SourceAndItemsPair.Value.Num()
312 Если (InParentWidget)
314   Объявляет — const bool bWasSuccessful = NumMovedOrCopiedItems > 0;
315   Объявляет — const ContentBrowserUtils::EDisplayMessageType MessageType = bWasSuccessful ? ContentBrowserUtils::EDisplayMessageType::Successful : ContentBrowserUtils::EDisplayMessageType::Info;
316   Объявляет — const FText Message = FText::Format(InMoveOrCopyMsg, NumMovedOrCopiedItems, InDropTargetItem.GetDisplayName());
317   Объявляет — const FVector2f& CursorPos = FSlateApplication::Get().GetCursorPos();
318   Объявляет — FSlateRect MessageAnchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
319   Вызывает ContentBrowserUtils::DisplayMessage(Message, MessageAnchor, InParentWidget.ToSharedRef(), MessageType)
```

<a id="sym-1016319"></a>

## DragDropHandler::HandleDragDropMove

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 323 · function

```
void DragDropHandler::HandleDragDropMove(const FContentBrowserItem & InDropTargetItem,const TArray<FContentBrowserItem> & InDraggedItems,const TSharedPtr<SWidget> & InParentWidget)
```

AST · строки 323–326

```
325 Возвращает HandleDragDropMoveOrCopy(InDropTargetItem, InDraggedItems, InParentWidget, LOCTEXT("ItemsDroppedMove", "{0} {0}|plural(one=item,other=items) moved to '.../{1}'"), &UContentBrowserDataSource::CanMoveItem, &UContentBrowserDataSource::BulkMoveItems)
```

<a id="sym-1016320"></a>

## DragDropHandler::HandleDragDropCopy

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 328 · function

```
void DragDropHandler::HandleDragDropCopy(const FContentBrowserItem & InDropTargetItem,const TArray<FContentBrowserItem> & InDraggedItems,const TSharedPtr<SWidget> & InParentWidget)
```

AST · строки 328–331

```
330 Возвращает HandleDragDropMoveOrCopy(InDropTargetItem, InDraggedItems, InParentWidget, LOCTEXT("ItemsDroppedCopy", "{0} {0}|plural(one=item,other=items) copied to '.../{1}'"), &UContentBrowserDataSource::CanCopyItem, &UContentBrowserDataSource::BulkCopyItems)
```

<a id="sym-1016321"></a>

## DragDropHandler::HandleDragDropOnItem

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 333 · function

```
bool DragDropHandler::HandleDragDropOnItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent,const TSharedRef<SWidget> & InParentWidget)
```

AST · строки 333–424

```
336 Если (HandleDragEventOverride(InItem, InDragDropEvent, &UContentBrowserDataSource::HandleDragDropOnItem))
338   Возвращает true
341 Если (!InItem.IsFolder())
343   Возвращает false
347 Если (TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = InDragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
349   Объявляет — static const FName MenuName = "ContentBrowser.DragDropContextMenu";
351   Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
352   Если (!ToolMenus->IsMenuRegistered(MenuName))
354     Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(MenuName);
355     Объявляет — FToolMenuSection& Section = Menu->AddSection("MoveCopy", LOCTEXT("MoveCopyMenuHeading_Generic", "Move/Copy..."));
357     Вызывает Section.AddDynamicEntry("DragDropMoveCopy_Dynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserDataMenuContext_DragDropMenu* ContextObject = InSection.FindContext<UContentBrowserDataMenuContext_DragDropMenu>(); checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_DragDropMenu was missing!")); if (ContextObject->bCanMove) { InSection.AddMenuEntry( "DragDropMove", LOCTEXT("DragDropMove", "Move Here"), LOCTEXT("DragDropMoveTooltip", "Move the dragged items to this folder, preserving the structure of any copied folders."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DropTargetItem = ContextObject->DropTargetItem, DraggedItems = ContextObject->DraggedItems, ParentWidget = ContextObject->ParentWidget]() { HandleDragDropMove(DropTargetItem, DraggedItems, ParentWidget.Pin()); })) ); } if (ContextObject->bCanCopy) { InSection.AddMenuEntry( "DragDropCopy", LOCTEXT("DragDropCopy", "Copy Here"), LOCTEXT("DragDropCopyTooltip", "Copy the dragged items to this folder, preserving the structure of any copied folders."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DropTargetItem = ContextObject->DropTargetItem, DraggedItems = ContextObject->DraggedItems, ParentWidget = ContextObject->ParentWidget]() { HandleDragDropCopy(DropTargetItem, DraggedItems, ParentWidget.Pin()); })) ); } }))
386   Если (UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName))
389     Вызывает Menu->AddSection("MoveCopy", FText::Format(LOCTEXT("MoveCopyMenuHeading_Fmt", "Move/Copy to {0}"), InItem.GetDisplayName()))
392   Объявляет — UContentBrowserDataMenuContext_DragDropMenu* ContextObject = NewObject<UContentBrowserDataMenuContext_DragDropMenu>();
393   Записывает в ContextObject->DropTargetItem значение InItem
394   Записывает в ContextObject->DraggedItems значение ContentDragDropOp->GetDraggedItems()
395   Записывает в ContextObject->bCanMove значение false
396   Записывает в ContextObject->bCanCopy значение false
397   Перебор — for (const FContentBrowserItem& DraggedItem : ContextObject->DraggedItems)
399     Обновляет ContextObject->bCanMove операцией |= с DraggedItem.CanMove(ContextObject->DropTargetItem.GetVirtualPath())
400     Обновляет ContextObject->bCanCopy операцией |= с DraggedItem.CanCopy(ContextObject->DropTargetItem.GetVirtualPath())
402     Если (ContextObject->bCanMove && ContextObject->bCanCopy)
404       Выходит из ближайшего цикла или switch — break;
407   Записывает в ContextObject->ParentWidget значение InParentWidget
409   Объявляет — FToolMenuContext MenuContext(ContextObject);
410   Объявляет — TSharedRef<SWidget> MenuWidget = ToolMenus->GenerateWidget(MenuName, MenuContext);
412   Вызывает FSlateApplication::Get().PushMenu( InParentWidget, FWidgetPath(), MenuWidget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
420   Возвращает true
423 Возвращает false
```

<a id="sym-1016322"></a>

## DragDropHandler::HandleDragDropOnItem::__anon87bc98550102

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 358 · function

```
DragDropHandler::HandleDragDropOnItem::__anon87bc98550102(FToolMenuSection& InSection)
```

Лямбда AST · строки 358–383

```
357 Захват лямбды — []
359 Объявляет — const UContentBrowserDataMenuContext_DragDropMenu* ContextObject = InSection.FindContext<UContentBrowserDataMenuContext_DragDropMenu>();
360 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_DragDropMenu was missing!"))
362 Если (ContextObject->bCanMove)
364   Вызывает InSection.AddMenuEntry( "DragDropMove", LOCTEXT("DragDropMove", "Move Here"), LOCTEXT("DragDropMoveTooltip", "Move the dragged items to this folder, preserving the structure of any copied folders."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DropTargetItem = ContextObject->DropTargetItem, DraggedItems = ContextObject->DraggedItems, ParentWidget = ContextObject->ParentWidget]() { HandleDragDropMove(DropTargetItem, DraggedItems, ParentWidget.Pin()); })) )
373 Если (ContextObject->bCanCopy)
375   Вызывает InSection.AddMenuEntry( "DragDropCopy", LOCTEXT("DragDropCopy", "Copy Here"), LOCTEXT("DragDropCopyTooltip", "Copy the dragged items to this folder, preserving the structure of any copied folders."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([DropTargetItem = ContextObject->DropTargetItem, DraggedItems = ContextObject->DraggedItems, ParentWidget = ContextObject->ParentWidget]() { HandleDragDropCopy(DropTargetItem, DraggedItems, ParentWidget.Pin()); })) )
```

<a id="sym-1016323"></a>

## DragDropHandler::HandleDragDropOnItem::__anon87bc98550102::__anon87bc98550202

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 369 · function

```
DragDropHandler::HandleDragDropOnItem::__anon87bc98550102::__anon87bc98550202()
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [DropTargetItem = ContextObject->DropTargetItem, DraggedItems = ContextObject->DraggedItems, ParentWidget = ContextObject->ParentWidget]
369 Вызывает HandleDragDropMove(DropTargetItem, DraggedItems, ParentWidget.Pin())
```

<a id="sym-1016324"></a>

## DragDropHandler::HandleDragDropOnItem::__anon87bc98550102::__anon87bc98550302

Source/Editor/ContentBrowser/Private/DragDropHandler.cpp, строка 380 · function

```
DragDropHandler::HandleDragDropOnItem::__anon87bc98550102::__anon87bc98550302()
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [DropTargetItem = ContextObject->DropTargetItem, DraggedItems = ContextObject->DraggedItems, ParentWidget = ContextObject->ParentWidget]
380 Вызывает HandleDragDropCopy(DropTargetItem, DraggedItems, ParentWidget.Pin())
```

<a id="sym-1016325"></a>

## DragDropHandler::CreateDragOperation

Source/Editor/ContentBrowser/Private/DragDropHandler.h, строка 20 · prototype

```
TSharedPtr<FDragDropOperation> DragDropHandler::CreateDragOperation(TArrayView<const FContentBrowserItem> InItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016312)

Комментарий исходника

```
Called to provide drag and drop handling when starting a drag event.
@return A drag operation, or null if no drag can be performed.
```

<a id="sym-1016326"></a>

## DragDropHandler::HandleDragEnterItem

Source/Editor/ContentBrowser/Private/DragDropHandler.h, строка 26 · prototype

```
bool DragDropHandler::HandleDragEnterItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016315)

Комментарий исходника

```
Called to provide drag and drop handling when a drag event enters an item, such as performing validation and reporting error information.
@return True if the drag event can be handled (even if it won't be because it's invalid), or false to allow something else to deal with it instead.
```

<a id="sym-1016327"></a>

## DragDropHandler::HandleDragOverItem

Source/Editor/ContentBrowser/Private/DragDropHandler.h, строка 32 · prototype

```
bool DragDropHandler::HandleDragOverItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016316)

Комментарий исходника

```
Called to provide drag and drop handling while a drag event is over an item, such as performing validation and reporting error information.
@return True if the drag event can be handled (even if it won't be because it's invalid), or false to allow something else to deal with it instead.
```

<a id="sym-1016328"></a>

## DragDropHandler::HandleDragLeaveItem

Source/Editor/ContentBrowser/Private/DragDropHandler.h, строка 38 · prototype

```
bool DragDropHandler::HandleDragLeaveItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016317)

Комментарий исходника

```
Called to provide drag and drop handling when a drag event leaves an item, such as clearing any error information set during earlier validation.
@return True if the drag event can be handled (even if it won't be because it's invalid), or false to allow something else to deal with it instead.
```

<a id="sym-1016329"></a>

## DragDropHandler::HandleDragDropOnItem

Source/Editor/ContentBrowser/Private/DragDropHandler.h, строка 44 · prototype

```
bool DragDropHandler::HandleDragDropOnItem(const FContentBrowserItem & InItem,const FDragDropEvent & InDragDropEvent,const TSharedRef<SWidget> & InParentWidget)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016321)

Комментарий исходника

```
Called to provide drag and drop handling when a drag event is dropped on an item.
@return True if the drag event can be handled (even if it wasn't because it was invalid), or false to allow something else to deal with it instead.
```

<a id="sym-1016330"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::CheckAndGetCollectionColor

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 12 · function

```
TOptional<FLinearColor> UE::Editor::ContentBrowser::ExtensionUtils::CheckAndGetCollectionColor(const FString & InVirtualPath)
```

AST · строки 12–24

```
14 Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
15 Объявляет — FName CollectionName;
16 Объявляет — ECollectionShareType::Type CollectionFolderShareType = ECollectionShareType::CST_All;
18 Если (ContentBrowserUtils::IsCollectionPath(InVirtualPath, &CollectionContainer , &CollectionName, &CollectionFolderShareType))
20   Возвращает CollectionViewUtils::GetCustomColor(CollectionContainer.Get(), CollectionName, CollectionFolderShareType)
23 Возвращает TOptional<FLinearColor>()
```

<a id="sym-1016331"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 26 · function

```
TOptional<FLinearColor> UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(const FContentBrowserItem & FolderItem)
```

AST · строки 26–34

```
28 Если (TOptional<FLinearColor> CollectionColor = CheckAndGetCollectionColor(FolderItem.GetVirtualPath().ToString()))
30   Возвращает CollectionColor
33 Возвращает ContentBrowserUtils::GetPathColor(FolderItem.GetInvariantPath().ToString())
```

<a id="sym-1016332"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 36 · function

```
TOptional<FLinearColor> UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(const FContentBrowserItemPath & FolderPath)
```

AST · строки 36–49

```
38 Если (TOptional<FLinearColor> CollectionColor = CheckAndGetCollectionColor(FolderPath.GetVirtualPathString()))
40   Возвращает CollectionColor
43 Если (FolderPath.HasInternalPath())
45   Возвращает ContentBrowserUtils::GetPathColor(FolderPath.GetInternalPathString())
48 Возвращает TOptional<FLinearColor>()
```

<a id="sym-1016333"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 51 · function

```
TOptional<FLinearColor> UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(const FName & FolderPath)
```

AST · строки 51–55

```
53 Объявляет — const FContentBrowserItemPath ItemPath(FolderPath, EContentBrowserPathType::Internal);
54 Возвращает GetFolderColor(ItemPath)
```

<a id="sym-1016334"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 57 · function

```
void UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor(const FName & FolderPath,const FLinearColor & FolderColor)
```

AST · строки 57–60

```
59 Вызывает ContentBrowserUtils::SetPathColor(FolderPath.ToString(), FolderColor)
```

<a id="sym-1016335"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 62 · function

```
bool UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite(const FContentBrowserItemPath & ItemPath)
```

Возвращает результат ContentBrowserUtils::IsFavoriteFolder с аргументами ItemPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает ContentBrowserUtils::IsFavoriteFolder(ItemPath)
```

<a id="sym-1016336"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserExtensionUtils.cpp, строка 67 · function

```
void UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite(const FString & FolderPath,bool bIsFavorite)
```

AST · строки 67–78

```
69 Если (bIsFavorite)
71   Вызывает ContentBrowserUtils::AddFavoriteFolder(FContentBrowserItemPath(FolderPath, EContentBrowserPathType::Internal))
73 Иначе
75   Вызывает ContentBrowserUtils::RemoveFavoriteFolder(FContentBrowserItemPath(FolderPath, EContentBrowserPathType::Internal))
```

<a id="sym-1016337"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ICBSearchOverrideInstance

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 13 · prototype

```
UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ICBSearchOverrideInstance()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1016338"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::~ICBSearchOverrideInstance

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 14 · prototype

```
UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::~ICBSearchOverrideInstance()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1016339"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::IsOverrideActive

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 16 · function

```
bool UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::IsOverrideActive() const
```

AST · строки 16–19

```
18 Возвращает bIsOverrideActive
```

<a id="sym-1016340"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ToggleOverride

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 21 · function

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ToggleOverride()
```

AST · строки 21–25

```
23 Записывает в bIsOverrideActive значение !bIsOverrideActive
24 Вызывает GetInternalApi().OnOverrideActiveChanged.Broadcast()
```

<a id="sym-1016341"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::SetUserSearching

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 27 · function

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::SetUserSearching(bool bIsSearching)
```

AST · строки 27–30

```
29 Вызывает GetInternalApi().OnRequestSetUserSearching.ExecuteIfBound(bIsSearching)
```

<a id="sym-1016342"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::RequestQuickFrontendListRefresh

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 32 · function

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::RequestQuickFrontendListRefresh()
```

AST · строки 32–35

```
34 Вызывает GetInternalApi().OnRequestQuickFrontendListRefresh.ExecuteIfBound()
```

<a id="sym-1016343"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::PublishResults

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 37 · function

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::PublishResults(TArrayView<TSharedPtr<FAssetViewItem>> Items)
```

AST · строки 37–40

```
39 Вызывает GetInternalApi().PublishedResults.Append(Items)
```

<a id="sym-1016344"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::GetInternalApi

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 42 · function

```
FInternalApiWrapper & UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::GetInternalApi()
```

Границы Ctags · строки 42–49

```
44 Если (!InternalApi)
46   Записывает в InternalApi значение MakeUnique<FInternalApiWrapper>(*this)
48 Возвращает *InternalApi
```

<a id="sym-1016345"></a>

## UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnFilteringReset

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 51 · function

```
void UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnFilteringReset()
```

AST · строки 51–56

```
53 Вызывает PublishedResults.Reset()
54 Записывает в bAllKnownItemsAvailableNotified значение false
55 Вызывает Instance.OnFilteringResetImplementation()
```

<a id="sym-1016346"></a>

## UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnAllKnownItemsAvailable

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverride.cpp, строка 58 · function

```
void UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnAllKnownItemsAvailable()
```

AST · строки 58–65

```
60 Если (!bAllKnownItemsAvailableNotified)
62   Записывает в bAllKnownItemsAvailableNotified значение true
63   Вызывает Instance.OnAllKnownItemsAvailableImplementation()
```

<a id="sym-1016347"></a>

## UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::FInternalApiWrapper

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverrideInternal.h, строка 16 · function

```
UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::FInternalApiWrapper(ICBSearchOverrideInstance & InInstance)
```

AST · строки 16–18

```
17 Инициализирует — : Instance(InInstance)
18 Пустое тело функции.
```

<a id="sym-1016348"></a>

## UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnFilteringReset

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverrideInternal.h, строка 20 · prototype

```
void UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnFilteringReset()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016345)

<a id="sym-1016349"></a>

## UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnAllKnownItemsAvailable

Source/Editor/ContentBrowser/Private/Experimental/ContentBrowserSearchOverrideInternal.h, строка 21 · prototype

```
void UE::Editor::ContentBrowser::Extension::FInternalApiWrapper::OnAllKnownItemsAvailable()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016346)

<a id="sym-1016350"></a>

## FFilter_ShowRedirectors::FFilter_ShowRedirectors

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 18 · function

```
FFilter_ShowRedirectors::FFilter_ShowRedirectors(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 18–21

```
19 Инициализирует — : FFrontendFilter(InCategory)
20 Пустое тело функции.
```

<a id="sym-1016351"></a>

## FFilter_ShowRedirectors::GetDisplayName

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 24 · function

```
FText FFilter_ShowRedirectors::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ShowRedirectors", "Show Redirectors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("FrontendFilter_ShowRedirectors", "Show Redirectors")
```

<a id="sym-1016352"></a>

## FFilter_ShowRedirectors::GetToolTipText

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 30 · function

```
FText FFilter_ShowRedirectors::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_ShowRedirectorsToolTip", "Allow display of Redirectors.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("FrontendFilter_ShowRedirectorsToolTip", "Allow display of Redirectors.")
```

<a id="sym-1016353"></a>

## FFilter_ShowRedirectors::GetIconName

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 36 · function

```
FName FFilter_ShowRedirectors::GetIconName() const
```

AST · строки 36–39

```
38 Возвращает NAME_None
```

<a id="sym-1016354"></a>

## FFilter_ShowRedirectors::ActiveStateChanged

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 42 · function

```
void FFilter_ShowRedirectors::ActiveStateChanged(bool bActive)
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-1016355"></a>

## FFilter_ShowRedirectors::SaveSettings

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 48 · function

```
void FFilter_ShowRedirectors::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1016356"></a>

## FFilter_ShowRedirectors::LoadSettings

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 54 · function

```
void FFilter_ShowRedirectors::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-1016357"></a>

## FFilter_HideOtherDevelopers::FFilter_HideOtherDevelopers

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 63 · function

```
FFilter_HideOtherDevelopers::FFilter_HideOtherDevelopers(TSharedPtr<FFrontendFilterCategory> InCategory,FName InFilterBarIdentifier)
```

AST · строки 63–73

```
64 Инициализирует — : FFrontendFilter(InCategory) , FilterBarIdentifier(InFilterBarIdentifier) , PathPermissionList(MakeShared<FPathPermissionList>())
68 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
69 Записывает в ItemDataUpdatedHandle значение ContentBrowserData->OnItemDataUpdated().AddRaw(this, &FFilter_HideOtherDevelopers::HandleItemDataUpdated)
70 Записывает в ItemDataRefreshedHandle значение ContentBrowserData->OnItemDataRefreshed().AddRaw(this, &FFilter_HideOtherDevelopers::HandleItemDataRefreshed)
72 Вызывает BuildFilter()
```

<a id="sym-1016358"></a>

## FFilter_HideOtherDevelopers::~FFilter_HideOtherDevelopers

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 75 · function

```
FFilter_HideOtherDevelopers::~FFilter_HideOtherDevelopers()
```

AST · строки 75–85

```
77 Если (IContentBrowserDataModule* ContentBrowserModule = IContentBrowserDataModule::GetPtr())
79   Если (UContentBrowserDataSubsystem* ContentBrowserData = ContentBrowserModule->GetSubsystem())
81     Вызывает ContentBrowserData->OnItemDataUpdated().Remove(ItemDataUpdatedHandle)
82     Вызывает ContentBrowserData->OnItemDataRefreshed().Remove(ItemDataRefreshedHandle)
```

<a id="sym-1016359"></a>

## FFilter_HideOtherDevelopers::GetPathPermissionList

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 87 · function

```
TSharedRef<const FPathPermissionList> FFilter_HideOtherDevelopers::GetPathPermissionList()
```

AST · строки 87–90

```
89 Возвращает PathPermissionList
```

<a id="sym-1016360"></a>

## FFilter_HideOtherDevelopers::BuildFilter

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 92 · function

```
void FFilter_HideOtherDevelopers::BuildFilter()
```

AST · строки 92–125

```
94 Объявляет — static const FName NAME_OtherDevelopers{"OtherDevelopers"};
96 Объявляет — FName BaseDevelopersPath{TEXTVIEW("/Game/Developers")};
97 Объявляет — FName UserDeveloperFolder(TStringBuilder<256>{ InPlace, BaseDevelopersPath, TEXTVIEW("/"), FPaths::GameUserDeveloperFolderName() });
99 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
100 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
101 Объявляет — TArray<FName> ChildPaths;
102 Вызывает AssetRegistry.GetSubPaths(BaseDevelopersPath, ChildPaths, false)
103 Объявляет — TSet<FName> PreviousPaths = MoveTemp(OtherDeveloperFolders);
104 Вызывает OtherDeveloperFolders.Reset()
105 Вызывает OtherDeveloperFolders.Append(TSet<FName>(ChildPaths))
106 Вызывает OtherDeveloperFolders.Remove(UserDeveloperFolder)
107 Если (OtherDeveloperFolders.Num() != PreviousPaths.Num() || OtherDeveloperFolders.Difference(PreviousPaths).Num() != 0 || PreviousPaths.Difference(OtherDeveloperFolders).Num() != 0)
110   Вызывает UE_LOGF(LogContentBrowser, Verbose, "[%ls] FFilterHideOtherDevelopers rebuilt exclusion list: %ls", *FilterBarIdentifier.ToString(), *FString::JoinBy(OtherDeveloperFolders, TEXT(","), UE_PROJECTION_MEMBER(FName, ToString)))
114   Записывает в PathPermissionList значение MakeShared<FPathPermissionList>()
115   Перебор — for (FName OtherPath : OtherDeveloperFolders)
117     Вызывает PathPermissionList->AddDenyListItem(NAME_OtherDevelopers, WriteToString<256>(OtherPath).ToView())
119   Вызывает BroadcastChangedEvent()
121 Иначе
123   Вызывает UE_LOGF(LogContentBrowser, Verbose, "[%ls] FFilterHideOtherDevelopers keeping previous exclusion list", *FilterBarIdentifier.ToString())
```

<a id="sym-1016361"></a>

## FFilter_HideOtherDevelopers::HandleItemDataRefreshed

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 127 · function

```
void FFilter_HideOtherDevelopers::HandleItemDataRefreshed()
```

Передаёт управление BuildFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает BuildFilter()
```

<a id="sym-1016362"></a>

## FFilter_HideOtherDevelopers::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 132 · function

```
void FFilter_HideOtherDevelopers::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

AST · строки 132–149

```
134 Объявляет — const bool bNeedsRebuild = Algo::AnyOf(InUpdatedItems, [](const FContentBrowserItemDataUpdate& Update){ FName InternalPath = Update.GetItemData().GetInternalPath(); if (!InternalPath.IsNone() && Update.GetItemData().IsFolder() && Update.GetUpdateType() == EContentBrowserItemUpdateType::Added) { if (WriteToString<256>(InternalPath).ToView().StartsWith(TEXTVIEW("/Game/Developers"), ESearchCase::IgnoreCase)) { return true; } } return false; });
145 Если (bNeedsRebuild)
147   Вызывает BuildFilter()
```

<a id="sym-1016363"></a>

## FFilter_HideOtherDevelopers::HandleItemDataUpdated::__anon4bde191d0102

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 134 · function

```
FFilter_HideOtherDevelopers::HandleItemDataUpdated::__anon4bde191d0102(const FContentBrowserItemDataUpdate& Update)
```

Лямбда AST · строки 134–144

```
134 Захват лямбды — []
135 Объявляет — FName InternalPath = Update.GetItemData().GetInternalPath();
136 Если (!InternalPath.IsNone() && Update.GetItemData().IsFolder() && Update.GetUpdateType() == EContentBrowserItemUpdateType::Added)
138   Если (WriteToString<256>(InternalPath).ToView().StartsWith(TEXTVIEW("/Game/Developers"), ESearchCase::IgnoreCase))
140     Возвращает true
143 Возвращает false
```

<a id="sym-1016364"></a>

## FFilter_HideOtherDevelopers::GetDisplayName

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 152 · function

```
FText FFilter_HideOtherDevelopers::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_HideOtherDevelopers", "Hide Other Developers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает LOCTEXT("FrontendFilter_HideOtherDevelopers", "Hide Other Developers")
```

<a id="sym-1016365"></a>

## FFilter_HideOtherDevelopers::GetToolTipText

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 158 · function

```
FText FFilter_HideOtherDevelopers::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FrontendFilter_HideOtherDevelopersTooltip", "Hide the display of assets in developer folders that aren't yours.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LOCTEXT("FrontendFilter_HideOtherDevelopersTooltip", "Hide the display of assets in developer folders that aren't yours.")
```

<a id="sym-1016366"></a>

## FFilter_HideOtherDevelopers::GetIconName

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 164 · function

```
FName FFilter_HideOtherDevelopers::GetIconName() const
```

AST · строки 164–167

```
166 Возвращает NAME_None
```

<a id="sym-1016367"></a>

## FFilter_HideOtherDevelopers::ActiveStateChanged

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 170 · function

```
void FFilter_HideOtherDevelopers::ActiveStateChanged(bool bActive)
```

AST · строки 170–180

```
172 Если (bActive)
174   Вызывает UE_LOGF(LogContentBrowser, Verbose, "[%ls] FFilterHideOtherDevelopers active, hiding content from other developers", *FilterBarIdentifier.ToString())
176 Иначе
178   Вызывает UE_LOGF(LogContentBrowser, Verbose, "[%ls] FFilterHideOtherDevelopers inactive, showing content from all developers", *FilterBarIdentifier.ToString())
```

<a id="sym-1016368"></a>

## FFilter_HideOtherDevelopers::SaveSettings

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 183 · function

```
void FFilter_HideOtherDevelopers::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-1016369"></a>

## FFilter_HideOtherDevelopers::LoadSettings

Source/Editor/ContentBrowser/Private/Filters.cpp, строка 188 · function

```
void FFilter_HideOtherDevelopers::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-1016370"></a>

## FFilter_ShowRedirectors::FFilter_ShowRedirectors

Source/Editor/ContentBrowser/Private/Filters.h, строка 26 · prototype

```
FFilter_ShowRedirectors::FFilter_ShowRedirectors(TSharedPtr<FFrontendFilterCategory> InCategory)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016350)

Комментарий исходника

```
TODO: Consider not giving this the entire viewmodel to sync with filter state
could make viewmode own/create this, or send a smaller interface ptr into the constructor?
```

<a id="sym-1016371"></a>

## FFilter_ShowRedirectors::GetName

Source/Editor/ContentBrowser/Private/Filters.h, строка 29 · function

```
FString FFilter_ShowRedirectors::GetName() const
```

Возвращает результат TEXT с аргументами "ShowRedirectorsBackend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("ShowRedirectorsBackend")
```

<a id="sym-1016372"></a>

## FFilter_ShowRedirectors::GetDisplayName

Source/Editor/ContentBrowser/Private/Filters.h, строка 32 · prototype

```
FText FFilter_ShowRedirectors::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016351)

Комментарий исходника

```
Returns the human readable name for this filter
```

<a id="sym-1016373"></a>

## FFilter_ShowRedirectors::GetToolTipText

Source/Editor/ContentBrowser/Private/Filters.h, строка 35 · prototype

```
FText FFilter_ShowRedirectors::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016352)

Комментарий исходника

```
Returns the tooltip for this filter, shown in the filters menu
```

<a id="sym-1016374"></a>

## FFilter_ShowRedirectors::GetIconName

Source/Editor/ContentBrowser/Private/Filters.h, строка 38 · prototype

```
FName FFilter_ShowRedirectors::GetIconName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016353)

Комментарий исходника

```
Returns the name of the icon to use in menu entries
```

<a id="sym-1016375"></a>

## FFilter_ShowRedirectors::IsInverseFilter

Source/Editor/ContentBrowser/Private/Filters.h, строка 42 · function

```
bool FFilter_ShowRedirectors::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–46

```
45 Возвращает true
```

<a id="sym-1016376"></a>

## FFilter_ShowRedirectors::ActiveStateChanged

Source/Editor/ContentBrowser/Private/Filters.h, строка 49 · prototype

```
void FFilter_ShowRedirectors::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016354)

Комментарий исходника

```
Notification that the filter became active or inactive
```

<a id="sym-1016377"></a>

## FFilter_ShowRedirectors::SaveSettings

Source/Editor/ContentBrowser/Private/Filters.h, строка 52 · prototype

```
void FFilter_ShowRedirectors::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016355)

Комментарий исходника

```
Can be overriden for custom FilterBar subclasses to save settings, currently not implemented in any gneeric Filter Bar
```

<a id="sym-1016378"></a>

## FFilter_ShowRedirectors::LoadSettings

Source/Editor/ContentBrowser/Private/Filters.h, строка 55 · prototype

```
void FFilter_ShowRedirectors::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016356)

Комментарий исходника

```
Can be overriden for custom FilterBar subclasses to load settings, currently not implemented in any gneeric Filter Bar
```

<a id="sym-1016379"></a>

## FFilter_ShowRedirectors::PassesFilter

Source/Editor/ContentBrowser/Private/Filters.h, строка 58 · function

```
bool FFilter_ShowRedirectors::PassesFilter(FAssetFilterType InItem) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1016380"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::FFrontendFilter_GatherDynamicCollectionsExpressionContext

Source/Editor/ContentBrowser/Private/Filters.h, строка 68 · prototype

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::FFrontendFilter_GatherDynamicCollectionsExpressionContext(const TArray<TSharedPtr<ICollectionContainer>> & CollectionContainers,TArray<FCollectionRef> & OutReferencedDynamicCollections)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016404)

<a id="sym-1016381"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::~FFrontendFilter_GatherDynamicCollectionsExpressionContext

Source/Editor/ContentBrowser/Private/Filters.h, строка 69 · prototype

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::~FFrontendFilter_GatherDynamicCollectionsExpressionContext()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016405)

<a id="sym-1016382"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestBasicStringExpression

Source/Editor/ContentBrowser/Private/Filters.h, строка 71 · prototype

```
bool FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016407)

<a id="sym-1016383"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestComplexExpression

Source/Editor/ContentBrowser/Private/Filters.h, строка 72 · prototype

```
bool FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016408)

<a id="sym-1016384"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestAgainstAvailableCollections

Source/Editor/ContentBrowser/Private/Filters.h, строка 75 · prototype

```
bool FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestAgainstAvailableCollections(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016409)

<a id="sym-1016385"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::FDynamicCollectionRefAndDepth::FDynamicCollectionRefAndDepth

Source/Editor/ContentBrowser/Private/Filters.h, строка 80 · function

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::FDynamicCollectionRefAndDepth::FDynamicCollectionRefAndDepth(const FCollectionRef & InCollection,const int32 InRecursionDepth)
```

AST · строки 80–84

```
81 Инициализирует — : Collection(InCollection) , RecursionDepth(InRecursionDepth)
83 Пустое тело функции.
```

<a id="sym-1016386"></a>

## FFilter_HideOtherDevelopers::FFilter_HideOtherDevelopers

Source/Editor/ContentBrowser/Private/Filters.h, строка 107 · prototype

```
FFilter_HideOtherDevelopers::FFilter_HideOtherDevelopers(TSharedPtr<FFrontendFilterCategory> InCategory,FName FilterBarIdentifier)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016357)

<a id="sym-1016387"></a>

## FFilter_HideOtherDevelopers::operator =

Source/Editor/ContentBrowser/Private/Filters.h, строка 108 · prototype

```
FFilter_HideOtherDevelopers & FFilter_HideOtherDevelopers::operator =(const FFilter_HideOtherDevelopers &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1016388"></a>

## FFilter_HideOtherDevelopers::~FFilter_HideOtherDevelopers

Source/Editor/ContentBrowser/Private/Filters.h, строка 109 · prototype

```
FFilter_HideOtherDevelopers::~FFilter_HideOtherDevelopers()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016358)

<a id="sym-1016389"></a>

## FFilter_HideOtherDevelopers::GetPathPermissionList

Source/Editor/ContentBrowser/Private/Filters.h, строка 112 · prototype

```
TSharedRef<const FPathPermissionList> FFilter_HideOtherDevelopers::GetPathPermissionList()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016359)

Комментарий исходника

```
Get the list of folders to be denied when this filter is active (visually disabled, becuase it's an inverse filter)
```

<a id="sym-1016390"></a>

## FFilter_HideOtherDevelopers::PassesFilter

Source/Editor/ContentBrowser/Private/Filters.h, строка 116 · function

```
bool FFilter_HideOtherDevelopers::PassesFilter(FAssetFilterType InItem) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-1016391"></a>

## FFilter_HideOtherDevelopers::GetName

Source/Editor/ContentBrowser/Private/Filters.h, строка 119 · function

```
FString FFilter_HideOtherDevelopers::GetName() const
```

Возвращает результат TEXT с аргументами "HideOtherDevelopersBackend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает TEXT("HideOtherDevelopersBackend")
```

<a id="sym-1016392"></a>

## FFilter_HideOtherDevelopers::GetDisplayName

Source/Editor/ContentBrowser/Private/Filters.h, строка 122 · prototype

```
FText FFilter_HideOtherDevelopers::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016364)

Комментарий исходника

```
Returns the human readable name for this filter
```

<a id="sym-1016393"></a>

## FFilter_HideOtherDevelopers::GetToolTipText

Source/Editor/ContentBrowser/Private/Filters.h, строка 125 · prototype

```
FText FFilter_HideOtherDevelopers::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016365)

Комментарий исходника

```
Returns the tooltip for this filter, shown in the filters menu
```

<a id="sym-1016394"></a>

## FFilter_HideOtherDevelopers::GetIconName

Source/Editor/ContentBrowser/Private/Filters.h, строка 128 · prototype

```
FName FFilter_HideOtherDevelopers::GetIconName() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016366)

Комментарий исходника

```
Returns the name of the icon to use in menu entries
```

<a id="sym-1016395"></a>

## FFilter_HideOtherDevelopers::ActiveStateChanged

Source/Editor/ContentBrowser/Private/Filters.h, строка 131 · prototype

```
void FFilter_HideOtherDevelopers::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016367)

Комментарий исходника

```
Notification that the filter became active or inactive
```

<a id="sym-1016396"></a>

## FFilter_HideOtherDevelopers::ModifyContextMenu

Source/Editor/ContentBrowser/Private/Filters.h, строка 134 · function

```
void FFilter_HideOtherDevelopers::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1016397"></a>

## FFilter_HideOtherDevelopers::SaveSettings

Source/Editor/ContentBrowser/Private/Filters.h, строка 137 · prototype

```
void FFilter_HideOtherDevelopers::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016368)

Комментарий исходника

```
Can be overriden for custom FilterBar subclasses to save settings, currently not implemented in any gneeric Filter Bar
```

<a id="sym-1016398"></a>

## FFilter_HideOtherDevelopers::LoadSettings

Source/Editor/ContentBrowser/Private/Filters.h, строка 140 · prototype

```
void FFilter_HideOtherDevelopers::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016369)

Комментарий исходника

```
Can be overriden for custom FilterBar subclasses to load settings, currently not implemented in any gneeric Filter Bar
```

<a id="sym-1016399"></a>

## FFilter_HideOtherDevelopers::BuildFilter

Source/Editor/ContentBrowser/Private/Filters.h, строка 143 · prototype

```
void FFilter_HideOtherDevelopers::BuildFilter()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016360)

<a id="sym-1016400"></a>

## FFilter_HideOtherDevelopers::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/Filters.h, строка 146 · prototype

```
void FFilter_HideOtherDevelopers::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016362)

Комментарий исходника

```
Handle new folders being added to rebuild the filter
```

<a id="sym-1016401"></a>

## FFilter_HideOtherDevelopers::HandleItemDataRefreshed

Source/Editor/ContentBrowser/Private/Filters.h, строка 147 · prototype

```
void FFilter_HideOtherDevelopers::HandleItemDataRefreshed()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016361)

<a id="sym-1016402"></a>

## FrontendFilterHelper::GetDependencies

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 82 · function

```
void FrontendFilterHelper::GetDependencies(const FARFilter & InAssetRegistryFilter,const IAssetRegistry & AssetRegistry,TSet<FName> & OutDependencySet)
```

AST · строки 82–111

```
84 Объявляет — TArray<FName> PackageNamesToProcess;
86 Объявляет — TArray<FAssetData> FoundAssets;
87 Вызывает AssetRegistry.GetAssets(InAssetRegistryFilter, FoundAssets)
88 Перебор — for (const FAssetData& AssetData : FoundAssets)
90   Вызывает PackageNamesToProcess.Add(AssetData.PackageName)
91   Вызывает OutDependencySet.Add(AssetData.PackageName)
95 Объявляет — TArray<FAssetIdentifier> AssetDependencies;
96 Цикл с условием — while (PackageNamesToProcess.Num() > 0)
98   Объявляет — const FName PackageName = PackageNamesToProcess.Pop(EAllowShrinking::No);
99   Вызывает AssetDependencies.Reset()
100   Вызывает AssetRegistry.GetDependencies(FAssetIdentifier(PackageName), AssetDependencies)
101   Перебор — for (const FAssetIdentifier& Dependency : AssetDependencies)
103     Объявляет — bool bIsAlreadyInSet = false;
104     Вызывает OutDependencySet.Add(Dependency.PackageName, &bIsAlreadyInSet)
105     Если (bIsAlreadyInSet == false)
107       Вызывает PackageNamesToProcess.Add(Dependency.PackageName)
```

<a id="sym-1016403"></a>

## FrontendFilterHelper::GetWorldBookmark

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 114 · function

```
bool FrontendFilterHelper::GetWorldBookmark(const IAssetRegistry * AssetRegistry,const FAssetData & InAssetData,FAssetData & OutValue)
```

AST · строки 114–127

```
117 Объявляет — FString WorldAssetName;
118 Если (InAssetData.GetTagValue(NAME_BookmarkWorld, WorldAssetName))
120   Объявляет — FSoftObjectPath WorldAsset = FSoftObjectPath(WorldAssetName);
121   Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldAsset)
122   Записывает в OutValue значение AssetRegistry->GetAssetByObjectPath(WorldAsset)
123   Возвращает true
126 Возвращает false
```

<a id="sym-1016404"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::FFrontendFilter_GatherDynamicCollectionsExpressionContext

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 140 · function

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::FFrontendFilter_GatherDynamicCollectionsExpressionContext(const TArray<TSharedPtr<ICollectionContainer>> & CollectionContainers,TArray<FCollectionRef> & OutReferencedDynamicCollections)
```

AST · строки 140–169

```
141 Инициализирует — : AvailableDynamicCollections() , ReferencedDynamicCollections(OutReferencedDynamicCollections) , CurrentRecursionDepth(0)
145 Объявляет — TArray<FCollectionNameType> AvailableCollections;
146 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
148   Если (CollectionContainer->IsHidden())
150     Переходит к следующей итерации — continue;
153   Вызывает AvailableCollections.Reset()
154   Вызывает CollectionContainer->GetCollections(AvailableCollections)
156   Перебор — for (const FCollectionNameType& AvailableCollection : AvailableCollections)
159     Объявляет — ECollectionStorageMode::Type StorageMode = ECollectionStorageMode::Static;
160     Вызывает CollectionContainer->GetCollectionStorageMode(AvailableCollection.Name, AvailableCollection.Type, StorageMode)
161     Если (StorageMode != ECollectionStorageMode::Dynamic)
163       Переходит к следующей итерации — continue;
166     Вызывает AvailableDynamicCollections.Emplace(CollectionContainer, AvailableCollection)
```

<a id="sym-1016405"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::~FFrontendFilter_GatherDynamicCollectionsExpressionContext

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 171 · function

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::~FFrontendFilter_GatherDynamicCollectionsExpressionContext()
```

AST · строки 171–186

```
174 Вызывает FoundDynamicCollections.Sort([](const FDynamicCollectionRefAndDepth& A, const FDynamicCollectionRefAndDepth& B) { return A.Collection.Container.Get() < B.Collection.Container.Get() || (A.Collection.Container.Get() == B.Collection.Container.Get() && A.RecursionDepth > B.RecursionDepth); })
180 Вызывает ReferencedDynamicCollections.Reset()
181 Вызывает ReferencedDynamicCollections.Reserve(FoundDynamicCollections.Num())
182 Перебор — for (const auto& FoundDynamicCollection : FoundDynamicCollections)
184   Вызывает ReferencedDynamicCollections.Add(FoundDynamicCollection.Collection)
```

<a id="sym-1016406"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::~FFrontendFilter_GatherDynamicCollectionsExpressionContext::__anon3b7710fd0102

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 175 · function

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::~FFrontendFilter_GatherDynamicCollectionsExpressionContext::__anon3b7710fd0102(const FDynamicCollectionRefAndDepth& A, const FDynamicCollectionRefAndDepth& B)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — []
176 Возвращает A.Collection.Container.Get() < B.Collection.Container.Get() || (A.Collection.Container.Get() == B.Collection.Container.Get() && A.RecursionDepth > B.RecursionDepth)
```

<a id="sym-1016407"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestBasicStringExpression

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 188 · function

```
bool FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 188–192

```
190 Вызывает TestAgainstAvailableCollections(InValue, InTextComparisonMode)
191 Возвращает false
```

<a id="sym-1016408"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestComplexExpression

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 194 · function

```
bool FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 194–211

```
196 Объявляет — using namespace UE::ContentBrowser;
199 Если (InKey == CollectionKeyName || InKey == TagKeyName)
202   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
204     Возвращает false
207   Вызывает TestAgainstAvailableCollections(InValue, InTextComparisonMode)
210 Возвращает false
```

<a id="sym-1016409"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestAgainstAvailableCollections

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 213 · function

```
bool FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestAgainstAvailableCollections(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 213–243

```
215 Перебор — for (const FCollectionRef& DynamicCollection : AvailableDynamicCollections)
217   Объявляет — const FString DynamicCollectionNameStr = DynamicCollection.Name.ToString();
218   Если (TextFilterUtils::TestBasicStringExpression(DynamicCollectionNameStr, InValue, InTextComparisonMode))
220     Объявляет — const bool bCollectionAlreadyProcessed = FoundDynamicCollections.ContainsByPredicate([&DynamicCollection](const FDynamicCollectionRefAndDepth& Other) { return DynamicCollection.Container == Other.Collection.Container && DynamicCollection.Name == Other.Collection.Name && DynamicCollection.Type == Other.Collection.Type; });
227     Если (!bCollectionAlreadyProcessed)
229       Вызывает FoundDynamicCollections.Emplace(DynamicCollection, CurrentRecursionDepth)
232       Операция — ++CurrentRecursionDepth
233       Объявляет — bool bUnused = false;
234       Вызывает DynamicCollection.Container->TestDynamicQuery(DynamicCollection.Name, DynamicCollection.Type, *this, bUnused)
235       Операция — --CurrentRecursionDepth
238     Возвращает true
242 Возвращает false
```

<a id="sym-1016410"></a>

## FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestAgainstAvailableCollections::__anon3b7710fd0202

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 221 · function

```
FFrontendFilter_GatherDynamicCollectionsExpressionContext::TestAgainstAvailableCollections::__anon3b7710fd0202(const FDynamicCollectionRefAndDepth& Other)
```

Лямбда AST · строки 221–225

```
220 Захват лямбды — [&DynamicCollection]
222 Возвращает DynamicCollection.Container == Other.Collection.Container && DynamicCollection.Name == Other.Collection.Name && DynamicCollection.Type == Other.Collection.Type
```

<a id="sym-1016411"></a>

## FFrontendFilter_TextFilterExpressionContext::FFrontendFilter_TextFilterExpressionContext

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 251 · function

```
FFrontendFilter_TextFilterExpressionContext::FFrontendFilter_TextFilterExpressionContext(const TArray<TSharedPtr<ICollectionContainer>> & InCollectionContainers,const TArray<FCollectionRef> & InReferencedDynamicCollections)
```

AST · строки 251–265

```
252 Инициализирует — : CollectionContainers(InCollectionContainers) , ReferencedDynamicCollections(InReferencedDynamicCollections) , AssetPtr(nullptr) , bIncludeClassName(true) , bIncludeAssetPath(false) , bIncludeCollectionNames(true) , NameKeyName("Name") , PathKeyName("Path") , ClassKeyName("Class") , TypeKeyName("Type") , CollectionKeyName("Collection") , TagKeyName("Tag")
264 Пустое тело функции.
```

<a id="sym-1016412"></a>

## FFrontendFilter_TextFilterExpressionContext::SetAsset

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 267 · function

```
void FFrontendFilter_TextFilterExpressionContext::SetAsset(FAssetFilterTypePtr InAsset)
```

AST · строки 267–320

```
269 Записывает в AssetPtr значение InAsset
271 Записывает в AssetDisplayName значение AssetPtr->GetDisplayName().ToString()
272 Вызывает AssetDisplayName.ToUpperInline()
274 Если (bIncludeAssetPath)
277   Вызывает AssetPtr->GetVirtualPath().AppendString(AssetFullPath)
279   Объявляет — int32 LastSlashIndex = INDEX_NONE;
280   Объявляет — int32 LastDotIndex = INDEX_NONE;
281   Если (AssetFullPath.FindLastChar(TEXT('/'), LastSlashIndex) && AssetFullPath.FindLastChar(TEXT('.'), LastDotIndex) && LastDotIndex > LastSlashIndex)
283     Вызывает AssetFullPath.LeftInline(LastDotIndex, EAllowShrinking::No)
286   Вызывает AssetFullPath.ParseIntoArray(AssetSplitPath, TEXT("/"))
287   Вызывает AssetFullPath.ToUpperInline()
289   Если (bIncludeClassName)
292     Вызывает AssetPtr->AppendItemReference(AssetExportTextName)
293     Вызывает AssetExportTextName.ToUpperInline()
297 Если (!CollectionContainers.IsEmpty())
299   Объявляет — FSoftObjectPath ItemCollectionId;
300   Если (AssetPtr->TryGetCollectionId(ItemCollectionId))
302     Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
304       Вызывает CollectionContainer->GetCollectionsContainingObject(ItemCollectionId, ECollectionShareType::CST_All, AssetCollectionNames, ECollectionRecursionFlags::SelfAndChildren)
309     Перебор — for (const FCollectionRef& DynamicCollection : ReferencedDynamicCollections)
311       Объявляет — bool bPassesCollectionFilter = false;
312       Вызывает DynamicCollection.Container->TestDynamicQuery(DynamicCollection.Name, DynamicCollection.Type, *this, bPassesCollectionFilter)
313       Если (bPassesCollectionFilter)
315         Вызывает AssetCollectionNames.AddUnique(DynamicCollection.Name)
```

<a id="sym-1016413"></a>

## FFrontendFilter_TextFilterExpressionContext::ClearAsset

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 322 · function

```
void FFrontendFilter_TextFilterExpressionContext::ClearAsset()
```

AST · строки 322–330

```
324 Записывает в AssetPtr значение nullptr
325 Вызывает AssetFullPath.Reset()
326 Вызывает AssetExportTextName.Reset()
327 Вызывает AssetSplitPath.Reset()
328 Вызывает AssetCollectionNames.Reset()
329 Вызывает AssetDisplayName.Reset()
```

<a id="sym-1016414"></a>

## FFrontendFilter_TextFilterExpressionContext::SetIncludeClassName

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 332 · function

```
void FFrontendFilter_TextFilterExpressionContext::SetIncludeClassName(const bool InIncludeClassName)
```

Выполняет присваивание bIncludeClassName из InIncludeClassName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–335

```
334 Записывает в bIncludeClassName значение InIncludeClassName
```

<a id="sym-1016415"></a>

## FFrontendFilter_TextFilterExpressionContext::GetIncludeClassName

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 337 · function

```
bool FFrontendFilter_TextFilterExpressionContext::GetIncludeClassName() const
```

AST · строки 337–340

```
339 Возвращает bIncludeClassName
```

<a id="sym-1016416"></a>

## FFrontendFilter_TextFilterExpressionContext::SetIncludeAssetPath

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 342 · function

```
void FFrontendFilter_TextFilterExpressionContext::SetIncludeAssetPath(const bool InIncludeAssetPath)
```

Выполняет присваивание bIncludeAssetPath из InIncludeAssetPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в bIncludeAssetPath значение InIncludeAssetPath
```

<a id="sym-1016417"></a>

## FFrontendFilter_TextFilterExpressionContext::GetIncludeAssetPath

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 347 · function

```
bool FFrontendFilter_TextFilterExpressionContext::GetIncludeAssetPath() const
```

AST · строки 347–350

```
349 Возвращает bIncludeAssetPath
```

<a id="sym-1016418"></a>

## FFrontendFilter_TextFilterExpressionContext::SetIncludeCollectionNames

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 352 · function

```
void FFrontendFilter_TextFilterExpressionContext::SetIncludeCollectionNames(const bool InIncludeCollectionNames)
```

Выполняет присваивание bIncludeCollectionNames из InIncludeCollectionNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в bIncludeCollectionNames значение InIncludeCollectionNames
```

<a id="sym-1016419"></a>

## FFrontendFilter_TextFilterExpressionContext::GetIncludeCollectionNames

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 357 · function

```
bool FFrontendFilter_TextFilterExpressionContext::GetIncludeCollectionNames() const
```

AST · строки 357–360

```
359 Возвращает bIncludeCollectionNames
```

<a id="sym-1016420"></a>

## FFrontendFilter_TextFilterExpressionContext::TestBasicStringExpression

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 362 · function

```
bool FFrontendFilter_TextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST с фрагментами · строки 362–428

```
364 Объявляет — bool bIsHandlerMatch = false;
365 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (UTextFilterValueHandlers::HandleTextFilterValue(*AssetPtr, InValue, InTextComparisonMode, bIsHandlerMatch))
368 Возвращает bIsHandlerMatch
370 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (InValue.CompareName(AssetPtr->GetItemName(), InTextComparisonMode))
374 Возвращает true
377 Если (InValue.CompareFString(AssetDisplayName, InTextComparisonMode))
379   Возвращает true
382 Если (bIncludeAssetPath)
384   Если (InValue.CompareFString(AssetFullPath, InTextComparisonMode))
386     Возвращает true
389   Перебор — for (const FString& AssetPathPart : AssetSplitPath)
391     Если (InValue.CompareFString(AssetPathPart, InTextComparisonMode))
393       Возвращает true
398 Если (bIncludeClassName)
400   Объявляет — const FContentBrowserItemDataAttributeValue ClassValue = AssetPtr->GetItemAttribute(NAME_Class);
401   Если (ClassValue.IsValid() && InValue.CompareName(ClassValue.GetValue<FName>(), InTextComparisonMode))
403     Возвращает true
407 Если (bIncludeClassName && bIncludeAssetPath)
410   Если (InValue.CompareFString(AssetExportTextName, InTextComparisonMode))
412     Возвращает true
416 Если (bIncludeCollectionNames)
418   Перебор — for (const FName& AssetCollectionName : AssetCollectionNames)
420     Если (InValue.CompareName(AssetCollectionName, InTextComparisonMode))
422       Возвращает true
427 Возвращает false
```

<a id="sym-1016421"></a>

## FFrontendFilter_TextFilterExpressionContext::TestComplexExpression

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 430 · function

```
bool FFrontendFilter_TextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST с фрагментами · строки 430–522

```
432 Объявляет — bool bIsHandlerMatch = false;
433 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (UTextFilterKeyValueHandlers::HandleTextFilterKeyValue(*AssetPtr, InKey, InValue, InComparisonOperation, InTextComparisonMode, bIsHandlerMatch))
436 Возвращает bIsHandlerMatch
438 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Special case for the asset name, as this isn't contained within the asset registry meta-data if (InKey == NameKeyName)
444 Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
446   Возвращает false
449 Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(AssetPtr->GetItemName(), InValue, InTextComparisonMode);
450 Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
454 Если (InKey == PathKeyName)
457   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
459     Возвращает false
463   Объявляет — bool bIsMatch = false;
464   Если (InTextComparisonMode == ETextFilterTextComparisonMode::Partial)
466     Записывает в bIsMatch значение TextFilterUtils::TestBasicStringExpression(AssetPtr->GetVirtualPath(), InValue, InTextComparisonMode)
468   Иначе
470     Записывает в bIsMatch значение TextFilterUtils::TestBasicStringExpression(AssetPtr->GetVirtualPath(), InValue, InTextComparisonMode) || (!AssetFullPath.IsEmpty() && TextFilterUtils::TestBasicStringExpression(AssetFullPath, InValue, InTextComparisonMode))
473   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
477 Если (InKey == ClassKeyName || InKey == TypeKeyName)
480   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
482     Возвращает false
485   Объявляет — const FContentBrowserItemDataAttributeValue ClassValue = AssetPtr->GetItemAttribute(NAME_Class);
486   Объявляет — const bool bIsMatch = ClassValue.IsValid() && TextFilterUtils::TestBasicStringExpression(ClassValue.GetValue<FName>(), InValue, InTextComparisonMode);
487   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
491 Если (InKey == CollectionKeyName || InKey == TagKeyName)
494   Если (InComparisonOperation != ETextFilterComparisonOperation::Equal && InComparisonOperation != ETextFilterComparisonOperation::NotEqual)
496     Возвращает false
499   Объявляет — bool bFoundMatch = false;
500   Перебор — for (const FName& AssetCollectionName : AssetCollectionNames)
502     Если (TextFilterUtils::TestBasicStringExpression(AssetCollectionName, InValue, InTextComparisonMode))
504       Записывает в bFoundMatch значение true
505       Выходит из ближайшего цикла или switch — break;
509   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bFoundMatch : !bFoundMatch
514 Объявляет — const FContentBrowserItemDataAttributeValue AttributeValue = AssetPtr->GetItemAttribute(InKey);
515 Если (AttributeValue.IsValid())
517   Возвращает TextFilterUtils::TestComplexExpression(AttributeValue.GetValue<FString>(), InValue, InComparisonOperation, InTextComparisonMode)
521 Возвращает false
```

<a id="sym-1016422"></a>

## FFrontendFilter_Text::FFrontendFilter_Text

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 566 · function

```
FFrontendFilter_Text::FFrontendFilter_Text()
```

AST · строки 566–589

```
567 Инициализирует — : FFrontendFilter(nullptr) , ReferencedDynamicCollections() , TextFilterExpressionContext(MakeShareable(new FFrontendFilter_TextFilterExpressionContext(CollectionContainers, ReferencedDynamicCollections))) , TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex)
572 Объявляет — FCollectionManagerModule& CollectionManagerModule = FCollectionManagerModule::GetModule();
574 Вызывает CollectionManagerModule.Get().GetCollectionContainers(CollectionContainers)
576 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
578   Объявляет — FCollectionContainerHandles& Handles = CollectionContainerHandles.AddDefaulted_GetRef();
580   Записывает в Handles.OnIsHiddenChangedHandle значение CollectionContainer->OnIsHiddenChanged().AddRaw(this, &FFrontendFilter_Text::HandleIsHiddenChanged)
581   Записывает в Handles.OnCollectionCreatedHandle значение CollectionContainer->OnCollectionCreated().AddRaw(this, &FFrontendFilter_Text::HandleCollectionCreated)
582   Записывает в Handles.OnCollectionDestroyedHandle значение CollectionContainer->OnCollectionDestroyed().AddRaw(this, &FFrontendFilter_Text::HandleCollectionDestroyed)
583   Записывает в Handles.OnCollectionRenamedHandle значение CollectionContainer->OnCollectionRenamed().AddRaw(this, &FFrontendFilter_Text::HandleCollectionRenamed)
584   Записывает в Handles.OnCollectionUpdatedHandle значение CollectionContainer->OnCollectionUpdated().AddRaw(this, &FFrontendFilter_Text::HandleCollectionUpdated)
587 Записывает в OnCollectionContainerCreatedHandle значение CollectionManagerModule.Get().OnCollectionContainerCreated().AddRaw(this, &FFrontendFilter_Text::HandleCollectionContainerCreated)
588 Записывает в OnCollectionContainerDestroyedHandle значение CollectionManagerModule.Get().OnCollectionContainerDestroyed().AddRaw(this, &FFrontendFilter_Text::HandleCollectionContainerDestroyed)
```

<a id="sym-1016423"></a>

## FFrontendFilter_Text::~FFrontendFilter_Text

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 591 · function

```
FFrontendFilter_Text::~FFrontendFilter_Text()
```

AST · строки 591–613

```
594 Если (FCollectionManagerModule::IsModuleAvailable())
596   Объявляет — FCollectionManagerModule& CollectionManagerModule = FCollectionManagerModule::GetModule();
598   Вызывает CollectionManagerModule.Get().OnCollectionContainerCreated().Remove(OnCollectionContainerCreatedHandle)
599   Вызывает CollectionManagerModule.Get().OnCollectionContainerDestroyed().Remove(OnCollectionContainerDestroyedHandle)
601   Цикл — for (int32 Index = 0; Index < CollectionContainers.Num(); ++Index)
603     Объявляет — const TSharedPtr<ICollectionContainer>& CollectionContainer = CollectionContainers[Index];
604     Объявляет — FCollectionContainerHandles& Handles = CollectionContainerHandles[Index];
606     Вызывает CollectionContainer->OnIsHiddenChanged().Remove(Handles.OnIsHiddenChangedHandle)
607     Вызывает CollectionContainer->OnCollectionCreated().Remove(Handles.OnCollectionCreatedHandle)
608     Вызывает CollectionContainer->OnCollectionDestroyed().Remove(Handles.OnCollectionDestroyedHandle)
609     Вызывает CollectionContainer->OnCollectionRenamed().Remove(Handles.OnCollectionRenamedHandle)
610     Вызывает CollectionContainer->OnCollectionUpdated().Remove(Handles.OnCollectionUpdatedHandle)
```

<a id="sym-1016424"></a>

## FFrontendFilter_Text::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 615 · function

```
bool FFrontendFilter_Text::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 615–621

```
617 Вызывает TextFilterExpressionContext->SetAsset(&InItem)
618 Объявляет — const bool bMatched = TextFilterExpressionEvaluator.TestTextFilter(*TextFilterExpressionContext);
619 Вызывает TextFilterExpressionContext->ClearAsset()
620 Возвращает bMatched
```

<a id="sym-1016425"></a>

## FFrontendFilter_Text::GetRawFilterText

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 623 · function

```
FText FFrontendFilter_Text::GetRawFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-1016426"></a>

## FFrontendFilter_Text::SetRawFilterText

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 628 · function

```
void FFrontendFilter_Text::SetRawFilterText(const FText & InFilterText)
```

AST · строки 628–637

```
630 Если (TextFilterExpressionEvaluator.SetFilterText(InFilterText))
632   Вызывает RebuildReferencedDynamicCollections()
635   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016427"></a>

## FFrontendFilter_Text::GetFilterErrorText

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 639 · function

```
FText FFrontendFilter_Text::GetFilterErrorText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает TextFilterExpressionEvaluator.GetFilterErrorText()
```

<a id="sym-1016428"></a>

## FFrontendFilter_Text::SetIncludeClassName

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 644 · function

```
void FFrontendFilter_Text::SetIncludeClassName(const bool InIncludeClassName)
```

AST · строки 644–653

```
646 Если (TextFilterExpressionContext->GetIncludeClassName() != InIncludeClassName)
648   Вызывает TextFilterExpressionContext->SetIncludeClassName(InIncludeClassName)
651   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016429"></a>

## FFrontendFilter_Text::SetIncludeAssetPath

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 655 · function

```
void FFrontendFilter_Text::SetIncludeAssetPath(const bool InIncludeAssetPath)
```

AST · строки 655–664

```
657 Если (TextFilterExpressionContext->GetIncludeAssetPath() != InIncludeAssetPath)
659   Вызывает TextFilterExpressionContext->SetIncludeAssetPath(InIncludeAssetPath)
662   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016430"></a>

## FFrontendFilter_Text::GetIncludeAssetPath

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 666 · function

```
bool FFrontendFilter_Text::GetIncludeAssetPath() const
```

Возвращает результат TextFilterExpressionContext->GetIncludeAssetPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает TextFilterExpressionContext->GetIncludeAssetPath()
```

<a id="sym-1016431"></a>

## FFrontendFilter_Text::SetIncludeCollectionNames

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 671 · function

```
void FFrontendFilter_Text::SetIncludeCollectionNames(const bool InIncludeCollectionNames)
```

AST · строки 671–680

```
673 Если (TextFilterExpressionContext->GetIncludeCollectionNames() != InIncludeCollectionNames)
675   Вызывает TextFilterExpressionContext->SetIncludeCollectionNames(InIncludeCollectionNames)
678   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016432"></a>

## FFrontendFilter_Text::GetIncludeCollectionNames

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 682 · function

```
bool FFrontendFilter_Text::GetIncludeCollectionNames() const
```

Возвращает результат TextFilterExpressionContext->GetIncludeCollectionNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает TextFilterExpressionContext->GetIncludeCollectionNames()
```

<a id="sym-1016433"></a>

## FFrontendFilter_Text::HandleCollectionContainerCreated

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 687 · function

```
void FFrontendFilter_Text::HandleCollectionContainerCreated(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 687–705

```
689 Вызывает CollectionContainers.Add(CollectionContainer)
690 Объявляет — FCollectionContainerHandles& Handles = CollectionContainerHandles.AddDefaulted_GetRef();
692 Записывает в Handles.OnIsHiddenChangedHandle значение CollectionContainer->OnIsHiddenChanged().AddRaw(this, &FFrontendFilter_Text::HandleIsHiddenChanged)
693 Записывает в Handles.OnCollectionCreatedHandle значение CollectionContainer->OnCollectionCreated().AddRaw(this, &FFrontendFilter_Text::HandleCollectionCreated)
694 Записывает в Handles.OnCollectionDestroyedHandle значение CollectionContainer->OnCollectionDestroyed().AddRaw(this, &FFrontendFilter_Text::HandleCollectionDestroyed)
695 Записывает в Handles.OnCollectionRenamedHandle значение CollectionContainer->OnCollectionRenamed().AddRaw(this, &FFrontendFilter_Text::HandleCollectionRenamed)
696 Записывает в Handles.OnCollectionUpdatedHandle значение CollectionContainer->OnCollectionUpdated().AddRaw(this, &FFrontendFilter_Text::HandleCollectionUpdated)
698 Если (!CollectionContainer->IsHidden())
700   Вызывает RebuildReferencedDynamicCollections()
703   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016434"></a>

## FFrontendFilter_Text::HandleCollectionContainerDestroyed

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 707 · function

```
void FFrontendFilter_Text::HandleCollectionContainerDestroyed(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 707–736

```
709 Объявляет — int32 Index;
710 Если (CollectionContainers.Find(CollectionContainer, Index))
713   Объявляет — FCollectionContainerHandles& Handles = CollectionContainerHandles[Index];
715   Вызывает CollectionContainer->OnIsHiddenChanged().Remove(Handles.OnIsHiddenChangedHandle)
716   Вызывает CollectionContainer->OnCollectionCreated().Remove(Handles.OnCollectionCreatedHandle)
717   Вызывает CollectionContainer->OnCollectionDestroyed().Remove(Handles.OnCollectionDestroyedHandle)
718   Вызывает CollectionContainer->OnCollectionRenamed().Remove(Handles.OnCollectionRenamedHandle)
719   Вызывает CollectionContainer->OnCollectionUpdated().Remove(Handles.OnCollectionUpdatedHandle)
722   Вызывает CollectionContainers.RemoveAt(Index)
723   Вызывает CollectionContainerHandles.RemoveAt(Index)
725   Если (ReferencedDynamicCollections.ContainsByPredicate([&CollectionContainer](const FCollectionRef& DynamicCollection) { return DynamicCollection.Container == CollectionContainer; }))
730     Вызывает RebuildReferencedDynamicCollections()
733     Вызывает BroadcastChangedEvent()
```

<a id="sym-1016435"></a>

## FFrontendFilter_Text::HandleCollectionContainerDestroyed::__anon3b7710fd0302

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 726 · function

```
FFrontendFilter_Text::HandleCollectionContainerDestroyed::__anon3b7710fd0302(const FCollectionRef& DynamicCollection)
```

Лямбда AST · строки 726–728

```
725 Захват лямбды — [&CollectionContainer]
727 Возвращает DynamicCollection.Container == CollectionContainer
```

<a id="sym-1016436"></a>

## FFrontendFilter_Text::HandleIsHiddenChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 738 · function

```
void FFrontendFilter_Text::HandleIsHiddenChanged(ICollectionContainer & CollectionContainer,bool bIsHidden)
```

AST · строки 738–750

```
740 Если (!bIsHidden || ReferencedDynamicCollections.ContainsByPredicate([&CollectionContainer](const FCollectionRef& DynamicCollection) { return DynamicCollection.Container.Get() == &CollectionContainer; }))
745   Вызывает RebuildReferencedDynamicCollections()
748   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016437"></a>

## FFrontendFilter_Text::HandleIsHiddenChanged::__anon3b7710fd0402

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 741 · function

```
FFrontendFilter_Text::HandleIsHiddenChanged::__anon3b7710fd0402(const FCollectionRef& DynamicCollection)
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [&CollectionContainer]
742 Возвращает DynamicCollection.Container.Get() == &CollectionContainer
```

<a id="sym-1016438"></a>

## FFrontendFilter_Text::HandleCollectionCreated

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 752 · function

```
void FFrontendFilter_Text::HandleCollectionCreated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 752–758

```
754 Вызывает RebuildReferencedDynamicCollections()
757 Вызывает BroadcastChangedEvent()
```

<a id="sym-1016439"></a>

## FFrontendFilter_Text::HandleCollectionDestroyed

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 760 · function

```
void FFrontendFilter_Text::HandleCollectionDestroyed(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 760–774

```
762 Если (ReferencedDynamicCollections.ContainsByPredicate([&CollectionContainer, &Collection](const FCollectionRef& DynamicCollection) { return DynamicCollection.Container.Get() == &CollectionContainer && DynamicCollection.Name == Collection.Name && DynamicCollection.Type == Collection.Type; }))
769   Вызывает RebuildReferencedDynamicCollections()
772   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016440"></a>

## FFrontendFilter_Text::HandleCollectionDestroyed::__anon3b7710fd0502

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 763 · function

```
FFrontendFilter_Text::HandleCollectionDestroyed::__anon3b7710fd0502(const FCollectionRef& DynamicCollection)
```

Лямбда AST · строки 763–767

```
762 Захват лямбды — [&CollectionContainer, &Collection]
764 Возвращает DynamicCollection.Container.Get() == &CollectionContainer && DynamicCollection.Name == Collection.Name && DynamicCollection.Type == Collection.Type
```

<a id="sym-1016441"></a>

## FFrontendFilter_Text::HandleCollectionRenamed

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 776 · function

```
void FFrontendFilter_Text::HandleCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

AST · строки 776–788

```
778 Перебор — for (FCollectionRef& DynamicCollection : ReferencedDynamicCollections)
780   Если (DynamicCollection.Container.Get() == &CollectionContainer && DynamicCollection.Name == OriginalCollection.Name && DynamicCollection.Type == OriginalCollection.Type)
784     Записывает в DynamicCollection.Name значение NewCollection.Name
785     Записывает в DynamicCollection.Type значение NewCollection.Type
```

<a id="sym-1016442"></a>

## FFrontendFilter_Text::HandleCollectionUpdated

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 790 · function

```
void FFrontendFilter_Text::HandleCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 790–796

```
792 Вызывает RebuildReferencedDynamicCollections()
795 Вызывает BroadcastChangedEvent()
```

<a id="sym-1016443"></a>

## FFrontendFilter_Text::RebuildReferencedDynamicCollections

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 798 · function

```
void FFrontendFilter_Text::RebuildReferencedDynamicCollections()
```

AST · строки 798–801

```
800 Вызывает TextFilterExpressionEvaluator.TestTextFilter(FFrontendFilter_GatherDynamicCollectionsExpressionContext(CollectionContainers, ReferencedDynamicCollections))
```

<a id="sym-1016444"></a>

## FFrontendFilter_CheckedOut::FFrontendFilter_CheckedOut

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 807 · function

```
FFrontendFilter_CheckedOut::FFrontendFilter_CheckedOut(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 807–812

```
808 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)), bSourceControlEnabled(false)
810 Пустое тело функции.
```

<a id="sym-1016445"></a>

## FFrontendFilter_CheckedOut::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 814 · function

```
void FFrontendFilter_CheckedOut::ActiveStateChanged(bool bActive)
```

AST · строки 814–820

```
816 Если (bActive)
818   Вызывает RequestStatus()
```

<a id="sym-1016446"></a>

## FFrontendFilter_CheckedOut::SetCurrentFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 822 · function

```
void FFrontendFilter_CheckedOut::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

AST · строки 822–825

```
824 Записывает в bSourceControlEnabled значение ISourceControlModule::Get().IsEnabled()
```

<a id="sym-1016447"></a>

## FFrontendFilter_CheckedOut::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 827 · function

```
bool FFrontendFilter_CheckedOut::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 827–843

```
829 Если (!bSourceControlEnabled)
831   Возвращает false
834 Объявляет — FString ItemDiskPath;
835 Если (!InItem.GetItemPhysicalPath(ItemDiskPath))
837   Возвращает false
839 Записывает в ItemDiskPath значение FPaths::ConvertRelativePathToFull(MoveTemp(ItemDiskPath))
841 Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(ItemDiskPath, EStateCacheUsage::Use);
842 Возвращает SourceControlState.IsValid() && (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
```

<a id="sym-1016448"></a>

## FFrontendFilter_CheckedOut::RequestStatus

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 845 · function

```
void FFrontendFilter_CheckedOut::RequestStatus()
```

AST · строки 845–855

```
847 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
848 Если ( ISourceControlModule::Get().IsEnabled() )
851   Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
852   Вызывает UpdateStatusOperation->SetGetOpenedOnly(true)
853   Вызывает SourceControlProvider.Execute(UpdateStatusOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FFrontendFilter_CheckedOut::SourceControlOperationComplete) )
```

<a id="sym-1016449"></a>

## FFrontendFilter_CheckedOut::SourceControlOperationComplete

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 857 · function

```
void FFrontendFilter_CheckedOut::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

Передаёт управление BroadcastChangedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает BroadcastChangedEvent()
```

<a id="sym-1016450"></a>

## FFrontendFilter_NotSourceControlled::FFrontendFilter_NotSourceControlled

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 866 · function

```
FFrontendFilter_NotSourceControlled::FFrontendFilter_NotSourceControlled(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 866–873

```
867 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)), bSourceControlEnabled(false), bIsRequestStatusRunning(false), bInitialRequestCompleted(false)
871 Пустое тело функции.
```

<a id="sym-1016451"></a>

## FFrontendFilter_NotSourceControlled::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 875 · function

```
void FFrontendFilter_NotSourceControlled::ActiveStateChanged(bool bActive)
```

AST · строки 875–884

```
877 Если (bActive)
879   Если (!bIsRequestStatusRunning)
881     Вызывает RequestStatus()
```

<a id="sym-1016452"></a>

## FFrontendFilter_NotSourceControlled::SetCurrentFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 886 · function

```
void FFrontendFilter_NotSourceControlled::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

AST · строки 886–889

```
888 Записывает в bSourceControlEnabled значение ISourceControlModule::Get().IsEnabled()
```

<a id="sym-1016453"></a>

## FFrontendFilter_NotSourceControlled::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 891 · function

```
bool FFrontendFilter_NotSourceControlled::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 891–928

```
893 Если (!bSourceControlEnabled)
895   Возвращает true
899 Если (!bInitialRequestCompleted)
901   Возвращает false
904 Объявляет — FString ItemDiskPath;
905 Если (!InItem.GetItemPhysicalPath(ItemDiskPath))
907   Возвращает false
909 Записывает в ItemDiskPath значение FPaths::ConvertRelativePathToFull(MoveTemp(ItemDiskPath))
911 Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(ItemDiskPath, EStateCacheUsage::Use);
912 Если (!SourceControlState.IsValid())
914   Возвращает false
917 Если (SourceControlState->IsUnknown())
919   Возвращает true
922 Если (SourceControlState->IsSourceControlled())
924   Возвращает false
927 Возвращает true
```

<a id="sym-1016454"></a>

## FFrontendFilter_NotSourceControlled::RequestStatus

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 930 · function

```
void FFrontendFilter_NotSourceControlled::RequestStatus()
```

AST · строки 930–947

```
932 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
933 Записывает в bSourceControlEnabled значение ISourceControlModule::Get().IsEnabled()
934 Если ( bSourceControlEnabled )
936   Записывает в bSourceControlEnabled значение true
937   Записывает в bIsRequestStatusRunning значение true
940   Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
942   Объявляет — TArray<FString> Filenames = SourceControlHelpers::GetSourceControlLocations(/*bContentOnly*/true);
944   Вызывает UpdateStatusOperation->SetCheckingAllFiles(false)
945   Вызывает SourceControlProvider.Execute(UpdateStatusOperation, Filenames, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FFrontendFilter_NotSourceControlled::SourceControlOperationComplete))
```

<a id="sym-1016455"></a>

## FFrontendFilter_NotSourceControlled::SourceControlOperationComplete

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 949 · function

```
void FFrontendFilter_NotSourceControlled::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 949–955

```
951 Записывает в bIsRequestStatusRunning значение false
952 Записывает в bInitialRequestCompleted значение true
954 Вызывает BroadcastChangedEvent()
```

<a id="sym-1016456"></a>

## FFrontendFilter_Modified::FFrontendFilter_Modified

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 961 · function

```
FFrontendFilter_Modified::FFrontendFilter_Modified(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 961–966

```
962 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)) , bIsCurrentlyActive(false)
965 Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &FFrontendFilter_Modified::OnPackageDirtyStateUpdated)
```

<a id="sym-1016457"></a>

## FFrontendFilter_Modified::~FFrontendFilter_Modified

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 968 · function

```
FFrontendFilter_Modified::~FFrontendFilter_Modified()
```

Передаёт управление UPackage::PackageDirtyStateChangedEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 968–971

```
970 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
```

<a id="sym-1016458"></a>

## FFrontendFilter_Modified::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 973 · function

```
void FFrontendFilter_Modified::ActiveStateChanged(bool bActive)
```

Выполняет присваивание bIsCurrentlyActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 973–976

```
975 Записывает в bIsCurrentlyActive значение bActive
```

<a id="sym-1016459"></a>

## FFrontendFilter_Modified::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 978 · function

```
bool FFrontendFilter_Modified::PassesFilter(FAssetFilterType InItem) const
```

Возвращает результат InItem.IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает InItem.IsDirty()
```

<a id="sym-1016460"></a>

## FFrontendFilter_Modified::OnPackageDirtyStateUpdated

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 983 · function

```
void FFrontendFilter_Modified::OnPackageDirtyStateUpdated(UPackage * Package)
```

AST · строки 983–989

```
985 Если (bIsCurrentlyActive)
987   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016461"></a>

## FFrontendFilter_ReplicatedBlueprint::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 995 · function

```
bool FFrontendFilter_ReplicatedBlueprint::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 995–1004

```
997 Объявляет — const FContentBrowserItemDataAttributeValue AttributeValue = InItem.GetItemAttribute(FBlueprintTags::NumReplicatedProperties);
998 Если (AttributeValue.IsValid())
1000   Объявляет — const int32 NumReplicatedProperties = AttributeValue.GetValue<int32>();
1001   Возвращает NumReplicatedProperties > 0
1003 Возвращает false
```

<a id="sym-1016462"></a>

## FFrontendFilter_ArbitraryComparisonOperation::FFrontendFilter_ArbitraryComparisonOperation

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1012 · function

```
FFrontendFilter_ArbitraryComparisonOperation::FFrontendFilter_ArbitraryComparisonOperation(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1012–1018

```
1013 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)) , TagName(TEXT("TagName")) , TargetTagValue(TEXT("Value")) , ComparisonOp(ETextFilterComparisonOperation::NotEqual)
1017 Пустое тело функции.
```

<a id="sym-1016463"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetName

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1020 · function

```
FString FFrontendFilter_ArbitraryComparisonOperation::GetName() const
```

Возвращает результат TEXT с аргументами "CompareTags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1020–1023

```
1022 Возвращает TEXT("CompareTags")
```

<a id="sym-1016464"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetDisplayName

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1025 · function

```
FText FFrontendFilter_ArbitraryComparisonOperation::GetDisplayName() const
```

AST · строки 1025–1031

```
1027 Возвращает FText::Format(LOCTEXT("FFrontendFilter_CompareOperation", "Compare Tags ({0} {1} {2})"), FText::FromName(TagName), FText::AsCultureInvariant(ConvertOperationToString(ComparisonOp)), FText::AsCultureInvariant(TargetTagValue))
```

<a id="sym-1016465"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetToolTipText

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1033 · function

```
FText FFrontendFilter_ArbitraryComparisonOperation::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_CompareOperation_ToolTip", "Compares AssetRegistrySearchable values on assets with a target value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1033–1036

```
1035 Возвращает LOCTEXT("FFrontendFilter_CompareOperation_ToolTip", "Compares AssetRegistrySearchable values on assets with a target value.")
```

<a id="sym-1016466"></a>

## FFrontendFilter_ArbitraryComparisonOperation::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1038 · function

```
bool FFrontendFilter_ArbitraryComparisonOperation::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1038–1051

```
1040 Объявляет — const FContentBrowserItemDataAttributeValue AttributeValue = InItem.GetItemAttribute(TagName);
1041 Если (AttributeValue.IsValid())
1043   Возвращает TextFilterUtils::TestComplexExpression(AttributeValue.GetValue<FString>(), TargetTagValue, ComparisonOp, ETextFilterTextComparisonMode::Exact)
1045 Иначе
1049   Возвращает false
```

<a id="sym-1016467"></a>

## FFrontendFilter_ArbitraryComparisonOperation::ModifyContextMenu

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1053 · function

```
void FFrontendFilter_ArbitraryComparisonOperation::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1053–1089

```
1055 Объявляет — FUIAction Action;
1057 Вызывает MenuBuilder.BeginSection(TEXT("ComparsionSection"), LOCTEXT("ComparisonSectionHeading", "AssetRegistrySearchable Comparison"))
1059 Объявляет — TSharedRef<SWidget> KeyWidget = SNew(SEditableTextBox) .Text_Raw(this, &FFrontendFilter_ArbitraryComparisonOperation::GetKeyValueAsText) .OnTextCommitted_Raw(this, &FFrontendFilter_ArbitraryComparisonOperation::OnKeyValueTextCommitted) .MinDesiredWidth(100.0f);
1064 Объявляет — TSharedRef<SWidget> ValueWidget = SNew(SEditableTextBox) .Text_Raw(this, &FFrontendFilter_ArbitraryComparisonOperation::GetTargetValueAsText) .OnTextCommitted_Raw(this, &FFrontendFilter_ArbitraryComparisonOperation::OnTargetValueTextCommitted) .MinDesiredWidth(100.0f);
1069 Вызывает MenuBuilder.AddWidget(KeyWidget, LOCTEXT("KeyMenuDesc", "Tag"))
1070 Вызывает MenuBuilder.AddWidget(ValueWidget, LOCTEXT("ValueMenuDesc", "Target Value"))
1072 Операция — #define UE_SET_COMP_OP(Operation) \ MenuBuilder.AddMenuEntry(FText::AsCultureInvariant(ConvertOperationToString(Operation)), \ LOCTEXT("SwitchOpsTooltip", "Switch comparsion type"), \ FSlateIcon(), \ FUIAction(FExecuteAction::CreateRaw(this, &FFrontendFilter_ArbitraryComparisonOperation::SetComparisonOperation, Operation), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FFrontendFilter_ArbitraryComparisonOperation::IsComparisonOperationEqualTo, Operation)), \ NAME_None, \ EUserInterfaceActionType::RadioButton);
1080 Вызывает UE_SET_COMP_OP(ETextFilterComparisonOperation::Equal)
1081 Вызывает UE_SET_COMP_OP(ETextFilterComparisonOperation::NotEqual)
1082 Вызывает UE_SET_COMP_OP(ETextFilterComparisonOperation::Less)
1083 Вызывает UE_SET_COMP_OP(ETextFilterComparisonOperation::LessOrEqual)
1084 Вызывает UE_SET_COMP_OP(ETextFilterComparisonOperation::Greater)
1085 Вызывает UE_SET_COMP_OP(ETextFilterComparisonOperation::GreaterOrEqual)
1086 Операция — #undef UE_SET_COMP_OP
1088 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1016468"></a>

## FFrontendFilter_ArbitraryComparisonOperation::SaveSettings

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1091 · function

```
void FFrontendFilter_ArbitraryComparisonOperation::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 1091–1096

```
1093 Вызывает GConfig->SetString(*IniSection, *(SettingsString + TEXT(".Key")), *TagName.ToString(), IniFilename)
1094 Вызывает GConfig->SetString(*IniSection, *(SettingsString + TEXT(".Value")), *TargetTagValue, IniFilename)
1095 Вызывает GConfig->SetString(*IniSection, *(SettingsString + TEXT(".Op")), *FString::FromInt((int32)ComparisonOp), IniFilename)
```

<a id="sym-1016469"></a>

## FFrontendFilter_ArbitraryComparisonOperation::LoadSettings

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1098 · function

```
void FFrontendFilter_ArbitraryComparisonOperation::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 1098–1113

```
1100 Объявляет — FString TagNameAsString;
1101 Если (GConfig->GetString(*IniSection, *(SettingsString + TEXT(".Key")), TagNameAsString, IniFilename))
1103   Записывает в TagName значение *TagNameAsString
1106 Вызывает GConfig->GetString(*IniSection, *(SettingsString + TEXT(".Value")), TargetTagValue, IniFilename)
1108 Объявляет — int32 OpAsInteger;
1109 Если (GConfig->GetInt(*IniSection, *(SettingsString + TEXT(".Op")), OpAsInteger, IniFilename))
1111   Записывает в ComparisonOp значение (ETextFilterComparisonOperation)OpAsInteger
```

<a id="sym-1016470"></a>

## FFrontendFilter_ArbitraryComparisonOperation::SetComparisonOperation

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1115 · function

```
void FFrontendFilter_ArbitraryComparisonOperation::SetComparisonOperation(ETextFilterComparisonOperation NewOp)
```

AST · строки 1115–1119

```
1117 Записывает в ComparisonOp значение NewOp
1118 Вызывает BroadcastChangedEvent()
```

<a id="sym-1016471"></a>

## FFrontendFilter_ArbitraryComparisonOperation::IsComparisonOperationEqualTo

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1121 · function

```
bool FFrontendFilter_ArbitraryComparisonOperation::IsComparisonOperationEqualTo(ETextFilterComparisonOperation TestOp) const
```

AST · строки 1121–1124

```
1123 Возвращает (ComparisonOp == TestOp)
```

<a id="sym-1016472"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetKeyValueAsText

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1126 · function

```
FText FFrontendFilter_ArbitraryComparisonOperation::GetKeyValueAsText() const
```

Возвращает результат FText::FromName с аргументами TagName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1129

```
1128 Возвращает FText::FromName(TagName)
```

<a id="sym-1016473"></a>

## FFrontendFilter_ArbitraryComparisonOperation::GetTargetValueAsText

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1131 · function

```
FText FFrontendFilter_ArbitraryComparisonOperation::GetTargetValueAsText() const
```

Возвращает результат FText::AsCultureInvariant с аргументами TargetTagValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1131–1134

```
1133 Возвращает FText::AsCultureInvariant(TargetTagValue)
```

<a id="sym-1016474"></a>

## FFrontendFilter_ArbitraryComparisonOperation::OnKeyValueTextCommitted

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1136 · function

```
void FFrontendFilter_ArbitraryComparisonOperation::OnKeyValueTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 1136–1143

```
1138 Если (!InText.IsEmpty())
1140   Записывает в TagName значение *InText.ToString()
1141   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016475"></a>

## FFrontendFilter_ArbitraryComparisonOperation::OnTargetValueTextCommitted

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1145 · function

```
void FFrontendFilter_ArbitraryComparisonOperation::OnTargetValueTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 1145–1149

```
1147 Записывает в TargetTagValue значение InText.ToString()
1148 Вызывает BroadcastChangedEvent()
```

<a id="sym-1016476"></a>

## FFrontendFilter_ArbitraryComparisonOperation::ConvertOperationToString

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1151 · function

```
FString FFrontendFilter_ArbitraryComparisonOperation::ConvertOperationToString(ETextFilterComparisonOperation Op)
```

AST · строки 1151–1171

```
1153 Выбор ветви — switch (Op)
1155   Ветка ETextFilterComparisonOperation::Equal
1156     Возвращает TEXT("==")
1157   Ветка ETextFilterComparisonOperation::NotEqual
1158     Возвращает TEXT("!=")
1159   Ветка ETextFilterComparisonOperation::Less
1160     Возвращает TEXT("<")
1161   Ветка ETextFilterComparisonOperation::LessOrEqual
1162     Возвращает TEXT("<=")
1163   Ветка ETextFilterComparisonOperation::Greater
1164     Возвращает TEXT(">")
1165   Ветка ETextFilterComparisonOperation::GreaterOrEqual
1166     Возвращает TEXT(">=")
1167   Ветка default
1168     Вызывает check(false)
1169     Возвращает TEXT("op")
1170 Операция — ;
```

<a id="sym-1016477"></a>

## FFrontendFilter_ShowOtherDevelopers::FFrontendFilter_ShowOtherDevelopers

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1179 · function

```
FFrontendFilter_ShowOtherDevelopers::FFrontendFilter_ShowOtherDevelopers(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1179–1188

```
1180 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)) , BaseDeveloperPath(TEXT("/Game/Developers/")) , BaseDeveloperPathAnsi() , UserDeveloperPath(BaseDeveloperPath + FPaths::GameUserDeveloperFolderName() + TEXT("/")) , bIsOnlyOneDeveloperPathSelected(false) , bShowOtherDeveloperAssets(false)
1187 Вызывает TextFilterUtils::TryConvertWideToAnsi(BaseDeveloperPath, BaseDeveloperPathAnsi)
```

<a id="sym-1016478"></a>

## FFrontendFilter_ShowOtherDevelopers::SetCurrentFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1190 · function

```
void FFrontendFilter_ShowOtherDevelopers::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

AST · строки 1190–1206

```
1192 Если ( InSourcePaths.Num() == 1 )
1194   Объявляет — FString PackagePath;
1195   Вызывает IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(InSourcePaths[0].ToString(), PackagePath)
1196   Обновляет PackagePath операцией += с TEXT("/")
1199   Записывает в bIsOnlyOneDeveloperPathSelected значение PackagePath.StartsWith(BaseDeveloperPath) && PackagePath.Len() != BaseDeveloperPath.Len()
1201 Иначе
1204   Записывает в bIsOnlyOneDeveloperPathSelected значение false
```

<a id="sym-1016479"></a>

## FFrontendFilter_ShowOtherDevelopers::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1208 · function

```
bool FFrontendFilter_ShowOtherDevelopers::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1208–1240

```
1211 Если ( bShowOtherDeveloperAssets )
1213   Возвращает true
1216 Если ( bIsOnlyOneDeveloperPathSelected )
1218   Возвращает true
1223 Объявляет — TStringBuilder<256> InternalPath{InPlace, InItem.GetInternalPath()};
1224 Объявляет — const bool bPackageInDeveloperFolder = InternalPath.ToView().StartsWith(BaseDeveloperPath, ESearchCase::IgnoreCase);
1225 Объявляет — const bool bPackageInUserDeveloperFolder = InternalPath.ToView().StartsWith(UserDeveloperPath, ESearchCase::IgnoreCase);
1226 Если (bPackageInDeveloperFolder && !bPackageInUserDeveloperFolder)
1230   Объявляет — FStringView ParentPath = FPathViews::GetPath(InternalPath.ToView());
1231   Объявляет — const bool bIsDirectlyInDevleoperFolder = ParentPath.Equals(FStringView(BaseDeveloperPath).LeftChop(1), ESearchCase::IgnoreCase);
1232   Если (bIsDirectlyInDevleoperFolder )
1234     Возвращает true
1236   Возвращает false
1239 Возвращает true
```

<a id="sym-1016480"></a>

## FFrontendFilter_ShowOtherDevelopers::SetShowOtherDeveloperAssets

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1242 · function

```
void FFrontendFilter_ShowOtherDevelopers::SetShowOtherDeveloperAssets(bool bValue)
```

AST · строки 1242–1249

```
1244 Если ( bShowOtherDeveloperAssets != bValue )
1246   Записывает в bShowOtherDeveloperAssets значение bValue
1247   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016481"></a>

## FFrontendFilter_ShowOtherDevelopers::GetShowOtherDeveloperAssets

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1251 · function

```
bool FFrontendFilter_ShowOtherDevelopers::GetShowOtherDeveloperAssets() const
```

AST · строки 1251–1254

```
1253 Возвращает bShowOtherDeveloperAssets
```

<a id="sym-1016482"></a>

## FFrontendFilter_ShowRedirectors::FFrontendFilter_ShowRedirectors

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1260 · function

```
FFrontendFilter_ShowRedirectors::FFrontendFilter_ShowRedirectors(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1260–1265

```
1261 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1263 Записывает в bAreRedirectorsInBaseFilter значение false
1264 Записывает в RedirectorClassName значение UObjectRedirector::StaticClass()->GetPathName()
```

<a id="sym-1016483"></a>

## FFrontendFilter_ShowRedirectors::SetCurrentFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1267 · function

```
void FFrontendFilter_ShowRedirectors::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

AST · строки 1267–1271

```
1269 Объявляет — const FContentBrowserDataClassFilter* ClassFilter = InBaseFilter.ExtraFilters.FindFilter<FContentBrowserDataClassFilter>();
1270 Записывает в bAreRedirectorsInBaseFilter значение ClassFilter && ClassFilter->ClassNamesToInclude.Contains(RedirectorClassName)
```

<a id="sym-1016484"></a>

## FFrontendFilter_ShowRedirectors::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1273 · function

```
bool FFrontendFilter_ShowRedirectors::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1273–1283

```
1276 Если ( !bAreRedirectorsInBaseFilter )
1278   Объявляет — const FContentBrowserItemDataAttributeValue ClassValue = InItem.GetItemAttribute(NAME_Class);
1279   Возвращает !ClassValue.IsValid() || ClassValue.GetValue<FString>() != RedirectorClassName
1282 Возвращает true
```

<a id="sym-1016485"></a>

## FFrontendFilter_InUseByLoadedLevels::FFrontendFilter_InUseByLoadedLevels

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1289 · function

```
FFrontendFilter_InUseByLoadedLevels::FFrontendFilter_InUseByLoadedLevels(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1289–1298

```
1290 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1292 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FFrontendFilter_InUseByLoadedLevels::OnEditorMapChange)
1294 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
1295 Вызывает AssetTools.OnAssetPostRename().AddRaw(this, &FFrontendFilter_InUseByLoadedLevels::OnAssetPostRename)
1297 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddRaw(this, &FFrontendFilter_InUseByLoadedLevels::OnAssetPostCompile)
```

<a id="sym-1016486"></a>

## FFrontendFilter_InUseByLoadedLevels::~FFrontendFilter_InUseByLoadedLevels

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1300 · function

```
FFrontendFilter_InUseByLoadedLevels::~FFrontendFilter_InUseByLoadedLevels()
```

AST · строки 1300–1313

```
1302 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
1304 Если (FAssetToolsModule::IsModuleLoaded())
1306   Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
1307   Вызывает AssetTools.OnAssetPostRename().RemoveAll(this)
1310 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().RemoveAll(this)
1312 Вызывает UnregisterDelayedRefresh()
```

<a id="sym-1016487"></a>

## FFrontendFilter_InUseByLoadedLevels::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1315 · function

```
void FFrontendFilter_InUseByLoadedLevels::ActiveStateChanged(bool bActive)
```

AST · строки 1315–1324

```
1317 Записывает в bIsCurrentlyActive значение bActive
1319 Если ( bActive )
1321   Вызывает ObjectTools::TagInUseObjects(ObjectTools::SO_LoadedLevels, ObjectTools::EInUseSearchFlags::SkipCompilingAssets)
1322   Записывает в bIsDirty значение false
```

<a id="sym-1016488"></a>

## FFrontendFilter_InUseByLoadedLevels::RegisterDelayedRefresh

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1326 · function

```
void FFrontendFilter_InUseByLoadedLevels::RegisterDelayedRefresh(float DelayInSeconds)
```

AST · строки 1326–1348

```
1328 Вызывает UnregisterDelayedRefresh()
1333 Записывает в DelayedRefreshHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("FFrontendFilter_InUseByLoadedLevels"), 0.0f, [this, FireInTickCount = 16, DelayInSeconds](float DeltaTime) mutable { DelayInSeconds -= DeltaTime; if (--FireInTickCount == 0 && DelayInSeconds <= 0.0f && FAssetCompilingManager::Get().GetNumRemainingAssets() == 0) { Refresh(); return false; } return true; } )
```

<a id="sym-1016489"></a>

## FFrontendFilter_InUseByLoadedLevels::RegisterDelayedRefresh::__anon3b7710fd0602

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1337 · function

```
FFrontendFilter_InUseByLoadedLevels::RegisterDelayedRefresh::__anon3b7710fd0602(float DeltaTime)
```

Лямбда AST · строки 1337–1346

```
1336 Захват лямбды — [this, FireInTickCount = 16, DelayInSeconds]
1338 Обновляет DelayInSeconds операцией -= с DeltaTime
1339 Если (--FireInTickCount == 0 && DelayInSeconds <= 0.0f && FAssetCompilingManager::Get().GetNumRemainingAssets() == 0)
1341   Вызывает Refresh()
1342   Возвращает false
1345 Возвращает true
```

<a id="sym-1016490"></a>

## FFrontendFilter_InUseByLoadedLevels::UnregisterDelayedRefresh

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1350 · function

```
void FFrontendFilter_InUseByLoadedLevels::UnregisterDelayedRefresh()
```

AST · строки 1350–1357

```
1352 Если (DelayedRefreshHandle.IsValid())
1354   Вызывает FTSTicker::RemoveTicker(DelayedRefreshHandle)
1355   Вызывает DelayedRefreshHandle.Reset()
```

<a id="sym-1016491"></a>

## FFrontendFilter_InUseByLoadedLevels::Refresh

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1359 · function

```
void FFrontendFilter_InUseByLoadedLevels::Refresh()
```

AST · строки 1359–1370

```
1361 Если (bIsCurrentlyActive)
1363   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFrontendFilter_InUseByLoadedLevels::Refresh)
1366   Вызывает ObjectTools::TagInUseObjects(ObjectTools::SO_LoadedLevels, ObjectTools::EInUseSearchFlags::SkipCompilingAssets)
1367   Записывает в bIsDirty значение false
1368   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016492"></a>

## FFrontendFilter_InUseByLoadedLevels::OnAssetPostCompile

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1372 · function

```
void FFrontendFilter_InUseByLoadedLevels::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

AST · строки 1372–1397

```
1374 Если (bIsCurrentlyActive && !bIsDirty)
1376   Перебор — for (const FAssetCompileData& CompileData : CompiledAssets)
1378     Если (CompileData.Asset.IsValid())
1380       Записывает в bIsDirty значение true
1381       Выходит из ближайшего цикла или switch — break;
1387 Если (bIsDirty && FAssetCompilingManager::Get().GetNumRemainingAssets() == 0)
1390   Вызывает RegisterDelayedRefresh(2.0f)
1392 Иначе
1395   Вызывает UnregisterDelayedRefresh()
```

<a id="sym-1016493"></a>

## FFrontendFilter_InUseByLoadedLevels::OnAssetPostRename

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1399 · function

```
void FFrontendFilter_InUseByLoadedLevels::OnAssetPostRename(const TArray<FAssetRenameData> & AssetsAndNames)
```

AST · строки 1399–1406

```
1401 Если (bIsCurrentlyActive)
1404   Вызывает Refresh()
```

<a id="sym-1016494"></a>

## FFrontendFilter_InUseByLoadedLevels::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1408 · function

```
bool FFrontendFilter_InUseByLoadedLevels::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1408–1444

```
1410 Объявляет — bool bObjectInUse = false;
1412 Объявляет — FAssetData ItemAssetData;
1413 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
1415   Объявляет — FString WorldAssetName;
1416   Если (GWorld && ItemAssetData.GetTagValue(FrontendFilterHelper::NAME_BookmarkWorld, WorldAssetName))
1418     Объявляет — FSoftObjectPath WorldAsset = FSoftObjectPath(WorldAssetName);
1419     Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldAsset)
1420     Объявляет — FSoftObjectPath CurrentWorld = FSoftObjectPath(GWorld);
1421     Возвращает (CurrentWorld == WorldAsset)
1424   Если (UObject* Asset = ItemAssetData.FastGetAsset(false))
1426     Объявляет — const bool bUnreferenced = !Asset->HasAnyMarks(OBJECTMARK_TagExp);
1427     Объявляет — const bool bIndirectlyReferencedObject = Asset->HasAnyMarks(OBJECTMARK_TagImp);
1428     Объявляет — const bool bRejectObject = Asset->GetOuter() == NULL || // Skip objects with null outers Asset->HasAnyFlags(RF_Transient) || // Skip transient objects (these shouldn't show up in the CB anyway) !IsValid(Asset) || // Objects that will be garbage collected bUnreferenced || // Unreferenced objects bIndirectlyReferencedObject;
1435     Если (!bRejectObject && Asset->HasAnyFlags(RF_Public))
1438       Записывает в bObjectInUse значение true
1443 Возвращает bObjectInUse
```

<a id="sym-1016495"></a>

## FFrontendFilter_InUseByLoadedLevels::OnEditorMapChange

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1446 · function

```
void FFrontendFilter_InUseByLoadedLevels::OnEditorMapChange(uint32 MapChangeFlags)
```

AST · строки 1446–1452

```
1448 Если ( MapChangeFlags == MapChangeEventFlags::NewMap && bIsCurrentlyActive )
1450   Вызывает Refresh()
```

<a id="sym-1016496"></a>

## FFrontendFilter_UsedInAnyLevel::FFrontendFilter_UsedInAnyLevel

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1458 · function

```
FFrontendFilter_UsedInAnyLevel::FFrontendFilter_UsedInAnyLevel(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1458–1465

```
1459 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1462 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1463 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
1464 Вызывает check (AssetRegistry != nullptr)
```

<a id="sym-1016497"></a>

## FFrontendFilter_UsedInAnyLevel::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1467 · function

```
void FFrontendFilter_UsedInAnyLevel::ActiveStateChanged(bool bActive)
```

AST · строки 1467–1480

```
1469 Вызывает LevelsDependencies.Empty()
1471 Если (bActive)
1474   Объявляет — FARFilter Filter;
1475   Вызывает Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
1476   Вызывает Filter.ClassPaths.Add(AActor::StaticClass()->GetClassPathName())
1477   Записывает в Filter.bRecursiveClasses значение true
1478   Вызывает FrontendFilterHelper::GetDependencies(Filter, *AssetRegistry, LevelsDependencies)
```

<a id="sym-1016498"></a>

## FFrontendFilter_UsedInAnyLevel::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1482 · function

```
bool FFrontendFilter_UsedInAnyLevel::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1482–1496

```
1484 Объявляет — FAssetData ItemAssetData;
1485 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
1487   Объявляет — FAssetData WorldInBookmark;
1488   Если (FrontendFilterHelper::GetWorldBookmark(AssetRegistry, ItemAssetData, WorldInBookmark))
1490     Возвращает WorldInBookmark.IsValid()
1493   Возвращает LevelsDependencies.Contains(ItemAssetData.PackageName)
1495 Возвращает false
```

<a id="sym-1016499"></a>

## FFrontendFilter_NotUsedInAnyLevel::FFrontendFilter_NotUsedInAnyLevel

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1502 · function

```
FFrontendFilter_NotUsedInAnyLevel::FFrontendFilter_NotUsedInAnyLevel(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1502–1509

```
1503 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1506 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1507 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
1508 Вызывает check (AssetRegistry != nullptr)
```

<a id="sym-1016500"></a>

## FFrontendFilter_NotUsedInAnyLevel::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1511 · function

```
void FFrontendFilter_NotUsedInAnyLevel::ActiveStateChanged(bool bActive)
```

AST · строки 1511–1524

```
1513 Вызывает LevelsDependencies.Empty()
1515 Если (bActive)
1518   Объявляет — FARFilter Filter;
1519   Вызывает Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
1520   Вызывает Filter.ClassPaths.Add(AActor::StaticClass()->GetClassPathName())
1521   Записывает в Filter.bRecursiveClasses значение true
1522   Вызывает FrontendFilterHelper::GetDependencies(Filter, *AssetRegistry, LevelsDependencies)
```

<a id="sym-1016501"></a>

## FFrontendFilter_NotUsedInAnyLevel::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1526 · function

```
bool FFrontendFilter_NotUsedInAnyLevel::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1526–1540

```
1528 Объявляет — FAssetData ItemAssetData;
1529 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
1531   Объявляет — FAssetData WorldInBookmark;
1532   Если (FrontendFilterHelper::GetWorldBookmark(AssetRegistry, ItemAssetData, WorldInBookmark))
1534     Возвращает !WorldInBookmark.IsValid()
1537   Возвращает !LevelsDependencies.Contains(ItemAssetData.PackageName)
1539 Возвращает false
```

<a id="sym-1016502"></a>

## FFrontendFilter_NotUsedInAnyAsset::FFrontendFilter_NotUsedInAnyAsset

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1546 · function

```
FFrontendFilter_NotUsedInAnyAsset::FFrontendFilter_NotUsedInAnyAsset(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1546–1551

```
1547 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1549 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1550 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
```

<a id="sym-1016503"></a>

## FFrontendFilter_NotUsedInAnyAsset::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1553 · function

```
bool FFrontendFilter_NotUsedInAnyAsset::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1553–1563

```
1555 Объявляет — FAssetData ItemAssetData;
1556 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
1558   Объявляет — TArray<FName> OutReferencers;
1559   Вызывает AssetRegistry->GetReferencers(ItemAssetData.PackageName, OutReferencers)
1560   Возвращает OutReferencers.IsEmpty()
1562 Возвращает false
```

<a id="sym-1016504"></a>

## FFrontendFilter_Recent::FFrontendFilter_Recent

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1569 · function

```
FFrontendFilter_Recent::FFrontendFilter_Recent(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1569–1574

```
1570 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)) , bIsCurrentlyActive(false)
1573 Вызывает UContentBrowserSettings::OnSettingChanged().AddRaw(this, &FFrontendFilter_Recent::ResetFilter)
```

<a id="sym-1016505"></a>

## FFrontendFilter_Recent::~FFrontendFilter_Recent

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1576 · function

```
FFrontendFilter_Recent::~FFrontendFilter_Recent()
```

AST · строки 1576–1579

```
1578 Вызывает UContentBrowserSettings::OnSettingChanged().RemoveAll(this)
```

<a id="sym-1016506"></a>

## FFrontendFilter_Recent::ActiveStateChanged

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1581 · function

```
void FFrontendFilter_Recent::ActiveStateChanged(bool bActive)
```

Выполняет присваивание bIsCurrentlyActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1581–1584

```
1583 Записывает в bIsCurrentlyActive значение bActive
```

<a id="sym-1016507"></a>

## FFrontendFilter_Recent::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1586 · function

```
bool FFrontendFilter_Recent::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1586–1594

```
1588 Объявляет — FAssetData ItemAssetData;
1589 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
1591   Возвращает RecentPackagePaths.Contains(ItemAssetData.PackageName)
1593 Возвращает false
```

<a id="sym-1016508"></a>

## FFrontendFilter_Recent::SetCurrentFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1596 · function

```
void FFrontendFilter_Recent::SetCurrentFilter(TArrayView<const FName> InSourcePaths,const FContentBrowserDataFilter & InBaseFilter)
```

Передаёт управление RefreshRecentPackagePaths без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1596–1599

```
1598 Вызывает RefreshRecentPackagePaths()
```

<a id="sym-1016509"></a>

## FFrontendFilter_Recent::RefreshRecentPackagePaths

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1601 · function

```
void FFrontendFilter_Recent::RefreshRecentPackagePaths()
```

AST · строки 1601–1616

```
1603 Объявляет — static const FName ContentBrowserName(TEXT("ContentBrowser"));
1605 Вызывает RecentPackagePaths.Reset()
1606 Объявляет — FContentBrowserModule& CBModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(ContentBrowserName);
1607 Объявляет — FMainMRUFavoritesList* RecentlyOpenedAssets = CBModule.GetRecentlyOpenedAssets();
1608 Если (RecentlyOpenedAssets)
1610   Вызывает RecentPackagePaths.Reserve(RecentlyOpenedAssets->GetNumItems())
1611   Цикл — for (int32 i = 0; i < RecentlyOpenedAssets->GetNumItems(); ++i)
1613     Вызывает RecentPackagePaths.Add(FName(*RecentlyOpenedAssets->GetMRUItem(i)))
```

<a id="sym-1016510"></a>

## FFrontendFilter_Recent::ResetFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1618 · function

```
void FFrontendFilter_Recent::ResetFilter(FName InName)
```

AST · строки 1618–1624

```
1620 Если (InName == FContentBrowserModule::NumberOfRecentAssetsName)
1622   Вызывает BroadcastChangedEvent()
```

<a id="sym-1016511"></a>

## FFrontendFilter_Writable::FFrontendFilter_Writable

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1630 · function

```
FFrontendFilter_Writable::FFrontendFilter_Writable(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1630–1633

```
1631 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1632 Пустое тело функции.
```

<a id="sym-1016512"></a>

## FFrontendFilter_Writable::~FFrontendFilter_Writable

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1635 · function

```
FFrontendFilter_Writable::~FFrontendFilter_Writable()
```

AST · строки 1635–1638

```
1636 Пустое тело функции.
```

<a id="sym-1016513"></a>

## FFrontendFilter_Writable::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1640 · function

```
bool FFrontendFilter_Writable::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1640–1651

```
1642 Объявляет — FString ItemDiskPath;
1643 Если (!InItem.GetItemPhysicalPath(ItemDiskPath))
1645   Возвращает false
1648 Записывает в ItemDiskPath значение FPaths::ConvertRelativePathToFull(MoveTemp(ItemDiskPath))
1650 Возвращает !IFileManager::Get().IsReadOnly(*ItemDiskPath)
```

<a id="sym-1016514"></a>

## FFrontendFilter_VirtualizedData::FFrontendFilter_VirtualizedData

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1657 · function

```
FFrontendFilter_VirtualizedData::FFrontendFilter_VirtualizedData(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1657–1660

```
1658 Инициализирует — : FFrontendFilter(MoveTemp(InCategory))
1659 Пустое тело функции.
```

<a id="sym-1016515"></a>

## FFrontendFilter_VirtualizedData::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1662 · function

```
bool FFrontendFilter_VirtualizedData::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1662–1673

```
1664 Объявляет — const FContentBrowserItemDataAttributeValue AttributeValue = InItem.GetItemAttribute(ContentBrowserItemAttributes::VirtualizedData);
1665 Если (AttributeValue.IsValid())
1667   Возвращает AttributeValue.GetValue<FString>() == TEXT("True")
1669 Иначе
1671   Возвращает false
```

<a id="sym-1016516"></a>

## FFrontendFilter_Unsupported::FFrontendFilter_Unsupported

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1675 · function

```
FFrontendFilter_Unsupported::FFrontendFilter_Unsupported(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1675–1678

```
1676 Инициализирует — :FFrontendFilter (InCategory)
1677 Пустое тело функции.
```

<a id="sym-1016517"></a>

## FFrontendFilter_Unsupported::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1680 · function

```
bool FFrontendFilter_Unsupported::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1680–1683

```
1682 Возвращает !InItem.IsSupported()
```

<a id="sym-1016518"></a>

## FFrontendFilter_Favorites::FFrontendFilter_Favorites

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1689 · function

```
FFrontendFilter_Favorites::FFrontendFilter_Favorites(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 1689–1694

```
1690 Инициализирует — :FFrontendFilter(InCategory)
1692 Объявляет — using namespace UE::Editor::DataStorage;
1693 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
```

<a id="sym-1016519"></a>

## FFrontendFilter_Favorites::PassesFilter

Source/Editor/ContentBrowser/Private/FrontendFilters.cpp, строка 1696 · function

```
bool FFrontendFilter_Favorites::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 1696–1728

```
1698 Объявляет — using namespace UE::Editor::DataStorage;
1700 Если (!DataStorage)
1702   Возвращает false
1705 Объявляет — FMapKey Path;
1707 Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_File)
1709   Если (FAssetData AssetData; InItem.Legacy_TryGetAssetData(AssetData))
1711     Записывает в Path значение FMapKey(AssetData.GetSoftObjectPath())
1715 Если (!Path.IsSet())
1717   Возвращает false
1720 Объявляет — const RowHandle Row = DataStorage->LookupMappedRow("Asset", Path);
1722 Если (DataStorage->IsRowAvailable(Row))
1724   Возвращает DataStorage->HasColumns<FFavoriteTag>(Row)
1727 Возвращает false
```

<a id="sym-1016520"></a>

## FHistoryManager::FHistoryManager

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 13 · function

```
FHistoryManager::FHistoryManager()
```

AST · строки 13–17

```
15 Записывает в CurrentHistoryIndex значение 0
16 Записывает в MaxHistoryEntries значение 300
```

<a id="sym-1016521"></a>

## FHistoryManager::SetOnApplyHistoryData

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 19 · function

```
void FHistoryManager::SetOnApplyHistoryData(const FOnApplyHistoryData & InOnApplyHistoryData)
```

Выполняет присваивание OnApplyHistoryData из InOnApplyHistoryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в OnApplyHistoryData значение InOnApplyHistoryData
```

<a id="sym-1016522"></a>

## FHistoryManager::SetOnUpdateHistoryData

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 24 · function

```
void FHistoryManager::SetOnUpdateHistoryData(const FOnUpdateHistoryData & InOnUpdateHistoryData)
```

Выполняет присваивание OnUpdateHistoryData из InOnUpdateHistoryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в OnUpdateHistoryData значение InOnUpdateHistoryData
```

<a id="sym-1016523"></a>

## FHistoryManager::GoBack

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 29 · function

```
bool FHistoryManager::GoBack()
```

AST · строки 29–46

```
31 Если ( CanGoBack() )
34   Вызывает UpdateCurrentHistoryData()
37   Операция — --CurrentHistoryIndex
40   Вызывает ApplyCurrentHistoryData()
42   Возвращает true
45 Возвращает false
```

<a id="sym-1016524"></a>

## FHistoryManager::GoForward

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 48 · function

```
bool FHistoryManager::GoForward()
```

AST · строки 48–65

```
50 Если ( CanGoForward() )
53   Вызывает UpdateCurrentHistoryData()
56   Операция — ++CurrentHistoryIndex
59   Вызывает ApplyCurrentHistoryData()
61   Возвращает true
64 Возвращает false
```

<a id="sym-1016525"></a>

## FHistoryManager::AddHistoryData

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 67 · function

```
void FHistoryManager::AddHistoryData()
```

AST · строки 67–100

```
69 Если (HistoryData.Num() == 0)
72   Вызывает HistoryData.Add(FHistoryData())
73   Записывает в CurrentHistoryIndex значение 0
75 Иначе
75   Если (CurrentHistoryIndex == HistoryData.Num() - 1)
78     Если (HistoryData.Num() == MaxHistoryEntries)
82       Вызывает HistoryData.RemoveAt(0)
84     Вызывает HistoryData.Add(FHistoryData())
86     Записывает в CurrentHistoryIndex значение HistoryData.Num() - 1
88   Иначе
92     Вызывает HistoryData.RemoveAt(CurrentHistoryIndex + 1, HistoryData.Num() - (CurrentHistoryIndex + 1))
93     Вызывает HistoryData.Add(FHistoryData())
95     Записывает в CurrentHistoryIndex значение HistoryData.Num() - 1
99 Вызывает UpdateCurrentHistoryData()
```

<a id="sym-1016526"></a>

## FHistoryManager::UpdateHistoryData

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 102 · function

```
void FHistoryManager::UpdateHistoryData()
```

Передаёт управление UpdateCurrentHistoryData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–106

```
105 Вызывает UpdateCurrentHistoryData()
```

<a id="sym-1016527"></a>

## FHistoryManager::CanGoForward

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 108 · function

```
bool FHistoryManager::CanGoForward() const
```

AST · строки 108–113

```
112 Возвращает HistoryData.Num() > 0 && CurrentHistoryIndex < HistoryData.Num() - 1
```

<a id="sym-1016528"></a>

## FHistoryManager::CanGoBack

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 115 · function

```
bool FHistoryManager::CanGoBack() const
```

AST · строки 115–120

```
119 Возвращает HistoryData.Num() > 0 && CurrentHistoryIndex > 0
```

<a id="sym-1016529"></a>

## FHistoryManager::GetBackDesc

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 122 · function

```
FText FHistoryManager::GetBackDesc() const
```

AST · строки 122–129

```
124 Если ( CanGoBack() )
126   Возвращает HistoryData[CurrentHistoryIndex - 1].HistoryDesc
128 Возвращает FText::GetEmpty()
```

<a id="sym-1016530"></a>

## FHistoryManager::GetForwardDesc

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 131 · function

```
FText FHistoryManager::GetForwardDesc() const
```

AST · строки 131–138

```
133 Если ( CanGoForward() )
135   Возвращает HistoryData[CurrentHistoryIndex + 1].HistoryDesc
137 Возвращает FText::GetEmpty()
```

<a id="sym-1016531"></a>

## FHistoryManager::GetAvailableHistoryMenuItems

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 140 · function

```
void FHistoryManager::GetAvailableHistoryMenuItems(bool bGetPrior,FMenuBuilder & MenuBuilder)
```

AST · строки 140–180

```
142 Объявляет — const FText HistoryHeadingString = (bGetPrior)? LOCTEXT("BackHistory", "Back History") : LOCTEXT("NextHistory", "Next History");
143 Вызывает MenuBuilder.BeginSection("HistoryBackNext", HistoryHeadingString)
145 Если (HistoryData.Num() > 1)
150   Объявляет — int32 StartIndex = 0;
152   Объявляет — int32 EndIndex = CurrentHistoryIndex;
154   Если (!bGetPrior)
157     Записывает в StartIndex значение CurrentHistoryIndex
158     Записывает в EndIndex значение HistoryData.Num() - 1
162   Если (StartIndex < HistoryData.Num() && EndIndex != -1)
165     Цикл — for (int32 HistoryIdx = StartIndex; HistoryIdx <= EndIndex; ++HistoryIdx)
167       Вызывает MenuBuilder.AddMenuEntry( HistoryData[HistoryIdx].HistoryDesc, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw( this, &FHistoryManager::ExecuteJumpToHistory, HistoryIdx ) ) )
179 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1016532"></a>

## FHistoryManager::ApplyCurrentHistoryData

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 182 · function

```
void FHistoryManager::ApplyCurrentHistoryData()
```

AST · строки 182–188

```
184 Если ( CurrentHistoryIndex >= 0 && CurrentHistoryIndex < HistoryData.Num())
186   Вызывает OnApplyHistoryData.ExecuteIfBound( HistoryData[CurrentHistoryIndex] )
```

<a id="sym-1016533"></a>

## FHistoryManager::UpdateCurrentHistoryData

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 190 · function

```
void FHistoryManager::UpdateCurrentHistoryData()
```

AST · строки 190–196

```
192 Если ( CurrentHistoryIndex >= 0 && CurrentHistoryIndex < HistoryData.Num())
194   Вызывает OnUpdateHistoryData.ExecuteIfBound( HistoryData[CurrentHistoryIndex] )
```

<a id="sym-1016534"></a>

## FHistoryManager::ExecuteJumpToHistory

Source/Editor/ContentBrowser/Private/HistoryManager.cpp, строка 198 · function

```
void FHistoryManager::ExecuteJumpToHistory(int32 HistoryIndex)
```

AST · строки 198–208

```
200 Если (HistoryIndex >= 0 && HistoryIndex < HistoryData.Num())
203   Записывает в CurrentHistoryIndex значение HistoryIndex
206   Вызывает ApplyCurrentHistoryData()
```

<a id="sym-1016535"></a>

## UE::Editor::ContentBrowser::Private::GetExtendedToolTipMouseWheel

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::Private::GetExtendedToolTipMouseWheel()
```

AST · строки 23–36

```
25 Объявляет — constexpr float ExtendedToolTipPadding = 8.f;
26 Возвращает SNew(SBox) .Padding(ExtendedToolTipPadding) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("RichTextBlock.DarkText")) .Text(LOCTEXT("CustomSizeToolTip", "Hold <RichTextBlock.BoldDarkText>Ctrl</> and use the <RichTextBlock.BoldDarkText>Scroll Wheel</> to scale the thumbnails." "\nHold <RichTextBlock.BoldDarkText>Ctrl+Shift</> and use the <RichTextBlock.BoldDarkText>Scroll Wheel</> to cycle through predefined thumbnail sizes.")) ]
```

<a id="sym-1016536"></a>

## UE::Editor::ContentBrowser::Private::GetThumbnailSizeToolTip

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 38 · function

```
TSharedRef<IToolTip> UE::Editor::ContentBrowser::Private::GetThumbnailSizeToolTip()
```

AST · строки 38–53

```
40 Возвращает SNew(SToolTip) .BorderImage(FAppStyle::GetBrush("ToolTip.BrightBackground")) .TextMargin(FMargin(1.f, 0.f)) .Content() [ SNew(SDocumentationToolTip) .OverrideExtendedToolTipContent(GetExtendedToolTipMouseWheel()) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::Black) .Text(LOCTEXT("ThumbnailSizeToolTip", "Adjust the size of thumbnails.")) ] ]
```

<a id="sym-1016537"></a>

## UE::Editor::ContentBrowser::Private::GetThumbnailSizeWidget

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 55 · function

```
TSharedRef<SWidget> UE::Editor::ContentBrowser::Private::GetThumbnailSizeWidget()
```

AST · строки 55–60

```
57 Возвращает SNew(STextBlock) .Text(LOCTEXT("ThumbnailSize", "Thumbnail Size")) .ToolTip(GetThumbnailSizeToolTip())
```

<a id="sym-1016538"></a>

## __anon286b359e0102

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 67 · function

```
__anon286b359e0102
```

Лямбда AST · строки 67–559

```
66 Захват лямбды — []
68 Объявляет — using namespace UE::Editor::ContentBrowser;
70 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
72 Объявляет — static const FName AssetViewOptionsMenuName("ContentBrowser.AssetViewOptions");
73 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AssetViewOptionsMenuName);
74 Записывает в Menu->bCloseSelfOnly значение true
76 Вызывает Menu->AddDynamicSection(NAME_Default, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FName OwningContentBrowserName = NAME_None; FFiltersAdditionalParams FilterParams; if (UContentBrowserAssetViewContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetViewContextMenuContext>()) { if (Context->AssetView.IsValid()) { auto SetEntryOrder = [](FToolMenuEntry& InEntry) { // New Style, >5.6: (entry name, entry to place after) map. If the named entry isn't found, the entry will not have an explicit order.
						static const TMap<FName, FName> NewEntryOrder = {
							{ "ShowFolders", "ShowFavorite" },
							{ "ShowEmptyFolders", "ShowFolders" },
							{ "OrganizeFolders", "ShowEmptyFolders" }
						};

						// <5.6 Style: (entry name, entry to place after) map. If the named entry isn't found, the entry will not have an explicit order. static const TMap<FName, FName> EntryOrder = { { "ShowAllFolder", "FilterRecursively" } }; if (const FName* InsertAfterEntry = IsNewStyleEnabled() ? NewEntryOrder.Find(InEntry.Name) : EntryOrder.Find(InEntry.Name)) { InEntry.InsertPosition = FToolMenuInsert(*InsertAfterEntry, EToolMenuInsertType::After); } }; const TSharedRef<SAssetView> AssetView = Context->AssetView.Pin().ToSharedRef(); // ViewType Section { FToolMenuSection& ViewTypeSection = InMenu->FindOrAddSection( "AssetViewType", LOCTEXT("ViewTypeHeading", "View Type")); // Use commands in the new CB if (UE::Editor::ContentBrowser::IsNewStyleEnabled()) { ViewTypeSection.AddMenuEntryWithCommandList(FContentBrowserCommands::Get().GridViewShortcut, AssetView->Commands); ViewTypeSection.AddMenuEntryWithCommandList(FContentBrowserCommands::Get().ListViewShortcut, AssetView->Commands); ViewTypeSection.AddMenuEntryWithCommandList(FContentBrowserCommands::Get().ColumnViewShortcut, AssetView->Commands); } else { ViewTypeSection.AddMenuEntry( "TileView", LOCTEXT("TileViewOption", "Grid"), LOCTEXT("TileViewOptionToolTip", "View assets as tiles in a grid."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Tile), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::Tile) ), EUserInterfaceActionType::RadioButton ); ViewTypeSection.AddMenuEntry( "ListView", LOCTEXT("ListViewOption", "List"), LOCTEXT("ListViewOptionToolTip", "View assets in a list with thumbnails."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::List), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::List) ), EUserInterfaceActionType::RadioButton ); } if (!UE::Editor::ContentBrowser::IsNewStyleEnabled()) { ViewTypeSection.AddMenuEntry( "ColumnView", LOCTEXT("ColumnViewOption", "Columns"), LOCTEXT("ColumnViewOptionToolTip", "View assets in a list with columns of details."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Column), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::Column) ), EUserInterfaceActionType::RadioButton ); } const FText CustomViewLabel = AssetView->ViewExtender ? AssetView->ViewExtender->GetViewDisplayName() : LOCTEXT("CustomViewOption", "Custom"); const FText CustomViewTooltip = AssetView->ViewExtender ? AssetView->ViewExtender->GetViewTooltipText() : LOCTEXT("CustomViewOptionToolTip", "A user specified custom view."); ViewTypeSection.AddMenuEntry( "CustomView", CustomViewLabel, CustomViewTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Custom), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::Custom), FIsActionButtonVisible::CreateSP(AssetView, &SAssetView::IsCustomViewSet) ), EUserInterfaceActionType::RadioButton ); } if (!IsNewStyleEnabled()) { // Filter Bar Section if (TSharedPtr<SFilterList> FilterBarPinned = AssetView->FilterBar.Pin()) { FToolMenuSection& Section = InMenu->FindOrAddSection( "FilterBar", LOCTEXT("FilterBarHeading", "Filter Display"), FToolMenuInsert("AssetViewType", EToolMenuInsertType::After));; Section.AddMenuEntry( "VerticalLayout", LOCTEXT("FilterListVerticalLayout", "Vertical"), LOCTEXT("FilterListVerticalLayoutToolTip", "Swap to a vertical layout for the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([FilterBarPinned]() { if (FilterBarPinned->GetFilterLayout() != EFilterBarLayout::Vertical) { FilterBarPinned->SetFilterLayout(EFilterBarLayout::Vertical); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([FilterBarPinned]() { return FilterBarPinned->GetFilterLayout() == EFilterBarLayout::Vertical; })), EUserInterfaceActionType::RadioButton ); Section.AddMenuEntry( "HorizontalLayout", LOCTEXT("FilterListHorizontalLayout", "Horizontal"), LOCTEXT("FilterListHorizontalLayoutToolTip", "Swap to a Horizontal layout for the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([FilterBarPinned]() { if (FilterBarPinned->GetFilterLayout() != EFilterBarLayout::Horizontal) { FilterBarPinned->SetFilterLayout(EFilterBarLayout::Horizontal); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([FilterBarPinned]() { return FilterBarPinned->GetFilterLayout() == EFilterBarLayout::Horizontal; })), EUserInterfaceActionType::RadioButton ); } } // Thumbnails Section { const FToolMenuInsert ThumbnailSectionInsert("Search", EToolMenuInsertType::After); FToolMenuSection& ThumbnailSection = InMenu->FindOrAddSection( "AssetThumbnails", LOCTEXT("ThumbnailsHeading", "Thumbnails"), ThumbnailSectionInsert); auto CreateThumbnailSizeSubMenu = [AssetView = &AssetView.Get()](UToolMenu* SubMenu) { FToolMenuSection& SizeSection = SubMenu->FindOrAddSection("ThumbnailSizes"); for (int32 EnumValue = static_cast<int32>(EThumbnailSize::Tiny); EnumValue < static_cast<int32>(EThumbnailSize::MAX); ++EnumValue) { if (!IsNewStyleEnabled()) { if ((EThumbnailSize)EnumValue == EThumbnailSize::XLarge) { continue; } } SizeSection.AddMenuEntry( FName(FString::Printf(TEXT("ThumbnailSizeValue_%d"), EnumValue)), SAssetView::ThumbnailSizeToDisplayName((EThumbnailSize)EnumValue), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::OnThumbnailSizeChanged, (EThumbnailSize)EnumValue), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsThumbnailScalingAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsThumbnailSizeChecked, (EThumbnailSize)EnumValue) ), EUserInterfaceActionType::RadioButton ); } }; ThumbnailSection.AddEntry(FToolMenuEntry::InitSubMenu( "ThumbnailSize", FToolUIActionChoice(), Private::GetThumbnailSizeWidget(), FNewToolMenuDelegate::CreateSPLambda(AssetView, CreateThumbnailSizeSubMenu), false )); ThumbnailSection.AddMenuEntry( "ThumbnailEditMode", LOCTEXT("ThumbnailEditModeOption", "Thumbnail Edit Mode"), LOCTEXT("ThumbnailEditModeOptionToolTip", "Toggle thumbnail editing mode. When in this mode you can rotate the camera on 3D thumbnails by dragging them."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleThumbnailEditMode), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsThumbnailEditModeAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsThumbnailEditMode) ), EUserInterfaceActionType::ToggleButton ); ThumbnailSection.AddMenuEntry( "RealTimeThumbnails", LOCTEXT("RealTimeThumbnailsOption", "Real-Time Thumbnails"), LOCTEXT("RealTimeThumbnailsOptionToolTip", "Renders the assets thumbnails in real-time"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleRealTimeThumbnails), FCanExecuteAction::CreateSP(AssetView, &SAssetView::CanShowRealTimeThumbnails), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingRealTimeThumbnails) ), EUserInterfaceActionType::ToggleButton ); } // AssetDetails Section if (UE::Editor::ContentBrowser::IsNewStyleEnabled()) { const FToolMenuInsert AssetDetailsSectionInsert("Search", EToolMenuInsertType::After); FToolMenuSection& AssetDetailsSection = InMenu->FindOrAddSection( "AssetDetails", LOCTEXT("AssetDetailsName", "Asset Details"), AssetDetailsSectionInsert); AssetDetailsSection.AddMenuEntry( "ThumbnailTooltip", LOCTEXT("ThumbnailTooltipExpanded", "Always Expand Tooltips"), LOCTEXT("ThumbnailTooltipExpandedTooltip", "Toggle Asset and Folder tooltip expansion default state"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleTooltipExpandedState), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsTooltipExpandedByDefault) ), EUserInterfaceActionType::ToggleButton); } // Show/View Section { FToolMenuSection& ShowSection = InMenu->FindOrAddSection( IsNewStyleEnabled() ? "Show" : "View", IsNewStyleEnabled() ? LOCTEXT("ShowHeading", "Show") : LOCTEXT("ViewHeading", "View")); const FText ShowFoldersLabel = IsNewStyleEnabled() ? LOCTEXT("ShowFoldersOption_NewStyle", "Folders") :LOCTEXT("ShowFoldersOption", "Show Folders"); SetEntryOrder( ShowSection.AddMenuEntry( "ShowFolders", ShowFoldersLabel, LOCTEXT("ShowFoldersOptionToolTip", "Show folders in the view as well as assets?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowFolders), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleShowFoldersAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingFolders) ), EUserInterfaceActionType::ToggleButton ) ); const FText ShowEmptyFoldersLabel = IsNewStyleEnabled() ? LOCTEXT("ShowEmptyFoldersOption_NewStyle", "Empty Folders") :LOCTEXT("ShowEmptyFoldersOption", "Show Empty Folders"); SetEntryOrder( ShowSection.AddMenuEntry( "ShowEmptyFolders", ShowEmptyFoldersLabel, LOCTEXT("ShowEmptyFoldersOptionToolTip", "Show empty folders in the view as well as assets?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowEmptyFolders), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleShowEmptyFoldersAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingEmptyFolders) ), EUserInterfaceActionType::ToggleButton ) ); const FText ShowFavoriteLabel = IsNewStyleEnabled() ? LOCTEXT("ShowFavoriteOptions_NewStyle", "Favorites") : LOCTEXT("ShowFavoriteOptions", "Show Favorites"); ShowSection.AddMenuEntry( "ShowFavorite", ShowFavoriteLabel, LOCTEXT("ShowFavoriteOptionToolTip", "Show the favorite folders in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowFavorites), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleShowFavoritesAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingFavorites) ), EUserInterfaceActionType::ToggleButton ); if (!IsNewStyleEnabled()) { ShowSection.AddMenuEntry( "FilterRecursively", LOCTEXT("FilterRecursivelyOption", "Filter Recursively"), LOCTEXT("FilterRecursivelyOptionToolTip", "Should filters apply recursively in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleFilteringRecursively), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleFilteringRecursivelyAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsFilteringRecursively) ), EUserInterfaceActionType::ToggleButton ); } SetEntryOrder( ShowSection.AddMenuEntry( "OrganizeFolders", LOCTEXT("OrganizeFoldersOption", "Organize Folders"), LOCTEXT("OrganizeFoldersOptionToolTip", "Organize folders in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleOrganizeFolders), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsOrganizingFolders) ), EUserInterfaceActionType::ToggleButton ) ); if (AssetView->bShowPathViewFilters) { ShowSection.AddSubMenu( "PathViewFilters", LOCTEXT("PathViewFilters", "Path View Filters"), LOCTEXT("PathViewFilters_ToolTip", "Path View Filters"), FNewToolMenuDelegate()); } } // Content Section { FToolMenuSection& ContentSection = InMenu->FindOrAddSection( "Content", IsNewStyleEnabled() ? FText::GetEmpty() : LOCTEXT("ContentHeading", "Content"), FToolMenuInsert(IsNewStyleEnabled() ? "Show" : "View", EToolMenuInsertType::After)); if (IsNewStyleEnabled()) { ContentSection.AddSeparator("ContentSeparator"); } const FText ShowAllFolderLabel = IsNewStyleEnabled() ? LOCTEXT("ShowAllFolderOption_NewStyle", "All Folder") : LOCTEXT("ShowAllFolderOption", "Show All Folder"); FToolMenuSection& ShowAllFolderSection = IsNewStyleEnabled() ? ContentSection : *InMenu->FindSection("View"); SetEntryOrder( ShowAllFolderSection.AddMenuEntry( "ShowAllFolder", ShowAllFolderLabel, LOCTEXT("ShowAllFolderOptionToolTip", "Show the all folder in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowAllFolder), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingAllFolder) ), EUserInterfaceActionType::ToggleButton ) ); } // Search Section { FToolMenuSection& SearchSection = InMenu->FindOrAddSection( "Search", LOCTEXT("SearchHeading", "Search"), FToolMenuInsert("Content", EToolMenuInsertType::After)); SearchSection.AddMenuEntry( "IncludeClassName", LOCTEXT("IncludeClassNameOption", "Search Asset Class Names"), LOCTEXT("IncludeClassesNameOptionTooltip", "Include asset type names in search criteria?  (e.g. Blueprint, Texture, Sound)"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleIncludeClassNames), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleIncludeClassNamesAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsIncludingClassNames) ), EUserInterfaceActionType::ToggleButton ); SearchSection.AddMenuEntry( "IncludeAssetPath", LOCTEXT("IncludeAssetPathOption", "Search Asset Path"), LOCTEXT("IncludeAssetPathOptionTooltip", "Include entire asset path in search criteria?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleIncludeAssetPaths), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleIncludeAssetPathsAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsIncludingAssetPaths) ), EUserInterfaceActionType::ToggleButton ); SearchSection.AddMenuEntry( "IncludeCollectionName", LOCTEXT("IncludeCollectionNameOption", "Search Collection Names"), LOCTEXT("IncludeCollectionNameOptionTooltip", "Include Collection names in search criteria?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleIncludeCollectionNames), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleIncludeCollectionNamesAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsIncludingCollectionNames) ), EUserInterfaceActionType::ToggleButton ); } if (IsNewStyleEnabled()) { // Manage Section { // @note: This section is used elsewhere - @see: SContentBrowser::ExtendViewOptionsMenu FToolMenuSection& Section = InMenu->FindOrAddSection("Manage", LOCTEXT("ManageHeading", "Manage"), FToolMenuInsert("Search", EToolMenuInsertType::After)); } } // Asset Columns/List Section if (AssetView->GetColumnViewVisibility() == EVisibility::Visible || (IsNewStyleEnabled() && AssetView->GetListViewVisibility() == EVisibility::Visible)) { { FToolMenuSection& Section = InMenu->FindOrAddSection("AssetColumns", LOCTEXT("ToggleColumnsHeading", "Columns"), FToolMenuInsert("Search", EToolMenuInsertType::After)); Section.AddMenuEntry( "ResetColumns", LOCTEXT("ResetColumns", "Reset Columns"), LOCTEXT("ResetColumnsToolTip", "Reset all columns to be visible again."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(AssetView, &SAssetView::ResetColumns)), EUserInterfaceActionType::Button ); } } // Asset Columns Section if (AssetView->GetColumnViewVisibility() == EVisibility::Visible) { { FToolMenuSection& Section = InMenu->FindOrAddSection("AssetColumns", LOCTEXT("ToggleColumnsHeading", "Columns"), FToolMenuInsert("Search", EToolMenuInsertType::After)); Section.AddMenuEntry( "ExportColumns", LOCTEXT("ExportColumns", "Export to CSV"), LOCTEXT("ExportColumnsToolTip", "Export column data to CSV."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(AssetView, &SAssetView::ExportColumns)), EUserInterfaceActionType::Button ); } } AssetView->PopulateFilterAdditionalParams(FilterParams); } if (Context->OwningContentBrowser.IsValid()) { OwningContentBrowserName = Context->OwningContentBrowser.Pin()->GetInstanceName(); } } ContentBrowserMenuUtils::AddFiltersToMenu(InMenu, OwningContentBrowserName, FilterParams); }))
```

<a id="sym-1016539"></a>

## __anon286b359e0102::__anon286b359e0202

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 77 · function

```
__anon286b359e0102::__anon286b359e0202(UToolMenu* InMenu)
```

Лямбда AST · строки 77–558

```
76 Захват лямбды — []
78 Объявляет — FName OwningContentBrowserName = NAME_None;
79 Объявляет — FFiltersAdditionalParams FilterParams;
80 Если (UContentBrowserAssetViewContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetViewContextMenuContext>())
82   Если (Context->AssetView.IsValid())
84     Объявляет — auto SetEntryOrder = [](FToolMenuEntry& InEntry) { // New Style, >5.6: (entry name, entry to place after) map. If the named entry isn't found, the entry will not have an explicit order.
						static const TMap<FName, FName> NewEntryOrder = {
							{ "ShowFolders", "ShowFavorite" },
							{ "ShowEmptyFolders", "ShowFolders" },
							{ "OrganizeFolders", "ShowEmptyFolders" }
						};

						// <5.6 Style: (entry name, entry to place after) map. If the named entry isn't found, the entry will not have an explicit order. static const TMap<FName, FName> EntryOrder = { { "ShowAllFolder", "FilterRecursively" } }; if (const FName* InsertAfterEntry = IsNewStyleEnabled() ? NewEntryOrder.Find(InEntry.Name) : EntryOrder.Find(InEntry.Name)) { InEntry.InsertPosition = FToolMenuInsert(*InsertAfterEntry, EToolMenuInsertType::After); } };
104     Объявляет — const TSharedRef<SAssetView> AssetView = Context->AssetView.Pin().ToSharedRef();
108     Объявляет — FToolMenuSection& ViewTypeSection = InMenu->FindOrAddSection( "AssetViewType", LOCTEXT("ViewTypeHeading", "View Type"));
113     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
115       Вызывает ViewTypeSection.AddMenuEntryWithCommandList(FContentBrowserCommands::Get().GridViewShortcut, AssetView->Commands)
116       Вызывает ViewTypeSection.AddMenuEntryWithCommandList(FContentBrowserCommands::Get().ListViewShortcut, AssetView->Commands)
117       Вызывает ViewTypeSection.AddMenuEntryWithCommandList(FContentBrowserCommands::Get().ColumnViewShortcut, AssetView->Commands)
119     Иначе
121       Вызывает ViewTypeSection.AddMenuEntry( "TileView", LOCTEXT("TileViewOption", "Grid"), LOCTEXT("TileViewOptionToolTip", "View assets as tiles in a grid."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Tile), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::Tile) ), EUserInterfaceActionType::RadioButton )
134       Вызывает ViewTypeSection.AddMenuEntry( "ListView", LOCTEXT("ListViewOption", "List"), LOCTEXT("ListViewOptionToolTip", "View assets in a list with thumbnails."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::List), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::List) ), EUserInterfaceActionType::RadioButton )
148     Если (!UE::Editor::ContentBrowser::IsNewStyleEnabled())
150       Вызывает ViewTypeSection.AddMenuEntry( "ColumnView", LOCTEXT("ColumnViewOption", "Columns"), LOCTEXT("ColumnViewOptionToolTip", "View assets in a list with columns of details."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Column), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::Column) ), EUserInterfaceActionType::RadioButton )
164     Объявляет — const FText CustomViewLabel = AssetView->ViewExtender ? AssetView->ViewExtender->GetViewDisplayName() : LOCTEXT("CustomViewOption", "Custom");
168     Объявляет — const FText CustomViewTooltip = AssetView->ViewExtender ? AssetView->ViewExtender->GetViewTooltipText() : LOCTEXT("CustomViewOptionToolTip", "A user specified custom view.");
172     Вызывает ViewTypeSection.AddMenuEntry( "CustomView", CustomViewLabel, CustomViewTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::SetCurrentViewTypeFromMenu, EAssetViewType::Custom), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsCurrentViewType, EAssetViewType::Custom), FIsActionButtonVisible::CreateSP(AssetView, &SAssetView::IsCustomViewSet) ), EUserInterfaceActionType::RadioButton )
187     Если (!IsNewStyleEnabled())
190       Если (TSharedPtr<SFilterList> FilterBarPinned = AssetView->FilterBar.Pin())
192         Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection( "FilterBar", LOCTEXT("FilterBarHeading", "Filter Display"), FToolMenuInsert("AssetViewType", EToolMenuInsertType::After));
195         Операция — ;
197         Вызывает Section.AddMenuEntry( "VerticalLayout", LOCTEXT("FilterListVerticalLayout", "Vertical"), LOCTEXT("FilterListVerticalLayoutToolTip", "Swap to a vertical layout for the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([FilterBarPinned]() { if (FilterBarPinned->GetFilterLayout() != EFilterBarLayout::Vertical) { FilterBarPinned->SetFilterLayout(EFilterBarLayout::Vertical); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([FilterBarPinned]() { return FilterBarPinned->GetFilterLayout() == EFilterBarLayout::Vertical; })), EUserInterfaceActionType::RadioButton )
218         Вызывает Section.AddMenuEntry( "HorizontalLayout", LOCTEXT("FilterListHorizontalLayout", "Horizontal"), LOCTEXT("FilterListHorizontalLayoutToolTip", "Swap to a Horizontal layout for the filter bar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([FilterBarPinned]() { if (FilterBarPinned->GetFilterLayout() != EFilterBarLayout::Horizontal) { FilterBarPinned->SetFilterLayout(EFilterBarLayout::Horizontal); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([FilterBarPinned]() { return FilterBarPinned->GetFilterLayout() == EFilterBarLayout::Horizontal; })), EUserInterfaceActionType::RadioButton )
243     Объявляет — const FToolMenuInsert ThumbnailSectionInsert("Search", EToolMenuInsertType::After);
244     Объявляет — FToolMenuSection& ThumbnailSection = InMenu->FindOrAddSection( "AssetThumbnails", LOCTEXT("ThumbnailsHeading", "Thumbnails"), ThumbnailSectionInsert);
249     Объявляет — auto CreateThumbnailSizeSubMenu = [AssetView = &AssetView.Get()](UToolMenu* SubMenu) { FToolMenuSection& SizeSection = SubMenu->FindOrAddSection("ThumbnailSizes"); for (int32 EnumValue = static_cast<int32>(EThumbnailSize::Tiny); EnumValue < static_cast<int32>(EThumbnailSize::MAX); ++EnumValue) { if (!IsNewStyleEnabled()) { if ((EThumbnailSize)EnumValue == EThumbnailSize::XLarge) { continue; } } SizeSection.AddMenuEntry( FName(FString::Printf(TEXT("ThumbnailSizeValue_%d"), EnumValue)), SAssetView::ThumbnailSizeToDisplayName((EThumbnailSize)EnumValue), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::OnThumbnailSizeChanged, (EThumbnailSize)EnumValue), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsThumbnailScalingAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsThumbnailSizeChecked, (EThumbnailSize)EnumValue) ), EUserInterfaceActionType::RadioButton ); } };
278     Вызывает ThumbnailSection.AddEntry(FToolMenuEntry::InitSubMenu( "ThumbnailSize", FToolUIActionChoice(), Private::GetThumbnailSizeWidget(), FNewToolMenuDelegate::CreateSPLambda(AssetView, CreateThumbnailSizeSubMenu), false ))
286     Вызывает ThumbnailSection.AddMenuEntry( "ThumbnailEditMode", LOCTEXT("ThumbnailEditModeOption", "Thumbnail Edit Mode"), LOCTEXT("ThumbnailEditModeOptionToolTip", "Toggle thumbnail editing mode. When in this mode you can rotate the camera on 3D thumbnails by dragging them."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleThumbnailEditMode), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsThumbnailEditModeAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsThumbnailEditMode) ), EUserInterfaceActionType::ToggleButton )
299     Вызывает ThumbnailSection.AddMenuEntry( "RealTimeThumbnails", LOCTEXT("RealTimeThumbnailsOption", "Real-Time Thumbnails"), LOCTEXT("RealTimeThumbnailsOptionToolTip", "Renders the assets thumbnails in real-time"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleRealTimeThumbnails), FCanExecuteAction::CreateSP(AssetView, &SAssetView::CanShowRealTimeThumbnails), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingRealTimeThumbnails) ), EUserInterfaceActionType::ToggleButton )
314     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
316       Объявляет — const FToolMenuInsert AssetDetailsSectionInsert("Search", EToolMenuInsertType::After);
317       Объявляет — FToolMenuSection& AssetDetailsSection = InMenu->FindOrAddSection( "AssetDetails", LOCTEXT("AssetDetailsName", "Asset Details"), AssetDetailsSectionInsert);
322       Вызывает AssetDetailsSection.AddMenuEntry( "ThumbnailTooltip", LOCTEXT("ThumbnailTooltipExpanded", "Always Expand Tooltips"), LOCTEXT("ThumbnailTooltipExpandedTooltip", "Toggle Asset and Folder tooltip expansion default state"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleTooltipExpandedState), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsTooltipExpandedByDefault) ), EUserInterfaceActionType::ToggleButton)
337     Объявляет — FToolMenuSection& ShowSection = InMenu->FindOrAddSection( IsNewStyleEnabled() ? "Show" : "View", IsNewStyleEnabled() ? LOCTEXT("ShowHeading", "Show") : LOCTEXT("ViewHeading", "View"));
341     Объявляет — const FText ShowFoldersLabel = IsNewStyleEnabled() ? LOCTEXT("ShowFoldersOption_NewStyle", "Folders") :LOCTEXT("ShowFoldersOption", "Show Folders");
342     Вызывает SetEntryOrder( ShowSection.AddMenuEntry( "ShowFolders", ShowFoldersLabel, LOCTEXT("ShowFoldersOptionToolTip", "Show folders in the view as well as assets?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowFolders), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleShowFoldersAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingFolders) ), EUserInterfaceActionType::ToggleButton ) )
357     Объявляет — const FText ShowEmptyFoldersLabel = IsNewStyleEnabled() ? LOCTEXT("ShowEmptyFoldersOption_NewStyle", "Empty Folders") :LOCTEXT("ShowEmptyFoldersOption", "Show Empty Folders");
358     Вызывает SetEntryOrder( ShowSection.AddMenuEntry( "ShowEmptyFolders", ShowEmptyFoldersLabel, LOCTEXT("ShowEmptyFoldersOptionToolTip", "Show empty folders in the view as well as assets?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowEmptyFolders), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleShowEmptyFoldersAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingEmptyFolders) ), EUserInterfaceActionType::ToggleButton ) )
373     Объявляет — const FText ShowFavoriteLabel = IsNewStyleEnabled() ? LOCTEXT("ShowFavoriteOptions_NewStyle", "Favorites") : LOCTEXT("ShowFavoriteOptions", "Show Favorites");
374     Вызывает ShowSection.AddMenuEntry( "ShowFavorite", ShowFavoriteLabel, LOCTEXT("ShowFavoriteOptionToolTip", "Show the favorite folders in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowFavorites), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleShowFavoritesAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingFavorites) ), EUserInterfaceActionType::ToggleButton )
387     Если (!IsNewStyleEnabled())
389       Вызывает ShowSection.AddMenuEntry( "FilterRecursively", LOCTEXT("FilterRecursivelyOption", "Filter Recursively"), LOCTEXT("FilterRecursivelyOptionToolTip", "Should filters apply recursively in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleFilteringRecursively), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleFilteringRecursivelyAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsFilteringRecursively) ), EUserInterfaceActionType::ToggleButton )
403     Вызывает SetEntryOrder( ShowSection.AddMenuEntry( "OrganizeFolders", LOCTEXT("OrganizeFoldersOption", "Organize Folders"), LOCTEXT("OrganizeFoldersOptionToolTip", "Organize folders in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleOrganizeFolders), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsOrganizingFolders) ), EUserInterfaceActionType::ToggleButton ) )
418     Если (AssetView->bShowPathViewFilters)
420       Вызывает ShowSection.AddSubMenu( "PathViewFilters", LOCTEXT("PathViewFilters", "Path View Filters"), LOCTEXT("PathViewFilters_ToolTip", "Path View Filters"), FNewToolMenuDelegate())
430     Объявляет — FToolMenuSection& ContentSection = InMenu->FindOrAddSection( "Content", IsNewStyleEnabled() ? FText::GetEmpty() : LOCTEXT("ContentHeading", "Content"), FToolMenuInsert(IsNewStyleEnabled() ? "Show" : "View", EToolMenuInsertType::After));
435     Если (IsNewStyleEnabled())
437       Вызывает ContentSection.AddSeparator("ContentSeparator")
440     Объявляет — const FText ShowAllFolderLabel = IsNewStyleEnabled() ? LOCTEXT("ShowAllFolderOption_NewStyle", "All Folder") : LOCTEXT("ShowAllFolderOption", "Show All Folder");
441     Объявляет — FToolMenuSection& ShowAllFolderSection = IsNewStyleEnabled() ? ContentSection : *InMenu->FindSection("View");
442     Вызывает SetEntryOrder( ShowAllFolderSection.AddMenuEntry( "ShowAllFolder", ShowAllFolderLabel, LOCTEXT("ShowAllFolderOptionToolTip", "Show the all folder in the view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleShowAllFolder), FCanExecuteAction(), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsShowingAllFolder) ), EUserInterfaceActionType::ToggleButton ) )
460     Объявляет — FToolMenuSection& SearchSection = InMenu->FindOrAddSection( "Search", LOCTEXT("SearchHeading", "Search"), FToolMenuInsert("Content", EToolMenuInsertType::After));
465     Вызывает SearchSection.AddMenuEntry( "IncludeClassName", LOCTEXT("IncludeClassNameOption", "Search Asset Class Names"), LOCTEXT("IncludeClassesNameOptionTooltip", "Include asset type names in search criteria?  (e.g. Blueprint, Texture, Sound)"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleIncludeClassNames), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleIncludeClassNamesAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsIncludingClassNames) ), EUserInterfaceActionType::ToggleButton )
478     Вызывает SearchSection.AddMenuEntry( "IncludeAssetPath", LOCTEXT("IncludeAssetPathOption", "Search Asset Path"), LOCTEXT("IncludeAssetPathOptionTooltip", "Include entire asset path in search criteria?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleIncludeAssetPaths), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleIncludeAssetPathsAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsIncludingAssetPaths) ), EUserInterfaceActionType::ToggleButton )
491     Вызывает SearchSection.AddMenuEntry( "IncludeCollectionName", LOCTEXT("IncludeCollectionNameOption", "Search Collection Names"), LOCTEXT("IncludeCollectionNameOptionTooltip", "Include Collection names in search criteria?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::ToggleIncludeCollectionNames), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsToggleIncludeCollectionNamesAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsIncludingCollectionNames) ), EUserInterfaceActionType::ToggleButton )
505     Если (IsNewStyleEnabled())
510       Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Manage", LOCTEXT("ManageHeading", "Manage"), FToolMenuInsert("Search", EToolMenuInsertType::After));
515     Если (AssetView->GetColumnViewVisibility() == EVisibility::Visible || (IsNewStyleEnabled() && AssetView->GetListViewVisibility() == EVisibility::Visible))
518       Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("AssetColumns", LOCTEXT("ToggleColumnsHeading", "Columns"), FToolMenuInsert("Search", EToolMenuInsertType::After));
520       Вызывает Section.AddMenuEntry( "ResetColumns", LOCTEXT("ResetColumns", "Reset Columns"), LOCTEXT("ResetColumnsToolTip", "Reset all columns to be visible again."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(AssetView, &SAssetView::ResetColumns)), EUserInterfaceActionType::Button )
532     Если (AssetView->GetColumnViewVisibility() == EVisibility::Visible)
535       Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("AssetColumns", LOCTEXT("ToggleColumnsHeading", "Columns"), FToolMenuInsert("Search", EToolMenuInsertType::After));
537       Вызывает Section.AddMenuEntry( "ExportColumns", LOCTEXT("ExportColumns", "Export to CSV"), LOCTEXT("ExportColumnsToolTip", "Export column data to CSV."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(AssetView, &SAssetView::ExportColumns)), EUserInterfaceActionType::Button )
548     Вызывает AssetView->PopulateFilterAdditionalParams(FilterParams)
551   Если (Context->OwningContentBrowser.IsValid())
553     Записывает в OwningContentBrowserName значение Context->OwningContentBrowser.Pin()->GetInstanceName()
557 Вызывает ContentBrowserMenuUtils::AddFiltersToMenu(InMenu, OwningContentBrowserName, FilterParams)
```

<a id="sym-1016540"></a>

## __anon286b359e0102::__anon286b359e0202::__anon286b359e0302

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 85 · function

```
__anon286b359e0102::__anon286b359e0202::__anon286b359e0302(FToolMenuEntry& InEntry)
```

Лямбда AST · строки 85–102

```
84 Захват лямбды — []
87 Объявляет — static const TMap<FName, FName> NewEntryOrder = { { "ShowFolders", "ShowFavorite" }, { "ShowEmptyFolders", "ShowFolders" }, { "OrganizeFolders", "ShowEmptyFolders" } };
94 Объявляет — static const TMap<FName, FName> EntryOrder = { { "ShowAllFolder", "FilterRecursively" } };
98 Если (const FName* InsertAfterEntry = IsNewStyleEnabled() ? NewEntryOrder.Find(InEntry.Name) : EntryOrder.Find(InEntry.Name))
100   Записывает в InEntry.InsertPosition значение FToolMenuInsert(*InsertAfterEntry, EToolMenuInsertType::After)
```

<a id="sym-1016541"></a>

## __anon286b359e0102::__anon286b359e0202::__anon286b359e0402

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 204 · function

```
__anon286b359e0102::__anon286b359e0202::__anon286b359e0402()
```

Лямбда AST · строки 204–209

```
203 Захват лямбды — [FilterBarPinned]
205 Если (FilterBarPinned->GetFilterLayout() != EFilterBarLayout::Vertical)
207   Вызывает FilterBarPinned->SetFilterLayout(EFilterBarLayout::Vertical)
```

<a id="sym-1016542"></a>

## __anon286b359e0102::__anon286b359e0202::__anon286b359e0502

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 212 · function

```
__anon286b359e0102::__anon286b359e0202::__anon286b359e0502()
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [FilterBarPinned]
213 Возвращает FilterBarPinned->GetFilterLayout() == EFilterBarLayout::Vertical
```

<a id="sym-1016543"></a>

## __anon286b359e0102::__anon286b359e0202::__anon286b359e0602

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 225 · function

```
__anon286b359e0102::__anon286b359e0202::__anon286b359e0602()
```

Лямбда AST · строки 225–230

```
224 Захват лямбды — [FilterBarPinned]
226 Если (FilterBarPinned->GetFilterLayout() != EFilterBarLayout::Horizontal)
228   Вызывает FilterBarPinned->SetFilterLayout(EFilterBarLayout::Horizontal)
```

<a id="sym-1016544"></a>

## __anon286b359e0102::__anon286b359e0202::__anon286b359e0702

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 233 · function

```
__anon286b359e0102::__anon286b359e0202::__anon286b359e0702()
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [FilterBarPinned]
234 Возвращает FilterBarPinned->GetFilterLayout() == EFilterBarLayout::Horizontal
```

<a id="sym-1016545"></a>

## __anon286b359e0102::__anon286b359e0202::__anon286b359e0802

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 250 · function

```
__anon286b359e0102::__anon286b359e0202::__anon286b359e0802(UToolMenu* SubMenu)
```

Лямбда AST · строки 250–276

```
249 Захват лямбды — [AssetView = &AssetView.Get()]
251 Объявляет — FToolMenuSection& SizeSection = SubMenu->FindOrAddSection("ThumbnailSizes");
253 Цикл — for (int32 EnumValue = static_cast<int32>(EThumbnailSize::Tiny); EnumValue < static_cast<int32>(EThumbnailSize::MAX); ++EnumValue)
255   Если (!IsNewStyleEnabled())
257     Если ((EThumbnailSize)EnumValue == EThumbnailSize::XLarge)
259       Переходит к следующей итерации — continue;
263   Вызывает SizeSection.AddMenuEntry( FName(FString::Printf(TEXT("ThumbnailSizeValue_%d"), EnumValue)), SAssetView::ThumbnailSizeToDisplayName((EThumbnailSize)EnumValue), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AssetView, &SAssetView::OnThumbnailSizeChanged, (EThumbnailSize)EnumValue), FCanExecuteAction::CreateSP(AssetView, &SAssetView::IsThumbnailScalingAllowed), FIsActionChecked::CreateSP(AssetView, &SAssetView::IsThumbnailSizeChecked, (EThumbnailSize)EnumValue) ), EUserInterfaceActionType::RadioButton )
```

<a id="sym-1016546"></a>

## __anon286b359e0902

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 564 · function

```
__anon286b359e0902
```

Лямбда AST · строки 564–632

```
563 Захват лямбды — []
565 Объявляет — using namespace UE::Editor::ContentBrowser;
568 Если (!IsNewStyleEnabled())
570   Завершает вызов без значения
573 Объявляет — static const FName ToolBarName("ContentBrowser.ToolBar");
574 Если (UToolMenu* ToolBarMenu = UToolMenus::Get()->ExtendMenu(ToolBarName))
576   Объявляет — FToolMenuSection& SortSection = ToolBarMenu->FindOrAddSection("Sort");
577   Записывает в SortSection.InsertPosition значение FToolMenuInsert("Search", EToolMenuInsertType::After)
578   Записывает в SortSection.ResizeParams.Wrapping.Allow значение true
579   Записывает в SortSection.ResizeParams.Wrapping.Priority значение 10
581   Вызывает SortSection.AddDynamicEntry( "Sort", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->AssetView.IsValid()) { const TSharedRef<SAssetView> AssetView = Context->AssetView.Pin().ToSharedRef(); const TAttribute<FSlateIcon> GetIcon = TAttribute<FSlateIcon>::Create( TAttribute<FSlateIcon>::FGetter::CreateSPLambda( AssetView, [AssetView = &AssetView.Get()]() { EColumnSortMode::Type ActiveSortMode = EColumnSortMode::Ascending; if (const TSharedPtr<FAssetViewSortManager> StrongSortManager = AssetView->GetSortManager().Pin()) { // @note: we don't use Secondary priorities, so this should change if/when we do ActiveSortMode = StrongSortManager->GetSortMode(EColumnSortPriority::Primary); } return ActiveSortMode == EColumnSortMode::Ascending ? FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown") : FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"); })); FToolUIAction SortAction; SortAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateSPLambda( AssetView, [AssetView = &AssetView.Get()](const FToolMenuContext&) { // Sort button only visible in Tile view mode - others have their own sorting UI representation. return AssetView->IsCurrentViewType(EAssetViewType::Tile); }); FToolMenuEntry& SortEntry = InSection.AddEntry( FToolMenuEntry::InitComboButton( "Sort", FToolUIActionChoice(SortAction), FNewToolMenuChoice( FNewToolMenuDelegate::CreateSP( AssetView, &SAssetView::PopulateSortingButtonMenu)), FText::GetEmpty(), // Empty as button... LOCTEXT("SortToolTip", "Sorting options for the current asset view."), GetIcon)); } } }))
```

<a id="sym-1016547"></a>

## __anon286b359e0902::__anon286b359e0a02

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 584 · function

```
__anon286b359e0902::__anon286b359e0a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 584–630

```
583 Захват лямбды — []
585 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
587   Если (Context->AssetView.IsValid())
589     Объявляет — const TSharedRef<SAssetView> AssetView = Context->AssetView.Pin().ToSharedRef();
591     Объявляет — const TAttribute<FSlateIcon> GetIcon = TAttribute<FSlateIcon>::Create( TAttribute<FSlateIcon>::FGetter::CreateSPLambda( AssetView, [AssetView = &AssetView.Get()]() { EColumnSortMode::Type ActiveSortMode = EColumnSortMode::Ascending; if (const TSharedPtr<FAssetViewSortManager> StrongSortManager = AssetView->GetSortManager().Pin()) { // @note: we don't use Secondary priorities, so this should change if/when we do ActiveSortMode = StrongSortManager->GetSortMode(EColumnSortPriority::Primary); } return ActiveSortMode == EColumnSortMode::Ascending ? FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown") : FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"); }));
608     Объявляет — FToolUIAction SortAction;
609     Записывает в SortAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSPLambda( AssetView, [AssetView = &AssetView.Get()](const FToolMenuContext&) { // Sort button only visible in Tile view mode - others have their own sorting UI representation. return AssetView->IsCurrentViewType(EAssetViewType::Tile); })
617     Объявляет — FToolMenuEntry& SortEntry = InSection.AddEntry( FToolMenuEntry::InitComboButton( "Sort", FToolUIActionChoice(SortAction), FNewToolMenuChoice( FNewToolMenuDelegate::CreateSP( AssetView, &SAssetView::PopulateSortingButtonMenu)), FText::GetEmpty(), // Empty as button... LOCTEXT("SortToolTip", "Sorting options for the current asset view."), GetIcon));
```

<a id="sym-1016548"></a>

## __anon286b359e0902::__anon286b359e0a02::__anon286b359e0b02

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 595 · function

```
__anon286b359e0902::__anon286b359e0a02::__anon286b359e0b02()
```

Лямбда AST · строки 595–606

```
594 Захват лямбды — [AssetView = &AssetView.Get()]
596 Объявляет — EColumnSortMode::Type ActiveSortMode = EColumnSortMode::Ascending;
597 Если (const TSharedPtr<FAssetViewSortManager> StrongSortManager = AssetView->GetSortManager().Pin())
600   Записывает в ActiveSortMode значение StrongSortManager->GetSortMode(EColumnSortPriority::Primary)
603 Возвращает ActiveSortMode == EColumnSortMode::Ascending ? FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown") : FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp")
```

<a id="sym-1016549"></a>

## __anon286b359e0902::__anon286b359e0a02::__anon286b359e0c02

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 612 · function

```
__anon286b359e0902::__anon286b359e0a02::__anon286b359e0c02(const FToolMenuContext&)
```

Лямбда AST · строки 612–615

```
611 Захват лямбды — [AssetView = &AssetView.Get()]
614 Возвращает AssetView->IsCurrentViewType(EAssetViewType::Tile)
```

<a id="sym-1016550"></a>

## __anon286b359e0d02

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 637 · function

```
__anon286b359e0d02
```

Лямбда AST · строки 637–692

```
636 Захват лямбды — []
638 Объявляет — static const FName NavigationBarName("ContentBrowser.NavigationBar");
639 Если (UToolMenu* NavigationBarMenu = UToolMenus::Get()->ExtendMenu(NavigationBarName))
641   Объявляет — static bool bIsNewStyleEnabled = UE::Editor::ContentBrowser::IsNewStyleEnabled();
643   Если (bIsNewStyleEnabled)
645     Объявляет — FToolMenuSection& AssetViewInfoSection = NavigationBarMenu->FindOrAddSection("AssetViewInfo", { }, FToolMenuInsert("History", EToolMenuInsertType::Last));
646     Записывает в AssetViewInfoSection.Alignment значение EToolMenuSectionAlign::Last
648     Вызывает AssetViewInfoSection.AddDynamicEntry( "AssetViewInfo", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->AssetView.IsValid()) { const TSharedRef<SAssetView> AssetView = Context->AssetView.Pin().ToSharedRef(); FToolMenuEntry& AssetViewInfoEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "AssetViewInfo", SNew(SBox) .Padding(FMargin(4, 0, 4, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ SNew(STextBlock) .Text(AssetView, &SAssetView::GetAssetCountText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1.0f) [ SNew(STextBlock) .Text(AssetView, &SAssetView::GetMajorityAssetTypeText) .Visibility(AssetView, &SAssetView::GetMajorityAssetTypeTextVisibility) .ToolTipText(AssetView, &SAssetView::GetMajorityAssetTypeToolTipText) ] ], FText::GetEmpty())); AssetViewInfoEntry.WidgetData.StyleParams.VerticalAlignment = VAlign_Center; AssetViewInfoEntry.WidgetData.StyleParams.HorizontalAlignment = HAlign_Fill; AssetViewInfoEntry.WidgetData.StyleParams.FillSize = 1.0f; AssetViewInfoEntry.WidgetData.StyleParams.SizeRule = FSizeParam::SizeRule_Stretch; } } }))
```

<a id="sym-1016551"></a>

## __anon286b359e0d02::__anon286b359e0e02

Source/Editor/ContentBrowser/Private/Menus/AssetViewMenus.cpp, строка 651 · function

```
__anon286b359e0d02::__anon286b359e0e02(FToolMenuSection& InSection)
```

Лямбда AST · строки 651–689

```
650 Захват лямбды — []
652 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
654   Если (Context->AssetView.IsValid())
656     Объявляет — const TSharedRef<SAssetView> AssetView = Context->AssetView.Pin().ToSharedRef();
658     Объявляет — FToolMenuEntry& AssetViewInfoEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "AssetViewInfo", SNew(SBox) .Padding(FMargin(4, 0, 4, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ SNew(STextBlock) .Text(AssetView, &SAssetView::GetAssetCountText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1.0f) [ SNew(STextBlock) .Text(AssetView, &SAssetView::GetMajorityAssetTypeText) .Visibility(AssetView, &SAssetView::GetMajorityAssetTypeTextVisibility) .ToolTipText(AssetView, &SAssetView::GetMajorityAssetTypeToolTipText) ] ], FText::GetEmpty()));
683     Записывает в AssetViewInfoEntry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
684     Записывает в AssetViewInfoEntry.WidgetData.StyleParams.HorizontalAlignment значение HAlign_Fill
685     Записывает в AssetViewInfoEntry.WidgetData.StyleParams.FillSize значение 1.0f
686     Записывает в AssetViewInfoEntry.WidgetData.StyleParams.SizeRule значение FSizeParam::SizeRule_Stretch
```

<a id="sym-1016552"></a>

## __anon40aac1620102

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 22 · function

```
__anon40aac1620102
```

Лямбда AST · строки 22–31

```
21 Захват лямбды — []
23 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
25 Объявляет — static const FName NavigationBarMenuName("ContentBrowser.NavigationBar");
26 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(NavigationBarMenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
27 Вызывает ToolBar->SetStyleSet(&UE::ContentBrowser::Private::FContentBrowserStyle::Get())
28 Записывает в ToolBar->StyleName значение "ContentBrowser.ToolBar"
```

<a id="sym-1016553"></a>

## __anon40aac1620202

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 36 · function

```
__anon40aac1620202
```

Лямбда AST · строки 36–64

```
35 Захват лямбды — []
37 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
39 Объявляет — static const FName AddNewContextMenuName("ContentBrowser.AddNewContextMenu");
40 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AddNewContextMenuName);
41 Вызывает Menu->SetStyleSet(&UE::ContentBrowser::Private::FContentBrowserStyle::Get())
42 Записывает в Menu->StyleName значение "ContentBrowser.AddNewMenu"
44 Вызывает Menu->AddDynamicSection("DynamicSection_Common", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { TSharedPtr<SContentBrowser> ContentBrowser; if (const UContentBrowserMenuContext* MenuContext = InMenu->FindContext<UContentBrowserMenuContext>()) { ContentBrowser = MenuContext->ContentBrowser.Pin(); } else { if (const UContentBrowserToolbarMenuContext* ToolbarContext = InMenu->FindContext<UContentBrowserToolbarMenuContext>()) { ContentBrowser = ToolbarContext->ContentBrowser.Pin(); } } if (ContentBrowser) { ContentBrowser->PopulateAddNewContextMenu(InMenu); } }))
```

<a id="sym-1016554"></a>

## __anon40aac1620202::__anon40aac1620302

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 45 · function

```
__anon40aac1620202::__anon40aac1620302(UToolMenu* InMenu)
```

Лямбда AST · строки 45–63

```
44 Захват лямбды — []
46 Объявляет — TSharedPtr<SContentBrowser> ContentBrowser;
47 Если (const UContentBrowserMenuContext* MenuContext = InMenu->FindContext<UContentBrowserMenuContext>())
49   Записывает в ContentBrowser значение MenuContext->ContentBrowser.Pin()
51 Иначе
53   Если (const UContentBrowserToolbarMenuContext* ToolbarContext = InMenu->FindContext<UContentBrowserToolbarMenuContext>())
55     Записывает в ContentBrowser значение ToolbarContext->ContentBrowser.Pin()
59 Если (ContentBrowser)
61   Вызывает ContentBrowser->PopulateAddNewContextMenu(InMenu)
```

<a id="sym-1016555"></a>

## __anon40aac1620402

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 69 · function

```
__anon40aac1620402
```

Лямбда AST · строки 69–84

```
68 Захват лямбды — []
70 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
72 Объявляет — static const FName FolderContextMenuName("ContentBrowser.FolderContextMenu");
73 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FolderContextMenuName);
74 Записывает в Menu->bCloseSelfOnly значение true
76 Вызывает Menu->AddDynamicSection(NAME_Default, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UContentBrowserFolderContext* Context = InMenu->FindContext<UContentBrowserFolderContext>(); if (Context && Context->ContentBrowser.IsValid()) { Context->ContentBrowser.Pin()->PopulateFolderContextMenu(InMenu); } }))
```

<a id="sym-1016556"></a>

## __anon40aac1620402::__anon40aac1620502

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 77 · function

```
__anon40aac1620402::__anon40aac1620502(UToolMenu* InMenu)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — []
78 Объявляет — UContentBrowserFolderContext* Context = InMenu->FindContext<UContentBrowserFolderContext>();
79 Если (Context && Context->ContentBrowser.IsValid())
81   Вызывает Context->ContentBrowser.Pin()->PopulateFolderContextMenu(InMenu)
```

<a id="sym-1016557"></a>

## __anon40aac1620602

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 89 · function

```
__anon40aac1620602
```

Лямбда AST · строки 89–112

```
88 Захват лямбды — []
90 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
92 Объявляет — static const FName PathViewFiltersMenuName("ContentBrowser.AssetViewOptions.PathViewFilters");
93 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(PathViewFiltersMenuName);
95 Вызывает Menu->AddDynamicSection(NAME_Default, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (const UContentBrowserAssetViewContextMenuContext* AssetViewContext = InMenu->FindContext<UContentBrowserAssetViewContextMenuContext>()) { if (const TSharedPtr<SContentBrowser> ContentBrowser = AssetViewContext->OwningContentBrowser.Pin()) { ContentBrowser->PopulatePathViewFiltersMenu(InMenu); } } else if (const UContentBrowserMenuContext* ContentBrowserContext = InMenu->FindContext<UContentBrowserMenuContext>()) { if (const TSharedPtr<SContentBrowser> ContentBrowser = ContentBrowserContext->ContentBrowser.Pin()) { ContentBrowser->PopulatePathViewFiltersMenu(InMenu); } } }))
```

<a id="sym-1016558"></a>

## __anon40aac1620602::__anon40aac1620702

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 96 · function

```
__anon40aac1620602::__anon40aac1620702(UToolMenu* InMenu)
```

Лямбда AST · строки 96–111

```
95 Захват лямбды — []
97 Если (const UContentBrowserAssetViewContextMenuContext* AssetViewContext = InMenu->FindContext<UContentBrowserAssetViewContextMenuContext>())
99   Если (const TSharedPtr<SContentBrowser> ContentBrowser = AssetViewContext->OwningContentBrowser.Pin())
101     Вызывает ContentBrowser->PopulatePathViewFiltersMenu(InMenu)
104 Иначе
104   Если (const UContentBrowserMenuContext* ContentBrowserContext = InMenu->FindContext<UContentBrowserMenuContext>())
106     Если (const TSharedPtr<SContentBrowser> ContentBrowser = ContentBrowserContext->ContentBrowser.Pin())
108       Вызывает ContentBrowser->PopulatePathViewFiltersMenu(InMenu)
```

<a id="sym-1016559"></a>

## __anon40aac1620802

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 117 · function

```
__anon40aac1620802
```

Лямбда AST · строки 117–535

```
116 Захват лямбды — []
118 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
120 Объявляет — static const FName ToolBarMenuName("ContentBrowser.ToolBar");
121 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(ToolBarMenuName, NAME_None, UE::Editor::ContentBrowser::IsNewStyleEnabled() ? EMultiBoxType::SlimWrappingToolBar : EMultiBoxType::SlimHorizontalToolBar);
123 Вызывает ToolBar->SetStyleSet(&UE::ContentBrowser::Private::FContentBrowserStyle::Get())
124 Записывает в ToolBar->StyleName значение ToolBarMenuName
126 Объявляет — FToolMenuSection& NewSection = ToolBar->FindOrAddSection("New");
128 Вызывает NewSection.AddDynamicEntry( "New", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); const TSharedRef<SPositiveActionButton> NewButton = SNew(SPositiveActionButton) .OnGetMenuContent_Lambda([Context] { return Context->ContentBrowser.Pin()->MakeAddNewContextMenu(EContentBrowserDataMenuContext_AddNewMenuDomain::Toolbar, Context); }) .ToolTipText(ContentBrowser, &SContentBrowser::GetAddNewToolTipText) .IsEnabled(ContentBrowser, &SContentBrowser::IsAddNewEnabled) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserNewAsset"))) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddAssetButton", "Add")); InSection.AddEntry( FToolMenuEntry::InitWidget( "NewButton", NewButton, FText::GetEmpty(), true, false )); } } }))
162 Объявляет — FToolMenuSection& SaveSection = ToolBar->FindOrAddSection("Save", {}, FToolMenuInsert("New", EToolMenuInsertType::After));
164 Вызывает SaveSection.AddDynamicEntry( "Save", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); TSharedPtr<SWidget> SaveButton = nullptr; if (UE::Editor::ContentBrowser::IsNewStyleEnabled()) { SaveButton = SNew(SActionButton) .ToolTipText(LOCTEXT("SaveDirtyPackagesTooltip", "Save all modified assets.")) .OnClicked(ContentBrowser, &SContentBrowser::OnSaveClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserSaveDirtyPackages"))) .Icon(FAppStyle::Get().GetBrush("MainFrame.SaveAll")) .Text(LOCTEXT("SaveAll", "Save All")); } else { SaveButton = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SaveDirtyPackagesTooltip", "Save all modified assets.")) .ContentPadding(2.f) .OnClicked(ContentBrowser, &SContentBrowser::OnSaveClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserSaveDirtyPackages"))) [ SNew(SHorizontalBox) // Save All Icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("MainFrame.SaveAll")) .ColorAndOpacity(FSlateColor::UseForeground()) ] // Save All Text + SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("SaveAll", "Save All")) ] ]; } InSection.AddEntry( FToolMenuEntry::InitWidget( "SaveButton", SaveButton.ToSharedRef(), FText::GetEmpty(), true, false )); } } }))
232 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
234   Объявляет — FToolMenuSection& HistorySection = ToolBar->FindOrAddSection("History", {}, FToolMenuInsert("Save", EToolMenuInsertType::After));
235   Записывает в HistorySection.ResizeParams.Wrapping.Allow значение true
236   Записывает в HistorySection.ResizeParams.Wrapping.Priority значение 5
237   Вызывает HistorySection.AddDynamicEntry( "History", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (!UE::Editor::ContentBrowser::IsNewStyleEnabled()) { return; } if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); const TSharedRef<SActionButton> HistoryBackButton = SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .ToolTipText(ContentBrowser, &SContentBrowser::GetHistoryBackTooltip) .IsEnabled(ContentBrowser, &SContentBrowser::IsBackEnabled) .OnClicked(ContentBrowser, &SContentBrowser::BackClicked) .Icon(FAppStyle::Get().GetBrush("Icons.CircleArrowLeft")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserHistoryBack"))); InSection.AddEntry( FToolMenuEntry::InitWidget( "HistoryBackButton", HistoryBackButton, FText::GetEmpty() )); const TSharedRef<SActionButton> HistoryForwardButton = SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .ToolTipText(ContentBrowser, &SContentBrowser::GetHistoryForwardTooltip) .IsEnabled(ContentBrowser, &SContentBrowser::IsForwardEnabled) .OnClicked(ContentBrowser, &SContentBrowser::ForwardClicked) .Icon(FAppStyle::Get().GetBrush("Icons.CircleArrowRight")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserHistoryForward"))); InSection.AddEntry( FToolMenuEntry::InitWidget( "HistoryForwardButton", HistoryForwardButton, FText::GetEmpty() )); } } }))
287   Объявляет — FToolMenuSection& PathSection = ToolBar->FindOrAddSection("Path", {}, FToolMenuInsert("History", EToolMenuInsertType::After));
288   Записывает в PathSection.ResizeParams.Wrapping.Allow значение true
289   Записывает в PathSection.ResizeParams.Wrapping.Mode значение UE::Slate::PrioritizedWrapBox::EWrapMode::Parent
290   Записывает в PathSection.ResizeParams.Wrapping.Priority значение 5
292   Вызывает PathSection.AddDynamicEntry( "Path", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { if (!UE::Editor::ContentBrowser::IsNewStyleEnabled()) { return; } if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); // Should have been initialized in SContentBrowser::CreateAssetView if (!ensure(ContentBrowser->LegacyContentSourceWidgets->NavigationBar.IsValid())) { return; } FToolMenuEntry& PathBoxEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "PathBox", ContentBrowser->LegacyContentSourceWidgets->NavigationBar.ToSharedRef(), FText::GetEmpty())); PathBoxEntry.WidgetData.StyleParams.SizeRule = FSizeParam::SizeRule_StretchContent; PathBoxEntry.WidgetData.StyleParams.FillSize = 1.0f; PathBoxEntry.WidgetData.StyleParams.DesiredHeightOverride = 24.0f; // Match the height of the other widgets } } }))
328   Объявляет — FToolMenuSection& FilterSection = ToolBar->FindOrAddSection("Filter", {}, FToolMenuInsert("Path", EToolMenuInsertType::After));
329   Записывает в FilterSection.ResizeParams.Wrapping.Allow значение true
330   Записывает в FilterSection.ResizeParams.Wrapping.ForceNewLine значение true
331   Записывает в FilterSection.ResizeParams.Wrapping.Priority значение 10
333   Вызывает FilterSection.AddDynamicEntry( "Filter", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); if (!ContentBrowser->FilterComboButton.IsValid()) { return; } FToolMenuEntry& FilterEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "Filter", SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ContentBrowser->FilterComboButton.ToSharedRef() ], LOCTEXT("Filter", "Filter") )); FilterEntry.WidgetData.StyleParams.HorizontalAlignment = HAlign_Left; FilterEntry.WidgetData.StyleParams.SizeRule = FSizeParam::ESizeRule::SizeRule_Auto; // ... no label when in the toolbar FilterEntry.ToolBarData.LabelOverride = FText::GetEmpty(); } } }))
370   Объявляет — FToolMenuSection& SearchSection = ToolBar->FindOrAddSection("Search", {}, FToolMenuInsert("Filter", EToolMenuInsertType::After));
371   Записывает в SearchSection.ResizeParams.Wrapping.Allow значение true
372   Записывает в SearchSection.ResizeParams.Wrapping.Mode значение UE::Slate::PrioritizedWrapBox::EWrapMode::Parent
373   Записывает в SearchSection.ResizeParams.Wrapping.Priority значение 10
375   Вызывает SearchSection.AddDynamicEntry( "Search", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { constexpr float SearchBoxMinWidth = 180.0f; constexpr float SearchBoxMaxWidth = 640.0f; if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); // Should have been initialized in SContentBrowser::CreateAssetView if (!ensure(ContentBrowser->LegacyContentSourceWidgets->SearchBoxPtr.IsValid())) { return; } FToolMenuEntry& SearchBoxEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "SearchBox", ContentBrowser->LegacyContentSourceWidgets->SearchBoxPtr.ToSharedRef(), FText::GetEmpty())); ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher->SetSizeRange(FInt16Range(static_cast<int16>(FMath::FloorToInt(SearchBoxMaxWidth)))); SearchBoxEntry.WidgetData.StyleParams.SizeRule = FSizeParam::SizeRule_StretchContent; SearchBoxEntry.WidgetData.StyleParams.FillSize = 1.0f; SearchBoxEntry.WidgetData.StyleParams.MinimumSize = SearchBoxMinWidth; SearchBoxEntry.WidgetData.StyleParams.MaximumSize = TAttribute<float>::Create( TAttribute<float>::FGetter::CreateSPLambda( ContentBrowser, [SizeSwitcher = ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher.ToWeakPtr()]() -> float { if (SizeSwitcher.IsValid()) { return SizeSwitcher.Pin()->GetDesiredSizeOverride(); } return 0.0f; })); SearchBoxEntry.WidgetData.StyleParams.DesiredWidthOverride = TAttribute<FOptionalSize>::Create( TAttribute<FOptionalSize>::FGetter::CreateSPLambda( ContentBrowser, [SizeSwitcher = ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher.ToWeakPtr()]() -> FOptionalSize { if (SizeSwitcher.IsValid()) { return FOptionalSize(SizeSwitcher.Pin()->GetDesiredSizeOverride()); } return FOptionalSize(); })); } } }))
436   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
439     Объявляет — FToolMenuSection& FiltersSection = ToolBar->FindOrAddSection("Filters", {}, FToolMenuInsert("Sort", EToolMenuInsertType::After));
440     Записывает в FiltersSection.ResizeParams.Wrapping.Allow значение true
441     Записывает в FiltersSection.ResizeParams.Wrapping.Priority значение 20
442     Записывает в FiltersSection.ResizeParams.Wrapping.Mode значение UE::Slate::PrioritizedWrapBox::EWrapMode::Parent
443     Записывает в FiltersSection.ResizeParams.Wrapping.VerticalOverflowBehavior значение UE::Slate::PrioritizedWrapBox::EVerticalOverflowBehavior::ExpandProportional
445     Вызывает FiltersSection.AddDynamicEntry( "Filters", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); // Should have been initialized in SContentBrowser::CreateAssetView if (!ensure(ContentBrowser->LegacyContentSourceWidgets->FilterListPtr.IsValid())) { return; } FToolMenuEntry& FilterListEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "FilterList", SNew(SBox) .Padding(FMargin(-3)) [ ContentBrowser->LegacyContentSourceWidgets->FilterListPtr.ToSharedRef() ], FText::GetEmpty())); const TAttribute<EVisibility> FilterListVisibility = TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateSPLambda( ContentBrowser, [WeakContentBrowser = ContentBrowser.ToWeakPtr()]() -> EVisibility { if (WeakContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> StrongContentBrowser = WeakContentBrowser.Pin().ToSharedRef(); const bool bIsHorizontal = StrongContentBrowser->GetFilterLayout() == EFilterBarLayout::Horizontal; const bool bHasAnyFilters = StrongContentBrowser->LegacyContentSourceWidgets && StrongContentBrowser->LegacyContentSourceWidgets->FilterListPtr.IsValid() && StrongContentBrowser->LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters(); return bIsHorizontal && bHasAnyFilters ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; })); FilterListEntry.Visibility = FilterListVisibility; FilterListEntry.WidgetData.StyleParams.SizeRule = FSizeParam::SizeRule_StretchContent; FilterListEntry.WidgetData.StyleParams.FillSizeMin = 0.1f; FilterListEntry.WidgetData.StyleParams.FillSize = 1.0f; } } }))
503   Объявляет — FToolMenuSection& SettingsSection = ToolBar->FindOrAddSection("Settings", { }, FToolMenuInsert("Search", EToolMenuInsertType::After));
504   Записывает в SettingsSection.Alignment значение EToolMenuSectionAlign::Last
506   Вызывает SettingsSection.AddDynamicEntry( "Settings", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>()) { if (Context->ContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef(); const TSharedRef<SWidget> LockToggleButton = SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .Icon(ContentBrowser, &SContentBrowser::GetLockIconBrush) .IconColorAndOpacity(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests.")) .OnClicked(ContentBrowser, &SContentBrowser::ToggleLockClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserLock"))); FToolMenuEntry& LockEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "Lock", LockToggleButton, FText::GetEmpty() )); } } }))
```

<a id="sym-1016560"></a>

## __anon40aac1620802::__anon40aac1620902

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 131 · function

```
__anon40aac1620802::__anon40aac1620902(FToolMenuSection& InSection)
```

Лямбда AST · строки 131–160

```
130 Захват лямбды — []
132 Если (UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
134   Если (Context->ContentBrowser.IsValid())
136     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
138     Объявляет — const TSharedRef<SPositiveActionButton> NewButton = SNew(SPositiveActionButton) .OnGetMenuContent_Lambda([Context] { return Context->ContentBrowser.Pin()->MakeAddNewContextMenu(EContentBrowserDataMenuContext_AddNewMenuDomain::Toolbar, Context); }) .ToolTipText(ContentBrowser, &SContentBrowser::GetAddNewToolTipText) .IsEnabled(ContentBrowser, &SContentBrowser::IsAddNewEnabled) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserNewAsset"))) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddAssetButton", "Add"));
150     Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "NewButton", NewButton, FText::GetEmpty(), true, false ))
```

<a id="sym-1016561"></a>

## __anon40aac1620802::__anon40aac1620902::__anon40aac1620a02

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 141 · function

```
__anon40aac1620802::__anon40aac1620902::__anon40aac1620a02
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [Context]
142 Возвращает Context->ContentBrowser.Pin()->MakeAddNewContextMenu(EContentBrowserDataMenuContext_AddNewMenuDomain::Toolbar, Context)
```

<a id="sym-1016562"></a>

## __anon40aac1620802::__anon40aac1620b02

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 167 · function

```
__anon40aac1620802::__anon40aac1620b02(FToolMenuSection& InSection)
```

Лямбда AST · строки 167–230

```
166 Захват лямбды — []
168 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
170   Если (Context->ContentBrowser.IsValid())
172     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
174     Объявляет — TSharedPtr<SWidget> SaveButton = nullptr;
175     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
177       Записывает в SaveButton значение SNew(SActionButton) .ToolTipText(LOCTEXT("SaveDirtyPackagesTooltip", "Save all modified assets.")) .OnClicked(ContentBrowser, &SContentBrowser::OnSaveClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserSaveDirtyPackages"))) .Icon(FAppStyle::Get().GetBrush("MainFrame.SaveAll")) .Text(LOCTEXT("SaveAll", "Save All"))
185     Иначе
187       Записывает в SaveButton значение SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SaveDirtyPackagesTooltip", "Save all modified assets.")) .ContentPadding(2.f) .OnClicked(ContentBrowser, &SContentBrowser::OnSaveClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserSaveDirtyPackages"))) [ SNew(SHorizontalBox) // Save All Icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("MainFrame.SaveAll")) .ColorAndOpacity(FSlateColor::UseForeground()) ] // Save All Text + SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("SaveAll", "Save All")) ] ]
220     Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "SaveButton", SaveButton.ToSharedRef(), FText::GetEmpty(), true, false ))
```

<a id="sym-1016563"></a>

## __anon40aac1620802::__anon40aac1620c02

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 240 · function

```
__anon40aac1620802::__anon40aac1620c02(FToolMenuSection& InSection)
```

Лямбда AST · строки 240–285

```
239 Захват лямбды — []
241 Если (!UE::Editor::ContentBrowser::IsNewStyleEnabled())
243   Завершает вызов без значения
246 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
248   Если (Context->ContentBrowser.IsValid())
250     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
252     Объявляет — const TSharedRef<SActionButton> HistoryBackButton = SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .ToolTipText(ContentBrowser, &SContentBrowser::GetHistoryBackTooltip) .IsEnabled(ContentBrowser, &SContentBrowser::IsBackEnabled) .OnClicked(ContentBrowser, &SContentBrowser::BackClicked) .Icon(FAppStyle::Get().GetBrush("Icons.CircleArrowLeft")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserHistoryBack")));
261     Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "HistoryBackButton", HistoryBackButton, FText::GetEmpty() ))
268     Объявляет — const TSharedRef<SActionButton> HistoryForwardButton = SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .ToolTipText(ContentBrowser, &SContentBrowser::GetHistoryForwardTooltip) .IsEnabled(ContentBrowser, &SContentBrowser::IsForwardEnabled) .OnClicked(ContentBrowser, &SContentBrowser::ForwardClicked) .Icon(FAppStyle::Get().GetBrush("Icons.CircleArrowRight")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserHistoryForward")));
277     Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "HistoryForwardButton", HistoryForwardButton, FText::GetEmpty() ))
```

<a id="sym-1016564"></a>

## __anon40aac1620802::__anon40aac1620d02

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 296 · function

```
__anon40aac1620802::__anon40aac1620d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 296–326

```
295 Захват лямбды — []
297 Если (!UE::Editor::ContentBrowser::IsNewStyleEnabled())
299   Завершает вызов без значения
302 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
304   Если (Context->ContentBrowser.IsValid())
306     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
309     Если (!ensure(ContentBrowser->LegacyContentSourceWidgets->NavigationBar.IsValid()))
311       Завершает вызов без значения
314     Объявляет — FToolMenuEntry& PathBoxEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "PathBox", ContentBrowser->LegacyContentSourceWidgets->NavigationBar.ToSharedRef(), FText::GetEmpty()));
321     Записывает в PathBoxEntry.WidgetData.StyleParams.SizeRule значение FSizeParam::SizeRule_StretchContent
322     Записывает в PathBoxEntry.WidgetData.StyleParams.FillSize значение 1.0f
323     Записывает в PathBoxEntry.WidgetData.StyleParams.DesiredHeightOverride значение 24.0f
```

<a id="sym-1016565"></a>

## __anon40aac1620802::__anon40aac1620e02

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 337 · function

```
__anon40aac1620802::__anon40aac1620e02(FToolMenuSection& InSection)
```

Лямбда AST · строки 337–368

```
336 Захват лямбды — []
338 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
340   Если (Context->ContentBrowser.IsValid())
342     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
344     Если (!ContentBrowser->FilterComboButton.IsValid())
346       Завершает вызов без значения
349     Объявляет — FToolMenuEntry& FilterEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "Filter", SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ContentBrowser->FilterComboButton.ToSharedRef() ], LOCTEXT("Filter", "Filter") ));
361     Записывает в FilterEntry.WidgetData.StyleParams.HorizontalAlignment значение HAlign_Left
362     Записывает в FilterEntry.WidgetData.StyleParams.SizeRule значение FSizeParam::ESizeRule::SizeRule_Auto
365     Записывает в FilterEntry.ToolBarData.LabelOverride значение FText::GetEmpty()
```

<a id="sym-1016566"></a>

## __anon40aac1620802::__anon40aac1620f02

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 379 · function

```
__anon40aac1620802::__anon40aac1620f02(FToolMenuSection& InSection)
```

Лямбда AST · строки 379–434

```
378 Захват лямбды — []
380 Объявляет — constexpr float SearchBoxMinWidth = 180.0f;
381 Объявляет — constexpr float SearchBoxMaxWidth = 640.0f;
383 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
385   Если (Context->ContentBrowser.IsValid())
387     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
390     Если (!ensure(ContentBrowser->LegacyContentSourceWidgets->SearchBoxPtr.IsValid()))
392       Завершает вызов без значения
395     Объявляет — FToolMenuEntry& SearchBoxEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "SearchBox", ContentBrowser->LegacyContentSourceWidgets->SearchBoxPtr.ToSharedRef(), FText::GetEmpty()));
402     Вызывает ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher->SetSizeRange(FInt16Range(static_cast<int16>(FMath::FloorToInt(SearchBoxMaxWidth))))
404     Записывает в SearchBoxEntry.WidgetData.StyleParams.SizeRule значение FSizeParam::SizeRule_StretchContent
405     Записывает в SearchBoxEntry.WidgetData.StyleParams.FillSize значение 1.0f
406     Записывает в SearchBoxEntry.WidgetData.StyleParams.MinimumSize значение SearchBoxMinWidth
407     Записывает в SearchBoxEntry.WidgetData.StyleParams.MaximumSize значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateSPLambda( ContentBrowser, [SizeSwitcher = ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher.ToWeakPtr()]() -> float { if (SizeSwitcher.IsValid()) { return SizeSwitcher.Pin()->GetDesiredSizeOverride(); } return 0.0f; }))
420     Записывает в SearchBoxEntry.WidgetData.StyleParams.DesiredWidthOverride значение TAttribute<FOptionalSize>::Create( TAttribute<FOptionalSize>::FGetter::CreateSPLambda( ContentBrowser, [SizeSwitcher = ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher.ToWeakPtr()]() -> FOptionalSize { if (SizeSwitcher.IsValid()) { return FOptionalSize(SizeSwitcher.Pin()->GetDesiredSizeOverride()); } return FOptionalSize(); }))
```

<a id="sym-1016567"></a>

## __anon40aac1620802::__anon40aac1620f02::__anon40aac1621002

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 411 · function

```
float __anon40aac1620802::__anon40aac1620f02::__anon40aac1621002()
```

Лямбда AST · строки 411–418

```
410 Захват лямбды — [SizeSwitcher = ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher.ToWeakPtr()]
412 Если (SizeSwitcher.IsValid())
414   Возвращает SizeSwitcher.Pin()->GetDesiredSizeOverride()
417 Возвращает 0.0f
```

<a id="sym-1016568"></a>

## __anon40aac1620802::__anon40aac1620f02::__anon40aac1621102

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 424 · function

```
FOptionalSize __anon40aac1620802::__anon40aac1620f02::__anon40aac1621102()
```

Лямбда AST · строки 424–431

```
423 Захват лямбды — [SizeSwitcher = ContentBrowser->LegacyContentSourceWidgets->SearchBoxSizeSwitcher.ToWeakPtr()]
425 Если (SizeSwitcher.IsValid())
427   Возвращает FOptionalSize(SizeSwitcher.Pin()->GetDesiredSizeOverride())
430 Возвращает FOptionalSize()
```

<a id="sym-1016569"></a>

## __anon40aac1620802::__anon40aac1621202

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 449 · function

```
__anon40aac1620802::__anon40aac1621202(FToolMenuSection& InSection)
```

Лямбда AST · строки 449–500

```
448 Захват лямбды — []
450 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
452   Если (Context->ContentBrowser.IsValid())
454     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
457     Если (!ensure(ContentBrowser->LegacyContentSourceWidgets->FilterListPtr.IsValid()))
459       Завершает вызов без значения
462     Объявляет — FToolMenuEntry& FilterListEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "FilterList", SNew(SBox) .Padding(FMargin(-3)) [ ContentBrowser->LegacyContentSourceWidgets->FilterListPtr.ToSharedRef() ], FText::GetEmpty()));
473     Объявляет — const TAttribute<EVisibility> FilterListVisibility = TAttribute<EVisibility>::Create( TAttribute<EVisibility>::FGetter::CreateSPLambda( ContentBrowser, [WeakContentBrowser = ContentBrowser.ToWeakPtr()]() -> EVisibility { if (WeakContentBrowser.IsValid()) { const TSharedRef<SContentBrowser> StrongContentBrowser = WeakContentBrowser.Pin().ToSharedRef(); const bool bIsHorizontal = StrongContentBrowser->GetFilterLayout() == EFilterBarLayout::Horizontal; const bool bHasAnyFilters = StrongContentBrowser->LegacyContentSourceWidgets && StrongContentBrowser->LegacyContentSourceWidgets->FilterListPtr.IsValid() && StrongContentBrowser->LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters(); return bIsHorizontal && bHasAnyFilters ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }));
494     Записывает в FilterListEntry.Visibility значение FilterListVisibility
495     Записывает в FilterListEntry.WidgetData.StyleParams.SizeRule значение FSizeParam::SizeRule_StretchContent
496     Записывает в FilterListEntry.WidgetData.StyleParams.FillSizeMin значение 0.1f
497     Записывает в FilterListEntry.WidgetData.StyleParams.FillSize значение 1.0f
```

<a id="sym-1016570"></a>

## __anon40aac1620802::__anon40aac1621202::__anon40aac1621302

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 477 · function

```
EVisibility __anon40aac1620802::__anon40aac1621202::__anon40aac1621302()
```

Лямбда AST · строки 477–492

```
476 Захват лямбды — [WeakContentBrowser = ContentBrowser.ToWeakPtr()]
478 Если (WeakContentBrowser.IsValid())
480   Объявляет — const TSharedRef<SContentBrowser> StrongContentBrowser = WeakContentBrowser.Pin().ToSharedRef();
481   Объявляет — const bool bIsHorizontal = StrongContentBrowser->GetFilterLayout() == EFilterBarLayout::Horizontal;
482   Объявляет — const bool bHasAnyFilters = StrongContentBrowser->LegacyContentSourceWidgets && StrongContentBrowser->LegacyContentSourceWidgets->FilterListPtr.IsValid() && StrongContentBrowser->LegacyContentSourceWidgets->FilterListPtr->HasAnyFilters();
486   Возвращает bIsHorizontal && bHasAnyFilters ? EVisibility::Visible : EVisibility::Collapsed
491 Возвращает EVisibility::Collapsed
```

<a id="sym-1016571"></a>

## __anon40aac1620802::__anon40aac1621402

Source/Editor/ContentBrowser/Private/Menus/ContentBrowserMenus.cpp, строка 509 · function

```
__anon40aac1620802::__anon40aac1621402(FToolMenuSection& InSection)
```

Лямбда AST · строки 509–533

```
508 Захват лямбды — []
510 Если (const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>())
512   Если (Context->ContentBrowser.IsValid())
514     Объявляет — const TSharedRef<SContentBrowser> ContentBrowser = Context->ContentBrowser.Pin().ToSharedRef();
516     Объявляет — const TSharedRef<SWidget> LockToggleButton = SNew(SActionButton) .ActionButtonType(EActionButtonType::Simple) .Icon(ContentBrowser, &SContentBrowser::GetLockIconBrush) .IconColorAndOpacity(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("LockToggleTooltip", "Toggle lock. If locked, this browser will ignore Find in Content Browser requests.")) .OnClicked(ContentBrowser, &SContentBrowser::ToggleLockClicked) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserLock")));
525     Объявляет — FToolMenuEntry& LockEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "Lock", LockToggleButton, FText::GetEmpty() ));
```

<a id="sym-1016572"></a>

## FNewAssetOrClassContextMenu::MakeContextMenu

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.cpp, строка 23 · function

```
void FNewAssetOrClassContextMenu::MakeContextMenu(UToolMenu * Menu,const TArray<FName> & InSelectedPaths,const FOnNewFolderRequested & InOnNewFolderRequested,const FOnGetContentRequested & InOnGetContentRequested)
```

AST · строки 23–130

```
30 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
32 Объявляет — const FName FirstSelectedPath = (InSelectedPaths.Num() > 0) ? InSelectedPaths[0] : FName();
33 Объявляет — const bool bIsValidNewFolderPath = ContentBrowserData->CanCreateFolder(FirstSelectedPath, nullptr);
34 Объявляет — const bool bHasSinglePathSelected = InSelectedPaths.Num() == 1;
36 Объявляет — auto CanExecuteFolderActions = [bHasSinglePathSelected, bIsValidNewFolderPath]() -> bool { // We can execute folder actions when we only have a single path selected, and that path is a valid path for creating a folder return bHasSinglePathSelected && bIsValidNewFolderPath; };
42 Объявляет — const FCanExecuteAction CanExecuteFolderActionsDelegate = FCanExecuteAction::CreateLambda(CanExecuteFolderActions);
46 Объявляет — const FText GetContentSectionLabel = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? LOCTEXT("GetContentMenuHeading_NewStyle", "Get") : LOCTEXT("GetContentMenuHeading", "Get Content");
51 Объявляет — FToolMenuSection& GetContentSection = Menu->AddSection("ContentBrowserGetContent", GetContentSectionLabel);
52 Объявляет — UContentBrowserDataMenuContext_AddNewMenu* AddNewMenuContext = Menu->FindContext<UContentBrowserDataMenuContext_AddNewMenu>();
54 Если ( InOnGetContentRequested.IsBound() )
56   Если (AddNewMenuContext && AddNewMenuContext->bCanBeModified && AddNewMenuContext->bContainsValidPackagePath)
58     Вызывает GetContentSection.AddMenuEntry( "GetContent", LOCTEXT( "GetContentText", "Add Feature or Content Pack..." ), LOCTEXT( "GetContentTooltip", "Add features and content packs to the project." ), FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.AddContent" ), FUIAction( FExecuteAction::CreateStatic( &FNewAssetOrClassContextMenu::ExecuteGetContent, InOnGetContentRequested ) ) )
69 Если (bHasSinglePathSelected && !bIsValidNewFolderPath)
71   Завершает вызов без значения
74 Объявляет — bool bDisplayFolders = GetDefault<UContentBrowserSettings>()->DisplayFolders;
76 Если (AddNewMenuContext && AddNewMenuContext->OwningInstanceConfig)
78   Записывает в bDisplayFolders значение AddNewMenuContext->OwningInstanceConfig->bShowFolders
82 Если (InOnNewFolderRequested.IsBound() && bDisplayFolders)
85   Объявляет — FToolMenuSection* Section = nullptr;
86   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
88     Записывает в Section значение &Menu->FindOrAddSection("ContentBrowserNewAsset")
90   Иначе
92     Записывает в Section значение &Menu->AddSection("ContentBrowserNewFolder", LOCTEXT("FolderMenuHeading", "Folder") )
95   Вызывает check(Section)
97   Объявляет — FText NewFolderToolTip;
98   Если (bHasSinglePathSelected)
100     Если (bIsValidNewFolderPath)
102       Записывает в NewFolderToolTip значение FText::Format( LOCTEXT("NewFolderTooltip_CreateIn", "Create a new folder in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(FirstSelectedPath, EContentBrowserItemTypeFilter::IncludeFolders))
106     Иначе
108       Записывает в NewFolderToolTip значение FText::Format( LOCTEXT("NewFolderTooltip_InvalidPath", "Cannot create new folders in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(FirstSelectedPath, EContentBrowserItemTypeFilter::IncludeFolders))
113   Иначе
115     Записывает в NewFolderToolTip значение LOCTEXT("NewFolderTooltip_InvalidNumberOfPaths", "Can only create folders when there is a single path selected.")
118   Вызывает Section->AddMenuEntry( "NewFolder", LOCTEXT("NewFolderLabel", "New Folder"), NewFolderToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.NewFolderIcon"), FUIAction( FExecuteAction::CreateStatic(&FNewAssetOrClassContextMenu::ExecuteNewFolder, FirstSelectedPath, InOnNewFolderRequested), CanExecuteFolderActionsDelegate ) )
```

<a id="sym-1016573"></a>

## FNewAssetOrClassContextMenu::MakeContextMenu::__anonfd004cff0102

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.cpp, строка 37 · function

```
bool FNewAssetOrClassContextMenu::MakeContextMenu::__anonfd004cff0102()
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [bHasSinglePathSelected, bIsValidNewFolderPath]
39 Возвращает bHasSinglePathSelected && bIsValidNewFolderPath
```

<a id="sym-1016574"></a>

## FNewAssetOrClassContextMenu::ExecuteNewFolder

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.cpp, строка 132 · function

```
void FNewAssetOrClassContextMenu::ExecuteNewFolder(FName InPath,FOnNewFolderRequested InOnNewFolderRequested)
```

AST · строки 132–138

```
134 Если (ensure(!InPath.IsNone()))
136   Вызывает InOnNewFolderRequested.ExecuteIfBound(InPath.ToString())
```

<a id="sym-1016575"></a>

## FNewAssetOrClassContextMenu::ExecuteGetContent

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.cpp, строка 140 · function

```
void FNewAssetOrClassContextMenu::ExecuteGetContent(FOnGetContentRequested InOnGetContentRequested)
```

Передаёт управление InOnGetContentRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает InOnGetContentRequested.ExecuteIfBound()
```

<a id="sym-1016576"></a>

## FNewAssetOrClassContextMenu::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.h, строка 15 · prototype

```
FNewAssetOrClassContextMenu::DECLARE_DELEGATE_OneParam(FOnNewFolderRequested,const FString &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewFolderRequested,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1016577"></a>

## FNewAssetOrClassContextMenu::DECLARE_DELEGATE

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.h, строка 16 · prototype

```
FNewAssetOrClassContextMenu::DECLARE_DELEGATE(FOnGetContentRequested)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetContentRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1016578"></a>

## FNewAssetOrClassContextMenu::ExecuteNewFolder

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.h, строка 28 · prototype

```
void FNewAssetOrClassContextMenu::ExecuteNewFolder(FName InPath,FOnNewFolderRequested InOnNewFolderRequested)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016574)

Комментарий исходника

```
Create a new folder at the specified path
```

<a id="sym-1016579"></a>

## FNewAssetOrClassContextMenu::ExecuteGetContent

Source/Editor/ContentBrowser/Private/NewAssetOrClassContextMenu.h, строка 31 · prototype

```
void FNewAssetOrClassContextMenu::ExecuteGetContent(FOnGetContentRequested InOnGetContentRequested)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016575)

Комментарий исходника

```
Handle when the "Get Content" button is clicked
```

<a id="sym-1016580"></a>

## FPathContextMenu::FPathContextMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 59 · function

```
FPathContextMenu::FPathContextMenu(const TWeakPtr<SWidget> & InParentContent)
```

AST · строки 59–62

```
60 Инициализирует — : ParentContent(InParentContent)
61 Пустое тело функции.
```

<a id="sym-1016581"></a>

## FPathContextMenu::SetOnRenameFolderRequested

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 64 · function

```
void FPathContextMenu::SetOnRenameFolderRequested(const FOnRenameFolderRequested & InOnRenameFolderRequested)
```

Выполняет присваивание OnRenameFolderRequested из InOnRenameFolderRequested. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в OnRenameFolderRequested значение InOnRenameFolderRequested
```

<a id="sym-1016582"></a>

## FPathContextMenu::SetOnFolderDeleted

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 69 · function

```
void FPathContextMenu::SetOnFolderDeleted(const FOnFolderDeleted & InOnFolderDeleted)
```

Выполняет присваивание OnFolderDeleted из InOnFolderDeleted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в OnFolderDeleted значение InOnFolderDeleted
```

<a id="sym-1016583"></a>

## FPathContextMenu::SetOnFolderFavoriteToggled

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 74 · function

```
void FPathContextMenu::SetOnFolderFavoriteToggled(const FOnFolderFavoriteToggled & InOnFolderFavoriteToggled)
```

Выполняет присваивание OnFolderFavoriteToggled из InOnFolderFavoriteToggled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в OnFolderFavoriteToggled значение InOnFolderFavoriteToggled
```

<a id="sym-1016584"></a>

## FPathContextMenu::SetOnFolderFavoriteEdited

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 79 · function

```
void FPathContextMenu::SetOnFolderFavoriteEdited(const FOnFolderFavoriteEdited & InOnFolderFavoriteEdited)
```

Выполняет присваивание OnFolderFavoriteEdited из InOnFolderFavoriteEdited. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в OnFolderFavoriteEdited значение InOnFolderFavoriteEdited
```

<a id="sym-1016585"></a>

## FPathContextMenu::SetOnPrivateContentEditToggled

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 84 · function

```
void FPathContextMenu::SetOnPrivateContentEditToggled(const FOnPrivateContentEditToggled & InOnPrivateContentEditToggled)
```

Выполняет присваивание OnPrivateContentEditToggled из InOnPrivateContentEditToggled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в OnPrivateContentEditToggled значение InOnPrivateContentEditToggled
```

<a id="sym-1016586"></a>

## FPathContextMenu::GetSelectedFolders

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 89 · function

```
const TArray<FContentBrowserItem> & FPathContextMenu::GetSelectedFolders() const
```

Границы Ctags · строки 89–92

```
91 Возвращает SelectedFolders
```

<a id="sym-1016587"></a>

## FPathContextMenu::SetSelectedFolders

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 94 · function

```
void FPathContextMenu::SetSelectedFolders(const TArray<FContentBrowserItem> & InSelectedFolders)
```

Выполняет присваивание SelectedFolders из InSelectedFolders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в SelectedFolders значение InSelectedFolders
```

<a id="sym-1016588"></a>

## FPathContextMenu::MakePathViewContextMenuExtender

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 99 · function

```
TSharedRef<FExtender> FPathContextMenu::MakePathViewContextMenuExtender(const TArray<FString> & InSelectedPaths)
```

AST · строки 99–115

```
102 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
103 Объявляет — TArray<FContentBrowserMenuExtender_SelectedPaths> MenuExtenderDelegates = ContentBrowserModule.GetAllPathViewContextMenuExtenders();
105 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
106 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
108   Если (MenuExtenderDelegates[i].IsBound())
110     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute( InSelectedPaths ))
113 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
114 Возвращает MenuExtender.ToSharedRef()
```

<a id="sym-1016589"></a>

## FPathContextMenu::MakePathViewContextMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 117 · function

```
void FPathContextMenu::MakePathViewContextMenu(UToolMenu * Menu)
```

AST · строки 117–306

```
119 Объявляет — UContentBrowserFolderContext* Context = Menu->FindContext<UContentBrowserFolderContext>();
122 Если ( SelectedFolders.Num() > 0 )
126   Объявляет — FToolMenuSection& Section = Menu->AddSection("PathViewFolderOptions", LOCTEXT("PathViewOptionsMenuHeading", "Folder Options") );
129   Объявляет — FText NewAssetToolTip;
130   Если (SelectedFolders.Num() == 1)
132     Если (Context->bCanBeModified)
134       Записывает в NewAssetToolTip значение FText::Format(LOCTEXT("NewAssetTooltip_CreateIn", "Create a new item in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(SelectedFolders[0]))
137   Иначе
139     Записывает в NewAssetToolTip значение LOCTEXT("NewAssetTooltip_InvalidNumberOfPaths", "Can only create items when there is a single path selected.")
143   Если (Context->bCanBeModified)
145     Объявляет — FToolMenuEntry& NewAssetEntry = Section.AddSubMenu( "NewAsset", LOCTEXT("AddImportLabel", "Add/Import Content"), NewAssetToolTip, FNewToolMenuDelegate::CreateSP(this, &FPathContextMenu::MakeNewAssetSubMenu), FUIAction(), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import") );
156     Записывает в NewAssetEntry.SubMenuData.Style.StyleSet значение &UE::ContentBrowser::Private::FContentBrowserStyle::Get()
161   Если (!Context->bNoFolderOnDisk)
163     Вызывает Section.AddMenuEntry( "Explore", ContentBrowserUtils::GetExploreFolderText(), LOCTEXT("ExploreTooltip", "Finds this folder on disk."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent"), FUIAction( FExecuteAction::CreateSP( this, &FPathContextMenu::ExecuteExplore ) ) )
172   Если (!Context->GetSelectedPackagePaths().IsEmpty())
174     Вызывает Section.AddMenuEntry( "CopyPath", LOCTEXT("CopyFolderPath", "Copy Path"), LOCTEXT("CopyFolderTooltip", "Copy the paths of the selected folder(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FExecuteAction::CreateSP(this, &FPathContextMenu::CopySelectedFolder) )
183   Если (Context->bCanBeModified)
185     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Rename, LOCTEXT("RenameFolder", "Rename"), LOCTEXT("RenameFolderTooltip", "Rename the selected folder.") )
192   Если ( ContentBrowserUtils::HasCustomColors() )
195     Вызывает Section.AddSubMenu( "SetColor", LOCTEXT("SetColor", "Set Color"), LOCTEXT("SetColorTooltip", "Sets the color this folder should appear as."), FNewToolMenuDelegate::CreateSP( this, &FPathContextMenu::MakeSetColorSubMenu ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Color") )
204   Иначе
207     Вызывает Section.AddMenuEntry( "SetColor", LOCTEXT("SetColor", "Set Color"), LOCTEXT("SetColorTooltip", "Sets the color this folder should appear as."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Color"), FUIAction( FExecuteAction::CreateSP( this, &FPathContextMenu::ExecutePickColor ) ) )
216   Объявляет — FString SelectedFolderPath = SelectedFolders[0].GetVirtualPath().ToString();
217   Объявляет — FContentBrowserItemPath SelectedFolderItemPath(SelectedFolders[0].GetVirtualPath(), EContentBrowserPathType::Virtual);
219   Если (ContentBrowserUtils::IsFavoriteFolder(SelectedFolderItemPath))
222     Вызывает Section.AddMenuEntry( "RemoveFromFavorites", LOCTEXT("RemoveFromFavorites", "Remove From Favorites"), LOCTEXT("RemoveFromFavoritesTooltip", "Removes this folder from the favorites section."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Favorites_Disabled"), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecuteFavorite)) )
230     Если (SelectedFolders.Num() == 1)
233       Вызывает Section.AddMenuEntry( "EditFavorite", LOCTEXT("EditFavorite", "Edit Favorite Item"), LOCTEXT("EditFavoriteTooltip", "Edit and configure favorite item options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecuteEditFavorite)) )
242   Иначе
245     Вызывает Section.AddMenuEntry( "AddToFavorites", LOCTEXT("AddToFavorites", "Add To Favorites"), LOCTEXT("AddToFavoritesTooltip", "Adds this folder to the favorites section for easy access."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Star"), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecuteFavorite)) )
254   Объявляет — static const IConsoleVariable* EnablePublicAssetFeatureCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("AssetTools.EnablePublicAssetFeature"));
255   Объявляет — const bool bIsPublicAssetUIEnabled = EnablePublicAssetFeatureCVar && EnablePublicAssetFeatureCVar->GetBool();
257   Объявляет — FStringView SelectedFolderPathView(SelectedFolderPath);
258   Если (bIsPublicAssetUIEnabled && FContentBrowserSingleton::Get().IsFolderShowPrivateContentToggleable(SelectedFolderPathView))
260     Если (FContentBrowserSingleton::Get().IsShowingPrivateContent(SelectedFolderPathView))
262       Вызывает Section.AddMenuEntry( "DisallowPrivateContentEditing", LOCTEXT("DisallowPrivateContentEditing", "Disallow Private Content Editing"), LOCTEXT("DisallowPrivateContentEditingTooltip", "Hides Private Content and prevents editing the Public/Private state of content in this folder"), FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.PrivateContentEdit"), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecutePrivateContentEdit)) )
270     Иначе
272       Вызывает Section.AddMenuEntry( "AllowPrivateContentEditing", LOCTEXT("AllowPrivateContentEditing", "Allow Private Content Editing"), LOCTEXT("AllowPrivateContentEditingTooltip", "Reveals Private Content and allows editing the Public/Private state of content in this folder"), FSlateIcon(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName(), "ContentBrowser.PrivateContentEdit"), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecutePrivateContentEdit)) )
283   Если (Context->bCanBeModified)
287     Объявляет — FToolMenuSection& Section = Menu->AddSection("PathContextBulkOperations", LOCTEXT("AssetTreeBulkMenuHeading", "Bulk Operations") );
290     Вызывает Section.AddMenuEntry(FContentBrowserCommands::Get().SaveAllCurrentFolder, LOCTEXT("SaveFolder", "Save All"), LOCTEXT("SaveFolderTooltip", "Saves all modified assets in this folder.") )
296     Вызывает Section.AddMenuEntry(FContentBrowserCommands::Get().ResaveAllCurrentFolder)
299     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete, LOCTEXT("DeleteFolder", "Delete"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FPathContextMenu::GetDeleteToolTip)) )
```

<a id="sym-1016590"></a>

## FPathContextMenu::MakeNewAssetSubMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 308 · function

```
void FPathContextMenu::MakeNewAssetSubMenu(UToolMenu * Menu)
```

AST · строки 308–311

```
310 Вызывает UToolMenus::Get()->AssembleMenuHierarchy(Menu, UToolMenus::Get()->CollectHierarchy("ContentBrowser.AddNewContextMenu"))
```

<a id="sym-1016591"></a>

## FPathContextMenu::MakeSetColorSubMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 313 · function

```
void FPathContextMenu::MakeSetColorSubMenu(UToolMenu * Menu)
```

AST · строки 313–371

```
316 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
319 Вызывает Section.AddMenuEntry( "NewColor", LOCTEXT("NewColor", "New Color"), LOCTEXT("NewColorTooltip", "Changes the color this folder should appear as."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecutePickColor)) )
328 Если (SelectedHasCustomColors())
330   Вызывает Section.AddMenuEntry( "ClearColor", LOCTEXT("ClearColor", "Clear Color"), LOCTEXT("ClearColorTooltip", "Resets the color this folder appears as."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FPathContextMenu::ExecuteResetColor)) )
341 Объявляет — TArray< FLinearColor > CustomColors;
342 Если ( ContentBrowserUtils::HasCustomColors( &CustomColors ) )
345   Объявляет — FToolMenuSection& Section = Menu->AddSection("PathContextCustomColors", LOCTEXT("CustomColorsExistingColors", "Existing Colors") );
346   Цикл — for ( int32 ColorIndex = 0; ColorIndex < CustomColors.Num(); ColorIndex++ )
348     Объявляет — const FLinearColor& Color = CustomColors[ ColorIndex ];
349     Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( NAME_None, SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "Menu.Button" ) .OnClicked( this, &FPathContextMenu::OnColorClicked, Color ) [ SNew(SColorBlock) .Color( Color ) .Size( FVector2D(77,16) ) ] ], FText::GetEmpty(), /*bNoIndent=*/true ))
```

<a id="sym-1016592"></a>

## FPathContextMenu::ExecuteExplore

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 373 · function

```
void FPathContextMenu::ExecuteExplore()
```

AST · строки 373–379

```
375 Если (TSharedPtr<SWidget> PinnedParentContent = ParentContent.Pin())
377   Вызывает ContentBrowserUtils::ExploreFolders(SelectedFolders, PinnedParentContent.ToSharedRef())
```

<a id="sym-1016593"></a>

## FPathContextMenu::CanExecuteRename

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 381 · function

```
bool FPathContextMenu::CanExecuteRename() const
```

AST · строки 381–384

```
383 Возвращает SelectedFolders.Num() == 1 && SelectedFolders[0].CanRename(nullptr)
```

<a id="sym-1016594"></a>

## FPathContextMenu::ExecuteRename

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 386 · function

```
void FPathContextMenu::ExecuteRename(EContentBrowserViewContext ViewContext)
```

AST · строки 386–393

```
388 Вызывает check(SelectedFolders.Num() == 1)
389 Если (OnRenameFolderRequested.IsBound())
391   Вызывает OnRenameFolderRequested.Execute(SelectedFolders[0], ViewContext)
```

<a id="sym-1016595"></a>

## FPathContextMenu::ExecuteResetColor

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 395 · function

```
void FPathContextMenu::ExecuteResetColor()
```

Передаёт управление ResetColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает ResetColors()
```

<a id="sym-1016596"></a>

## FPathContextMenu::ExecutePickColor

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 400 · function

```
void FPathContextMenu::ExecutePickColor()
```

AST · строки 400–431

```
402 Если (SelectedFolders.Num() == 0)
404   Завершает вызов без значения
408 Объявляет — FLinearColor InitialColor = ContentBrowserUtils::GetDefaultColor();
409 Если (SelectedFolders.Num() > 0)
412   Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
414     Объявляет — const FString Path = SelectedItem.GetInvariantPath().ToString();
416     Объявляет — TOptional<FLinearColor> Color = ContentBrowserUtils::GetPathColor(Path);
417     Если (Color.IsSet())
420       Записывает в InitialColor значение Color.GetValue()
421       Выходит из ближайшего цикла или switch — break;
426 Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(InitialColor, FOnLinearColorValueChanged::CreateSP(this, &FPathContextMenu::OnLinearColorValueChanged));
427 Записывает в PickerArgs.bIsModal значение false
428 Записывает в PickerArgs.ParentWidget значение ParentContent.Pin()
430 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1016597"></a>

## FPathContextMenu::ExecuteFavorite

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 433 · function

```
void FPathContextMenu::ExecuteFavorite()
```

AST · строки 433–442

```
435 Объявляет — TArray<FString> PathsToUpdate;
436 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
438   Вызывает PathsToUpdate.Add(SelectedItem.GetVirtualPath().ToString())
441 Вызывает OnFolderFavoriteToggled.ExecuteIfBound(PathsToUpdate)
```

<a id="sym-1016598"></a>

## FPathContextMenu::ExecuteEditFavorite

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 444 · function

```
void FPathContextMenu::ExecuteEditFavorite()
```

AST · строки 444–450

```
446 Если (SelectedFolders.Num() == 1)
448   Вызывает OnFolderFavoriteEdited.ExecuteIfBound(SelectedFolders[0].GetItemPath())
```

<a id="sym-1016599"></a>

## FPathContextMenu::ExecutePrivateContentEdit

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 452 · function

```
void FPathContextMenu::ExecutePrivateContentEdit()
```

AST · строки 452–461

```
454 Объявляет — TArray<FString> PathsToUpdate;
455 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
457   Вызывает PathsToUpdate.Add(SelectedItem.GetVirtualPath().ToString())
460 Вызывает OnPrivateContentEditToggled.ExecuteIfBound(PathsToUpdate)
```

<a id="sym-1016600"></a>

## FPathContextMenu::OnLinearColorValueChanged

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 463 · function

```
void FPathContextMenu::OnLinearColorValueChanged(const FLinearColor InColor)
```

Передаёт управление OnColorClicked с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает OnColorClicked(InColor)
```

<a id="sym-1016601"></a>

## FPathContextMenu::OnColorClicked

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 468 · function

```
FReply FPathContextMenu::OnColorClicked(const FLinearColor InColor)
```

AST · строки 468–481

```
471 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
473   Объявляет — const FString Path = SelectedItem.GetInvariantPath().ToString();
474   Вызывает ContentBrowserUtils::SetPathColor(Path, InColor)
478 Вызывает FSlateApplication::Get().DismissAllMenus()
480 Возвращает FReply::Handled()
```

<a id="sym-1016602"></a>

## FPathContextMenu::ResetColors

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 483 · function

```
void FPathContextMenu::ResetColors()
```

AST · строки 483–490

```
486 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
488   Вызывает ContentBrowserUtils::SetPathColor(SelectedItem.GetInvariantPath().ToString(), TOptional<FLinearColor>())
```

<a id="sym-1016603"></a>

## FPathContextMenu::ExecuteSaveFolder

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 492 · function

```
void FPathContextMenu::ExecuteSaveFolder()
```

Передаёт управление SaveFilesWithinSelectedFolders с аргументами EContentBrowserItemSaveFlags::SaveOnlyIfDirty | EContentBrowserItemSaveFlags::SaveOnlyIfLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает SaveFilesWithinSelectedFolders(EContentBrowserItemSaveFlags::SaveOnlyIfDirty | EContentBrowserItemSaveFlags::SaveOnlyIfLoaded)
```

<a id="sym-1016604"></a>

## FPathContextMenu::ExecuteResaveFolder

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 497 · function

```
void FPathContextMenu::ExecuteResaveFolder()
```

Передаёт управление SaveFilesWithinSelectedFolders с аргументами EContentBrowserItemSaveFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает SaveFilesWithinSelectedFolders(EContentBrowserItemSaveFlags::None)
```

<a id="sym-1016605"></a>

## FPathContextMenu::CopySelectedFolder

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 502 · function

```
void FPathContextMenu::CopySelectedFolder()
```

Передаёт управление CopySelectedFoldersToClipoard без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает CopySelectedFoldersToClipoard()
```

<a id="sym-1016606"></a>

## FPathContextMenu::SaveFilesWithinSelectedFolders

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 507 · function

```
void FPathContextMenu::SaveFilesWithinSelectedFolders(EContentBrowserItemSaveFlags InSaveFlags)
```

AST · строки 507–540

```
509 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
512 Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
513 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
515   Объявляет — FContentBrowserDataFilter SubFileFilter;
516   Записывает в SubFileFilter.bRecursivePaths значение true
517   Записывает в SubFileFilter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFiles
520   Вызывает ContentBrowserData->EnumerateItemsUnderPath(SelectedItem.GetVirtualPath(), SubFileFilter, [InSaveFlags , &SourcesAndItems](FContentBrowserItemData&& InFileItem) { if (UContentBrowserDataSource* ItemDataSource = InFileItem.GetOwnerDataSource()) { if (ItemDataSource->CanSaveItem(InFileItem, InSaveFlags, nullptr)) { TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource); ItemsForSource.Add(MoveTemp(InFileItem)); } } return true; })
536 Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
538   Вызывает SourceAndItemsPair.Key->BulkSaveItems(SourceAndItemsPair.Value, InSaveFlags)
```

<a id="sym-1016607"></a>

## FPathContextMenu::SaveFilesWithinSelectedFolders::__anon0819828b0102

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 521 · function

```
FPathContextMenu::SaveFilesWithinSelectedFolders::__anon0819828b0102(FContentBrowserItemData&& InFileItem)
```

Лямбда AST · строки 521–532

```
520 Захват лямбды — [InSaveFlags , &SourcesAndItems]
522 Если (UContentBrowserDataSource* ItemDataSource = InFileItem.GetOwnerDataSource())
524   Если (ItemDataSource->CanSaveItem(InFileItem, InSaveFlags, nullptr))
526     Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
527     Вызывает ItemsForSource.Add(MoveTemp(InFileItem))
531 Возвращает true
```

<a id="sym-1016608"></a>

## FPathContextMenu::CopySelectedFoldersToClipoard

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 542 · function

```
void FPathContextMenu::CopySelectedFoldersToClipoard()
```

Передаёт управление ContentBrowserUtils::CopyFolderReferencesToClipboard с аргументами SelectedFolders. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает ContentBrowserUtils::CopyFolderReferencesToClipboard(SelectedFolders)
```

<a id="sym-1016609"></a>

## FPathContextMenu::CanExecuteDelete

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 547 · function

```
bool FPathContextMenu::CanExecuteDelete() const
```

AST · строки 547–555

```
549 Объявляет — bool bCanDelete = false;
550 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
552   Обновляет bCanDelete операцией |= с SelectedItem.CanDelete()
554 Возвращает bCanDelete
```

<a id="sym-1016610"></a>

## FPathContextMenu::GetDeleteToolTip

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 557 · function

```
FText FPathContextMenu::GetDeleteToolTip() const
```

AST · строки 557–572

```
559 Объявляет — FText ErrorMessage;
560 Объявляет — bool bCanDelete = false;
561 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
563   Обновляет bCanDelete операцией |= с SelectedItem.CanDelete(&ErrorMessage)
566 Если (!bCanDelete && !ErrorMessage.IsEmpty())
568   Возвращает ErrorMessage
571 Возвращает LOCTEXT("DeleteFolderTooltip", "Removes this folder and all assets it contains.")
```

<a id="sym-1016611"></a>

## FPathContextMenu::ExecuteDelete

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 574 · function

```
void FPathContextMenu::ExecuteDelete()
```

AST · строки 574–581

```
576 Объявляет — TSharedPtr<SWidget> ParentContentPtr = ParentContent.Pin();
577 Если (ParentContentPtr && SelectedFolders.Num() > 0)
579   Вызывает ExecuteDeleteFolderConfirmed()
```

<a id="sym-1016612"></a>

## FPathContextMenu::ExecuteDeleteFolderConfirmed

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 583 · function

```
FReply FPathContextMenu::ExecuteDeleteFolderConfirmed()
```

AST · строки 583–622

```
586 Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
587 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
589   Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = SelectedItem.GetInternalItems();
590   Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
592     Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
594       Объявляет — FText DeleteErrorMsg;
595       Если (ItemDataSource->CanDeleteItem(ItemData, &DeleteErrorMsg))
597         Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
598         Вызывает ItemsForSource.Add(ItemData)
600       Иначе
602         Вызывает AssetViewUtils::ShowErrorNotifcation(DeleteErrorMsg)
609 Объявляет — bool bDidDelete = false;
610 Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
612   Обновляет bDidDelete операцией |= с SourceAndItemsPair.Key->BulkDeleteItems(SourceAndItemsPair.Value)
615 Если (bDidDelete)
617   Вызывает ResetColors()
618   Вызывает OnFolderDeleted.ExecuteIfBound()
621 Возвращает FReply::Handled()
```

<a id="sym-1016613"></a>

## FPathContextMenu::SelectedHasCustomColors

Source/Editor/ContentBrowser/Private/PathContextMenu.cpp, строка 624 · function

```
bool FPathContextMenu::SelectedHasCustomColors() const
```

AST · строки 624–638

```
626 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolders)
628   Если (const TOptional<FLinearColor> Color = ContentBrowserUtils::GetPathColor(SelectedItem.GetInvariantPath().ToString()))
631     Если (!Color->Equals(ContentBrowserUtils::GetDefaultColor()))
633       Возвращает true
637 Возвращает false
```

<a id="sym-1016614"></a>

## FPathContextMenu::FPathContextMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 28 · prototype

```
FPathContextMenu::FPathContextMenu(const TWeakPtr<SWidget> & InParentContent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016580)

Комментарий исходника

```
Constructor
```

<a id="sym-1016615"></a>

## FPathContextMenu::DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 31 · prototype

```
FPathContextMenu::DECLARE_DELEGATE_TwoParams(FOnRenameFolderRequested,const FContentBrowserItem &,EContentBrowserViewContext)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameFolderRequested,const FContentBrowserItem &,EContentBrowserViewContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1016616"></a>

## FPathContextMenu::SetOnRenameFolderRequested

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 32 · prototype

```
void FPathContextMenu::SetOnRenameFolderRequested(const FOnRenameFolderRequested & InOnRenameFolderRequested)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016581)

<a id="sym-1016617"></a>

## FPathContextMenu::DECLARE_DELEGATE

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 35 · prototype

```
FPathContextMenu::DECLARE_DELEGATE(FOnFolderDeleted)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFolderDeleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1016618"></a>

## FPathContextMenu::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 39 · prototype

```
FPathContextMenu::DECLARE_DELEGATE_OneParam(FOnFolderFavoriteToggled,const TArray<FString> &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFolderFavoriteToggled,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1016619"></a>

## FPathContextMenu::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 43 · prototype

```
FPathContextMenu::DECLARE_DELEGATE_OneParam(FOnFolderFavoriteEdited,const FContentBrowserItemPath &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFolderFavoriteEdited,const FContentBrowserItemPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1016620"></a>

## FPathContextMenu::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 47 · prototype

```
FPathContextMenu::DECLARE_DELEGATE_OneParam(FOnPrivateContentEditToggled,const TArray<FString> &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPrivateContentEditToggled,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1016621"></a>

## FPathContextMenu::GetSelectedFolders

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 51 · prototype

```
const TArray<FContentBrowserItem> & FPathContextMenu::GetSelectedFolders() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016586)

Комментарий исходника

```
Gets the currently selected folders
```

<a id="sym-1016622"></a>

## FPathContextMenu::SetSelectedFolders

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 54 · prototype

```
void FPathContextMenu::SetSelectedFolders(const TArray<FContentBrowserItem> & InSelectedFolders)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016587)

Комментарий исходника

```
Sets the currently selected folders
```

<a id="sym-1016623"></a>

## FPathContextMenu::MakePathViewContextMenuExtender

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 57 · prototype

```
TSharedRef<FExtender> FPathContextMenu::MakePathViewContextMenuExtender(const TArray<FString> & InSelectedPaths)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016588)

Комментарий исходника

```
Makes the asset tree context menu extender
```

<a id="sym-1016624"></a>

## FPathContextMenu::MakePathViewContextMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 60 · prototype

```
void FPathContextMenu::MakePathViewContextMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016589)

Комментарий исходника

```
Makes the asset tree context menu widget
```

<a id="sym-1016625"></a>

## FPathContextMenu::MakeNewAssetSubMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 63 · prototype

```
void FPathContextMenu::MakeNewAssetSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016590)

Комментарий исходника

```
Makes the new asset submenu
```

<a id="sym-1016626"></a>

## FPathContextMenu::MakeSetColorSubMenu

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 66 · prototype

```
void FPathContextMenu::MakeSetColorSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016591)

Комментарий исходника

```
Makes the set color submenu
```

<a id="sym-1016627"></a>

## FPathContextMenu::ExecuteExplore

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 69 · prototype

```
void FPathContextMenu::ExecuteExplore()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016592)

Комментарий исходника

```
Handler for when "Explore" is selected
```

<a id="sym-1016628"></a>

## FPathContextMenu::CanExecuteRename

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 72 · prototype

```
bool FPathContextMenu::CanExecuteRename() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016593)

Комментарий исходника

```
Handler to check to see if a rename command is allowed
```

<a id="sym-1016629"></a>

## FPathContextMenu::ExecuteRename

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 75 · prototype

```
void FPathContextMenu::ExecuteRename(EContentBrowserViewContext ViewContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016594)

Комментарий исходника

```
Handler for Rename
```

<a id="sym-1016630"></a>

## FPathContextMenu::CanExecuteDelete

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 78 · prototype

```
bool FPathContextMenu::CanExecuteDelete() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016609)

Комментарий исходника

```
Handler to check to see if a delete command is allowed
```

<a id="sym-1016631"></a>

## FPathContextMenu::ExecuteDelete

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 81 · prototype

```
void FPathContextMenu::ExecuteDelete()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016611)

Комментарий исходника

```
Handler for Delete
```

<a id="sym-1016632"></a>

## FPathContextMenu::ExecuteResetColor

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 84 · prototype

```
void FPathContextMenu::ExecuteResetColor()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016595)

Комментарий исходника

```
Handler for when reset color is selected
```

<a id="sym-1016633"></a>

## FPathContextMenu::ExecutePickColor

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 87 · prototype

```
void FPathContextMenu::ExecutePickColor()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016596)

Комментарий исходника

```
Handler for when new or set color is selected
```

<a id="sym-1016634"></a>

## FPathContextMenu::ExecuteFavorite

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 90 · prototype

```
void FPathContextMenu::ExecuteFavorite()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016597)

Комментарий исходника

```
Handler for favoriting
```

<a id="sym-1016635"></a>

## FPathContextMenu::ExecuteEditFavorite

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 93 · prototype

```
void FPathContextMenu::ExecuteEditFavorite()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016598)

Комментарий исходника

```
Handler for favorite editing
```

<a id="sym-1016636"></a>

## FPathContextMenu::ExecutePrivateContentEdit

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 96 · prototype

```
void FPathContextMenu::ExecutePrivateContentEdit()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016599)

Комментарий исходника

```
Handler for enabling private content editing
```

<a id="sym-1016637"></a>

## FPathContextMenu::ExecuteSaveFolder

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 99 · prototype

```
void FPathContextMenu::ExecuteSaveFolder()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016603)

Комментарий исходника

```
Handler for when "Save" is selected
```

<a id="sym-1016638"></a>

## FPathContextMenu::ExecuteResaveFolder

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 102 · prototype

```
void FPathContextMenu::ExecuteResaveFolder()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016604)

Комментарий исходника

```
Handler for when "Resave" is selected
```

<a id="sym-1016639"></a>

## FPathContextMenu::CopySelectedFolder

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 105 · prototype

```
void FPathContextMenu::CopySelectedFolder()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016605)

Комментарий исходника

```
Handler for when "Copy AssetPath" is selected
```

<a id="sym-1016640"></a>

## FPathContextMenu::ExecuteDeleteFolderConfirmed

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 108 · prototype

```
FReply FPathContextMenu::ExecuteDeleteFolderConfirmed()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016612)

Комментарий исходника

```
Handler for when "Delete" is selected and the delete was confirmed
```

<a id="sym-1016641"></a>

## FPathContextMenu::GetParentContent

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 111 · function

```
TSharedPtr<SWidget> FPathContextMenu::GetParentContent() const
```

Возвращает результат ParentContent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает ParentContent.Pin()
```

<a id="sym-1016642"></a>

## FPathContextMenu::GetDeleteToolTip

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 115 · prototype

```
FText FPathContextMenu::GetDeleteToolTip() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016610)

Комментарий исходника

```
Get tooltip for delete
```

<a id="sym-1016643"></a>

## FPathContextMenu::SaveFilesWithinSelectedFolders

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 117 · prototype

```
void FPathContextMenu::SaveFilesWithinSelectedFolders(EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016606)

<a id="sym-1016644"></a>

## FPathContextMenu::CopySelectedFoldersToClipoard

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 119 · prototype

```
void FPathContextMenu::CopySelectedFoldersToClipoard()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016608)

<a id="sym-1016645"></a>

## FPathContextMenu::SelectedHasCustomColors

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 122 · prototype

```
bool FPathContextMenu::SelectedHasCustomColors() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016613)

Комментарий исходника

```
Checks to see if any of the selected paths use custom colors
```

<a id="sym-1016646"></a>

## FPathContextMenu::OnLinearColorValueChanged

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 125 · prototype

```
void FPathContextMenu::OnLinearColorValueChanged(const FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016600)

Комментарий исходника

```
Callback when the color picker dialog changed the color.
```

<a id="sym-1016647"></a>

## FPathContextMenu::OnColorClicked

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 128 · prototype

```
FReply FPathContextMenu::OnColorClicked(const FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016601)

Комментарий исходника

```
Callback when the color is picked from the set color submenu
```

<a id="sym-1016648"></a>

## FPathContextMenu::ResetColors

Source/Editor/ContentBrowser/Private/PathContextMenu.h, строка 131 · prototype

```
void FPathContextMenu::ResetColors()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016602)

Комментарий исходника

```
Resets the colors of the selected paths
```

<a id="sym-1016649"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 13 · function

```
FTreeItem::FTreeItem(FContentBrowserItem && InItem)
```

AST · строки 13–17

```
14 Инициализирует — : Item(MoveTemp(InItem))
16 Вызывает checkf(Item.IsFolder(), TEXT("FTreeItem must be constructed from a folder item!"))
```

<a id="sym-1016650"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 19 · function

```
FTreeItem::FTreeItem(const FContentBrowserItem & InItem)
```

AST · строки 19–23

```
20 Инициализирует — : Item(InItem)
22 Вызывает checkf(Item.IsFolder(), TEXT("FTreeItem must be constructed from a folder item!"))
```

<a id="sym-1016651"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 25 · function

```
FTreeItem::FTreeItem(FContentBrowserItemData && InItemData)
```

AST · строки 25–29

```
26 Инициализирует — : Item(MoveTemp(InItemData))
28 Вызывает checkf(Item.IsFolder(), TEXT("FTreeItem must be constructed from a folder item!"))
```

<a id="sym-1016652"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 31 · function

```
FTreeItem::FTreeItem(const FContentBrowserItemData & InItemData)
```

AST · строки 31–35

```
32 Инициализирует — : Item(InItemData)
34 Вызывает checkf(Item.IsFolder(), TEXT("FTreeItem must be constructed from a folder item!"))
```

<a id="sym-1016653"></a>

## FTreeItem::AppendItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 37 · function

```
void FTreeItem::AppendItemData(const FContentBrowserItem & InItem)
```

AST · строки 37–41

```
39 Вызывает checkf(InItem.IsFolder(), TEXT("FTreeItem can only contain folder items!"))
40 Вызывает Item.Append(InItem)
```

<a id="sym-1016654"></a>

## FTreeItem::AppendItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 43 · function

```
void FTreeItem::AppendItemData(const FContentBrowserItemData & InItemData)
```

AST · строки 43–47

```
45 Вызывает checkf(InItemData.IsFolder(), TEXT("FTreeItem can only contain folder items!"))
46 Вызывает Item.Append(InItemData)
```

<a id="sym-1016655"></a>

## FTreeItem::RemoveItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 49 · function

```
void FTreeItem::RemoveItemData(const FContentBrowserItem & InItem)
```

AST · строки 49–53

```
51 Вызывает checkf(InItem.IsFolder(), TEXT("FTreeItem can only contain folder items!"))
52 Вызывает Item.Remove(InItem)
```

<a id="sym-1016656"></a>

## FTreeItem::RemoveItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 55 · function

```
void FTreeItem::RemoveItemData(const FContentBrowserItemData & InItemData)
```

AST · строки 55–59

```
57 Вызывает checkf(InItemData.IsFolder(), TEXT("FTreeItem can only contain folder items!"))
58 Вызывает Item.Remove(InItemData)
```

<a id="sym-1016657"></a>

## FTreeItem::RemoveItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 61 · function

```
FContentBrowserItemData FTreeItem::RemoveItemData(const FContentBrowserMinimalItemData & InItemKey)
```

Возвращает результат Item.TryRemove с аргументами InItemKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Item.TryRemove(InItemKey)
```

<a id="sym-1016658"></a>

## FTreeItem::SetItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 66 · function

```
void FTreeItem::SetItemData(FContentBrowserItem InItem)
```

AST · строки 66–69

```
68 Записывает в Item значение MoveTemp(InItem)
```

<a id="sym-1016659"></a>

## FTreeItem::GetItem

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 71 · function

```
const FContentBrowserItem & FTreeItem::GetItem() const
```

Границы Ctags · строки 71–74

```
73 Возвращает Item
```

<a id="sym-1016660"></a>

## FTreeItem::SetVisible

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 76 · function

```
void FTreeItem::SetVisible(bool bInIsVisible)
```

Выполняет присваивание bIsVisible из bInIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в bIsVisible значение bInIsVisible
```

<a id="sym-1016661"></a>

## FTreeItem::SetHasVisibleDescendants

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 81 · function

```
void FTreeItem::SetHasVisibleDescendants(bool bValue)
```

Выполняет присваивание bHasVisibleDescendants из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bHasVisibleDescendants значение bValue
```

<a id="sym-1016662"></a>

## FTreeItem::GetHasVisibleDescendants

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 86 · function

```
bool FTreeItem::GetHasVisibleDescendants() const
```

AST · строки 86–89

```
88 Возвращает bHasVisibleDescendants
```

<a id="sym-1016663"></a>

## FTreeItem::IsVisible

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 91 · function

```
bool FTreeItem::IsVisible() const
```

AST · строки 91–94

```
93 Возвращает bIsVisible || bHasVisibleDescendants
```

<a id="sym-1016664"></a>

## FTreeItem::OnRenameRequested

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 96 · function

```
FSimpleMulticastDelegate & FTreeItem::OnRenameRequested()
```

Границы Ctags · строки 96–99

```
98 Возвращает RenameRequestedEvent
```

<a id="sym-1016665"></a>

## FTreeItem::IsNamingFolder

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 101 · function

```
bool FTreeItem::IsNamingFolder() const
```

AST · строки 101–104

```
103 Возвращает bNamingFolder
```

<a id="sym-1016666"></a>

## FTreeItem::SetNamingFolder

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 106 · function

```
void FTreeItem::SetNamingFolder(const bool InNamingFolder)
```

Выполняет присваивание bNamingFolder из InNamingFolder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в bNamingFolder значение InNamingFolder
```

<a id="sym-1016667"></a>

## FTreeItem::IsChildOf

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 111 · function

```
bool FTreeItem::IsChildOf(const FTreeItem & InParent)
```

AST · строки 111–125

```
113 Объявляет — TSharedPtr<FTreeItem> CurrentParent = Parent.Pin();
114 Цикл с условием — while (CurrentParent.IsValid())
116   Если (CurrentParent.Get() == &InParent)
118     Возвращает true
121   Записывает в CurrentParent значение CurrentParent->Parent.Pin()
124 Возвращает false
```

<a id="sym-1016668"></a>

## FTreeItem::AddChild

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 127 · function

```
void FTreeItem::AddChild(const TSharedRef<FTreeItem> & InChild)
```

AST · строки 127–133

```
129 Вызывает checkSlow(!AllChildren.Contains(InChild))
130 Вызывает AllChildren.Add(InChild)
131 Записывает в InChild->Parent значение AsWeak()
132 Записывает в bChildrenRequireSort значение true
```

<a id="sym-1016669"></a>

## FTreeItem::RemoveChild

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 135 · function

```
void FTreeItem::RemoveChild(const TSharedRef<FTreeItem> & InChild)
```

AST · строки 135–142

```
137 Если (InChild->Parent == AsWeak())
139   Вызывает AllChildren.Remove(InChild)
140   Записывает в InChild->Parent значение nullptr
```

<a id="sym-1016670"></a>

## FTreeItem::RemoveAllChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 144 · function

```
void FTreeItem::RemoveAllChildren()
```

Передаёт управление AllChildren.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает AllChildren.Reset()
```

<a id="sym-1016671"></a>

## FTreeItem::GetChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 149 · function

```
TConstArrayView<TSharedPtr<FTreeItem>> FTreeItem::GetChildren() const
```

AST · строки 149–152

```
151 Возвращает AllChildren
```

<a id="sym-1016672"></a>

## FTreeItem::GetChild

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 154 · function

```
TSharedPtr<FTreeItem> FTreeItem::GetChild(const FName InChildFolderName) const
```

AST · строки 154–165

```
156 Перебор — for (const TSharedPtr<FTreeItem>& Child : AllChildren)
158   Если (Child->Item.GetItemName() == InChildFolderName)
160     Возвращает Child
164 Возвращает nullptr
```

<a id="sym-1016673"></a>

## FTreeItem::GetParent

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 167 · function

```
TSharedPtr<FTreeItem> FTreeItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Parent.Pin()
```

<a id="sym-1016674"></a>

## FTreeItem::FindItemRecursive

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 172 · function

```
TSharedPtr<FTreeItem> FTreeItem::FindItemRecursive(const FName InFullPath)
```

AST · строки 172–188

```
174 Если (InFullPath == Item.GetVirtualPath())
176   Возвращает SharedThis(this)
179 Перебор — for (const TSharedPtr<FTreeItem>& Child : AllChildren)
181   Если (TSharedPtr<FTreeItem> ChildItem = Child->FindItemRecursive(InFullPath))
183     Возвращает ChildItem
187 Возвращает nullptr
```

<a id="sym-1016675"></a>

## FTreeItem::ForAllChildrenRecursive

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 190 · function

```
void FTreeItem::ForAllChildrenRecursive(TFunctionRef<void (const TSharedRef<FTreeItem> &)> Functor)
```

AST · строки 190–200

```
192 Перебор — for (const TSharedPtr<FTreeItem>& Child : AllChildren)
194   Если (Child.IsValid())
196     Вызывает Functor(Child.ToSharedRef())
197     Вызывает Child->ForAllChildrenRecursive(Functor)
```

<a id="sym-1016676"></a>

## FTreeItem::RequestSortChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 202 · function

```
void FTreeItem::RequestSortChildren()
```

Выполняет присваивание bChildrenRequireSort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в bChildrenRequireSort значение true
```

<a id="sym-1016677"></a>

## FTreeItem::GetSortedVisibleChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 207 · function

```
void FTreeItem::GetSortedVisibleChildren(TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

AST · строки 207–216

```
209 Если (bChildrenRequireSort)
211   Вызывает UE::PathView::DefaultSort(AllChildren)
212   Записывает в bChildrenRequireSort значение false
214 Вызывает OutChildren.Reset()
215 Вызывает Algo::CopyIf(AllChildren, OutChildren, UE_PROJECTION_MEMBER(FTreeItem, IsVisible))
```

<a id="sym-1016678"></a>

## FTreeItem::IsDisplayOnlyFolder

Source/Editor/ContentBrowser/Private/PathViewTypes.cpp, строка 218 · function

```
bool FTreeItem::IsDisplayOnlyFolder() const
```

AST · строки 218–221

```
220 Возвращает GetItem().IsDisplayOnlyFolder()
```

<a id="sym-1016679"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 15 · prototype

```
DECLARE_DELEGATE_TwoParams(FSortTreeItemChildrenDelegate,const FTreeItem *,TArray<TSharedPtr<FTreeItem>> &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FSortTreeItemChildrenDelegate,const FTreeItem *,TArray<TSharedPtr<FTreeItem>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1016680"></a>

## UE::PathView::DefaultSort

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 19 · prototype

```
void UE::PathView::DefaultSort(TArray<TSharedPtr<FTreeItem>> & InChildren)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017937)

<a id="sym-1016681"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 26 · prototype

```
FTreeItem::FTreeItem()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1016682"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 28 · prototype

```
FTreeItem::FTreeItem(FContentBrowserItem && InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016649)

<a id="sym-1016683"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 29 · prototype

```
FTreeItem::FTreeItem(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016650)

<a id="sym-1016684"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 31 · prototype

```
FTreeItem::FTreeItem(FContentBrowserItemData && InItemData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016651)

<a id="sym-1016685"></a>

## FTreeItem::FTreeItem

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 32 · prototype

```
FTreeItem::FTreeItem(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016652)

<a id="sym-1016686"></a>

## FTreeItem::SetItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 35 · prototype

```
void FTreeItem::SetItemData(FContentBrowserItem InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016658)

Комментарий исходника

```
Replace the current item data or pending item data with the given item data
```

<a id="sym-1016687"></a>

## FTreeItem::AppendItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 37 · prototype

```
void FTreeItem::AppendItemData(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016653)

<a id="sym-1016688"></a>

## FTreeItem::AppendItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 38 · prototype

```
void FTreeItem::AppendItemData(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016654)

<a id="sym-1016689"></a>

## FTreeItem::RemoveItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 39 · prototype

```
void FTreeItem::RemoveItemData(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016655)

<a id="sym-1016690"></a>

## FTreeItem::RemoveItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 40 · prototype

```
void FTreeItem::RemoveItemData(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016656)

<a id="sym-1016691"></a>

## FTreeItem::RemoveItemData

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 41 · prototype

```
FContentBrowserItemData FTreeItem::RemoveItemData(const FContentBrowserMinimalItemData & InItemKey)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016657)

<a id="sym-1016692"></a>

## FTreeItem::GetItem

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 44 · prototype

```
const FContentBrowserItem & FTreeItem::GetItem() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016659)

Комментарий исходника

```
Get the underlying Content Browser item
```

<a id="sym-1016693"></a>

## FTreeItem::OnRenameRequested

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 47 · prototype

```
FSimpleMulticastDelegate & FTreeItem::OnRenameRequested()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016664)

Комментарий исходника

```
Get the event fired whenever a rename is requested
```

<a id="sym-1016694"></a>

## FTreeItem::SetVisible

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 50 · prototype

```
void FTreeItem::SetVisible(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016660)

Комментарий исходника

```
Set whether the item passes current filtering and should be displayed
```

<a id="sym-1016695"></a>

## FTreeItem::SetHasVisibleDescendants

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 53 · prototype

```
void FTreeItem::SetHasVisibleDescendants(bool bValue)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016661)

Комментарий исходника

```
Set whether this item has any descendants which explicitly passed filtering
```

<a id="sym-1016696"></a>

## FTreeItem::GetHasVisibleDescendants

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 56 · prototype

```
bool FTreeItem::GetHasVisibleDescendants() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016662)

Комментарий исходника

```
Return whether this item has any descendants which explicitly passed filtering
```

<a id="sym-1016697"></a>

## FTreeItem::IsVisible

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 59 · prototype

```
bool FTreeItem::IsVisible() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016663)

Комментарий исходника

```
Returns whether the item passes current filtering and should be displayed, or whether any of its descendants did
```

<a id="sym-1016698"></a>

## FTreeItem::IsNamingFolder

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 62 · prototype

```
bool FTreeItem::IsNamingFolder() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016665)

Комментарий исходника

```
True if this folder is in the process of being named
```

<a id="sym-1016699"></a>

## FTreeItem::SetNamingFolder

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 65 · prototype

```
void FTreeItem::SetNamingFolder(const bool InNamingFolder)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016666)

Комментарий исходника

```
Set whether this folder is in the process of being named
```

<a id="sym-1016700"></a>

## FTreeItem::IsChildOf

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 68 · prototype

```
bool FTreeItem::IsChildOf(const FTreeItem & InParent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016667)

Комментарий исходника

```
Returns true if this item is a child of the specified item
```

<a id="sym-1016701"></a>

## FTreeItem::AddChild

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 71 · prototype

```
void FTreeItem::AddChild(const TSharedRef<FTreeItem> & InChild)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016668)

Комментарий исходника

```
Add a child item and link its Parent backreference.
```

<a id="sym-1016702"></a>

## FTreeItem::RemoveChild

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 74 · prototype

```
void FTreeItem::RemoveChild(const TSharedRef<FTreeItem> & InChild)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016669)

Комментарий исходника

```
Remove a child item and unlink its Parent backreference.
```

<a id="sym-1016703"></a>

## FTreeItem::RemoveAllChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 77 · prototype

```
void FTreeItem::RemoveAllChildren()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016670)

Комментарий исходника

```
Remove all children when recycling this item. They may be re-added later.
```

<a id="sym-1016704"></a>

## FTreeItem::GetChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 80 · prototype

```
TConstArrayView<TSharedPtr<FTreeItem>> FTreeItem::GetChildren() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016671)

Комментарий исходника

```
Get a view of all the direct children of this node
```

<a id="sym-1016705"></a>

## FTreeItem::GetChild

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 83 · prototype

```
TSharedPtr<FTreeItem> FTreeItem::GetChild(const FName InChildFolderName) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016672)

Комментарий исходника

```
Returns the child item by name or NULL if the child does not exist
```

<a id="sym-1016706"></a>

## FTreeItem::GetParent

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 86 · prototype

```
TSharedPtr<FTreeItem> FTreeItem::GetParent() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016673)

Комментарий исходника

```
Returns the parent item if any
```

<a id="sym-1016707"></a>

## FTreeItem::FindItemRecursive

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 89 · prototype

```
TSharedPtr<FTreeItem> FTreeItem::FindItemRecursive(const FName InFullPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016674)

Комментарий исходника

```
Finds the child who's path matches the one specified
```

<a id="sym-1016708"></a>

## FTreeItem::ForAllChildrenRecursive

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 92 · prototype

```
void FTreeItem::ForAllChildrenRecursive(TFunctionRef<void (const TSharedRef<FTreeItem> &)> Functor)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016675)

Комментарий исходника

```
Execute the given functor on all children of this item recursively
```

<a id="sym-1016709"></a>

## FTreeItem::RequestSortChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 95 · prototype

```
void FTreeItem::RequestSortChildren()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016676)

Комментарий исходника

```
Request that the children be sorted the next time someone calls SortChildrenIfNeeded
```

<a id="sym-1016710"></a>

## FTreeItem::GetSortedVisibleChildren

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 98 · prototype

```
void FTreeItem::GetSortedVisibleChildren(TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016677)

Комментарий исходника

```
Sort the children if necessary and populate the output parameter with a copy
```

<a id="sym-1016711"></a>

## FTreeItem::IsDisplayOnlyFolder

Source/Editor/ContentBrowser/Private/PathViewTypes.h, строка 101 · prototype

```
bool FTreeItem::IsDisplayOnlyFolder() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016678)

Комментарий исходника

```
Represents a folder that does not correspond to a mounted location
```

<a id="sym-1016712"></a>

## SAssetDialog::SAssetDialog

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 85 · function

```
SAssetDialog::SAssetDialog()
```

AST · строки 85–92

```
86 Инициализирует — : DialogType(EAssetDialogType::Open) , ExistingAssetPolicy(ESaveAssetDialogExistingAssetPolicy::Disallow) , bLastInputValidityCheckSuccessful(false) , bPendingFocusNextFrame(true) , bValidAssetsChosen(false)
91 Пустое тело функции.
```

<a id="sym-1016713"></a>

## SAssetDialog::~SAssetDialog

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 94 · function

```
SAssetDialog::~SAssetDialog()
```

AST · строки 94–100

```
96 Если (!bValidAssetsChosen)
98   Вызывает OnAssetDialogCancelled.ExecuteIfBound()
```

<a id="sym-1016714"></a>

## SAssetDialog::Construct

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 103 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAssetDialog::Construct(const FArguments & InArgs,const FSharedAssetDialogConfig & InConfig)
```

AST · строки 103–443

```
105 Записывает в DialogType значение InConfig.GetDialogType()
107 Записывает в AssetClassNames значение InConfig.AssetClassNames
109 Вызывает HistoryManager.SetOnApplyHistoryData(FOnApplyHistoryData::CreateSP(this, &SAssetDialog::OnApplyHistoryData))
110 Вызывает HistoryManager.SetOnUpdateHistoryData(FOnUpdateHistoryData::CreateSP(this, &SAssetDialog::OnUpdateHistoryData))
112 Записывает в RecentDirectories.MaxItems значение 30
114 Объявляет — const FString DefaultPath = InConfig.DefaultPath;
116 Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SAssetDialog::SetFocusPostConstruct ) )
118 Объявляет — FPathPickerConfig PathPickerConfig;
119 Записывает в PathPickerConfig.DefaultPath значение DefaultPath
120 Записывает в PathPickerConfig.bFocusSearchBoxWhenOpened значение false
121 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SAssetDialog::SetCurrentlySelectedPath, EContentBrowserPathType::Virtual)
122 Вызывает PathPickerConfig.SetPathsDelegates.Add(&SetPathsDelegate)
123 Записывает в PathPickerConfig.OnGetFolderContextMenu значение FOnGetFolderContextMenu::CreateSP(this, &SAssetDialog::OnGetFolderContextMenu, EAssetDialogCommandContext::PathView)
124 Записывает в PathPickerConfig.bOnPathSelectedPassesVirtualPaths значение true
126 Объявляет — FAssetPickerConfig AssetPickerConfig;
127 Вызывает AssetPickerConfig.Filter.ClassPaths.Append(AssetClassNames)
128 Записывает в AssetPickerConfig.bAllowDragging значение false
129 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
130 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAssetDialog::OnAssetSelected)
131 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SAssetDialog::OnAssetsActivated)
132 Вызывает AssetPickerConfig.SetFilterDelegates.Add(&SetFilterDelegate)
133 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
134 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("AssetDialog")
135 Записывает в AssetPickerConfig.bCanShowFolders значение true
136 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение true
137 Записывает в AssetPickerConfig.OnFolderEntered значение FOnPathSelected::CreateSP(this, &SAssetDialog::SetCurrentlySelectedPath, EContentBrowserPathType::Virtual)
138 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SAssetDialog::OnGetAssetContextMenu)
139 Записывает в AssetPickerConfig.OnGetFolderContextMenu значение FOnGetFolderContextMenu::CreateSP(this, &SAssetDialog::OnGetFolderContextMenu, EAssetDialogCommandContext::AssetView)
141 Записывает в OnPathSelected значение InConfig.OnPathSelected
144 Объявляет — FText ConfirmButtonText;
145 Объявляет — bool bIncludeNameBox = false;
146 Выбор ветви — switch (DialogType)
148   Ветка EAssetDialogType::Open
150     Объявляет — const FOpenAssetDialogConfig& OpenAssetConfig = static_cast<const FOpenAssetDialogConfig&>(InConfig);
151     Записывает в PathPickerConfig.bAllowContextMenu значение true
152     Записывает в ConfirmButtonText значение LOCTEXT("AssetDialogOpenButton", "Open")
153     Записывает в AssetPickerConfig.SelectionMode значение OpenAssetConfig.bAllowMultipleSelection ? ESelectionMode::Multi : ESelectionMode::Single
154     Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
155     Записывает в bIncludeNameBox значение false
156     Выходит из ближайшего цикла или switch — break;
159   Ветка EAssetDialogType::Save
161     Объявляет — const FSaveAssetDialogConfig& SaveAssetConfig = static_cast<const FSaveAssetDialogConfig&>(InConfig);
162     Записывает в PathPickerConfig.bAllowContextMenu значение true
163     Записывает в PathPickerConfig.bAllowReadOnlyFolders значение false
164     Записывает в ConfirmButtonText значение LOCTEXT("AssetDialogSaveButton", "Save")
165     Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
166     Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение false
167     Записывает в AssetPickerConfig.bCanShowReadOnlyFolders значение false
168     Записывает в bIncludeNameBox значение true
169     Записывает в ExistingAssetPolicy значение SaveAssetConfig.ExistingAssetPolicy
170     Вызывает SetCurrentlyEnteredAssetName(SaveAssetConfig.DefaultAssetName)
171     Выходит из ближайшего цикла или switch — break;
174   Ветка default
175     Вызывает ensureMsgf(0, TEXT("AssetDialog type %d is not supported."), DialogType)
176     Выходит из ближайшего цикла или switch — break;
179 Записывает в PathPicker значение StaticCastSharedRef<SPathPicker>(FContentBrowserSingleton::Get().CreatePathPicker(PathPickerConfig))
181 Объявляет — TArray<FString> SelectedVirtualPaths = PathPicker->GetPaths();
186 Если (SelectedVirtualPaths.Num() == 0 && !DefaultPath.IsEmpty())
188   Объявляет — const FName VirtualDefaultPath = IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(*DefaultPath);
189   Вызывает PathPicker->SetPaths({ VirtualDefaultPath.ToString() })
190   Записывает в SelectedVirtualPaths значение PathPicker->GetPaths()
193 Если (SelectedVirtualPaths.Num() == 0)
196   Объявляет — const TSharedPtr<SPathView>& PathView = PathPicker->GetPathView();
197   Объявляет — const TArray<FName> DefaultPathsToSelect = PathView->GetDefaultPathsToSelect();
198   Если (DefaultPathsToSelect.Num() > 0)
201     Вызывает PathPicker->SetPaths({ DefaultPathsToSelect[0].ToString() })
204     Записывает в SelectedVirtualPaths значение PathPicker->GetPaths()
207   Если (SelectedVirtualPaths.Num() == 0)
210     Объявляет — const TArray<FName> RootPathItemNames = PathView->GetRootPathItemNames();
211     Если (RootPathItemNames.Num() > 0)
214       Вызывает PathPicker->SetPaths({ FString(TEXT("/")) + RootPathItemNames[0].ToString() })
217       Записывает в SelectedVirtualPaths значение PathPicker->GetPaths()
223 Если (SelectedVirtualPaths.Num() > 0)
225   Записывает в AssetPickerConfig.Filter.PackagePaths значение { FName(*SelectedVirtualPaths[0]) }
228 Записывает в AssetPicker значение StaticCastSharedRef<SAssetPicker>(FContentBrowserSingleton::Get().CreateAssetPicker(AssetPickerConfig))
230 Вызывает FContentBrowserCommands::Register()
231 Вызывает BindCommands()
234 Объявляет — TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
237 Операция — MainVerticalBox->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) // History Back Button +SHorizontalBox::Slot() .Padding(10, 0, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(this, &SAssetDialog::GetBackTooltip ) .ContentPadding( FMargin(1, 0) ) .OnClicked(this, &SAssetDialog::OnBackClicked) .IsEnabled(this, &SAssetDialog::IsBackEnabled) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowLeft")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // History Forward Button + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText( this, &SAssetDialog::GetForwardTooltip ) .ContentPadding( FMargin(1, 0) ) .OnClicked(this, &SAssetDialog::OnForwardClicked) .IsEnabled(this, &SAssetDialog::IsForwardEnabled) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowRight")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.0f) .Padding(2, 0, 0, 0) [ SAssignNew(NavigationBar, SNavigationBar) .OnPathClicked(this, &SAssetDialog::SetCurrentlySelectedPath, EContentBrowserPathType::Virtual) .OnNavigateToPath(this, &SAssetDialog::OnPathTextEdited) .OnGetEditPathAsText(this, &SAssetDialog::OnGetEditPathAsText) .OnCompletePrefix(this, &SAssetDialog::OnCompletePathPrefix) .GetPathMenuContent(this, &SAssetDialog::OnGetCrumbDelimiterContent) .GetComboOptions(this, &SAssetDialog::GetRecentPaths) ] ] ]
298 Операция — MainVerticalBox->AddSlot() .FillHeight(1) .Padding(0, 0, 0, 4) [ SNew(SSplitter) +SSplitter::Slot() .Value(0.25f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ PathPicker.ToSharedRef() ] ] +SSplitter::Slot() .Value(0.75f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ AssetPicker.ToSharedRef() ] ] ]
326 Если (bIncludeNameBox)
329   Операция — MainVerticalBox->AddSlot() .AutoHeight() [ SNew(SWarningOrErrorBox) .Padding(FMargin(8.0f, 4.0f, 4.0f, 4.0f)) .IconSize(FVector2D(16,16)) .MessageStyle(EMessageStyle::Error) .Message(this, &SAssetDialog::GetNameErrorLabelText) .Visibility(this, &SAssetDialog::GetNameErrorLabelVisibility) ]
341 Объявляет — TSharedRef<SVerticalBox> LabelsBox = SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .VAlign(VAlign_Center) .Padding(0, 4, 0, 4) [ SNew(STextBlock).Text(LOCTEXT("PathBoxLabel", "Path:")) ];
350 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .VAlign(VAlign_Center) .Padding(0, 4, 0, 4) [ SAssignNew(PathText, STextBlock) .Text(this, &SAssetDialog::GetPathNameText) ];
360 Если (bIncludeNameBox)
362   Операция — LabelsBox->AddSlot() .FillHeight(1) .VAlign(VAlign_Center) .Padding(0, 4, 0, 4) [ SNew(STextBlock).Text(LOCTEXT("NameBoxLabel", "Name:")) ]
370   Операция — ContentBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0, 0, 0, 0) [ SAssignNew(NameEditableText, SEditableTextBox) .Text(this, &SAssetDialog::GetAssetNameText) .OnTextCommitted(this, &SAssetDialog::OnAssetNameTextCommited) .OnTextChanged(this, &SAssetDialog::OnAssetNameTextCommited, ETextCommit::Default) .SelectAllTextWhenFocused(true) ]
384 Объявляет — TSharedRef<SHorizontalBox> ButtonsAndNameBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.f, 0.f, 4.f, 0.f) [ LabelsBox ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Bottom) .Padding(4.f, 0.f) [ ContentBox ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4.f, 0.f) [ SNew(SPrimaryButton) .Text(ConfirmButtonText) .IsEnabled(this, &SAssetDialog::IsConfirmButtonEnabled) .OnClicked(this, &SAssetDialog::OnConfirmClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4.f, 0.f, 0.0f, 0.0f) [ SNew(SButton) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("AssetDialogCancelButton", "Cancel")) .OnClicked(this, &SAssetDialog::OnCancelClicked) ];
421 Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(16.f, 4.f, 16.f, 16.f) [ ButtonsAndNameBox ]
429 Операция — ChildSlot [ MainVerticalBox ]
435 Если (SelectedVirtualPaths.Num() > 0)
437   Вызывает SetCurrentlySelectedPath(SelectedVirtualPaths[0], EContentBrowserPathType::Virtual)
439 Иначе
441   Вызывает SetCurrentlySelectedPath(DefaultPath, EContentBrowserPathType::Internal)
```

<a id="sym-1016715"></a>

## SAssetDialog::OnKeyDown

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 446 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SAssetDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 446–472

```
448 Если ( InKeyEvent.GetKey() == EKeys::Escape )
450   Вызывает CloseDialog()
451   Возвращает FReply::Handled()
453 Иначе
455   Если (FSlateApplication::Get().HasFocusedDescendants(PathPicker->GetPathView().ToSharedRef()))
457     Если (PathViewCommands->ProcessCommandBindings(InKeyEvent))
459       Возвращает FReply::Handled()
462   Иначе
462     Если (FSlateApplication::Get().HasFocusedDescendants(AssetPicker->GetAssetView().ToSharedRef()))
464       Если (AssetViewCommands->ProcessCommandBindings(InKeyEvent))
466         Возвращает FReply::Handled()
471 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1016716"></a>

## SAssetDialog::OnMouseButtonDown

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 474 · function

```
FReply SAssetDialog::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 474–489

```
477 Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
479   Вызывает HistoryManager.GoBack()
480   Возвращает FReply::Handled()
482 Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
484   Вызывает HistoryManager.GoForward()
485   Возвращает FReply::Handled()
488 Возвращает FReply::Unhandled()
```

<a id="sym-1016717"></a>

## SAssetDialog::OnMouseButtonDoubleClick

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 491 · function

```
FReply SAssetDialog::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 491–506

```
494 Если (InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
496   Вызывает HistoryManager.GoBack()
497   Возвращает FReply::Handled()
499 Если (InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
501   Вызывает HistoryManager.GoForward()
502   Возвращает FReply::Handled()
505 Возвращает FReply::Unhandled()
```

<a id="sym-1016718"></a>

## SAssetDialog::BindCommands

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 508 · function

```
void SAssetDialog::BindCommands()
```

AST · строки 508–532

```
510 Объявляет — auto MapActions = [this](EAssetDialogCommandContext CommandContext, TSharedPtr<FUICommandList>& OutCommands) { OutCommands = MakeShared<FUICommandList>(); OutCommands->MapAction(FGenericCommands::Get().Rename, FUIAction( FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteRename, CommandContext), FCanExecuteAction::CreateSP(this, &SAssetDialog::CanExecuteRename, CommandContext) )); OutCommands->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteDelete, CommandContext), FCanExecuteAction::CreateSP(this, &SAssetDialog::CanExecuteDelete, CommandContext) )); OutCommands->MapAction(FContentBrowserCommands::Get().CreateNewFolder, FUIAction( FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteCreateNewFolder, CommandContext), FCanExecuteAction::CreateSP(this, &SAssetDialog::CanExecuteCreateNewFolder, CommandContext) )); };
530 Вызывает MapActions(EAssetDialogCommandContext::AssetView, AssetViewCommands)
531 Вызывает MapActions(EAssetDialogCommandContext::PathView, PathViewCommands)
```

<a id="sym-1016719"></a>

## SAssetDialog::BindCommands::__anon843f78070102

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 511 · function

```
SAssetDialog::BindCommands::__anon843f78070102(EAssetDialogCommandContext CommandContext, TSharedPtr<FUICommandList>& OutCommands)
```

Лямбда AST · строки 511–528

```
510 Захват лямбды — [this]
512 Записывает в OutCommands значение MakeShared<FUICommandList>()
514 Вызывает OutCommands->MapAction(FGenericCommands::Get().Rename, FUIAction( FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteRename, CommandContext), FCanExecuteAction::CreateSP(this, &SAssetDialog::CanExecuteRename, CommandContext) ))
519 Вызывает OutCommands->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteDelete, CommandContext), FCanExecuteAction::CreateSP(this, &SAssetDialog::CanExecuteDelete, CommandContext) ))
524 Вызывает OutCommands->MapAction(FContentBrowserCommands::Get().CreateNewFolder, FUIAction( FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteCreateNewFolder, CommandContext), FCanExecuteAction::CreateSP(this, &SAssetDialog::CanExecuteCreateNewFolder, CommandContext) ))
```

<a id="sym-1016720"></a>

## SAssetDialog::CanExecuteRename

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 534 · function

```
bool SAssetDialog::CanExecuteRename(EAssetDialogCommandContext CommandContext) const
```

AST · строки 534–543

```
536 Выбор ветви — switch (CommandContext)
538   Ветка EAssetDialogCommandContext::AssetView
538     Возвращает ContentBrowserUtils::CanRenameFromAssetView(AssetPicker->GetAssetView())
539   Ветка EAssetDialogCommandContext::PathView
539     Возвращает ContentBrowserUtils::CanRenameFromPathView(PathPicker->GetPathView())
542 Возвращает false
```

<a id="sym-1016721"></a>

## SAssetDialog::ExecuteRename

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 545 · function

```
void SAssetDialog::ExecuteRename(EAssetDialogCommandContext CommandContext)
```

AST · строки 545–568

```
547 Выбор ветви — switch (CommandContext)
549   Ветка EAssetDialogCommandContext::AssetView
551     Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetPicker->GetAssetView()->GetSelectedItems();
552     Если (SelectedItems.Num() == 1)
554       Вызывает AssetPicker->GetAssetView()->RenameItem(SelectedItems[0])
556     Выходит из ближайшего цикла или switch — break;
558   Ветка EAssetDialogCommandContext::PathView
560     Объявляет — const TArray<FContentBrowserItem> SelectedFolders = PathPicker->GetPathView()->GetSelectedFolderItems();
561     Если (SelectedFolders.Num() == 1)
563       Вызывает PathPicker->GetPathView()->RenameFolderItem(SelectedFolders[0])
565     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1016722"></a>

## SAssetDialog::CanExecuteDelete

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 570 · function

```
bool SAssetDialog::CanExecuteDelete(EAssetDialogCommandContext CommandContext) const
```

AST · строки 570–579

```
572 Выбор ветви — switch (CommandContext)
574   Ветка EAssetDialogCommandContext::AssetView
574     Возвращает ContentBrowserUtils::CanDeleteFromAssetView(AssetPicker->GetAssetView())
575   Ветка EAssetDialogCommandContext::PathView
575     Возвращает ContentBrowserUtils::CanDeleteFromPathView(PathPicker->GetPathView())
578 Возвращает false
```

<a id="sym-1016723"></a>

## SAssetDialog::ExecuteDelete

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 581 · function

```
void SAssetDialog::ExecuteDelete(EAssetDialogCommandContext CommandContext)
```

AST · строки 581–663

```
584 Если (GIsEditor)
586   Объявляет — UEditorEngine* Editor = GEditor;
587   Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
588   Если (PIEWorldContext)
590     Объявляет — FNotificationInfo Notification(LOCTEXT("CannotDeleteAssetInPIE", "Assets cannot be deleted while in PIE."));
591     Записывает в Notification.ExpireDuration значение 3.0f
592     Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
593     Завершает вызов без значения
597 Если (CommandContext != EAssetDialogCommandContext::PathView)
599   Объявляет — const TArray<FContentBrowserItem> SelectedFiles = AssetPicker->GetAssetView()->GetSelectedFileItems();
602   Объявляет — TMap<UContentBrowserDataSource*, TArray<FContentBrowserItemData>> SourcesAndItems;
603   Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFiles)
605     Объявляет — FContentBrowserItem::FItemDataArrayView ItemDataArray = SelectedItem.GetInternalItems();
606     Перебор — for (const FContentBrowserItemData& ItemData : ItemDataArray)
608       Если (UContentBrowserDataSource* ItemDataSource = ItemData.GetOwnerDataSource())
610         Объявляет — FText DeleteErrorMsg;
611         Если (ItemDataSource->CanDeleteItem(ItemData, &DeleteErrorMsg))
613           Объявляет — TArray<FContentBrowserItemData>& ItemsForSource = SourcesAndItems.FindOrAdd(ItemDataSource);
614           Вызывает ItemsForSource.Add(ItemData)
616         Иначе
618           Вызывает AssetViewUtils::ShowErrorNotifcation(DeleteErrorMsg)
625   Перебор — for (const auto& SourceAndItemsPair : SourcesAndItems)
627     Вызывает SourceAndItemsPair.Key->BulkDeleteItems(SourceAndItemsPair.Value)
632 Объявляет — FText FirstFolderDisplayName;
633 Объявляет — TArray<FString> SelectedFolderInternalPaths;
635 Объявляет — const TArray<FContentBrowserItem> SelectedFolderItems = (CommandContext == EAssetDialogCommandContext::PathView) ? PathPicker->GetPathView()->GetSelectedFolderItems() : AssetPicker->GetAssetView()->GetSelectedFolderItems();
639 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedFolderItems)
641   Если (SelectedItem.CanDelete())
644     Объявляет — const FName ConvertedPath = SelectedItem.GetInternalPath();
645     Если (!ConvertedPath.IsNone())
647       Если (SelectedFolderInternalPaths.Num() == 0)
649         Записывает в FirstFolderDisplayName значение SelectedItem.GetDisplayName()
652       Вызывает SelectedFolderInternalPaths.Add(ConvertedPath.ToString())
658 Если (SelectedFolderInternalPaths.Num() > 0)
660   Объявляет — const bool bResetSelection = CommandContext == EAssetDialogCommandContext::PathView;
661   Вызывает ExecuteDeleteFolderConfirmed(SelectedFolderInternalPaths, bResetSelection)
```

<a id="sym-1016724"></a>

## SAssetDialog::ExecuteDeleteFolderConfirmed

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 665 · function

```
FReply SAssetDialog::ExecuteDeleteFolderConfirmed(const TArray<FString> SelectedFolderInternalPaths,const bool bResetSelection)
```

AST · строки 665–680

```
667 Если (SelectedFolderInternalPaths.Num() > 0)
669   Если (ContentBrowserUtils::DeleteFolders(SelectedFolderInternalPaths))
671     Если (bResetSelection)
674       Вызывает SelectDefaultPaths()
679 Возвращает FReply::Handled()
```

<a id="sym-1016725"></a>

## SAssetDialog::SelectDefaultPaths

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 682 · function

```
void SAssetDialog::SelectDefaultPaths()
```

AST · строки 682–697

```
684 Объявляет — const TArray<FName> DefaultVirtualPathsToSelect = PathPicker->GetPathView()->GetDefaultPathsToSelect();
686 Объявляет — TArray<FString> DefaultSelectedPaths;
687 Вызывает DefaultSelectedPaths.Reserve(DefaultVirtualPathsToSelect.Num())
688 Перебор — for (const FName DefaultVirtualPathToSelect : DefaultVirtualPathsToSelect)
690   Вызывает DefaultSelectedPaths.Add(DefaultVirtualPathToSelect.ToString())
693 Вызывает PathPicker->GetPathView()->SetSelectedPaths(DefaultSelectedPaths)
695 Объявляет — FAssetViewContentSources DefaultContentSources(DefaultVirtualPathsToSelect);
696 Вызывает AssetPicker->GetAssetView()->SetContentSources(DefaultContentSources)
```

<a id="sym-1016726"></a>

## SAssetDialog::ExecuteExplore

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 699 · function

```
void SAssetDialog::ExecuteExplore(EAssetDialogCommandContext Widget)
```

AST · строки 699–717

```
701 Объявляет — TArray<FContentBrowserItem> SelectedItems;
702 Объявляет — TSharedPtr<SWidget> ParentContent;
703 Выбор ветви — switch (Widget)
705   Ветка EAssetDialogCommandContext::AssetView
706     Записывает в SelectedItems значение AssetPicker->GetAssetView()->GetSelectedItems()
707     Записывает в ParentContent значение AssetPicker->GetAssetView()
708     Выходит из ближайшего цикла или switch — break;
709   Ветка EAssetDialogCommandContext::PathView
710     Записывает в SelectedItems значение PathPicker->GetPathView()->GetSelectedFolderItems()
711     Записывает в ParentContent значение PathPicker->GetPathView()
712     Выходит из ближайшего цикла или switch — break;
713   Ветка default
714     Завершает вызов без значения
716 Вызывает ContentBrowserUtils::ExploreFolders(SelectedItems, ParentContent.ToSharedRef())
```

<a id="sym-1016727"></a>

## SAssetDialog::CanExecuteExplore

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 719 · function

```
bool SAssetDialog::CanExecuteExplore(EAssetDialogCommandContext Widget)
```

AST · строки 719–734

```
721 Объявляет — TArray<FContentBrowserItem> SelectedItems;
722 Выбор ветви — switch (Widget)
724   Ветка EAssetDialogCommandContext::AssetView
725     Записывает в SelectedItems значение AssetPicker->GetAssetView()->GetSelectedItems()
726     Выходит из ближайшего цикла или switch — break;
727   Ветка EAssetDialogCommandContext::PathView
728     Записывает в SelectedItems значение PathPicker->GetPathView()->GetSelectedFolderItems()
729     Выходит из ближайшего цикла или switch — break;
730   Ветка default
731     Возвращает false
733 Возвращает ContentBrowserUtils::CanExploreFolders(SelectedItems)
```

<a id="sym-1016728"></a>

## SAssetDialog::GetCreateNewFolderParent

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 736 · function

```
FContentBrowserItem SAssetDialog::GetCreateNewFolderParent(EAssetDialogCommandContext CommandContext) const
```

AST · строки 736–760

```
738 Если (CommandContext == EAssetDialogCommandContext::AssetView)
740   Объявляет — TArray<FContentBrowserItem> SelectedItems = AssetPicker->GetAssetView()->GetSelectedItems();
741   Если (!SelectedItems.IsEmpty())
743     Если (SelectedItems.Num() == 1 && SelectedItems[0].IsFolder())
745       Возвращает SelectedItems[0]
747     Возвращает {}
752 Объявляет — TArray<FContentBrowserItem> SelectedFolders = PathPicker->GetPathView()->GetSelectedFolderItems();
754 Если (SelectedFolders.Num() == 1)
756   Возвращает SelectedFolders[0]
759 Возвращает {}
```

<a id="sym-1016729"></a>

## SAssetDialog::CanExecuteCreateNewFolder

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 762 · function

```
bool SAssetDialog::CanExecuteCreateNewFolder(EAssetDialogCommandContext CommandContext) const
```

AST · строки 762–772

```
764 Объявляет — const FContentBrowserItem CreateNewFolderParent = GetCreateNewFolderParent(CommandContext);
765 Если (!CreateNewFolderParent.IsValid())
767   Возвращает false
770 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
771 Возвращает ContentBrowserData->CanCreateFolder(CreateNewFolderParent.GetVirtualPath(), nullptr)
```

<a id="sym-1016730"></a>

## SAssetDialog::ExecuteCreateNewFolder

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 774 · function

```
void SAssetDialog::ExecuteCreateNewFolder(EAssetDialogCommandContext CommandContext)
```

AST · строки 774–794

```
776 Объявляет — const FContentBrowserItem CreateNewFolderParent = GetCreateNewFolderParent(CommandContext);
777 Если (!CreateNewFolderParent.IsValid())
779   Завершает вызов без значения
782 Объявляет — FOnCreateNewFolder OnCreateNewFolder;
783 Выбор ветви — switch (CommandContext)
785   Ветка EAssetDialogCommandContext::AssetView
786     Записывает в OnCreateNewFolder значение FOnCreateNewFolder::CreateSP(AssetPicker->GetAssetView().ToSharedRef(), &SAssetView::NewFolderItemRequested)
787     Выходит из ближайшего цикла или switch — break;
788   Ветка EAssetDialogCommandContext::PathView
789     Записывает в OnCreateNewFolder значение FOnCreateNewFolder::CreateSP(PathPicker->GetPathView().ToSharedRef(), &SPathView::NewFolderItemRequested)
790     Выходит из ближайшего цикла или switch — break;
793 Вызывает PathPicker->CreateNewFolder(CreateNewFolderParent.GetVirtualPath().ToString(), OnCreateNewFolder)
```

<a id="sym-1016731"></a>

## SAssetDialog::OnGetFolderContextMenu

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 796 · function

```
TSharedPtr<SWidget> SAssetDialog::OnGetFolderContextMenu(const TArray<FString> & SelectedPaths,FContentBrowserMenuExtender_SelectedPaths InMenuExtender,FOnCreateNewFolder InOnCreateNewFolder,EAssetDialogCommandContext CommandContext)
```

AST · строки 796–819

```
798 Объявляет — TSharedPtr<const FUICommandList> Commands;
799 Выбор ветви — switch (CommandContext)
801   Ветка EAssetDialogCommandContext::AssetView
802     Записывает в Commands значение AssetViewCommands
803     Выходит из ближайшего цикла или switch — break;
804   Ветка EAssetDialogCommandContext::PathView
805     Записывает в Commands значение PathViewCommands
806     Выходит из ближайшего цикла или switch — break;
809 Объявляет — TSharedPtr<FExtender> Extender;
810 Если (InMenuExtender.IsBound())
812   Записывает в Extender значение InMenuExtender.Execute(SelectedPaths)
815 Объявляет — FMenuBuilder MenuBuilder(true /*bInShouldCloseWindowAfterMenuSelection*/, Commands, Extender);
816 Вызывает SetupContextMenuContent(CommandContext, MenuBuilder)
818 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1016732"></a>

## SAssetDialog::OnGetAssetContextMenu

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 821 · function

```
TSharedPtr<SWidget> SAssetDialog::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 821–828

```
823 Объявляет — FMenuBuilder MenuBuilder(true /*bInShouldCloseWindowAfterMenuSelection*/, AssetViewCommands);
825 Вызывает SetupContextMenuContent(EAssetDialogCommandContext::AssetView, MenuBuilder)
827 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1016733"></a>

## SAssetDialog::SetupContextMenuContent

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 830 · function

```
void SAssetDialog::SetupContextMenuContent(EAssetDialogCommandContext CommandContext,FMenuBuilder & MenuBuilder)
```

AST · строки 830–874

```
832 Объявляет — const FName ContentBrowserStyleSetName = UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetStyleSetName();
834 Объявляет — FText NewFolderToolTip;
836 Объявляет — const FContentBrowserItem CreateNewFolderParent = GetCreateNewFolderParent(CommandContext);
837 Если (CreateNewFolderParent.IsValid())
839   Если (CanExecuteCreateNewFolder(CommandContext))
841     Записывает в NewFolderToolTip значение FText::Format( LOCTEXT("NewFolderTooltip_CreateIn", "Create a new folder in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(CreateNewFolderParent))
845   Иначе
847     Записывает в NewFolderToolTip значение FText::Format( LOCTEXT("NewFolderTooltip_InvalidPath", "Cannot create new folders in {0}."), IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(CreateNewFolderParent))
852 Иначе
854   Записывает в NewFolderToolTip значение FText(LOCTEXT("NewFolderTooltip_InvalidAction", "Can only create folders when there is a single path selected."))
857 Вызывает MenuBuilder.BeginSection("AssetDialogOptions", LOCTEXT("AssetDialogMenuHeading", "Options"))
859 Вызывает MenuBuilder.AddMenuEntry(FContentBrowserCommands::Get().CreateNewFolder, NAME_None, LOCTEXT("NewFolder", "New Folder"), NewFolderToolTip, FSlateIcon(ContentBrowserStyleSetName, "ContentBrowser.NewFolderIcon"))
860 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("RenameFolder", "Rename"), LOCTEXT("RenameFolderTooltip", "Rename the selected folder."), FSlateIcon(ContentBrowserStyleSetName, "ContentBrowser.AssetActions.Rename"))
861 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("DeleteFolder", "Delete"), LOCTEXT("DeleteFolderTooltip", "Removes this folder and all assets it contains."))
863 Вызывает MenuBuilder.EndSection()
865 Если (CanExecuteExplore(CommandContext))
867   Вызывает MenuBuilder.BeginSection("AssetDialogExplore", LOCTEXT("AssetDialogExploreHeading", "Explore"))
868   Вызывает MenuBuilder.AddMenuEntry(ContentBrowserUtils::GetExploreFolderText(), LOCTEXT("ExploreTooltip", "Finds this folder on disk."), FSlateIcon(ContentBrowserStyleSetName, "SystemWideCommands.FindInContentBrowser"), FUIAction(FExecuteAction::CreateSP(this, &SAssetDialog::ExecuteExplore, CommandContext)))
872   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1016734"></a>

## SAssetDialog::SetFocusPostConstruct

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 876 · function

```
EActiveTimerReturnType SAssetDialog::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 876–880

```
878 Вызывает FocusNameBox()
879 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1016735"></a>

## SAssetDialog::SetOnAssetsChosenForOpen

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 882 · function

```
void SAssetDialog::SetOnAssetsChosenForOpen(const FOnAssetsChosenForOpen & InOnAssetsChosenForOpen)
```

Выполняет присваивание OnAssetsChosenForOpen из InOnAssetsChosenForOpen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 882–885

```
884 Записывает в OnAssetsChosenForOpen значение InOnAssetsChosenForOpen
```

<a id="sym-1016736"></a>

## SAssetDialog::SetOnObjectPathChosenForSave

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 887 · function

```
void SAssetDialog::SetOnObjectPathChosenForSave(const FOnObjectPathChosenForSave & InOnObjectPathChosenForSave)
```

Выполняет присваивание OnObjectPathChosenForSave из InOnObjectPathChosenForSave. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 887–890

```
889 Записывает в OnObjectPathChosenForSave значение InOnObjectPathChosenForSave
```

<a id="sym-1016737"></a>

## SAssetDialog::SetOnAssetDialogCancelled

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 892 · function

```
void SAssetDialog::SetOnAssetDialogCancelled(const FOnAssetDialogCancelled & InOnAssetDialogCancelled)
```

Выполняет присваивание OnAssetDialogCancelled из InOnAssetDialogCancelled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 892–895

```
894 Записывает в OnAssetDialogCancelled значение InOnAssetDialogCancelled
```

<a id="sym-1016738"></a>

## SAssetDialog::FocusNameBox

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 897 · function

```
void SAssetDialog::FocusNameBox()
```

AST · строки 897–903

```
899 Если ( NameEditableText.IsValid() )
901   Вызывает FSlateApplication::Get().SetKeyboardFocus(NameEditableText.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-1016739"></a>

## SAssetDialog::IsBackEnabled

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 905 · function

```
bool SAssetDialog::IsBackEnabled() const
```

Возвращает результат HistoryManager.CanGoBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–908

```
907 Возвращает HistoryManager.CanGoBack()
```

<a id="sym-1016740"></a>

## SAssetDialog::IsForwardEnabled

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 910 · function

```
bool SAssetDialog::IsForwardEnabled() const
```

Возвращает результат HistoryManager.CanGoForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает HistoryManager.CanGoForward()
```

<a id="sym-1016741"></a>

## SAssetDialog::GetBackTooltip

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 915 · function

```
FText SAssetDialog::GetBackTooltip() const
```

AST · строки 915–922

```
917 Если (HistoryManager.CanGoBack())
919   Возвращает FText::Format(LOCTEXT("HistoryBackTooltipFmt", "Back to {0}"), HistoryManager.GetBackDesc())
921 Возвращает FText::GetEmpty()
```

<a id="sym-1016742"></a>

## SAssetDialog::GetForwardTooltip

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 924 · function

```
FText SAssetDialog::GetForwardTooltip() const
```

AST · строки 924–931

```
926 Если (HistoryManager.CanGoForward())
928   Возвращает FText::Format(LOCTEXT("HistoryForwardTooltipFmt", "Forward to {0}"), HistoryManager.GetForwardDesc())
930 Возвращает FText::GetEmpty()
```

<a id="sym-1016743"></a>

## SAssetDialog::OnBackClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 933 · function

```
FReply SAssetDialog::OnBackClicked()
```

AST · строки 933–937

```
935 Вызывает HistoryManager.GoBack()
936 Возвращает FReply::Handled()
```

<a id="sym-1016744"></a>

## SAssetDialog::OnForwardClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 939 · function

```
FReply SAssetDialog::OnForwardClicked()
```

AST · строки 939–943

```
941 Вызывает HistoryManager.GoForward()
942 Возвращает FReply::Handled()
```

<a id="sym-1016745"></a>

## SAssetDialog::OnApplyHistoryData

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 945 · function

```
void SAssetDialog::OnApplyHistoryData(const FHistoryData & History)
```

AST · строки 945–951

```
947 Вызывает PathPicker->GetPathView()->ApplyHistoryData(History)
948 Вызывает AssetPicker->GetAssetView()->ApplyHistoryData(History)
950 Вызывает ContentBrowserUtils::UpdateNavigationBar(NavigationBar.ToSharedRef(), AssetPicker->GetAssetView().ToSharedRef(), PathPicker->GetPathView().ToSharedRef())
```

<a id="sym-1016746"></a>

## SAssetDialog::OnUpdateHistoryData

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 953 · function

```
void SAssetDialog::OnUpdateHistoryData(FHistoryData & HistoryData) const
```

AST · строки 953–975

```
955 Если (!AssetPicker)
957   Завершает вызов без значения
960 Объявляет — const FAssetViewContentSources& ContentSources = AssetPicker->GetAssetView()->GetContentSources();
961 Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetPicker->GetAssetView()->GetSelectedItems();
963 Объявляет — const FText NewSource = ContentSources.HasVirtualPaths() ? IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(ContentSources.GetVirtualPaths()[0], EContentBrowserItemTypeFilter::IncludeFolders) : (ContentSources.HasCollections() ? FText::FromName(ContentSources.GetCollections()[0].Name) : LOCTEXT("AllAssets", "All Assets"));
967 Записывает в HistoryData.HistoryDesc значение NewSource
968 Записывает в HistoryData.ContentSources значение ContentSources
970 Вызывает HistoryData.SelectionData.Reset()
971 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
973   Вызывает HistoryData.SelectionData.SelectedVirtualPaths.Add(SelectedItem.GetVirtualPath())
```

<a id="sym-1016747"></a>

## SAssetDialog::GetAssetNameText

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 977 · function

```
FText SAssetDialog::GetAssetNameText() const
```

Возвращает результат FText::FromString с аргументами CurrentlyEnteredAssetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–980

```
979 Возвращает FText::FromString(CurrentlyEnteredAssetName)
```

<a id="sym-1016748"></a>

## SAssetDialog::GetPathNameText

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 982 · function

```
FText SAssetDialog::GetPathNameText() const
```

AST · строки 982–985

```
984 Возвращает IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(GetCurrentSelectedVirtualPath(), EContentBrowserItemTypeFilter::IncludeFolders)
```

<a id="sym-1016749"></a>

## SAssetDialog::OnAssetNameTextCommited

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 987 · function

```
void SAssetDialog::OnAssetNameTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 987–995

```
989 Вызывает SetCurrentlyEnteredAssetName(InText.ToString())
991 Если ( InCommitType == ETextCommit::OnEnter )
993   Вызывает CommitObjectPathForSave()
```

<a id="sym-1016750"></a>

## SAssetDialog::GetNameErrorLabelVisibility

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 997 · function

```
EVisibility SAssetDialog::GetNameErrorLabelVisibility() const
```

AST · строки 997–1000

```
999 Возвращает GetNameErrorLabelText().IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1016751"></a>

## SAssetDialog::GetNameErrorLabelText

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1002 · function

```
FText SAssetDialog::GetNameErrorLabelText() const
```

AST · строки 1002–1010

```
1004 Если (!bLastInputValidityCheckSuccessful)
1006   Возвращает LastInputValidityErrorText
1009 Возвращает FText::GetEmpty()
```

<a id="sym-1016752"></a>

## SAssetDialog::OnGetEditPathAsText

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1012 · function

```
FText SAssetDialog::OnGetEditPathAsText(const FString & Path) const
```

AST · строки 1012–1024

```
1014 Объявляет — const FAssetViewContentSources& ContentSources = AssetPicker->GetAssetView()->GetContentSources();
1015 Если (ContentSources.HasCollections())
1017   Возвращает FText::GetEmpty()
1019 Иначе
1019   Если (ContentSources.HasVirtualPaths())
1021     Возвращает ContentBrowserUtils::GetUserFacingPathFromVirtualPath(FName(Path))
1023 Возвращает FText::GetEmpty()
```

<a id="sym-1016753"></a>

## SAssetDialog::OnPathTextEdited

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1026 · function

```
void SAssetDialog::OnPathTextEdited(const FString & NewPath)
```

AST · строки 1026–1033

```
1028 Объявляет — FContentBrowserItem Item = ContentBrowserUtils::TryGetItemFromUserProvidedPath(NewPath);
1029 Если (Item.IsValid())
1031   Вызывает SyncToItems({ Item })
```

<a id="sym-1016754"></a>

## SAssetDialog::OnCompletePathPrefix

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1035 · function

```
TArray<FNavigationBarComboOption> SAssetDialog::OnCompletePathPrefix(const FString & Prefix) const
```

AST · строки 1035–1060

```
1037 Объявляет — FStringView PrefixView = Prefix;
1040 Если (int32 Index = UE::String::FindLastChar(PrefixView, '/'); Index != INDEX_NONE)
1042   Вызывает PrefixView.LeftInline(FMath::Max(1, Index))
1046 Объявляет — TArray<FString> ChildPaths = ContentBrowserUtils::GetChildPathsFromUserProvidedPath( PrefixView, PathPicker->GetPathView()->GetContentBrowserItemCategoryFilter(), PathPicker->GetPathView()->GetContentBrowserItemAttributeFilter(), NAME_None, *PathPicker->GetPathView() );
1054 Объявляет — TArray<FNavigationBarComboOption> Results;
1055 Перебор — for (const FString& ChildPath : ChildPaths)
1057   Вызывает Results.Emplace(FText::AsCultureInvariant(ChildPath), ChildPath)
1059 Возвращает Results
```

<a id="sym-1016755"></a>

## SAssetDialog::OnGetCrumbDelimiterContent

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1062 · function

```
TSharedRef<SWidget> SAssetDialog::OnGetCrumbDelimiterContent(const FString & CrumbData) const
```

AST · строки 1062–1119

```
1064 Объявляет — TArray<FContentBrowserItem> SubItems = ContentBrowserUtils::GetChildItemsFromVirtualPath( *CrumbData, PathPicker->GetPathView()->GetContentBrowserItemCategoryFilter(), PathPicker->GetPathView()->GetContentBrowserItemAttributeFilter(), NAME_None, *PathPicker->GetPathView() );
1072 Вызывает SubItems.Sort([](const FContentBrowserItem& ItemOne, const FContentBrowserItem& ItemTwo) { return ItemOne.GetDisplayName().CompareTo(ItemTwo.GetDisplayName()) < 0; })
1077 Если (SubItems.Num() > 0)
1079   Объявляет — FMenuBuilder MenuBuilder( true, nullptr );
1081   Перебор — for (const FContentBrowserItem& SubItem : SubItems)
1083     Объявляет — FName FolderBrushName = NAME_None;
1084     Объявляет — FName FolderShadowBrushName = NAME_None;
1085     Вызывает ContentBrowserUtils::TryGetFolderBrushAndShadowNameSmall(SubItem, FolderBrushName, FolderShadowBrushName)
1087     Объявляет — FText EntryName = SubItem.GetDisplayName();
1088     Объявляет — FUIAction EntryAction = FUIAction(FExecuteAction::CreateSP(const_cast<SAssetDialog*>(this), &SAssetDialog::OnCrumbDelimiterItemClicked, SubItem.GetVirtualPath().ToString()));
1090     Если (FolderBrushName != NAME_None)
1092       Объявляет — FLinearColor FolderColor = UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(SubItem).Get(ContentBrowserUtils::GetDefaultColor());
1094       Объявляет — FMenuEntryParams Params;
1095       Записывает в Params.EntryWidget значение ContentBrowserUtils::GetFolderWidgetForNavigationBar(EntryName, FolderBrushName, FolderColor)
1096       Записывает в Params.DirectActions значение EntryAction
1097       Вызывает MenuBuilder.AddMenuEntry(Params)
1099     Иначе
1101       Вызывает MenuBuilder.AddMenuEntry( EntryName, FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), FolderBrushName), EntryAction )
1110   Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(400.0f) [ MenuBuilder.MakeWidget() ]
1118 Возвращает SNullWidget::NullWidget
```

<a id="sym-1016756"></a>

## SAssetDialog::OnGetCrumbDelimiterContent::__anon843f78070202

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1073 · function

```
SAssetDialog::OnGetCrumbDelimiterContent::__anon843f78070202(const FContentBrowserItem& ItemOne, const FContentBrowserItem& ItemTwo)
```

Лямбда AST · строки 1073–1075

```
1072 Захват лямбды — []
1074 Возвращает ItemOne.GetDisplayName().CompareTo(ItemTwo.GetDisplayName()) < 0
```

<a id="sym-1016757"></a>

## SAssetDialog::OnCrumbDelimiterItemClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1121 · function

```
void SAssetDialog::OnCrumbDelimiterItemClicked(FString ClickedPath)
```

Передаёт управление SetCurrentlySelectedPath с аргументами ClickedPath, EContentBrowserPathType::Virtual. Сам вызов записан как отдельная инструкция.

AST · строки 1121–1124

```
1123 Вызывает SetCurrentlySelectedPath(ClickedPath, EContentBrowserPathType::Virtual)
```

<a id="sym-1016758"></a>

## SAssetDialog::GetRecentPaths

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1126 · function

```
TArray<FNavigationBarComboOption> SAssetDialog::GetRecentPaths() const
```

AST · строки 1126–1140

```
1128 Объявляет — TArray<FNavigationBarComboOption> RecentPaths;
1129 Вызывает RecentPaths.Reserve(RecentDirectories.Num())
1130 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1131 Перебор — for (const FString& RecentDirectory : RecentDirectories)
1133   Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(FName(RecentDirectory), EContentBrowserItemTypeFilter::IncludeFolders);
1134   Если (Item.IsValid())
1136     Вызывает RecentPaths.Emplace(ContentBrowserData->ConvertVirtualPathToDisplay(Item), RecentDirectory)
1139 Возвращает RecentPaths
```

<a id="sym-1016759"></a>

## SAssetDialog::SetCurrentlySelectedPath

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1142 · function

```
void SAssetDialog::SetCurrentlySelectedPath(const FString & NewPath,const EContentBrowserPathType InPathType)
```

AST · строки 1142–1188

```
1144 Записывает в CurrentlySelectedPath значение NewPath
1145 Записывает в CurrentlySelectedPathType значение InPathType
1147 Объявляет — const FName NewVirtualPath = InPathType == EContentBrowserPathType::Virtual ? FName(NewPath) : IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(*NewPath);
1150 Если (PathPicker)
1152   Объявляет — TArray<FString> SelectedVirtualPaths = PathPicker->GetPaths();
1153   Если (SelectedVirtualPaths.Num() == 0 || NewVirtualPath != *SelectedVirtualPaths[0])
1155     Вызывает SetPathsDelegate.Execute({ NewVirtualPath.ToString() })
1159 Если (AssetPicker)
1163   Объявляет — const FAssetViewContentSources& Sources = AssetPicker->GetAssetView()->GetContentSources();
1164   Если (!Sources.HasVirtualPaths() || Sources.GetVirtualPaths()[0] != NewVirtualPath)
1166     Объявляет — FARFilter NewFilter;
1168     Вызывает NewFilter.ClassPaths.Append(AssetClassNames)
1169     Вызывает NewFilter.PackagePaths.Add(NewVirtualPath)
1171     Вызывает SetFilterDelegate.Execute(NewFilter)
1176 Если (NavigationBar && AssetPicker && PathPicker)
1179   Вызывает ContentBrowserUtils::UpdateNavigationBar(NavigationBar, AssetPicker->GetAssetView(), PathPicker->GetPathView())
1182 Вызывает UpdateInputValidity()
1184 Вызывает HistoryManager.AddHistoryData()
1185 Вызывает RecentDirectories.AddUnique(InPathType == EContentBrowserPathType::Virtual ? CurrentlySelectedPath : NewVirtualPath.ToString())
1187 Вызывает OnPathSelected.ExecuteIfBound(NewPath)
```

<a id="sym-1016760"></a>

## SAssetDialog::SyncToItems

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1190 · function

```
void SAssetDialog::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync)
```

AST · строки 1190–1198

```
1192 Объявляет — TArray<FContentBrowserItem> NewItemsToSync = ContentBrowserUtils::FilterOrAliasItems(ItemsToSync, *PathPicker->GetPathView());
1193 Записывает в ItemsToSync значение NewItemsToSync
1196 Вызывает PathPicker->SyncToItems(ItemsToSync, bAllowImplicitSync)
1197 Вызывает AssetPicker->SyncToItems(ItemsToSync, bAllowImplicitSync, true)
```

<a id="sym-1016761"></a>

## SAssetDialog::IsConfirmButtonEnabled

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1200 · function

```
bool SAssetDialog::IsConfirmButtonEnabled() const
```

AST · строки 1200–1212

```
1202 Выбор ветви — switch (DialogType)
1204   Ветка EAssetDialogType::Open
1205     Возвращает GetCurrentSelectionDelegate.Execute().Num() > 0
1206   Ветка EAssetDialogType::Save
1207     Возвращает bLastInputValidityCheckSuccessful
1208   Ветка default
1209     Вызывает ensureMsgf(0, TEXT("AssetDialog type %d is not supported."), DialogType)
1210     Возвращает false
```

<a id="sym-1016762"></a>

## SAssetDialog::OnConfirmClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1214 · function

```
FReply SAssetDialog::OnConfirmClicked()
```

AST · строки 1214–1238

```
1216 Выбор ветви — switch (DialogType)
1218   Ветка EAssetDialogType::Open
1220     Объявляет — TArray<FAssetData> SelectedAssets = GetCurrentSelectionDelegate.Execute();
1221     Если (SelectedAssets.Num() > 0)
1223       Вызывает ChooseAssetsForOpen(SelectedAssets)
1225     Выходит из ближайшего цикла или switch — break;
1228   Ветка EAssetDialogType::Save
1230     Вызывает CommitObjectPathForSave()
1231     Выходит из ближайшего цикла или switch — break;
1233   Ветка default
1234     Вызывает ensureMsgf(0, TEXT("AssetDialog type %d is not supported."), DialogType)
1235     Выходит из ближайшего цикла или switch — break;
1237 Возвращает FReply::Handled()
```

<a id="sym-1016763"></a>

## SAssetDialog::OnCancelClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1240 · function

```
FReply SAssetDialog::OnCancelClicked()
```

AST · строки 1240–1245

```
1242 Вызывает CloseDialog()
1244 Возвращает FReply::Handled()
```

<a id="sym-1016764"></a>

## SAssetDialog::OnAssetSelected

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1247 · function

```
void SAssetDialog::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 1247–1254

```
1249 Если ( AssetData.IsValid() )
1251   Вызывает SetCurrentlySelectedPath(AssetData.PackagePath.ToString(), EContentBrowserPathType::Internal)
1252   Вызывает SetCurrentlyEnteredAssetName(AssetData.AssetName.ToString())
```

<a id="sym-1016765"></a>

## SAssetDialog::OnAssetsActivated

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1256 · function

```
void SAssetDialog::OnAssetsActivated(const TArray<FAssetData> & SelectedAssets,EAssetTypeActivationMethod::Type ActivationType)
```

AST · строки 1256–1281

```
1258 Объявляет — const bool bCorrectActivationMethod = (ActivationType == EAssetTypeActivationMethod::DoubleClicked || ActivationType == EAssetTypeActivationMethod::Opened);
1259 Если (SelectedAssets.Num() > 0 && bCorrectActivationMethod)
1261   Выбор ветви — switch (DialogType)
1263     Ветка EAssetDialogType::Open
1264       Вызывает ChooseAssetsForOpen(SelectedAssets)
1265       Выходит из ближайшего цикла или switch — break;
1267     Ветка EAssetDialogType::Save
1269       Объявляет — const FAssetData& AssetData = SelectedAssets[0];
1270       Вызывает SetCurrentlySelectedPath(AssetData.PackagePath.ToString(), EContentBrowserPathType::Internal)
1271       Вызывает SetCurrentlyEnteredAssetName(AssetData.AssetName.ToString())
1272       Вызывает CommitObjectPathForSave()
1273       Выходит из ближайшего цикла или switch — break;
1276     Ветка default
1277       Вызывает ensureMsgf(0, TEXT("AssetDialog type %d is not supported."), DialogType)
1278       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1016766"></a>

## SAssetDialog::CloseDialog

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1283 · function

```
void SAssetDialog::CloseDialog()
```

AST · строки 1283–1291

```
1285 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1287 Если (ContainingWindow.IsValid())
1289   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-1016767"></a>

## SAssetDialog::SetCurrentlyEnteredAssetName

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1293 · function

```
void SAssetDialog::SetCurrentlyEnteredAssetName(const FString & NewName)
```

AST · строки 1293–1297

```
1295 Записывает в CurrentlyEnteredAssetName значение NewName
1296 Вызывает UpdateInputValidity()
```

<a id="sym-1016768"></a>

## SAssetDialog::UpdateInputValidity

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1299 · function

```
void SAssetDialog::UpdateInputValidity()
```

AST · строки 1299–1374

```
1301 Записывает в bLastInputValidityCheckSuccessful значение true
1303 Если ( CurrentlyEnteredAssetName.IsEmpty() )
1306   Записывает в LastInputValidityErrorText значение FText::GetEmpty()
1307   Записывает в bLastInputValidityCheckSuccessful значение false
1310 Если (bLastInputValidityCheckSuccessful)
1312   Если ( CurrentlySelectedPath.IsEmpty() )
1314     Записывает в LastInputValidityErrorText значение LOCTEXT("AssetDialog_NoPathSelected", "You must select a path.")
1315     Записывает в bLastInputValidityCheckSuccessful значение false
1317   Иначе
1317     Если (CurrentlySelectedPathType == EContentBrowserPathType::Virtual)
1319       Объявляет — FName ConvertedPath;
1320       Объявляет — const EContentBrowserPathType ConvertedType = IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(CurrentlySelectedPath, ConvertedPath);
1322       Объявляет — bool bIsMountedInternalPath = false;
1323       Если (ConvertedType == EContentBrowserPathType::Internal)
1325         Объявляет — FString CheckPath = ConvertedPath.ToString();
1326         Если (!CheckPath.EndsWith(TEXT("/")))
1328           Обновляет CheckPath операцией += с TEXT("/")
1331         Если (FPackageName::IsValidPath(CheckPath))
1333           Записывает в bIsMountedInternalPath значение true
1337       Если (!bIsMountedInternalPath)
1339         Записывает в LastInputValidityErrorText значение LOCTEXT("AssetDialog_VirtualPathSelected", "The selected folder cannot be modified.")
1340         Записывает в bLastInputValidityCheckSuccessful значение false
1345 Если ( DialogType == EAssetDialogType::Save )
1347   Если ( bLastInputValidityCheckSuccessful )
1349     Объявляет — const FString ObjectPath = GetObjectPathForSave();
1350     Объявляет — FText ErrorMessage;
1351     Объявляет — const bool bAllowExistingAsset = (ExistingAssetPolicy == ESaveAssetDialogExistingAssetPolicy::AllowButWarn);
1353     Объявляет — FTopLevelAssetPath AssetClassName = AssetClassNames.Num() == 1 ? AssetClassNames[0] : FTopLevelAssetPath();
1354     Объявляет — UClass* AssetClass = !AssetClassName.IsNull() ? FindObject<UClass>(AssetClassName, EFindObjectFlags::ExactClass) : nullptr;
1356     Если ( !ContentBrowserUtils::IsValidObjectPathForCreate(ObjectPath, AssetClass, ErrorMessage, bAllowExistingAsset) )
1358       Записывает в LastInputValidityErrorText значение ErrorMessage
1359       Записывает в bLastInputValidityCheckSuccessful значение false
1361     Иначе
1361       Если (bAllowExistingAsset && AssetClassNames.Num() > 1)
1363         Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1364         Объявляет — FAssetData ExistingAsset = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
1365         Если (ExistingAsset.IsValid() && !AssetClassNames.Contains(ExistingAsset.AssetClassPath))
1367           Объявляет — const FString ObjectName = FPackageName::ObjectPathToObjectName(ObjectPath);
1368           Записывает в LastInputValidityErrorText значение FText::Format(LOCTEXT("AssetDialog_AssetAlreadyExists", "An asset of type '{0}' already exists at this location with the name '{1}'."), FText::FromString(ExistingAsset.AssetClassPath.ToString()), FText::FromString(ObjectName))
1369           Записывает в bLastInputValidityCheckSuccessful значение false
```

<a id="sym-1016769"></a>

## SAssetDialog::GetCurrentSelectedVirtualPath

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1376 · function

```
FName SAssetDialog::GetCurrentSelectedVirtualPath() const
```

AST · строки 1376–1386

```
1378 Если (CurrentlySelectedPathType == EContentBrowserPathType::Virtual)
1380   Возвращает *CurrentlySelectedPath
1382 Иначе
1384   Возвращает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(*CurrentlySelectedPath)
```

<a id="sym-1016770"></a>

## SAssetDialog::ChooseAssetsForOpen

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1388 · function

```
void SAssetDialog::ChooseAssetsForOpen(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 1388–1399

```
1390 Если ( ensure(DialogType == EAssetDialogType::Open) )
1392   Если (SelectedAssets.Num() > 0)
1394     Записывает в bValidAssetsChosen значение true
1395     Вызывает OnAssetsChosenForOpen.ExecuteIfBound(SelectedAssets)
1396     Вызывает CloseDialog()
```

<a id="sym-1016771"></a>

## SAssetDialog::GetObjectPathForSave

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1401 · function

```
FString SAssetDialog::GetObjectPathForSave() const
```

AST · строки 1401–1420

```
1403 Объявляет — FString Base = CurrentlySelectedPath;
1405 Если (CurrentlySelectedPathType == EContentBrowserPathType::Virtual)
1407   Объявляет — FName ConvertedPath;
1408   Объявляет — const EContentBrowserPathType ConvertedType = IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(CurrentlySelectedPath, ConvertedPath);
1409   Если (ConvertedType == EContentBrowserPathType::Internal)
1411     Записывает в Base значение ConvertedPath.ToString()
1413   Иначе
1415     Возвращает FString()
1419 Возвращает Base / CurrentlyEnteredAssetName + TEXT(".") + CurrentlyEnteredAssetName
```

<a id="sym-1016772"></a>

## SAssetDialog::CommitObjectPathForSave

Source/Editor/ContentBrowser/Private/SAssetDialog.cpp, строка 1422 · function

```
void SAssetDialog::CommitObjectPathForSave()
```

AST · строки 1422–1452

```
1424 Если ( ensure(DialogType == EAssetDialogType::Save) )
1426   Если ( bLastInputValidityCheckSuccessful )
1428     Объявляет — const FString ObjectPath = GetObjectPathForSave();
1430     Объявляет — bool bProceedWithSave = true;
1433     Если ( ExistingAssetPolicy == ESaveAssetDialogExistingAssetPolicy::AllowButWarn )
1435       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1436       Объявляет — FAssetData ExistingAsset = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
1437       Если ( ExistingAsset.IsValid() && AssetClassNames.Contains(ExistingAsset.AssetClassPath) )
1439         Объявляет — EAppReturnType::Type ShouldReplace = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(LOCTEXT("ReplaceAssetMessage", "{0} already exists. Do you want to replace it?"), FText::FromString(CurrentlyEnteredAssetName)) );
1440         Записывает в bProceedWithSave значение (ShouldReplace == EAppReturnType::Yes)
1444     Если ( bProceedWithSave )
1446       Записывает в bValidAssetsChosen значение true
1447       Вызывает OnObjectPathChosenForSave.ExecuteIfBound(ObjectPath)
1448       Вызывает CloseDialog()
```

<a id="sym-1016773"></a>

## SAssetDialog::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 46 · function

```
SAssetDialog::SLATE_BEGIN_ARGS(SAssetDialog)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1016774"></a>

## SAssetDialog::SAssetDialog

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 50 · prototype

```
SLATE_END_ARGS () SAssetDialog::SAssetDialog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1016775"></a>

## SAssetDialog::~SAssetDialog

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 51 · prototype

```
SAssetDialog::~SAssetDialog()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016713)

<a id="sym-1016776"></a>

## SAssetDialog::Construct

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 53 · prototype

```
void SAssetDialog::Construct(const FArguments & InArgs,const FSharedAssetDialogConfig & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1016777"></a>

## SAssetDialog::OnKeyDown

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 55 · prototype

```
FReply SAssetDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1016778"></a>

## SAssetDialog::OnMouseButtonDown

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 56 · prototype

```
FReply SAssetDialog::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016716)

<a id="sym-1016779"></a>

## SAssetDialog::OnMouseButtonDoubleClick

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 57 · prototype

```
FReply SAssetDialog::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016717)

<a id="sym-1016780"></a>

## SAssetDialog::SetOnAssetsChosenForOpen

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 60 · prototype

```
void SAssetDialog::SetOnAssetsChosenForOpen(const FOnAssetsChosenForOpen & InOnAssetsChosenForOpen)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016735)

Комментарий исходника

```
Sets the delegate handler for when an open operation is committed
```

<a id="sym-1016781"></a>

## SAssetDialog::SetOnObjectPathChosenForSave

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 63 · prototype

```
void SAssetDialog::SetOnObjectPathChosenForSave(const FOnObjectPathChosenForSave & InOnObjectPathChosenForSave)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016736)

Комментарий исходника

```
Sets the delegate handler for when a save operation is committed
```

<a id="sym-1016782"></a>

## SAssetDialog::SetOnAssetDialogCancelled

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 66 · prototype

```
void SAssetDialog::SetOnAssetDialogCancelled(const FOnAssetDialogCancelled & InOnAssetDialogCancelled)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016737)

Комментарий исходника

```
Sets the delegate handler for when the dialog is closed or cancelled
```

<a id="sym-1016783"></a>

## SAssetDialog::SelectDefaultPaths

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 69 · prototype

```
void SAssetDialog::SelectDefaultPaths()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016725)

Комментарий исходника

```
Reset selected paths to default choices
```

<a id="sym-1016784"></a>

## SAssetDialog::SetFocusPostConstruct

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 74 · prototype

```
EActiveTimerReturnType SAssetDialog::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016734)

Комментарий исходника

```
Used to focus the name box immediately following construction
```

<a id="sym-1016785"></a>

## SAssetDialog::FocusNameBox

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 77 · prototype

```
void SAssetDialog::FocusNameBox()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016738)

Комментарий исходника

```
Moves keyboard focus to the name box if this is a save dialog
```

<a id="sym-1016786"></a>

## SAssetDialog::IsBackEnabled

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 81 · prototype

```
bool SAssetDialog::IsBackEnabled() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016739)

Комментарий исходника

```
--- History Callbacks ---
```

<a id="sym-1016787"></a>

## SAssetDialog::IsForwardEnabled

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 82 · prototype

```
bool SAssetDialog::IsForwardEnabled() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016740)

<a id="sym-1016788"></a>

## SAssetDialog::GetBackTooltip

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 84 · prototype

```
FText SAssetDialog::GetBackTooltip() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016741)

<a id="sym-1016789"></a>

## SAssetDialog::GetForwardTooltip

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 85 · prototype

```
FText SAssetDialog::GetForwardTooltip() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016742)

<a id="sym-1016790"></a>

## SAssetDialog::OnBackClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 87 · prototype

```
FReply SAssetDialog::OnBackClicked()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016743)

<a id="sym-1016791"></a>

## SAssetDialog::OnForwardClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 88 · prototype

```
FReply SAssetDialog::OnForwardClicked()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016744)

<a id="sym-1016792"></a>

## SAssetDialog::OnApplyHistoryData

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 91 · prototype

```
void SAssetDialog::OnApplyHistoryData(const FHistoryData & History)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016745)

Комментарий исходника

```
Handles when the history manager shifts to a different history state.
```

<a id="sym-1016793"></a>

## SAssetDialog::OnUpdateHistoryData

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 93 · prototype

```
void SAssetDialog::OnUpdateHistoryData(FHistoryData & History) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016746)

Комментарий исходника

```
Fills in the history item with the current state.
```

<a id="sym-1016794"></a>

## SAssetDialog::GetAssetNameText

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 97 · prototype

```
FText SAssetDialog::GetAssetNameText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016747)

Комментарий исходника

```
Gets the name to display in the asset name box
```

<a id="sym-1016795"></a>

## SAssetDialog::GetPathNameText

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 100 · prototype

```
FText SAssetDialog::GetPathNameText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016748)

Комментарий исходника

```
Gets the name to display in the path text block
```

<a id="sym-1016796"></a>

## SAssetDialog::OnAssetNameTextCommited

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 103 · prototype

```
void SAssetDialog::OnAssetNameTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016749)

Комментарий исходника

```
Fired when the asset name box text is commited
```

<a id="sym-1016797"></a>

## SAssetDialog::GetNameErrorLabelVisibility

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 106 · prototype

```
EVisibility SAssetDialog::GetNameErrorLabelVisibility() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016750)

Комментарий исходника

```
Gets the visibility of the name error label
```

<a id="sym-1016798"></a>

## SAssetDialog::GetNameErrorLabelText

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 109 · prototype

```
FText SAssetDialog::GetNameErrorLabelText() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016751)

Комментарий исходника

```
Gets the text to display in the name error label
```

<a id="sym-1016799"></a>

## SAssetDialog::OnGetEditPathAsText

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 114 · prototype

```
FText SAssetDialog::OnGetEditPathAsText(const FString & Path) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016752)

Комментарий исходника

```
Returns how the currently shown location should be presented to the user as text when beginning to edit the path
```

<a id="sym-1016800"></a>

## SAssetDialog::OnPathTextEdited

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 117 · prototype

```
void SAssetDialog::OnPathTextEdited(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016753)

Комментарий исходника

```
Respond to edited text from the navigation bar
```

<a id="sym-1016801"></a>

## SAssetDialog::OnCompletePathPrefix

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 120 · prototype

```
TArray<FNavigationBarComboOption> SAssetDialog::OnCompletePathPrefix(const FString & Prefix) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016754)

Комментарий исходника

```
Provides autocomplete for text-based path editing in the navigation bar
```

<a id="sym-1016802"></a>

## SAssetDialog::OnGetCrumbDelimiterContent

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 123 · prototype

```
TSharedRef<SWidget> SAssetDialog::OnGetCrumbDelimiterContent(const FString & CrumbData) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016755)

Комментарий исходника

```
Provide content for the navigation bar's breadcrumb menues.
```

<a id="sym-1016803"></a>

## SAssetDialog::OnCrumbDelimiterItemClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 124 · prototype

```
void SAssetDialog::OnCrumbDelimiterItemClicked(FString ClickedPath)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016757)

<a id="sym-1016804"></a>

## SAssetDialog::GetRecentPaths

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 127 · prototype

```
TArray<FNavigationBarComboOption> SAssetDialog::GetRecentPaths() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016758)

Комментарий исходника

```
Get a list of recently visited paths for the navigation bar.
```

<a id="sym-1016805"></a>

## SAssetDialog::SetCurrentlySelectedPath

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 132 · prototype

```
void SAssetDialog::SetCurrentlySelectedPath(const FString & NewPath,const EContentBrowserPathType InPathType)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016759)

Комментарий исходника

```
Synchronizes all pickers & views to a new path state
```

<a id="sym-1016806"></a>

## SAssetDialog::SyncToItems

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 135 · prototype

```
void SAssetDialog::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync=false)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016760)

Комментарий исходника

```
Changes sources to show the specified items and selects them
```

<a id="sym-1016807"></a>

## SAssetDialog::IsConfirmButtonEnabled

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 139 · prototype

```
bool SAssetDialog::IsConfirmButtonEnabled() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016761)

Комментарий исходника

```
Determines if the confirm button (e.g. Open/Save) is enabled.
```

<a id="sym-1016808"></a>

## SAssetDialog::OnConfirmClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 142 · prototype

```
FReply SAssetDialog::OnConfirmClicked()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016762)

Комментарий исходника

```
Handler for when the confirm button (e.g. Open/Save) is clicked
```

<a id="sym-1016809"></a>

## SAssetDialog::OnCancelClicked

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 145 · prototype

```
FReply SAssetDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016763)

Комментарий исходника

```
Handler for when the cancel button is clicked
```

<a id="sym-1016810"></a>

## SAssetDialog::OnAssetSelected

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 148 · prototype

```
void SAssetDialog::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016764)

Комментарий исходника

```
Handler for when an asset was selected in the asset picker
```

<a id="sym-1016811"></a>

## SAssetDialog::OnAssetsActivated

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 151 · prototype

```
void SAssetDialog::OnAssetsActivated(const TArray<FAssetData> & SelectedAssets,EAssetTypeActivationMethod::Type ActivationType)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016765)

Комментарий исходника

```
Handler for when an asset was double clicked in the asset picker
```

<a id="sym-1016812"></a>

## SAssetDialog::OnGetAssetContextMenu

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 155 · prototype

```
TSharedPtr<SWidget> SAssetDialog::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016732)

Комментарий исходника

```
Will generate the context menu if an asset or a folder is selected, either from the PathView or AssetView
```

<a id="sym-1016813"></a>

## SAssetDialog::OnGetFolderContextMenu

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 156 · prototype

```
TSharedPtr<SWidget> SAssetDialog::OnGetFolderContextMenu(const TArray<FString> & SelectedPaths,FContentBrowserMenuExtender_SelectedPaths InMenuExtender,FOnCreateNewFolder InOnCreateNewFolder,EAssetDialogCommandContext CommandContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016731)

<a id="sym-1016814"></a>

## SAssetDialog::CanExecuteRename

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 159 · prototype

```
bool SAssetDialog::CanExecuteRename(EAssetDialogCommandContext CommandContext) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016720)

Комментарий исходника

```
Handler to check to see if a rename command is allowed
```

<a id="sym-1016815"></a>

## SAssetDialog::ExecuteRename

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 162 · prototype

```
void SAssetDialog::ExecuteRename(EAssetDialogCommandContext CommandContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016721)

Комментарий исходника

```
Handler for Rename
```

<a id="sym-1016816"></a>

## SAssetDialog::CanExecuteDelete

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 165 · prototype

```
bool SAssetDialog::CanExecuteDelete(EAssetDialogCommandContext CommandContext) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016722)

Комментарий исходника

```
Handler to check to see if a delete command is allowed
```

<a id="sym-1016817"></a>

## SAssetDialog::ExecuteDelete

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 168 · prototype

```
void SAssetDialog::ExecuteDelete(EAssetDialogCommandContext CommandContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016723)

Комментарий исходника

```
Handler for Delete
```

<a id="sym-1016818"></a>

## SAssetDialog::ExecuteDeleteFolderConfirmed

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 169 · prototype

```
FReply SAssetDialog::ExecuteDeleteFolderConfirmed(const TArray<FString> SelectedFolderInternalPaths,const bool bResetSelection)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016724)

<a id="sym-1016819"></a>

## SAssetDialog::GetCreateNewFolderParent

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 171 · prototype

```
FContentBrowserItem SAssetDialog::GetCreateNewFolderParent(EAssetDialogCommandContext CommandContext) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016728)

<a id="sym-1016820"></a>

## SAssetDialog::CanExecuteCreateNewFolder

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 174 · prototype

```
bool SAssetDialog::CanExecuteCreateNewFolder(EAssetDialogCommandContext CommandContext) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016729)

Комментарий исходника

```
Handler to check to see if a create new folder command is allowed
```

<a id="sym-1016821"></a>

## SAssetDialog::ExecuteCreateNewFolder

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 177 · prototype

```
void SAssetDialog::ExecuteCreateNewFolder(EAssetDialogCommandContext CommandContext)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016730)

Комментарий исходника

```
Handler for creating new folder
```

<a id="sym-1016822"></a>

## SAssetDialog::ExecuteExplore

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 180 · prototype

```
void SAssetDialog::ExecuteExplore(EAssetDialogCommandContext Widget)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016726)

Комментарий исходника

```
Handler for show in explorer
```

<a id="sym-1016823"></a>

## SAssetDialog::CanExecuteExplore

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 181 · prototype

```
bool SAssetDialog::CanExecuteExplore(EAssetDialogCommandContext Widget)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016727)

<a id="sym-1016824"></a>

## SAssetDialog::SetupContextMenuContent

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 184 · prototype

```
void SAssetDialog::SetupContextMenuContent(EAssetDialogCommandContext CommandContext,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016733)

Комментарий исходника

```
Setup function for the context menu creation of folder and assets
```

<a id="sym-1016825"></a>

## SAssetDialog::BindCommands

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 186 · prototype

```
void SAssetDialog::BindCommands()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016718)

<a id="sym-1016826"></a>

## SAssetDialog::CloseDialog

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 189 · prototype

```
void SAssetDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016766)

Комментарий исходника

```
Closes this dialog
```

<a id="sym-1016827"></a>

## SAssetDialog::SetCurrentlyEnteredAssetName

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 191 · prototype

```
void SAssetDialog::SetCurrentlyEnteredAssetName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016767)

<a id="sym-1016828"></a>

## SAssetDialog::GetCurrentSelectedVirtualPath

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 193 · prototype

```
FName SAssetDialog::GetCurrentSelectedVirtualPath() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016769)

<a id="sym-1016829"></a>

## SAssetDialog::UpdateInputValidity

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 195 · prototype

```
void SAssetDialog::UpdateInputValidity()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016768)

<a id="sym-1016830"></a>

## SAssetDialog::ChooseAssetsForOpen

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 198 · prototype

```
void SAssetDialog::ChooseAssetsForOpen(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016770)

Комментарий исходника

```
Used to commit the assets that were selected for open in this dialog
```

<a id="sym-1016831"></a>

## SAssetDialog::GetObjectPathForSave

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 200 · prototype

```
FString SAssetDialog::GetObjectPathForSave() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016771)

<a id="sym-1016832"></a>

## SAssetDialog::CommitObjectPathForSave

Source/Editor/ContentBrowser/Private/SAssetDialog.h, строка 203 · prototype

```
void SAssetDialog::CommitObjectPathForSave()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016772)

Комментарий исходника

```
Used to commit the object path used for saving in this dialog
```

<a id="sym-1016833"></a>

## SAssetPicker::~SAssetPicker

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 71 · function

```
SAssetPicker::~SAssetPicker()
```

Передаёт управление SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает SaveSettings()
```

<a id="sym-1016834"></a>

## SAssetPicker::Construct

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 76 · function

```
void SAssetPicker::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 76–442

```
78 Вызывает BindCommands()
80 Записывает в OnAssetsActivated значение InArgs._AssetPickerConfig.OnAssetsActivated
81 Записывает в OnAssetsDragged значение InArgs._AssetPickerConfig.OnAssetsDragged
82 Записывает в OnAssetSelected значение InArgs._AssetPickerConfig.OnAssetSelected
83 Записывает в OnAssetDoubleClicked значение InArgs._AssetPickerConfig.OnAssetDoubleClicked
84 Записывает в OnAssetEnterPressed значение InArgs._AssetPickerConfig.OnAssetEnterPressed
85 Записывает в bPendingFocusNextFrame значение InArgs._AssetPickerConfig.bFocusSearchBoxWhenOpened
86 Записывает в DefaultFilterMenuExpansion значение InArgs._AssetPickerConfig.DefaultFilterMenuExpansion
87 Записывает в SaveSettingsName значение InArgs._AssetPickerConfig.SaveSettingsName
88 Записывает в FilterBarSaveSettingsNameOverride значение InArgs._AssetPickerConfig.FilterBarSaveSettingsNameOverride
89 Записывает в OnFolderEnteredDelegate значение InArgs._AssetPickerConfig.OnFolderEntered
90 Записывает в OnGetAssetContextMenu значение InArgs._AssetPickerConfig.OnGetAssetContextMenu
91 Записывает в OnGetFolderContextMenu значение InArgs._AssetPickerConfig.OnGetFolderContextMenu
92 Записывает в OnSearchTextChangedDelegate значение InArgs._AssetPickerConfig.OnSearchTextChanged
95 Объявляет — TArray<FCollectionRef> CollectionsFilter = InArgs._AssetPickerConfig.CollectionsFilter;
97 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CollectionsFilter.IsEmpty() && !InArgs._AssetPickerConfig.Collections.IsEmpty())
101 Вызывает CollectionsFilter.Reserve(InArgs._AssetPickerConfig.Collections.Num())
102 Вызывает Algo::Transform( InArgs._AssetPickerConfig.Collections, CollectionsFilter, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
107 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CurrentContentSources = FAssetViewContentSources(InArgs._AssetPickerConfig.Filter.PackagePaths, MoveTemp(CollectionsFilter));
110 Записывает в CurrentBackendFilter значение InArgs._AssetPickerConfig.Filter
111 Вызывает CurrentBackendFilter.PackagePaths.Reset()
113 Записывает в bAllowRename значение InArgs._AssetPickerConfig.bAllowRename
115 Объявляет — FOnGetContentBrowserItemContextMenu OnGetItemContextMenu;
116 Если (OnGetAssetContextMenu.IsBound() || OnGetFolderContextMenu.IsBound())
118   Записывает в OnGetItemContextMenu значение FOnGetContentBrowserItemContextMenu::CreateSP(this, &SAssetPicker::GetItemContextMenu)
121 Если ( InArgs._AssetPickerConfig.bFocusSearchBoxWhenOpened )
123   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SAssetPicker::SetFocusPostConstruct ) )
126 Цикл — for (auto DelegateIt = InArgs._AssetPickerConfig.GetCurrentSelectionDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
128   Если ((*DelegateIt) != nullptr)
130     Записывает в (**DelegateIt) значение FGetCurrentSelectionDelegate::CreateSP(this, &SAssetPicker::GetCurrentSelection)
134 Цикл — for(auto DelegateIt = InArgs._AssetPickerConfig.SyncToAssetsDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
136   Если ((*DelegateIt) != nullptr)
138     Записывает в (**DelegateIt) значение FSyncToAssetsDelegate::CreateSP(this, &SAssetPicker::SyncToAssets)
142 Цикл — for (auto DelegateIt = InArgs._AssetPickerConfig.SetFilterDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
144   Если ((*DelegateIt) != nullptr)
146     Записывает в (**DelegateIt) значение FSetARFilterDelegate::CreateSP(this, &SAssetPicker::SetNewBackendFilter)
150 Цикл — for (auto DelegateIt = InArgs._AssetPickerConfig.RefreshAssetViewDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
152   Если ((*DelegateIt) != nullptr)
154     Записывает в (**DelegateIt) значение FRefreshAssetViewDelegate::CreateSP(this, &SAssetPicker::RefreshAssetView)
158 Цикл — for (auto DelegateIt = InArgs._AssetPickerConfig.SaveAssetViewSettingsDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
160   Если ((*DelegateIt) != nullptr)
162     Записывает в (**DelegateIt) значение FSaveAssetViewSettingsDelegate::CreateSP(this, &SAssetPicker::SaveSettings)
166 Цикл — for (auto DelegateIt = InArgs._AssetPickerConfig.LoadAssetViewSettingsDelegates.CreateConstIterator(); DelegateIt; ++DelegateIt)
168   Если ((*DelegateIt) != nullptr)
170     Записывает в (**DelegateIt) значение FLoadAssetViewSettingsDelegate::CreateSP(this, &SAssetPicker::LoadSettings)
174 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
176 Операция — ChildSlot [ VerticalBox ]
181 Объявляет — TAttribute< FText > HighlightText;
182 Объявляет — EThumbnailLabel::Type ThumbnailLabel = InArgs._AssetPickerConfig.ThumbnailLabel;
184 Записывает в FrontendFilters значение MakeShareable(new FAssetFilterCollectionType())
186 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
188 Если (!InArgs._AssetPickerConfig.bAutohideSearchBar)
191   Записывает в HighlightText значение TAttribute< FText >(this, &SAssetPicker::GetHighlightedText)
192   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) [ SAssignNew( SearchBoxPtr, SAssetSearchBox ) .HintText(NSLOCTEXT( "ContentBrowser", "SearchBoxHint", "Search Assets" )) .OnTextChanged( this, &SAssetPicker::OnSearchBoxChanged ) .OnTextCommitted( this, &SAssetPicker::OnSearchBoxCommitted ) .DelayChangeNotificationsWhileTyping( true ) .OnKeyDownHandler( this, &SAssetPicker::HandleKeyDownFromSearchBox ) ]
204   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(4.f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckBox") .ToolTipText(this, &SAssetPicker::GetShowOtherDevelopersToolTip) .OnCheckStateChanged(this, &SAssetPicker::HandleShowOtherDevelopersCheckStateChanged) .IsChecked(this, &SAssetPicker::GetShowOtherDevelopersCheckState) .Padding(4.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetBrush("ContentBrowser.ColumnViewDeveloperFolderIcon")) ] ]
221 Иначе
223   Операция — HorizontalBox->AddSlot() .FillWidth(1.0) [ SNew(SSpacer) ]
231 Если (InArgs._AssetPickerConfig.bAddFilterUI)
234   Объявляет — TArray<UClass*> FilterClassList;
235   Цикл — for(auto Iter = CurrentBackendFilter.ClassPaths.CreateIterator(); Iter; ++Iter)
237     Объявляет — FTopLevelAssetPath ClassName = (*Iter);
238     Объявляет — UClass* FilterClass = FindObject<UClass>(ClassName);
239     Если (FilterClass)
241       Вызывает FilterClassList.AddUnique(FilterClass)
245   Вызывает SAssignNew(FilterListPtr, SFilterList) .CommandList(Commands) .OnFilterChanged(this, &SAssetPicker::OnFilterChanged) .FrontendFilters(FrontendFilters) .InitialClassFilters(FilterClassList) .FilterBarIdentifier(FName(FilterBarSaveSettingsNameOverride.Get(SaveSettingsName))) .ExtraFrontendFilters(InArgs._AssetPickerConfig.ExtraFrontendFilters) .DefaultMenuExpansionCategory(ConvertAssetTypeCategoryToAssetCategoryPath(DefaultFilterMenuExpansion).Get(EAssetCategoryPaths::Basic)) .OnExtendAddFilterMenu(InArgs._AssetPickerConfig.OnExtendAddFilterMenu) .bUseSectionsForCustomCategories(InArgs._AssetPickerConfig.bUseSectionsForCustomFilterCategories)
256   Записывает в FilterComboButtonPtr значение StaticCastSharedRef<SComboButton>(SFilterList::MakeAddFilterButton(FilterListPtr.ToSharedRef()))
258   Операция — HorizontalBox->InsertSlot(0) .AutoWidth() [ FilterComboButtonPtr.ToSharedRef() ]
265 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(8.f, 0.f, 8.f, 8.f) [ HorizontalBox ]
273 Если (InArgs._AssetPickerConfig.bAllowNullSelection)
275   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ButtonStyle(UE::ContentBrowser::Private::FContentBrowserStyle::Get(), "ContentBrowser.NoneButton" ) .TextStyle(UE::ContentBrowser::Private::FContentBrowserStyle::Get(), "ContentBrowser.NoneButtonText" ) .Text( LOCTEXT("NoneButtonText", "( None )") ) .ToolTipText( LOCTEXT("NoneButtonTooltip", "Clears the asset selection.") ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SAssetPicker::OnNoneButtonClicked) ] // Trailing separator + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ]
305 Если (InArgs._AssetPickerConfig.bAddFilterUI)
307   Операция — VerticalBox->AddSlot() .AutoHeight() [ FilterListPtr.ToSharedRef() ]
314   Записывает в HideOtherDevelopersFilter значение StaticCastSharedPtr<FFilter_HideOtherDevelopers>(FilterListPtr->GetFrontendFilter(TEXT("HideOtherDevelopersBackend")))
316 Иначе
319   Записывает в HideOtherDevelopersFilter значение MakeShared<FFilter_HideOtherDevelopers>(nullptr, FName(SaveSettingsName))
320   Вызывает HideOtherDevelopersFilter->SetActiveInCollection(HideOtherDevelopersFilter.ToSharedRef(), false, *FrontendFilters)
324 Объявляет — FOnShouldFilterAsset ShouldFilterAssetDelegate;
326 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
327 Вызывает AssetReferenceFilterContext.AddReferencingAssets(InArgs._AssetPickerConfig.AdditionalReferencingAssets)
328 Вызывает AssetReferenceFilterContext.AddReferencingAssetsFromPropertyHandle(InArgs._AssetPickerConfig.PropertyHandle)
330 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
331 Если (AssetReferenceFilter.IsValid())
333   Объявляет — FOnShouldFilterAsset ConfigFilter = InArgs._AssetPickerConfig.OnShouldFilterAsset;
334   Записывает в ShouldFilterAssetDelegate значение FOnShouldFilterAsset::CreateLambda([ConfigFilter, AssetReferenceFilter](const FAssetData& AssetData) -> bool { if (!AssetReferenceFilter->PassesFilter(AssetData)) { return true; } if (ConfigFilter.IsBound()) { return ConfigFilter.Execute(AssetData); } return false; })
346 Иначе
348   Записывает в ShouldFilterAssetDelegate значение InArgs._AssetPickerConfig.OnShouldFilterAsset
352 Если (!InArgs._AssetPickerConfig.bAutohideSearchBar)
354   Записывает в TextFilter значение MakeShared<FAssetTextFilter>()
358 Операция — VerticalBox->AddSlot() .FillHeight(1.f) [ SAssignNew(AssetViewPtr, SAssetView) .InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAssets) .SelectionMode( InArgs._AssetPickerConfig.SelectionMode ) .OnShouldFilterAsset(ShouldFilterAssetDelegate) .OnNewItemRequested(this, &SAssetPicker::HandleNewItemRequested) .OnItemSelectionChanged(this, &SAssetPicker::HandleItemSelectionChanged) .OnItemsActivated(this, &SAssetPicker::HandleItemsActivated) .OnItemsDragged(this, &SAssetPicker::HandleItemsDragged) .OnGetItemContextMenu(OnGetItemContextMenu) .OnIsAssetValidForCustomToolTip(InArgs._AssetPickerConfig.OnIsAssetValidForCustomToolTip) .OnGetCustomAssetToolTip(InArgs._AssetPickerConfig.OnGetCustomAssetToolTip) .OnVisualizeAssetToolTip(InArgs._AssetPickerConfig.OnVisualizeAssetToolTip) .OnAssetToolTipClosing(InArgs._AssetPickerConfig.OnAssetToolTipClosing) .FrontendFilters(FrontendFilters) .TextFilter(TextFilter) .ShowRedirectors(InArgs._AssetPickerConfig.bAddFilterUI ? ContentBrowserUtils::ShouldShowRedirectors(FilterListPtr) : false) .InitialContentSources(CurrentContentSources) .InitialBackendFilter(CurrentBackendFilter) .InitialViewType(InArgs._AssetPickerConfig.InitialAssetViewType) .InitialAssetSelection(InArgs._AssetPickerConfig.InitialAssetSelection) .ShowBottomToolbar(InArgs._AssetPickerConfig.bShowBottomToolbar) .OnAssetTagWantsToBeDisplayed(InArgs._AssetPickerConfig.OnAssetTagWantsToBeDisplayed) .OnGetCustomSourceAssets(InArgs._AssetPickerConfig.OnGetCustomSourceAssets) .AllowDragging( InArgs._AssetPickerConfig.bAllowDragging ) .CanShowClasses( InArgs._AssetPickerConfig.bCanShowClasses ) .CanShowFolders( InArgs._AssetPickerConfig.bCanShowFolders ) .CanShowReadOnlyFolders( InArgs._AssetPickerConfig.bCanShowReadOnlyFolders ) .ShowPathInColumnView( InArgs._AssetPickerConfig.bShowPathInColumnView) .ShowTypeInColumnView( InArgs._AssetPickerConfig.bShowTypeInColumnView) .ShowViewOptions(false) // We control this in the asset picker .SortByPathInColumnView( InArgs._AssetPickerConfig.bSortByPathInColumnView) .FilterRecursivelyWithBackendFilter( false ) .CanShowRealTimeThumbnails( InArgs._AssetPickerConfig.bCanShowRealTimeThumbnails ) .CanShowDevelopersFolder( InArgs._AssetPickerConfig.bCanShowDevelopersFolder ) .ForceShowEngineContent( InArgs._AssetPickerConfig.bForceShowEngineContent ) .ForceShowPluginContent( InArgs._AssetPickerConfig.bForceShowPluginContent ) .HighlightedText( HighlightText ) .ThumbnailLabel( ThumbnailLabel ) .AssetShowWarningText( InArgs._AssetPickerConfig.AssetShowWarningText) .AssetShowWarningTextJustification( InArgs._AssetPickerConfig.AssetShowWarningTextJustification ) .AssetShowWarningTextSelectable( InArgs._AssetPickerConfig.AssetShowWarningTextSelectable ) .AllowFocusOnSync(false) // Stop the asset view from stealing focus (we're in control of that) .HiddenColumnNames(InArgs._AssetPickerConfig.HiddenColumnNames) .ListHiddenColumnNames(InArgs._AssetPickerConfig.ListHiddenColumnNames) .CustomColumns(InArgs._AssetPickerConfig.CustomColumns) .OnColumnVisibilityChanged(InArgs._AssetPickerConfig.OnColumnVisibilityChanged) .OnSearchOptionsChanged(this, &SAssetPicker::HandleSearchSettingsChanged) .InitialThumbnailSize(InArgs._AssetPickerConfig.InitialThumbnailSize) .AssetViewOptionsProfile(InArgs._AssetPickerConfig.AssetViewOptionsProfile) ]
413 Операция — HorizontalBox->AddSlot() .AutoWidth() [ SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(AssetViewPtr.ToSharedRef(), &SAssetView::GetViewButtonContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ]
429 Вызывает InArgs._AssetPickerConfig.OnExtendAssetPickerTopBar.ExecuteIfBound(HorizontalBox)
431 Вызывает LoadSettings()
433 Если (TextFilter.IsValid())
435   Объявляет — bool bClassNamesProvided = (InArgs._AssetPickerConfig.Filter.ClassPaths.Num() != 1);
436   Вызывает TextFilter->SetIncludeClassName(bClassNamesProvided || AssetViewPtr->IsIncludingClassNames())
437   Вызывает TextFilter->SetIncludeAssetPath(AssetViewPtr->IsIncludingAssetPaths())
438   Вызывает TextFilter->SetIncludeCollectionNames(AssetViewPtr->IsIncludingCollectionNames())
441 Вызывает AssetViewPtr->RequestSlowFullListRefresh()
```

<a id="sym-1016835"></a>

## SAssetPicker::Construct::__anon29bb29d50102

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 105 · function

```
SAssetPicker::Construct::__anon29bb29d50102(const FCollectionNameType& Collection)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-1016836"></a>

## SAssetPicker::Construct::__anon29bb29d50202

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 334 · function

```
bool SAssetPicker::Construct::__anon29bb29d50202(const FAssetData& AssetData)
```

Лямбда AST · строки 334–344

```
334 Захват лямбды — [ConfigFilter, AssetReferenceFilter]
335 Если (!AssetReferenceFilter->PassesFilter(AssetData))
337   Возвращает true
339 Если (ConfigFilter.IsBound())
341   Возвращает ConfigFilter.Execute(AssetData)
343 Возвращает false
```

<a id="sym-1016837"></a>

## SAssetPicker::ClearSearchText

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 444 · function

```
void SAssetPicker::ClearSearchText()
```

AST · строки 444–450

```
446 Если (SearchBoxPtr.IsValid())
448   Вызывает SearchBoxPtr->SetText(FText::GetEmpty())
```

<a id="sym-1016838"></a>

## SAssetPicker::GetFilterList

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 452 · function

```
TSharedPtr<SFilterList> SAssetPicker::GetFilterList() const
```

AST · строки 452–455

```
454 Возвращает FilterListPtr
```

<a id="sym-1016839"></a>

## SAssetPicker::GetSearchBox

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 457 · function

```
TSharedPtr<SWidget> SAssetPicker::GetSearchBox() const
```

AST · строки 457–460

```
459 Возвращает SearchBoxPtr
```

<a id="sym-1016840"></a>

## SAssetPicker::SetFocusPostConstruct

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 462 · function

```
EActiveTimerReturnType SAssetPicker::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 462–474

```
464 Если (SearchBoxPtr.IsValid())
466   Объявляет — FWidgetPath WidgetToFocusPath;
467   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchBoxPtr.ToSharedRef(), WidgetToFocusPath)
468   Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
469   Вызывает WidgetToFocusPath.GetWindow()->SetWidgetToFocusOnActivate(SearchBoxPtr)
470   Возвращает EActiveTimerReturnType::Stop
473 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1016841"></a>

## SAssetPicker::HandleKeyDownFromSearchBox

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 476 · function

```
FReply SAssetPicker::HandleKeyDownFromSearchBox(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 476–504

```
479 Если (FilterComboButtonPtr.IsValid())
481   Вызывает FilterComboButtonPtr->SetIsOpen(false)
485 Объявляет — int32 SelectionDelta = 0;
487 Если (InKeyEvent.GetKey() == EKeys::Up)
489   Записывает в SelectionDelta значение -1
491 Иначе
491   Если (InKeyEvent.GetKey() == EKeys::Down)
493     Записывает в SelectionDelta значение +1
496 Если (SelectionDelta != 0)
498   Вызывает AssetViewPtr->AdjustActiveSelection(SelectionDelta)
500   Возвращает FReply::Handled()
503 Возвращает FReply::Unhandled()
```

<a id="sym-1016842"></a>

## SAssetPicker::OnKeyDown

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 506 · function

```
FReply SAssetPicker::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 506–522

```
508 Если (InKeyEvent.GetKey() == EKeys::Enter)
510   Объявляет — TArray<FContentBrowserItem> SelectionSet = AssetViewPtr->GetSelectedFileItems();
511   Вызывает HandleItemsActivated(SelectionSet, EAssetTypeActivationMethod::Opened)
513   Возвращает FReply::Handled()
516 Если (Commands->ProcessCommandBindings(InKeyEvent))
518   Возвращает FReply::Handled()
521 Возвращает FReply::Unhandled()
```

<a id="sym-1016843"></a>

## SAssetPicker::FolderEntered

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 524 · function

```
void SAssetPicker::FolderEntered(const FString & FolderPath)
```

AST · строки 524–531

```
526 Вызывает CurrentContentSources.SetVirtualPath(FName(*FolderPath))
528 Вызывает AssetViewPtr->SetContentSources(CurrentContentSources)
530 Вызывает OnFolderEnteredDelegate.ExecuteIfBound(FolderPath)
```

<a id="sym-1016844"></a>

## SAssetPicker::GetHighlightedText

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 533 · function

```
FText SAssetPicker::GetHighlightedText() const
```

Возвращает результат TextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает TextFilter->GetRawFilterText()
```

<a id="sym-1016845"></a>

## SAssetPicker::SetSearchBoxText

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 538 · function

```
void SAssetPicker::SetSearchBoxText(const FText & InSearchText)
```

AST · строки 538–553

```
541 Если (!InSearchText.ToString().Equals(TextFilter->GetRawFilterText().ToString(), ESearchCase::CaseSensitive))
543   Вызывает TextFilter->SetRawFilterText(InSearchText)
544   Если (InSearchText.IsEmpty())
546     Вызывает AssetViewPtr->SetUserSearching(false)
548   Иначе
550     Вызывает AssetViewPtr->SetUserSearching(true)
```

<a id="sym-1016846"></a>

## SAssetPicker::OnSearchBoxChanged

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 555 · function

```
void SAssetPicker::OnSearchBoxChanged(const FText & InSearchText)
```

AST · строки 555–559

```
557 Вызывает SetSearchBoxText( InSearchText )
558 Вызывает OnSearchTextChangedDelegate.ExecuteIfBound(InSearchText)
```

<a id="sym-1016847"></a>

## SAssetPicker::OnSearchBoxCommitted

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 561 · function

```
void SAssetPicker::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

AST · строки 561–575

```
563 Вызывает SetSearchBoxText( InSearchText )
565 Если (CommitInfo == ETextCommit::OnEnter)
567   Объявляет — TArray<FContentBrowserItem> SelectionSet = AssetViewPtr->GetSelectedFileItems();
568   Если ( SelectionSet.Num() == 0 )
570     Вызывает AssetViewPtr->AdjustActiveSelection(1)
571     Записывает в SelectionSet значение AssetViewPtr->GetSelectedFileItems()
573   Вызывает HandleItemsActivated(SelectionSet, EAssetTypeActivationMethod::Opened)
```

<a id="sym-1016848"></a>

## SAssetPicker::SetNewBackendFilter

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 577 · function

```
void SAssetPicker::SetNewBackendFilter(const FARFilter & NewFilter)
```

AST · строки 577–595

```
579 Вызывает CurrentContentSources.SetVirtualPaths(NewFilter.PackagePaths)
580 Если (AssetViewPtr.IsValid())
582   Вызывает AssetViewPtr->SetContentSources(CurrentContentSources)
585 Записывает в CurrentBackendFilter значение NewFilter
586 Вызывает CurrentBackendFilter.PackagePaths.Reset()
589 Если (TextFilter.IsValid())
591   Вызывает TextFilter->SetIncludeClassName(NewFilter.ClassPaths.Num() != 1)
594 Вызывает OnFilterChanged()
```

<a id="sym-1016849"></a>

## SAssetPicker::OnFilterChanged

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 597 · function

```
void SAssetPicker::OnFilterChanged()
```

AST · строки 597–616

```
599 Объявляет — FARFilter Filter;
600 Объявляет — TArray<TSharedRef<const FPathPermissionList>> CustomPermissionLists;
602 Если ( FilterListPtr.IsValid() )
604   Записывает в Filter значение FilterListPtr->GetCombinedBackendFilter(CustomPermissionLists)
606 Иначе
606   Если (!IsShowingOtherDevelopersContent())
608     Вызывает CustomPermissionLists.Add(HideOtherDevelopersFilter->GetPathPermissionList())
611 Вызывает Filter.Append(CurrentBackendFilter)
612 Если (AssetViewPtr.IsValid())
614   Вызывает AssetViewPtr->SetBackendFilter(Filter, &CustomPermissionLists)
```

<a id="sym-1016850"></a>

## SAssetPicker::OnNoneButtonClicked

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 618 · function

```
FReply SAssetPicker::OnNoneButtonClicked()
```

AST · строки 618–626

```
620 Вызывает OnAssetSelected.ExecuteIfBound(FAssetData())
621 Если (AssetViewPtr.IsValid())
623   Вызывает AssetViewPtr->ClearSelection(true)
625 Возвращает FReply::Handled()
```

<a id="sym-1016851"></a>

## SAssetPicker::HandleNewItemRequested

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 628 · function

```
void SAssetPicker::HandleNewItemRequested(const FContentBrowserItem & NewItem)
```

AST · строки 628–633

```
631 Объявляет — const FString ItemOwnerPath = FPaths::GetPath(NewItem.GetVirtualPath().ToString());
632 Вызывает FolderEntered(ItemOwnerPath)
```

<a id="sym-1016852"></a>

## SAssetPicker::HandleItemSelectionChanged

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 635 · function

```
void SAssetPicker::HandleItemSelectionChanged(const FContentBrowserItem & InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 635–644

```
637 Если (InSelectInfo != ESelectInfo::Direct)
639   Объявляет — FAssetData ItemAssetData;
640   Вызывает InSelectedItem.Legacy_TryGetAssetData(ItemAssetData)
641   Вызывает OnAssetSelected.ExecuteIfBound(ItemAssetData)
```

<a id="sym-1016853"></a>

## SAssetPicker::HandleItemsActivated

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 646 · function

```
void SAssetPicker::HandleItemsActivated(TArrayView<const FContentBrowserItem> ActivatedItems,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 646–695

```
648 Объявляет — FContentBrowserItem FirstActivatedFolder;
650 Объявляет — TArray<FAssetData> ActivatedAssets;
651 Перебор — for (const FContentBrowserItem& ActivatedItem : ActivatedItems)
653   Если (ActivatedItem.IsFile())
655     Объявляет — FAssetData ItemAssetData;
656     Если (ActivatedItem.Legacy_TryGetAssetData(ItemAssetData))
658       Вызывает ActivatedAssets.Add(MoveTemp(ItemAssetData))
662   Если (ActivatedItem.IsFolder() && !FirstActivatedFolder.IsValid())
664     Записывает в FirstActivatedFolder значение ActivatedItem
668 Если (FirstActivatedFolder.IsValid())
670   Если (ActivatedAssets.Num() == 0)
672     Вызывает FolderEntered(FirstActivatedFolder.GetVirtualPath().ToString())
674   Завершает вызов без значения
677 Если (ActivatedAssets.Num() == 0)
679   Завершает вызов без значения
682 Если (ActivationMethod == EAssetTypeActivationMethod::DoubleClicked)
684   Если (ActivatedAssets.Num() == 1)
686     Вызывает OnAssetDoubleClicked.ExecuteIfBound(ActivatedAssets[0])
689 Иначе
689   Если (ActivationMethod == EAssetTypeActivationMethod::Opened)
691     Вызывает OnAssetEnterPressed.ExecuteIfBound(ActivatedAssets)
694 Вызывает OnAssetsActivated.ExecuteIfBound( ActivatedAssets, ActivationMethod )
```

<a id="sym-1016854"></a>

## SAssetPicker::HandleItemsDragged

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 697 · function

```
void SAssetPicker::HandleItemsDragged(TArrayView<const FContentBrowserItem> DraggedItems)
```

AST · строки 697–718

```
699 Объявляет — TArray<FAssetData> DraggedAssets;
700 Перебор — for (const FContentBrowserItem& DraggedItem : DraggedItems)
702   Если (DraggedItem.IsFile())
704     Объявляет — FAssetData ItemAssetData;
705     Если (DraggedItem.Legacy_TryGetAssetData(ItemAssetData))
707       Вызывает DraggedAssets.Add(MoveTemp(ItemAssetData))
712 Если (DraggedAssets.Num() == 0)
714   Завершает вызов без значения
717 Вызывает OnAssetsDragged.ExecuteIfBound(DraggedAssets)
```

<a id="sym-1016855"></a>

## SAssetPicker::SyncToAssets

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 720 · function

```
void SAssetPicker::SyncToAssets(const TArray<FAssetData> & AssetDataList)
```

AST · строки 720–723

```
722 Вызывает AssetViewPtr->SyncToLegacy(AssetDataList, TArray<FString>())
```

<a id="sym-1016856"></a>

## SAssetPicker::SyncToItems

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 725 · function

```
void SAssetPicker::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync,const bool bDisableFiltersThatHideAssets)
```

AST · строки 725–745

```
727 Если (bDisableFiltersThatHideAssets)
729   Если (FilterListPtr)
731     Вызывает FilterListPtr->DisableFiltersThatHideItems(ItemsToSync)
734   Если (SearchBoxPtr)
736     Вызывает SetSearchBoxText(FText::GetEmpty())
737     Вызывает SearchBoxPtr->SetText(FText::GetEmpty())
738     Вызывает SearchBoxPtr->SetError(FText::GetEmpty())
741 Если (AssetViewPtr)
743   Вызывает AssetViewPtr->SyncToItems(ItemsToSync, bAllowImplicitSync)
```

<a id="sym-1016857"></a>

## SAssetPicker::GetCurrentSelection

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 747 · function

```
TArray<FAssetData> SAssetPicker::GetCurrentSelection()
```

Возвращает результат AssetViewPtr->GetSelectedAssets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает AssetViewPtr->GetSelectedAssets()
```

<a id="sym-1016858"></a>

## SAssetPicker::RefreshAssetView

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 752 · function

```
void SAssetPicker::RefreshAssetView(bool bRefreshSources)
```

AST · строки 752–762

```
754 Если (bRefreshSources)
756   Вызывает AssetViewPtr->RequestSlowFullListRefresh()
758 Иначе
760   Вызывает AssetViewPtr->RequestQuickFrontendListRefresh()
```

<a id="sym-1016859"></a>

## SAssetPicker::IsShowingOtherDevelopersContent

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 764 · function

```
bool SAssetPicker::IsShowingOtherDevelopersContent() const
```

AST · строки 764–782

```
766 Если (FilterListPtr.IsValid())
769   Возвращает FilterListPtr->IsFrontendFilterActive(HideOtherDevelopersFilter)
771 Иначе
773   Перебор — for (const TSharedPtr<IFilter<FAssetFilterType>>& Filter : *FrontendFilters.Get())
775     Если (Filter == HideOtherDevelopersFilter)
777       Возвращает false
780   Возвращает true
```

<a id="sym-1016860"></a>

## SAssetPicker::GetShowOtherDevelopersToolTip

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 784 · function

```
FText SAssetPicker::GetShowOtherDevelopersToolTip() const
```

AST · строки 784–795

```
787 Если (IsShowingOtherDevelopersContent())
789   Возвращает LOCTEXT("ShowingOtherDevelopersFilterTooltipText", "Showing Other Developers Assets")
791 Иначе
793   Возвращает LOCTEXT("HidingOtherDevelopersFilterTooltipText", "Hiding Other Developers Assets")
```

<a id="sym-1016861"></a>

## SAssetPicker::HandleShowOtherDevelopersCheckStateChanged

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 797 · function

```
void SAssetPicker::HandleShowOtherDevelopersCheckStateChanged(ECheckBoxState InCheckboxState)
```

AST · строки 797–817

```
799 Если (FilterListPtr)
802   Вызывает FilterListPtr->SetFrontendFilterCheckState(HideOtherDevelopersFilter, InCheckboxState)
804 Иначе
806   Если (InCheckboxState == ECheckBoxState::Checked)
808     Вызывает HideOtherDevelopersFilter->SetActiveInCollection(HideOtherDevelopersFilter.ToSharedRef(), /* do show other developers content*/ false, *FrontendFilters)
810   Иначе
812     Вызывает HideOtherDevelopersFilter->SetActiveInCollection(HideOtherDevelopersFilter.ToSharedRef(), /* do not show other developers content*/ true, *FrontendFilters)
816 Вызывает OnFilterChanged()
```

<a id="sym-1016862"></a>

## SAssetPicker::GetShowOtherDevelopersCheckState

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 819 · function

```
ECheckBoxState SAssetPicker::GetShowOtherDevelopersCheckState() const
```

AST · строки 819–836

```
821 Если (FilterListPtr)
823   Возвращает FilterListPtr->GetFrontendFilterCheckState(HideOtherDevelopersFilter)
825 Иначе
827   Если (IsShowingOtherDevelopersContent())
829     Возвращает ECheckBoxState::Checked
831   Иначе
833     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1016863"></a>

## SAssetPicker::OnRenameRequested

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 838 · function

```
void SAssetPicker::OnRenameRequested() const
```

AST · строки 838–845

```
840 Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetViewPtr->GetSelectedItems();
841 Если (SelectedItems.Num() == 1)
843   Вызывает AssetViewPtr->RenameItem(SelectedItems[0])
```

<a id="sym-1016864"></a>

## SAssetPicker::CanExecuteRenameRequested

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 847 · function

```
bool SAssetPicker::CanExecuteRenameRequested()
```

AST · строки 847–854

```
849 Если (!bAllowRename)
851   Возвращает false
853 Возвращает ContentBrowserUtils::CanRenameFromAssetView(AssetViewPtr)
```

<a id="sym-1016865"></a>

## SAssetPicker::CanFilterBySelection

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 856 · function

```
bool SAssetPicker::CanFilterBySelection()
```

AST · строки 856–865

```
858 Если (!AssetViewPtr.IsValid() || !FilterListPtr.IsValid())
860   Возвращает false
863 Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetViewPtr->GetSelectedItems();
864 Возвращает !SelectedItems.IsEmpty()
```

<a id="sym-1016866"></a>

## SAssetPicker::OnFilterBySelection

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 867 · function

```
void SAssetPicker::OnFilterBySelection()
```

AST · строки 867–888

```
869 Если (!AssetViewPtr.IsValid() || !FilterListPtr.IsValid())
871   Завершает вызов без значения
874 Объявляет — const TArray<FContentBrowserItem> SelectedItems = AssetViewPtr->GetSelectedItems();
876 Объявляет — TArray<FTopLevelAssetPath> AssetPaths;
877 Вызывает AssetPaths.Reserve(SelectedItems.Num())
878 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
880   Объявляет — FContentBrowserItemDataAttributeValue AttributeValue = SelectedItem.GetItemAttribute(ContentBrowserItemAttributes::ItemTypeName);
881   Если (AttributeValue.IsValid())
883     Вызывает AssetPaths.Add(FTopLevelAssetPath(AttributeValue.GetValueString()))
887 Вызывает FilterListPtr->SetActiveFilters(AssetPaths)
```

<a id="sym-1016867"></a>

## SAssetPicker::ExecuteRenameCommand

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 890 · function

```
void SAssetPicker::ExecuteRenameCommand()
```

AST · строки 890–896

```
892 Если (Commands.IsValid())
894   Вызывает Commands->TryExecuteAction(FGenericCommands::Get().Rename.ToSharedRef())
```

<a id="sym-1016868"></a>

## SAssetPicker::BindCommands

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 898 · function

```
void SAssetPicker::BindCommands()
```

AST · строки 898–914

```
900 Записывает в Commands значение MakeShareable(new FUICommandList)
902 Вызывает Commands->MapAction( FGenericCommands::Get().Rename, FUIAction( FExecuteAction::CreateSP( this, &SAssetPicker::OnRenameRequested ), FCanExecuteAction::CreateSP( this, &SAssetPicker::CanExecuteRenameRequested ) ))
907 Вызывает Commands->MapAction( FContentBrowserCommands::Get().FilterBySelection, FUIAction( FExecuteAction::CreateSP(this, &SAssetPicker::OnFilterBySelection), FCanExecuteAction::CreateSP(this, &SAssetPicker::CanFilterBySelection) ) )
```

<a id="sym-1016869"></a>

## SAssetPicker::LoadSettings

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 916 · function

```
void SAssetPicker::LoadSettings()
```

AST · строки 916–930

```
918 Объявляет — const FString& SettingsString = SaveSettingsName;
920 Если ( !SettingsString.IsEmpty() )
923   Если (FilterListPtr.IsValid())
925     Вызывает FilterListPtr->LoadSettings()
928   Вызывает AssetViewPtr->LoadSettings(GEditorPerProjectIni, SContentBrowser::SettingsIniSection, SettingsString)
```

<a id="sym-1016870"></a>

## SAssetPicker::SaveSettings

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 932 · function

```
void SAssetPicker::SaveSettings() const
```

AST · строки 932–946

```
934 Объявляет — const FString& SettingsString = SaveSettingsName;
936 Если ( !SettingsString.IsEmpty() )
939   Если (FilterListPtr.IsValid())
941     Вызывает FilterListPtr->SaveSettings()
944   Вызывает AssetViewPtr->SaveSettings(GEditorPerProjectIni, SContentBrowser::SettingsIniSection, SettingsString)
```

<a id="sym-1016871"></a>

## SAssetPicker::HandleSearchSettingsChanged

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 948 · function

```
void SAssetPicker::HandleSearchSettingsChanged()
```

AST · строки 948–954

```
950 Объявляет — bool bClassNamesProvided = (FilterListPtr.IsValid() ? FilterListPtr->GetInitialClassFilters().Num() != 1 : false);
951 Вызывает TextFilter->SetIncludeClassName(bClassNamesProvided || AssetViewPtr->IsIncludingClassNames())
952 Вызывает TextFilter->SetIncludeAssetPath(AssetViewPtr->IsIncludingAssetPaths())
953 Вызывает TextFilter->SetIncludeCollectionNames(AssetViewPtr->IsIncludingCollectionNames())
```

<a id="sym-1016872"></a>

## SAssetPicker::GetItemContextMenu

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 956 · function

```
TSharedPtr<SWidget> SAssetPicker::GetItemContextMenu(TArrayView<const FContentBrowserItem> SelectedItems)
```

AST · строки 956–1009

```
959 Объявляет — TArray<const FContentBrowserItem*> SelectedFolders;
960 Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
962   Если (SelectedItem.IsFolder())
964     Вызывает SelectedFolders.Add(&SelectedItem)
968 Если (SelectedFolders.Num() > 0)
972   Объявляет — TArray<FString> SelectedPackagePaths;
973   Вызывает SelectedPackagePaths.Reserve(SelectedFolders.Num())
974   Перебор — for (const FContentBrowserItem* SelectedFolder : SelectedFolders)
976     Объявляет — const FName PackagePath = SelectedFolder->GetInternalPath();
977     Если (!PackagePath.IsNone())
979       Вызывает SelectedPackagePaths.Add(PackagePath.ToString())
983   Если (SelectedPackagePaths.Num() > 0 && OnGetFolderContextMenu.IsBound())
985     Возвращает OnGetFolderContextMenu.Execute(SelectedPackagePaths, FContentBrowserMenuExtender_SelectedPaths(), FOnCreateNewFolder::CreateSP(AssetViewPtr.Get(), &SAssetView::NewFolderItemRequested))
988 Иначе
992   Объявляет — TArray<FAssetData> SelectedAssets;
993   Перебор — for (const FContentBrowserItem& SelectedItem : SelectedItems)
995     Объявляет — FAssetData ItemAssetData;
996     Если (SelectedItem.IsFile() && SelectedItem.Legacy_TryGetAssetData(ItemAssetData))
998       Вызывает SelectedAssets.Add(MoveTemp(ItemAssetData))
1002   Если (OnGetAssetContextMenu.IsBound())
1004     Возвращает OnGetAssetContextMenu.Execute(SelectedAssets)
1008 Возвращает nullptr
```

<a id="sym-1016873"></a>

## SAssetPicker::ConvertAssetTypeCategoryToAssetCategoryPath

Source/Editor/ContentBrowser/Private/SAssetPicker.cpp, строка 1011 · function

```
TOptional<FAssetCategoryPath> SAssetPicker::ConvertAssetTypeCategoryToAssetCategoryPath(EAssetTypeCategories::Type InDefaultFilterMenuExpansion)
```

AST · строки 1011–1046

```
1015 Выбор ветви — switch (InDefaultFilterMenuExpansion)
1017   Ветка EAssetTypeCategories::Basic
1018     Возвращает EAssetCategoryPaths::Basic
1019   Ветка EAssetTypeCategories::Animation
1020     Возвращает EAssetCategoryPaths::Animation
1021   Ветка EAssetTypeCategories::Materials
1022     Возвращает EAssetCategoryPaths::Material
1023   Ветка EAssetTypeCategories::Sounds
1024     Возвращает EAssetCategoryPaths::Audio
1025   Ветка EAssetTypeCategories::Physics
1026     Возвращает EAssetCategoryPaths::Physics
1027   Ветка EAssetTypeCategories::UI
1028     Возвращает EAssetCategoryPaths::UI
1029   Ветка EAssetTypeCategories::Misc
1030     Возвращает EAssetCategoryPaths::Misc
1031   Ветка EAssetTypeCategories::Gameplay
1032     Возвращает EAssetCategoryPaths::Gameplay
1033   Ветка EAssetTypeCategories::Blueprint
1034     Возвращает EAssetCategoryPaths::Blueprint
1035   Ветка EAssetTypeCategories::Media
1036     Возвращает EAssetCategoryPaths::Media
1037   Ветка EAssetTypeCategories::Textures
1038     Возвращает EAssetCategoryPaths::Texture
1039   Ветка EAssetTypeCategories::World
1040     Выходит из ближайшего цикла или switch — break;
1041   Ветка EAssetTypeCategories::FX
1042     Возвращает EAssetCategoryPaths::FX
1045 Возвращает TOptional<FAssetCategoryPath>()
```

<a id="sym-1016874"></a>

## UE::AssetView::GetMaxTextFilterItemBatch

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 132 · function

```
int32 UE::AssetView::GetMaxTextFilterItemBatch()
```

AST · строки 132–136

```
134 Объявляет — static const int32 NumWorkers = LowLevelTasks::FScheduler::Get().GetNumWorkers();
135 Возвращает AllowParallelism ? NumWorkers * 1024 : 1024
```

<a id="sym-1016875"></a>

## UE::AssetView::AreBackendFiltersDifferent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 138 · function

```
bool UE::AssetView::AreBackendFiltersDifferent(const FARFilter & A,const FARFilter & B)
```

AST · строки 138–202

```
140 Если (A.PackageNames.Num() != B.PackageNames.Num() || A.PackagePaths.Num() != B.PackagePaths.Num() || A.SoftObjectPaths.Num() != B.SoftObjectPaths.Num() || A.ClassPaths.Num() != B.ClassPaths.Num() || A.TagsAndValues.Num() != B.TagsAndValues.Num() || A.RecursiveClassPathsExclusionSet.Num() != B.RecursiveClassPathsExclusionSet.Num() || A.bRecursivePaths != B.bRecursivePaths || A.bRecursiveClasses != B.bRecursiveClasses || A.bIncludeOnlyOnDiskAssets != B.bIncludeOnlyOnDiskAssets || A.WithoutPackageFlags != B.WithoutPackageFlags || A.WithPackageFlags != B.WithPackageFlags)
152   Возвращает true
156 Если (!Algo::Compare(A.PackageNames, B.PackageNames) || !Algo::Compare(A.PackagePaths, B.PackagePaths) || !Algo::Compare(A.SoftObjectPaths, B.SoftObjectPaths) || !Algo::Compare(A.ClassPaths, B.ClassPaths))
161   Возвращает true
164 Перебор — for (const FTopLevelAssetPath& Path : A.RecursiveClassPathsExclusionSet)
166   Если (!B.RecursiveClassPathsExclusionSet.Contains(Path))
168     Возвращает true
172 Перебор — for (const FTopLevelAssetPath& Path : B.RecursiveClassPathsExclusionSet)
174   Если (!A.RecursiveClassPathsExclusionSet.Contains(Path))
176     Возвращает true
180 Объявляет — TArray<FName> AKeys;
181 Вызывает A.TagsAndValues.GetKeys(AKeys)
182 Перебор — for (FName Key : AKeys)
184   Если (!B.TagsAndValues.Contains(Key))
186     Возвращает true
188   Объявляет — TArray<TOptional<FString>> AValues;
189   Вызывает A.TagsAndValues.MultiFind(Key, AValues)
190   Вызывает Algo::SortBy(AValues, [](const TOptional<FString>& S) { return S.Get(FString()); })
191   Объявляет — TArray<TOptional<FString>> BValues;
192   Вызывает B.TagsAndValues.MultiFind(Key, BValues)
193   Вызывает Algo::SortBy(BValues, [](const TOptional<FString>& S) { return S.Get(FString()); })
195   Если (!Algo::Compare(AValues, BValues))
197     Возвращает true
201 Возвращает false
```

<a id="sym-1016876"></a>

## UE::AssetView::AreBackendFiltersDifferent::__anon89cdee320102

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 190 · function

```
UE::AssetView::AreBackendFiltersDifferent::__anon89cdee320102(const TOptional<FString>& S)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Возвращает S.Get(FString())
```

<a id="sym-1016877"></a>

## UE::AssetView::AreBackendFiltersDifferent::__anon89cdee320202

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 193 · function

```
UE::AssetView::AreBackendFiltersDifferent::__anon89cdee320202(const TOptional<FString>& S)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает S.Get(FString())
```

<a id="sym-1016878"></a>

## UE::AssetView::AreCustomPermissionListsDifferent

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 204 · function

```
bool UE::AssetView::AreCustomPermissionListsDifferent(TArray<TSharedRef<const FPathPermissionList>> * InCustomPermissionLists,TArray<TSharedRef<const FPathPermissionList>> & ExistingPermissionLists)
```

AST · строки 204–215

```
207 Если (InCustomPermissionLists == nullptr)
209   Возвращает ExistingPermissionLists.IsEmpty()
214 Возвращает !Algo::Compare(*InCustomPermissionLists, ExistingPermissionLists)
```

<a id="sym-1016879"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 218 · function

```
FAssetViewDragAndDropExtender::FPayload::FPayload(TSharedPtr<FDragDropOperation> InDragDropOp,const TArray<FName> & InPackagePaths,const TArray<FCollectionRef> & InCollectionSources)
```

Границы Ctags с фрагментами · строки 218–234

```
226 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Fill out deprecated Collections with game project Collections for backwards compatibility. Algo::TransformIf( CollectionSources, TempCollections, [](const FCollectionRef& Collection) { return Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(); }, [](const FCollectionRef& Collection) { return FCollectionNameType(Collection.Name, Collection.Type); });
233 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1016880"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload::__anon89cdee320302

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 231 · function

```
FAssetViewDragAndDropExtender::FPayload::FPayload::__anon89cdee320302(const FCollectionRef& Collection)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Возвращает Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer()
```

<a id="sym-1016881"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload::__anon89cdee320402

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 232 · function

```
FAssetViewDragAndDropExtender::FPayload::FPayload::__anon89cdee320402(const FCollectionRef& Collection)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает FCollectionNameType(Collection.Name, Collection.Type)
```

<a id="sym-1016882"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 236 · function

```
FAssetViewDragAndDropExtender::FPayload::FPayload(TSharedPtr<FDragDropOperation> InDragDropOp,const TArray<FName> & InPackagePaths,const TArray<FCollectionNameType> & InCollections)
```

Границы Ctags с фрагментами · строки 236–251

```
244 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TempCollectionSources.Reserve(Collections.Num());
246 Вызывает Algo::Transform( Collections, TempCollectionSources, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
250 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1016883"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload::__anon89cdee320502

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 249 · function

```
FAssetViewDragAndDropExtender::FPayload::FPayload::__anon89cdee320502(const FCollectionNameType& Collection)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — []
249 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-1016884"></a>

## SAssetView::ThumbnailSizeToDisplayName

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 253 · function

```
FText SAssetView::ThumbnailSizeToDisplayName(EThumbnailSize InSize)
```

AST · строки 253–272

```
255 Выбор ветви — switch (InSize)
257   Ветка EThumbnailSize::Tiny
258     Возвращает LOCTEXT("TinyThumbnailSize", "Tiny")
259   Ветка EThumbnailSize::Small
260     Возвращает LOCTEXT("SmallThumbnailSize", "Small")
261   Ветка EThumbnailSize::Medium
262     Возвращает LOCTEXT("MediumThumbnailSize", "Medium")
263   Ветка EThumbnailSize::Large
264     Возвращает LOCTEXT("LargeThumbnailSize", "Large")
265   Ветка EThumbnailSize::XLarge
266     Возвращает LOCTEXT("XLargeThumbnailSize", "X Large")
267   Ветка EThumbnailSize::Huge
268     Возвращает LOCTEXT("HugeThumbnailSize", "Huge")
269   Ветка default
270     Возвращает FText::GetEmpty()
```

<a id="sym-1016885"></a>

## FAssetViewFrontendFilterHelper::FAssetViewFrontendFilterHelper

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 277 · function

```
FAssetViewFrontendFilterHelper::FAssetViewFrontendFilterHelper(SAssetView * InAssetView)
```

AST · строки 277–291

```
278 Инициализирует — : AssetView(InAssetView) , ContentBrowserData(IContentBrowserDataModule::Get().GetSubsystem()) , FolderFilter() , bDisplayEmptyFolders(AssetView->IsShowingEmptyFolders())
283 Если (bDisplayEmptyFolders)
285   Записывает в FolderFilter.HideFolderIfEmptyFilter значение ContentBrowserData->CreateHideFolderIfEmptyFilter()
287 Иначе
289   Записывает в FolderFilter.ItemCategoryFilter значение InAssetView->DetermineItemCategoryFilter()
```

<a id="sym-1016886"></a>

## FAssetViewFrontendFilterHelper::NeedsQueryFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 293 · function

```
bool FAssetViewFrontendFilterHelper::NeedsQueryFilter()
```

AST · строки 293–296

```
295 Возвращает AssetView->OnShouldFilterItem.IsBound() || AssetView->OnShouldFilterAsset.IsBound()
```

<a id="sym-1016887"></a>

## FAssetViewFrontendFilterHelper::DoesItemPassQueryFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 298 · function

```
bool FAssetViewFrontendFilterHelper::DoesItemPassQueryFilter(const TSharedPtr<FAssetViewItem> & InItemToFilter)
```

AST · строки 298–323

```
301 Если (InItemToFilter->IsFolder())
303   Возвращает true
306 Если (AssetView->OnShouldFilterItem.IsBound() && AssetView->OnShouldFilterItem.Execute(InItemToFilter->GetItem()))
308   Возвращает false
313 Если (AssetView->OnShouldFilterAsset.IsBound())
315   Объявляет — FAssetData ItemAssetData;
316   Если (!InItemToFilter->GetItem().Legacy_TryGetAssetData(ItemAssetData) || AssetView->OnShouldFilterAsset.Execute(ItemAssetData))
318     Возвращает false
322 Возвращает true
```

<a id="sym-1016888"></a>

## FAssetViewFrontendFilterHelper::DoesItemPassFrontendFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 325 · function

```
bool FAssetViewFrontendFilterHelper::DoesItemPassFrontendFilter(const TSharedPtr<FAssetViewItem> & InItemToFilter)
```

AST · строки 325–344

```
328 Если (InItemToFilter->IsFolder())
330   Если (!ContentBrowserData->IsFolderVisible(InItemToFilter->GetItem().GetVirtualPath(), ContentBrowserUtils::GetIsFolderVisibleFlags(bDisplayEmptyFolders), FolderFilter))
332     Возвращает false
334   Возвращает true
338 Если (AssetView->IsFrontendFilterActive() && !AssetView->PassesCurrentFrontendFilter(InItemToFilter->GetItem()))
340   Возвращает false
343 Возвращает true
```

<a id="sym-1016889"></a>

## FAssetViewItemCollection::FAssetViewItemCollection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 373 · function

```
FAssetViewItemCollection::FAssetViewItemCollection()
```

AST · строки 373–378

```
375 Записывает в bShowingContentVersePath значение IAssetTools::Get().ShowingContentVersePath()
377 Вызывает IPluginManager::Get().OnPluginEdited().AddRaw(this, &FAssetViewItemCollection::OnPluginEdited)
```

<a id="sym-1016890"></a>

## FAssetViewItemCollection::~FAssetViewItemCollection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 380 · function

```
FAssetViewItemCollection::~FAssetViewItemCollection()
```

AST · строки 380–383

```
382 Вызывает IPluginManager::Get().OnPluginEdited().RemoveAll(this)
```

<a id="sym-1016891"></a>

## FAssetViewItemCollection::Num

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 386 · function

```
int32 FAssetViewItemCollection::Num() const
```

AST · строки 386–386

```
386 Возвращает NumValidItems
```

<a id="sym-1016892"></a>

## FAssetViewItemCollection::HasItemsPendingFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 389 · function

```
bool FAssetViewItemCollection::HasItemsPendingFilter()
```

AST · строки 389–393

```
392 Возвращает ItemsPendingPriorityFilter.Num() != 0 || PublishProgress < Items.Num() || ItemsPendingPriorityPublish.Num()
```

<a id="sym-1016893"></a>

## FAssetViewItemCollection::GetFilterProgress

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 396 · function

```
int32 FAssetViewItemCollection::GetFilterProgress() const
```

AST · строки 396–399

```
398 Возвращает PublishProgress
```

<a id="sym-1016894"></a>

## FAssetViewItemCollection::RefreshItemsFromBackend

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 407 · prototype

```
void FAssetViewItemCollection::RefreshItemsFromBackend(const FAssetViewContentSources & ContentSources,const FContentBrowserDataFilter & DataFilter,bool bAllowItemRecycling)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017011)

Комментарий исходника

```
Fetch all items from the given paths (sources) matching the given filter, recycling old FAssetViewItem objects.

@param bAllowItemRecycling Whether or not to allow reuse of items and therefore widgets. 
	Setting to false can avoid lots of time firing modification delegates for recursive searches.
```

<a id="sym-1016895"></a>

## FAssetViewItemCollection::FindItemForRename

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 413 · prototype

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::FindItemForRename(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016921)

Комментарий исходника

```
Find an FAssetViewItem containing the given content browser data if one exists.
Returned item should not be modified as background text processing may be operating on it.
```

<a id="sym-1016896"></a>

## FAssetViewItemCollection::CreateItemFromUser

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 419 · prototype

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::CreateItemFromUser(FContentBrowserItem && InItem,TArray<TSharedPtr<FAssetViewItem>> & FilteredAssetItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016922)

Комментарий исходника

```
Create the given item from user interaction (e.g. create asset, rename asset).
Makes the item visible immediately.
```

<a id="sym-1016897"></a>

## FAssetViewItemCollection::UpdateData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 426 · prototype

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::UpdateData(FContentBrowserItemData && InData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016923)

Комментарий исходника

```
Find an existing item or create one from an incremental data update.
If an item exists, the data in it is replaced and a callback fired to be handled by widgets bound to it.
Safe to call during threaded text filtering.
```

<a id="sym-1016898"></a>

## FAssetViewItemCollection::RemoveItemData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 433 · prototype

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::RemoveItemData(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016924)

Комментарий исходника

```
Remove the given item data from the FAssetViewItem that contains it and if that item no longer contains any data,
remove the FAssetViewItem and return it.
Safe to call during threaded text filtering.
```

<a id="sym-1016899"></a>

## FAssetViewItemCollection::RemoveItemData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 434 · prototype

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::RemoveItemData(const FContentBrowserMinimalItemData & InItemData)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016925)

<a id="sym-1016900"></a>

## FAssetViewItemCollection::RemoveItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 440 · prototype

```
void FAssetViewItemCollection::RemoveItem(const TSharedPtr<FAssetViewItem> & ToRemove)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016926)

Комментарий исходника

```
Remove the given item that was being created/renamed.
Safe to call during threaded text filtering.
```

<a id="sym-1016901"></a>

## FAssetViewItemCollection::AbortTextFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 445 · prototype

```
void FAssetViewItemCollection::AbortTextFiltering()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016928)

Комментарий исходника

```
Cancel any in progress async text filtering operation and wait for tasks to shut down.
```

<a id="sym-1016902"></a>

## FAssetViewItemCollection::ResetFilterState

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 451 · prototype

```
void FAssetViewItemCollection::ResetFilterState()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016927)

Комментарий исходника

```
Clear the filtering results of all known non-removed items to be run again with new filters.
Cancels async text filtering and waits for cancellation to complete safely.
```

<a id="sym-1016903"></a>

## FAssetViewItemCollection::StartTextFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 457 · prototype

```
void FAssetViewItemCollection::StartTextFiltering(TSharedPtr<FAssetTextFilter> TextFilter)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016929)

Комментарий исходника

```
Start filtering all items against the given text filter in the background.
Results will be fetched and merged during UpdateItemFiltering.
```

<a id="sym-1016904"></a>

## FAssetViewItemCollection::UpdateItemFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 465 · prototype

```
void FAssetViewItemCollection::UpdateItemFiltering(FAssetViewFrontendFilterHelper & InHelper,double InEndTime,TArray<TSharedPtr<FAssetViewItem>> & OutItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016935)

Комментарий исходника

```
Run main-thread filtering on items until the specified end time.

@param InTextFilter Text filter if any for launching new async text filtering tasks if necessary
@param OutItems Array to populate with new items that passed the filter if any.
```

<a id="sym-1016905"></a>

## FAssetViewItemCollection::PerformPriorityFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 473 · prototype

```
bool FAssetViewItemCollection::PerformPriorityFiltering(FAssetViewFrontendFilterHelper & Helper,TArray<TSharedPtr<FAssetViewItem>> & FilteredAssetItems)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016939)

Комментарий исходника

```
Perform filtering on any items which already existed and had been filtered when a data update was received.
Returns true if any items changed filter result.

@param FilteredAssetItems Items which have already been determined to be visible, to be updated.
```

<a id="sym-1016906"></a>

## FAssetViewItemCollection::GetShowingContentVersePath

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 476 · function

```
bool FAssetViewItemCollection::GetShowingContentVersePath() const
```

AST · строки 476–479

```
478 Возвращает bShowingContentVersePath
```

<a id="sym-1016907"></a>

## FAssetViewItemCollection::UpdateShowingContentVersePath

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 485 · prototype

```
bool FAssetViewItemCollection::UpdateShowingContentVersePath()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016941)

Комментарий исходника

```
Check if we need to update the path text of any items.
Returns true if the path text may have changed to indicate items need to be sorted and filtered again.
```

<a id="sym-1016908"></a>

## FAssetViewItemCollection::CreateItem_Locked

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 488 · function

```
int32 FAssetViewItemCollection::CreateItem_Locked(FContentBrowserItemData && InItem)
```

AST · строки 488–491

```
490 Возвращает CreateItem_Locked(FContentBrowserItem(MoveTemp(InItem)))
```

<a id="sym-1016909"></a>

## FAssetViewItemCollection::CreateItem_Locked

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 493 · function

```
int32 FAssetViewItemCollection::CreateItem_Locked(FContentBrowserItem && InItem)
```

AST · строки 493–515

```
495 Объявляет — uint32 Hash = HashItem(InItem);
496 Объявляет — TSharedPtr<FAssetViewItem> NewItem = MakeShared<FAssetViewItem>(Items.Num(), MoveTemp(InItem));
497 Вызывает NewItem->ConfigureAssetPathText(bShowingContentVersePath)
498 Если (TextFilterTask.IsValid() && bCompiledTextFilterRequiresVersePaths)
500   Вызывает NewItem->CacheVersePathTextForTextFiltering()
502 Вызывает Items.Add(MoveTemp(NewItem))
503 Вызывает FilterState.AddZeroed(1)
504 Операция — ++NumValidItems
505 Если (!RefreshLookup())
508   Если (Lookup.GetIndexSize() < (uint32)Items.Num())
510     Вызывает Lookup.Resize(Items.Max())
512   Вызывает Lookup.Add(Hash, Items.Num() - 1)
514 Возвращает Items.Num() - 1
```

<a id="sym-1016910"></a>

## FAssetViewItemCollection::HashItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 517 · function

```
uint32 FAssetViewItemCollection::HashItem(const FContentBrowserItem & Item)
```

AST · строки 517–521

```
519 Вызывает check(Item.IsValid())
520 Возвращает GetTypeHash(Item.GetVirtualPath())
```

<a id="sym-1016911"></a>

## FAssetViewItemCollection::HashItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 522 · function

```
uint32 FAssetViewItemCollection::HashItem(const FContentBrowserItemData & Item)
```

AST · строки 522–526

```
524 Вызывает check(Item.IsValid())
525 Возвращает GetTypeHash(Item.GetVirtualPath())
```

<a id="sym-1016912"></a>

## FAssetViewItemCollection::HashItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 527 · function

```
uint32 FAssetViewItemCollection::HashItem(const FContentBrowserMinimalItemData & Item)
```

AST · строки 527–531

```
529 Вызывает check(!Item.GetVirtualPath().IsNone())
530 Возвращает GetTypeHash(Item.GetVirtualPath())
```

<a id="sym-1016913"></a>

## FAssetViewItemCollection::IsItemValid

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 533 · function

```
bool FAssetViewItemCollection::IsItemValid(int32 ItemIndex)
```

AST · строки 533–536

```
535 Возвращает Items[ItemIndex].IsValid() && FilterState[ItemIndex].Removed == false
```

<a id="sym-1016914"></a>

## FAssetViewItemCollection::AsyncFilterText

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 544 · prototype

```
FTextFilterResult FAssetViewItemCollection::AsyncFilterText(int32 StartIndex,int32 MaxItems) const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016931)

<a id="sym-1016915"></a>

## FAssetViewItemCollection::ItemPassedAllFilters

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 546 · function

```
bool FAssetViewItemCollection::ItemPassedAllFilters(int32 Index) const
```

AST · строки 546–549

```
548 Возвращает !FilterState[Index].Removed && FilterState[Index].PassedFrontendFilter && (bAllItemsPassedTextFilter || FilterState[Index].PassedTextFilter)
```

<a id="sym-1016916"></a>

## FAssetViewItemCollection::MarkItemRemoved

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 551 · function

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::MarkItemRemoved(int32 Index)
```

AST · строки 551–559

```
553 Вызывает check(Items[Index].IsValid() && !FilterState[Index].Removed)
554 Операция — --NumValidItems
555 Записывает в bItemsPendingRemove значение true
556 Записывает в FilterState[Index].Removed значение true
558 Возвращает Items[Index]
```

<a id="sym-1016917"></a>

## FAssetViewItemCollection::RefreshLookup

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 565 · prototype

```
bool FAssetViewItemCollection::RefreshLookup()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016919)

Комментарий исходника

```
If the number of stored items has grown beyond the bounds of Lookup, rebuild it with larger hash 
@return true if the lookup was rebuilt
```

<a id="sym-1016918"></a>

## FAssetViewItemCollection::OnPluginEdited

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 567 · function

```
void FAssetViewItemCollection::OnPluginEdited(IPlugin & InPlugin)
```

Выполняет присваивание bShouldInvalidateVersePaths из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 567–571

```
570 Записывает в bShouldInvalidateVersePaths значение true
```

<a id="sym-1016919"></a>

## FAssetViewItemCollection::RefreshLookup

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 628 · function

```
bool FAssetViewItemCollection::RefreshLookup()
```

AST · строки 628–647

```
630 Объявляет — uint32 HashSize = FDefaultSparseSetAllocator::GetNumberOfHashBuckets(Items.Num());
631 Если (Lookup.GetHashSize() < HashSize)
633   Вызывает Lookup.Clear(HashSize, Items.Max())
634   Вызывает ParallelFor(TEXT("FAssetViewItemCollection::RefreshLookup"), Items.Num(), 16 * 1024, [this](int32 ItemIndex){ if (!IsItemValid(ItemIndex)) { return; } const TSharedPtr<FAssetViewItem> Item = Items[ItemIndex]; uint32 Hash = HashItem(Item->GetItem()); Lookup.Add_Concurrent(Hash, ItemIndex); }, UE::AssetView::AllowParallelism ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
644   Возвращает true
646 Возвращает false
```

<a id="sym-1016920"></a>

## FAssetViewItemCollection::RefreshLookup::__anon89cdee320602

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 634 · function

```
FAssetViewItemCollection::RefreshLookup::__anon89cdee320602(int32 ItemIndex)
```

Лямбда AST · строки 634–643

```
634 Захват лямбды — [this]
635 Если (!IsItemValid(ItemIndex))
637   Завершает вызов без значения
640 Объявляет — const TSharedPtr<FAssetViewItem> Item = Items[ItemIndex];
641 Объявляет — uint32 Hash = HashItem(Item->GetItem());
642 Вызывает Lookup.Add_Concurrent(Hash, ItemIndex)
```

<a id="sym-1016921"></a>

## FAssetViewItemCollection::FindItemForRename

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 649 · function

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::FindItemForRename(const FContentBrowserItem & InItem)
```

AST · строки 649–663

```
651 Объявляет — const uint32 Hash = HashItem(InItem);
652 Объявляет — FContentBrowserItemKey ItemKey(InItem);
653 Цикл — for (uint32 It = Lookup.First(Hash); Lookup.IsValid(It); It = Lookup.Next(It))
655   Если (IsItemValid(It) && ItemKey == FContentBrowserItemKey(Items[It]->GetItem()))
657     Вызывает checkf(FilterState[It].Published, TEXT("Only items which have been made visible in the UI should be available for renaming to maintain thread safety with async text filtering."))
659     Возвращает Items[It]
662 Возвращает {}
```

<a id="sym-1016922"></a>

## FAssetViewItemCollection::CreateItemFromUser

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 665 · function

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::CreateItemFromUser(FContentBrowserItem && InItem,TArray<TSharedPtr<FAssetViewItem>> & FilteredAssetItems)
```

AST · строки 665–679

```
667 Объявляет — int32 Index;
669 Объявляет — FWriteScopeLock Guard(Lock);
670 Записывает в Index значение CreateItem_Locked(MoveTemp(InItem))
673 Записывает в FilterState[Index].PassedFrontendFilter значение true
674 Записывает в FilterState[Index].PassedTextFilter значение true
675 Записывает в FilterState[Index].Published значение true
676 Записывает в FilterState[Index].PriorityFiltered значение true
677 Вызывает FilteredAssetItems.Add(Items[Index])
678 Возвращает Items[Index]
```

<a id="sym-1016923"></a>

## FAssetViewItemCollection::UpdateData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 681 · function

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::UpdateData(FContentBrowserItemData && InData)
```

AST · строки 681–715

```
683 Объявляет — const uint32 Hash = HashItem(InData);
684 Объявляет — FContentBrowserItemKey ItemKey(InData);
685 Объявляет — int32 ExistingItemIndex = INDEX_NONE;
686 Цикл — for (uint32 It = Lookup.First(Hash); Lookup.IsValid(It); It = Lookup.Next(It))
688   Если (IsItemValid(It) && ItemKey == FContentBrowserItemKey(Items[It]->GetItem()))
690     Записывает в ExistingItemIndex значение It
691     Выходит из ближайшего цикла или switch — break;
695 Если (ExistingItemIndex != INDEX_NONE)
697   Объявляет — FWriteScopeLock Guard(Lock);
699   Вызывает Items[ExistingItemIndex]->AppendItemData(MoveTemp(InData))
700   Вызывает Items[ExistingItemIndex]->BroadcastItemDataChanged()
701   Вызывает check(!FilterState[ExistingItemIndex].Removed)
703 Иначе
705   Объявляет — FWriteScopeLock Guard(Lock);
706   Записывает в ExistingItemIndex значение CreateItem_Locked(MoveTemp(InData))
709 Если (ExistingItemIndex < PublishProgress)
712   Вызывает ItemsPendingPriorityFilter.Add(ExistingItemIndex)
714 Возвращает Items[ExistingItemIndex]
```

<a id="sym-1016924"></a>

## FAssetViewItemCollection::RemoveItemData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 717 · function

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::RemoveItemData(const FContentBrowserItemData & InItemData)
```

AST · строки 717–720

```
719 Возвращает RemoveItemData(FContentBrowserMinimalItemData(InItemData))
```

<a id="sym-1016925"></a>

## FAssetViewItemCollection::RemoveItemData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 722 · function

```
TSharedPtr<FAssetViewItem> FAssetViewItemCollection::RemoveItemData(const FContentBrowserMinimalItemData & InItemData)
```

AST · строки 722–754

```
724 Объявляет — const uint32 Hash = HashItem(InItemData);
725 Объявляет — FContentBrowserItemKey ItemKey(InItemData.GetItemType(), InItemData.GetVirtualPath(), InItemData.GetDataSource());
726 Цикл — for (uint32 It = Lookup.First(Hash); Lookup.IsValid(It); It = Lookup.Next(It))
728   Если (IsItemValid(It) && ItemKey == FContentBrowserItemKey(Items[It]->GetItem()))
730     Объявляет — TSharedRef<FAssetViewItem> ItemToRemove = Items[It].ToSharedRef();
734     Объявляет — FWriteScopeLock Guard(Lock);
735     Вызывает ItemToRemove->RemoveItemData(InItemData)
739     Если (ItemToRemove->GetItem().IsValid())
741       Возвращает {}
745     Если (It < (uint32)PublishProgress)
747       Вызывает ItemsPendingPriorityFilter.Add(It)
749     Вызывает Lookup.Remove(Hash, It)
750     Возвращает MarkItemRemoved(It)
753 Возвращает {}
```

<a id="sym-1016926"></a>

## FAssetViewItemCollection::RemoveItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 757 · function

```
void FAssetViewItemCollection::RemoveItem(const TSharedPtr<FAssetViewItem> & ToRemove)
```

AST · строки 757–776

```
760 Объявляет — const uint32 Hash = HashItem(ToRemove->GetItem());
761 Цикл — for (uint32 It = Lookup.First(Hash); Lookup.IsValid(It); It = Lookup.Next(It))
763   Если (Items[It] == ToRemove)
765     Вызывает check(!FilterState[It].Removed)
766     Вызывает Lookup.Remove(Hash, It)
768     Если (It < (uint32)PublishProgress)
770       Вызывает ItemsPendingPriorityFilter.Add(It)
772     Вызывает MarkItemRemoved(It)
773     Завершает вызов без значения
```

<a id="sym-1016927"></a>

## FAssetViewItemCollection::ResetFilterState

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 778 · function

```
void FAssetViewItemCollection::ResetFilterState()
```

AST · строки 778–814

```
780 Вызывает check(!TextFilterTask.IsValid())
782 Если (bItemsPendingRemove)
784   Цикл — for (int32 i=0; i < Items.Num(); ++i)
786     Если (FilterState[i].Removed)
788       Вызывает Items[i].Reset()
791   Записывает в bItemsPendingRemove значение false
794 Записывает в ShouldCancelTextFiltering значение true
796 Вызывает ItemsPendingPriorityPublish.Reset()
797 Вызывает FilterState.Reset()
798 Вызывает FilterState.AddZeroed(Items.Num())
799 Записывает в FrontendFilterProgress значение 0
800 Записывает в PublishProgress значение 0
801 Записывает в TextFilterProgress значение 0
804 Если (Items.Num() != NumValidItems)
806   Цикл — for (int32 i=0; i < Items.Num(); ++i)
808     Если (!Items[i].IsValid())
810       Записывает в FilterState[i].Removed значение true
```

<a id="sym-1016928"></a>

## FAssetViewItemCollection::AbortTextFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 816 · function

```
void FAssetViewItemCollection::AbortTextFiltering()
```

AST · строки 816–825

```
818 Записывает в ShouldCancelTextFiltering значение true
820 Цикл с условием — while (TextFilterTask.IsValid())
822   Вызывает TextFilterTask.Wait()
823   Записывает в TextFilterTask значение TextFilterTask.GetResult().Next
```

<a id="sym-1016929"></a>

## FAssetViewItemCollection::StartTextFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 827 · function

```
void FAssetViewItemCollection::StartTextFiltering(TSharedPtr<FAssetTextFilter> TextFilter)
```

AST · строки 827–864

```
830 Вызывает check(!TextFilterTask.IsValid())
832 Записывает в ShouldCancelTextFiltering значение false
833 Если (!TextFilter.IsValid() || TextFilter->IsEmpty())
835   Вызывает CompiledTextFilter.Reset()
836   Записывает в bCompiledTextFilterRequiresVersePaths значение false
837   Записывает в bAllItemsPassedTextFilter значение true
838   Завершает вызов без значения
841 Записывает в CompiledTextFilter значение TextFilter->Compile()
842 Записывает в bCompiledTextFilterRequiresVersePaths значение bShowingContentVersePath
843 Записывает в bAllItemsPassedTextFilter значение false
845 Если (UE::AssetView::AllowAsync)
848   Если (bCompiledTextFilterRequiresVersePaths)
850     Перебор — for (const TSharedPtr<FAssetViewItem>& Item : Items)
852       Если (Item.IsValid())
854         Вызывает Item->CacheVersePathTextForTextFiltering()
859   Объявляет — const int32 MaxItemsPerTask = UE::AssetView::GetMaxTextFilterItemBatch();
860   Записывает в TextFilterTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, MaxItemsPerTask]() { return AsyncFilterText(0, MaxItemsPerTask); })
```

<a id="sym-1016930"></a>

## FAssetViewItemCollection::StartTextFiltering::__anon89cdee320702

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 860 · function

```
FAssetViewItemCollection::StartTextFiltering::__anon89cdee320702()
```

Лямбда AST · строки 860–862

```
860 Захват лямбды — [this, MaxItemsPerTask]
861 Возвращает AsyncFilterText(0, MaxItemsPerTask)
```

<a id="sym-1016931"></a>

## FAssetViewItemCollection::AsyncFilterText

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 866 · function

```
FAssetViewItemCollection::FTextFilterResult FAssetViewItemCollection::AsyncFilterText(int32 StartIndex,int32 InMaxItems) const
```

AST · строки 866–914

```
868 Если (ShouldCancelTextFiltering)
870   Возвращает FTextFilterResult{ StartIndex, {}, {} }
873 Объявляет — FReadScopeLock Guard(Lock);
876 Объявляет — int32 NumItemsToFilter = FMath::Min(InMaxItems, Items.Num() - StartIndex);
878 Объявляет — TBitArray<> MergedResult;
879 Вызывает MergedResult.Add(false, NumItemsToFilter)
881 Объявляет — constexpr int32 MinThreadWorkSize = 1024;
882 Объявляет — TArray<FCompiledAssetTextFilter> Contexts;
883 Объявляет — auto CreateContext = [this](int32 ContextIndex, int32 NumContexts) { return CompiledTextFilter->CloneForThreading(); };
886 Объявляет — auto DoWork = [&MergedResult, StartIndex, this](FCompiledAssetTextFilter& Filter, int32 TaskIndex) { const TSharedPtr<FAssetViewItem>& Item = Items[StartIndex + TaskIndex]; bool bPasses = Item.IsValid() && (bCompiledTextFilterRequiresVersePaths ? Filter.PassesFilter(Item->GetItem(), Item->GetVersePathTextForTextFiltering().ToString()) : Filter.PassesFilter(Item->GetItem())); if (bPasses) { MergedResult[TaskIndex].AtomicSet(true); } };
897 Вызывает ParallelForWithTaskContext(TEXT("AssetViewTextFiltering"), Contexts, NumItemsToFilter, MinThreadWorkSize, CreateContext, DoWork, UE::AssetView::AllowParallelism ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
900 Объявляет — int32 NextStartIndex = StartIndex + NumItemsToFilter;
902 Объявляет — bool bContinue = NextStartIndex < Items.Num() && UE::AssetView::AllowAsync && !ShouldCancelTextFiltering;
903 Объявляет — UE::Tasks::TTask<FTextFilterResult> NextTask;
904 Если (bContinue)
906   Возвращает FTextFilterResult{ StartIndex, MoveTemp(MergedResult), UE::Tasks::Launch( UE_SOURCE_LOCATION, [this, NextStartIndex, InMaxItems]() { return AsyncFilterText(NextStartIndex, InMaxItems); }) }
910 Иначе
912   Возвращает FTextFilterResult{ StartIndex, MoveTemp(MergedResult), {} }
```

<a id="sym-1016932"></a>

## FAssetViewItemCollection::AsyncFilterText::__anon89cdee320802

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 883 · function

```
FAssetViewItemCollection::AsyncFilterText::__anon89cdee320802(int32 ContextIndex, int32 NumContexts)
```

Лямбда AST · строки 883–885

```
883 Захват лямбды — [this]
884 Возвращает CompiledTextFilter->CloneForThreading()
```

<a id="sym-1016933"></a>

## FAssetViewItemCollection::AsyncFilterText::__anon89cdee320902

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 886 · function

```
FAssetViewItemCollection::AsyncFilterText::__anon89cdee320902(FCompiledAssetTextFilter& Filter, int32 TaskIndex)
```

Лямбда AST · строки 886–896

```
886 Захват лямбды — [&MergedResult, StartIndex, this]
887 Объявляет — const TSharedPtr<FAssetViewItem>& Item = Items[StartIndex + TaskIndex];
888 Объявляет — bool bPasses = Item.IsValid() && (bCompiledTextFilterRequiresVersePaths ? Filter.PassesFilter(Item->GetItem(), Item->GetVersePathTextForTextFiltering().ToString()) : Filter.PassesFilter(Item->GetItem()));
892 Если (bPasses)
894   Вызывает MergedResult[TaskIndex].AtomicSet(true)
```

<a id="sym-1016934"></a>

## FAssetViewItemCollection::AsyncFilterText::__anon89cdee320a02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 908 · function

```
FAssetViewItemCollection::AsyncFilterText::__anon89cdee320a02()
```

Лямбда AST · строки 908–908

```
908 Захват лямбды — [this, NextStartIndex, InMaxItems]
908 Возвращает AsyncFilterText(NextStartIndex, InMaxItems)
```

<a id="sym-1016935"></a>

## FAssetViewItemCollection::UpdateItemFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 916 · function

```
void FAssetViewItemCollection::UpdateItemFiltering(FAssetViewFrontendFilterHelper & InHelper,double InEndTime,TArray<TSharedPtr<FAssetViewItem>> & OutItems)
```

AST · строки 916–1053

```
919 Если (ItemsPendingPriorityFilter.Num())
921   Вызывает PerformPriorityFiltering(InHelper, OutItems)
924 Объявляет — const bool bNeedsQueryFilter = InHelper.NeedsQueryFilter();
925 Тело цикла — do
927   Объявляет — constexpr int FilterBatchSize = 128;
928   Объявляет — const int32 End = FMath::Min(FrontendFilterProgress + FilterBatchSize, Items.Num());
931   Если (bNeedsQueryFilter)
933     Цикл — for (int32 Index = FrontendFilterProgress; Index < End; ++Index)
935       Если (FilterState[Index].Removed || FilterState[Index].PriorityFiltered)
937         Переходит к следующей итерации — continue;
939       Если (!InHelper.DoesItemPassQueryFilter(Items[Index]))
942         Вызывает MarkItemRemoved(Index)
946   Цикл — for (int32 Index = FrontendFilterProgress; Index < End; ++Index)
948     Если (FilterState[Index].Removed || FilterState[Index].PriorityFiltered)
950       Переходит к следующей итерации — continue;
953     Если (InHelper.DoesItemPassFrontendFilter(Items[Index]))
955       Записывает в FilterState[Index].PassedFrontendFilter значение true
959   Если (!bAllItemsPassedTextFilter)
961     Вызывает check(CompiledTextFilter.IsValid())
963     Объявляет — auto MergeTextFilterResult = [this](FTextFilterResult Result) { TextFilterTask = MoveTemp(Result.Next); TextFilterProgress = Result.StartIndex + Result.Results.Num(); for (TConstSetBitIterator<> It(Result.Results); It; ++It) { int32 ItemIndex = Result.StartIndex + It.GetIndex(); if (!FilterState[ItemIndex].PriorityFiltered) { FilterState[ItemIndex].PassedTextFilter = true; } } };
977     Если (TextFilterTask.IsValid() && TextFilterTask.IsCompleted())
979       Вызывает MergeTextFilterResult(MoveTemp(TextFilterTask.GetResult()))
982     Объявляет — auto CacheVersePathTextForTextFiltering = [this]() { // Verse paths need to be computed on the game thread at the moment. if (bCompiledTextFilterRequiresVersePaths) { for (int32 Index = TextFilterProgress; Index < Items.Num(); ++Index) { if (Items[Index].IsValid()) { Items[Index]->CacheVersePathTextForTextFiltering(); } } } };
997     Если (!TextFilterTask.IsValid() && TextFilterProgress < Items.Num() && UE::AssetView::AllowAsync)
999       Вызывает CacheVersePathTextForTextFiltering()
1002       Записывает в TextFilterTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, StartIndex = TextFilterProgress]() { return AsyncFilterText(StartIndex, UE::AssetView::GetMaxTextFilterItemBatch()); })
1009     Если (!UE::AssetView::AllowAsync && !TextFilterTask.IsValid() && TextFilterProgress < Items.Num())
1011       Вызывает CacheVersePathTextForTextFiltering()
1013       Объявляет — FTextFilterResult Result = AsyncFilterText(TextFilterProgress, UE::AssetView::GetMaxTextFilterItemBatch());
1014       Вызывает MergeTextFilterResult(Result)
1018   Записывает в FrontendFilterProgress значение End
925 Условие продолжения — (FPlatformTime::Seconds() < InEndTime && FrontendFilterProgress < Items.Num())
1022 Объявляет — int32 CanPublish = FMath::Min(FrontendFilterProgress, bAllItemsPassedTextFilter ? Items.Num() : TextFilterProgress);
1023 Цикл — for (int32 i = PublishProgress; i < CanPublish; ++i)
1025   Если (!FilterState[i].PriorityFiltered && ensureMsgf(!FilterState[i].Published, TEXT("Standard-publish item %d was already published. PublishProgress: %d CanPublish: %d"), i, PublishProgress, CanPublish))
1027     Объявляет — const bool bPublish = ItemPassedAllFilters(i);
1028     Записывает в FilterState[i].Published значение bPublish
1029     Если (bPublish)
1031       Вызывает OutItems.Add(Items[i])
1037 Перебор — for (int32 Index : ItemsPendingPriorityPublish)
1039   Если (ensureMsgf(!FilterState[Index].Published, TEXT("Priority-publish item %d was already published. PublishProgress: %d CanPublish: %d"), Index, PublishProgress, CanPublish))
1042     Объявляет — const bool bPublish = ItemPassedAllFilters(Index);
1043     Записывает в FilterState[Index].Published значение bPublish
1044     Если (bPublish)
1046       Вызывает OutItems.Add(Items[Index])
1050 Вызывает ItemsPendingPriorityPublish.Reset()
1052 Записывает в PublishProgress значение CanPublish
```

<a id="sym-1016936"></a>

## FAssetViewItemCollection::UpdateItemFiltering::__anon89cdee320b02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 963 · function

```
FAssetViewItemCollection::UpdateItemFiltering::__anon89cdee320b02(FTextFilterResult Result)
```

Лямбда AST · строки 963–975

```
963 Захват лямбды — [this]
964 Записывает в TextFilterTask значение MoveTemp(Result.Next)
965 Записывает в TextFilterProgress значение Result.StartIndex + Result.Results.Num()
967 Цикл — for (TConstSetBitIterator<> It(Result.Results); It; ++It)
969   Объявляет — int32 ItemIndex = Result.StartIndex + It.GetIndex();
970   Если (!FilterState[ItemIndex].PriorityFiltered)
972     Записывает в FilterState[ItemIndex].PassedTextFilter значение true
```

<a id="sym-1016937"></a>

## FAssetViewItemCollection::UpdateItemFiltering::__anon89cdee320c02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 983 · function

```
FAssetViewItemCollection::UpdateItemFiltering::__anon89cdee320c02()
```

Лямбда AST · строки 983–995

```
982 Захват лямбды — [this]
985 Если (bCompiledTextFilterRequiresVersePaths)
987   Цикл — for (int32 Index = TextFilterProgress; Index < Items.Num(); ++Index)
989     Если (Items[Index].IsValid())
991       Вызывает Items[Index]->CacheVersePathTextForTextFiltering()
```

<a id="sym-1016938"></a>

## FAssetViewItemCollection::UpdateItemFiltering::__anon89cdee320d02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1003 · function

```
FAssetViewItemCollection::UpdateItemFiltering::__anon89cdee320d02()
```

Лямбда AST · строки 1003–1005

```
1003 Захват лямбды — [this, StartIndex = TextFilterProgress]
1004 Возвращает AsyncFilterText(StartIndex, UE::AssetView::GetMaxTextFilterItemBatch())
```

<a id="sym-1016939"></a>

## FAssetViewItemCollection::PerformPriorityFiltering

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1055 · function

```
bool FAssetViewItemCollection::PerformPriorityFiltering(FAssetViewFrontendFilterHelper & Helper,TArray<TSharedPtr<FAssetViewItem>> & FilteredAssetItems)
```

AST · строки 1055–1152

```
1058 Объявляет — int32 PrevNum = FilteredAssetItems.Num();
1059 Если (ItemsPendingPriorityFilter.Num())
1061   Объявляет — const bool bRunQueryFilter = Helper.NeedsQueryFilter();
1062   Если (bRunQueryFilter)
1064     Перебор — for (int32 Index : ItemsPendingPriorityFilter)
1066       Если (FilterState[Index].Removed)
1068         Переходит к следующей итерации — continue;
1070       Если (!Helper.DoesItemPassQueryFilter(Items[Index]))
1073         Вызывает MarkItemRemoved(Index)
1077   Перебор — for (int32 Index : ItemsPendingPriorityFilter)
1079     Если (FilterState[Index].Removed)
1081       Переходит к следующей итерации — continue;
1085     Записывает в FilterState[Index].PassedFrontendFilter значение Helper.DoesItemPassFrontendFilter(Items[Index])
1088   Если (!bAllItemsPassedTextFilter)
1090     Вызывает check(CompiledTextFilter.IsValid())
1092     Перебор — for (int32 Index : ItemsPendingPriorityFilter)
1094       Если (FilterState[Index].Removed)
1096         Переходит к следующей итерации — continue;
1099       Объявляет — bool bPassed = bCompiledTextFilterRequiresVersePaths ? CompiledTextFilter->PassesFilter(Items[Index]->GetItem(), Items[Index]->GetVersePathTextForTextFiltering().ToString()) : CompiledTextFilter->PassesFilter(Items[Index]->GetItem());
1102       Записывает в FilterState[Index].PassedTextFilter значение bPassed
1106   Объявляет — TSet<TSharedPtr<FAssetViewItem>> ToRemove;
1107   Перебор — for (int32 Index : ItemsPendingPriorityFilter)
1109     Если (Index >= PublishProgress)
1112       Переходит к следующей итерации — continue;
1116     Записывает в FilterState[Index].PriorityFiltered значение true
1117     Объявляет — const bool bPublish = !FilterState[Index].Removed && FilterState[Index].PassedFrontendFilter && (bAllItemsPassedTextFilter || FilterState[Index].PassedTextFilter);
1120     Если (FilterState[Index].Published && !bPublish)
1123       Вызывает ToRemove.Add(Items[Index])
1125     Иначе
1125       Если (!FilterState[Index].Published && bPublish)
1129         Вызывает ItemsPendingPriorityPublish.Add(Index)
1133   Вызывает FilteredAssetItems.SetNum(Algo::StableRemoveIf( FilteredAssetItems, [&ToRemove](const TSharedPtr<FAssetViewItem> Item) { return ToRemove.Contains(Item); }))
1136   Вызывает ItemsPendingPriorityFilter.Reset()
1139 Если (bItemsPendingRemove)
1141   Объявляет — FWriteScopeLock Guard(Lock);
1142   Цикл — for (int32 i=0; i < Items.Num(); ++i)
1144     Если (FilterState[i].Removed && Items[i].IsValid())
1146       Вызывает Items[i].Reset()
1149   Записывает в bItemsPendingRemove значение false
1151 Возвращает PrevNum != FilteredAssetItems.Num()
```

<a id="sym-1016940"></a>

## FAssetViewItemCollection::PerformPriorityFiltering::__anon89cdee320e02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1134 · function

```
FAssetViewItemCollection::PerformPriorityFiltering::__anon89cdee320e02(const TSharedPtr<FAssetViewItem> Item)
```

Лямбда AST · строки 1134–1134

```
1134 Захват лямбды — [&ToRemove]
1134 Возвращает ToRemove.Contains(Item)
```

<a id="sym-1016941"></a>

## FAssetViewItemCollection::UpdateShowingContentVersePath

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1154 · function

```
bool FAssetViewItemCollection::UpdateShowingContentVersePath()
```

AST · строки 1154–1192

```
1156 Объявляет — bool bInvalidateAssetPathText = false;
1158 Объявляет — const bool bNewShowingContentVersePath = IAssetTools::Get().ShowingContentVersePath();
1159 Если (bShowingContentVersePath != bNewShowingContentVersePath)
1161   Записывает в bShowingContentVersePath значение bNewShowingContentVersePath
1163   Записывает в bInvalidateAssetPathText значение true
1166 Если (bShouldInvalidateVersePaths)
1168   Записывает в bShouldInvalidateVersePaths значение false
1170   Если (bShowingContentVersePath)
1172     Записывает в bInvalidateAssetPathText значение true
1176 Если (bInvalidateAssetPathText)
1179   Объявляет — FWriteScopeLock Guard(Lock);
1180   Перебор — for (const TSharedPtr<FAssetViewItem>& Item : Items)
1182     Если (Item.IsValid())
1184       Вызывает Item->ConfigureAssetPathText(bShowingContentVersePath)
1185       Вызывает Item->BroadcastItemDataChanged()
1188   Возвращает true
1191 Возвращает false
```

<a id="sym-1016942"></a>

## SAssetView::SAssetView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1197 · function

```
SAssetView::SAssetView()
```

AST · строки 1197–1201

```
1198 Инициализирует — : Items(MakePimpl<FAssetViewItemCollection>())
1199 Пустое тело функции.
```

<a id="sym-1016943"></a>

## SAssetView::~SAssetView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1203 · function

```
SAssetView::~SAssetView()
```

AST · строки 1203–1242

```
1205 Если (IContentBrowserDataModule* ContentBrowserDataModule = IContentBrowserDataModule::GetPtr())
1207   Если (UContentBrowserDataSubsystem* ContentBrowserData = ContentBrowserDataModule->GetSubsystem())
1209     Вызывает ContentBrowserData->OnItemDataUpdated().RemoveAll(this)
1210     Вызывает ContentBrowserData->OnItemDataRefreshed().RemoveAll(this)
1211     Вызывает ContentBrowserData->OnItemDataDiscoveryComplete().RemoveAll(this)
1216 Вызывает UContentBrowserSettings::OnSettingChanged().RemoveAll(this)
1218 Объявляет — TSet<TSharedPtr<ICollectionContainer>> UniqueCollectionContainers;
1219 Перебор — for (const FCollectionRef& Collection : ContentSources.GetCollections())
1221   Объявляет — bool bIsAlreadyInSet = false;
1222   Вызывает UniqueCollectionContainers.Add(Collection.Container, &bIsAlreadyInSet)
1223   Если (!bIsAlreadyInSet)
1225     Вызывает Collection.Container->OnAssetsAddedToCollection().RemoveAll(this)
1226     Вызывает Collection.Container->OnAssetsRemovedFromCollection().RemoveAll(this)
1227     Вызывает Collection.Container->OnCollectionRenamed().RemoveAll(this)
1228     Вызывает Collection.Container->OnCollectionUpdated().RemoveAll(this)
1232 Если ( FrontendFilters.IsValid() )
1235   Вызывает FrontendFilters->OnChanged().RemoveAll( this )
1238 Если (TextFilter.IsValid())
1240   Вызывает TextFilter->OnChanged().RemoveAll(this)
```

<a id="sym-1016944"></a>

## SAssetView::Construct

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1245 · function

```
void SAssetView::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 1245–1683

```
1247 Записывает в ViewCorrelationGuid значение FGuid::NewGuid()
1249 Записывает в InitialNumAmortizedTasks значение 0
1250 Записывает в TotalAmortizeTime значение 0
1251 Записывает в AmortizeStartTime значение 0
1252 Записывает в MaxSecondsPerFrame значение 0.015f
1254 Записывает в bFillEmptySpaceInTileView значение InArgs._FillEmptySpaceInTileView
1255 Записывает в FillScale значение 1.0f
1257 Записывает в bShowRedirectors значение InArgs._ShowRedirectors
1258 Записывает в bLastShowRedirectors значение bShowRedirectors.Get(false)
1260 Вызывает ThumbnailHintFadeInSequence.JumpToStart()
1261 Вызывает ThumbnailHintFadeInSequence.AddCurve(0, 0.5f, ECurveEaseFunction::Linear)
1263 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1264 Вызывает ContentBrowserData->OnItemDataUpdated().AddSP(this, &SAssetView::HandleItemDataUpdated)
1265 Вызывает ContentBrowserData->OnItemDataRefreshed().AddSP(this, &SAssetView::RequestSlowFullListRefresh)
1266 Вызывает ContentBrowserData->OnItemDataDiscoveryComplete().AddSP(this, &SAssetView::HandleItemDataDiscoveryComplete)
1267 Вызывает FilterCacheID.Initialaze(ContentBrowserData)
1270 Вызывает UContentBrowserSettings::OnSettingChanged().AddSP(this, &SAssetView::HandleSettingChanged)
1272 Записывает в ThumbnailSizes значение TMap<EAssetViewType::Type, EThumbnailSize> { {EAssetViewType::List, InArgs._InitialThumbnailSize}, {EAssetViewType::Tile, InArgs._InitialThumbnailSize}, // Force only the column default to be tiny like the older CB {EAssetViewType::Column, EThumbnailSize::Tiny}, {EAssetViewType::Custom, InArgs._InitialThumbnailSize}, // Set a default for this case even though it should never land here {EAssetViewType::MAX, InArgs._InitialThumbnailSize} }
1284 Объявляет — FDisplayMetrics DisplayMetrics;
1285 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics( DisplayMetrics )
1287 Объявляет — const FIntPoint DisplaySize( DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top );
1291 Записывает в ThumbnailScaleRangeScalar значение (float)DisplaySize.Y / 2160.f
1294 Записывает в AssetThumbnailPool значение UThumbnailManager::Get().GetSharedThumbnailPool()
1295 Записывает в NumOffscreenThumbnails значение 64
1296 Записывает в ListViewThumbnailResolution значение 256
1297 Записывает в ListViewThumbnailPadding значение UE::Editor::ContentBrowser::IsNewStyleEnabled() ? 2 : 4
1298 Записывает в TileViewThumbnailResolution значение 256
1299 Записывает в TileViewThumbnailPadding значение 9
1302 Объявляет — const int32 MaxTileViewThumbnailSize = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? 160 : 150;
1304 Записывает в TileViewThumbnailSize значение MaxTileViewThumbnailSize
1306 Объявляет — const int32 MaxListViewThumbnailViewSize = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? 160 : 64;
1308 Записывает в ListViewThumbnailSize значение MaxListViewThumbnailViewSize
1310 Записывает в TileViewNameHeight значение 50
1313 Если (InArgs._InitialViewType >= 0 && InArgs._InitialViewType < EAssetViewType::MAX)
1315   Записывает в CurrentViewType значение InArgs._InitialViewType
1317 Иначе
1319   Записывает в CurrentViewType значение EAssetViewType::Tile
1322 Вызывает UpdateThumbnailSizeValue()
1323 Записывает в MinThumbnailScale значение 0.2f * ThumbnailScaleRangeScalar
1324 Записывает в MaxThumbnailScale значение 1.9f * ThumbnailScaleRangeScalar
1326 Записывает в SortManager значение MakeShared<FAssetViewSortManager>()
1328 Записывает в bCanShowClasses значение InArgs._CanShowClasses
1330 Записывает в bCanShowFolders значение InArgs._CanShowFolders
1332 Записывает в bCanShowReadOnlyFolders значение InArgs._CanShowReadOnlyFolders
1334 Записывает в bFilterRecursivelyWithBackendFilter значение InArgs._FilterRecursivelyWithBackendFilter
1336 Записывает в bCanShowRealTimeThumbnails значение InArgs._CanShowRealTimeThumbnails
1338 Записывает в bCanShowDevelopersFolder значение InArgs._CanShowDevelopersFolder
1340 Записывает в bCanShowFavorites значение InArgs._CanShowFavorites
1342 Записывает в SelectionMode значение InArgs._SelectionMode
1344 Записывает в bShowPathInColumnView значение InArgs._ShowPathInColumnView
1345 Записывает в bShowTypeInColumnView значение InArgs._ShowTypeInColumnView
1346 Записывает в bShowAssetAccessSpecifier значение InArgs._ShowAssetAccessSpecifier
1347 Записывает в bSortByPathInColumnView значение bShowPathInColumnView && InArgs._SortByPathInColumnView
1348 Записывает в bShowTypeInTileView значение InArgs._ShowTypeInTileView
1349 Записывает в bForceShowEngineContent значение InArgs._ForceShowEngineContent
1350 Записывает в bForceShowPluginContent значение InArgs._ForceShowPluginContent
1351 Записывает в bForceHideScrollbar значение InArgs._ForceHideScrollbar
1352 Записывает в bShowDisallowedAssetClassAsUnsupportedItems значение InArgs._ShowDisallowedAssetClassAsUnsupportedItems
1354 Записывает в bPendingUpdateThumbnails значение false
1355 Записывает в bShouldNotifyNextAssetSync значение true
1356 Записывает в CurrentThumbnailSize значение TileViewThumbnailSize
1358 Записывает в ContentSources значение InArgs._InitialContentSources
1360 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ContentSources.IsEmpty() && !InArgs._InitialSourcesData.IsEmpty())
1365 Объявляет — TArray<FCollectionRef> Collections;
1366 Вызывает Collections.Reserve(InArgs._InitialSourcesData.Collections.Num())
1367 Вызывает Algo::Transform( InArgs._InitialSourcesData.Collections, Collections, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
1372 Записывает в ContentSources значение FAssetViewContentSources(InArgs._InitialSourcesData.VirtualPaths, MoveTemp(Collections))
1374 Записывает в ContentSources.OnEnumerateCustomSourceItemDatas значение InArgs._InitialSourcesData.OnEnumerateCustomSourceItemDatas
1375 Записывает в ContentSources.bIncludeVirtualPaths значение InArgs._InitialSourcesData.IsIncludingVirtualPaths()
1377 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TSet<TSharedPtr<ICollectionContainer>> UniqueCollectionContainers;
1380 Перебор — for (const FCollectionRef& Collection : ContentSources.GetCollections())
1382   Объявляет — bool bIsAlreadyInSet = false;
1383   Вызывает UniqueCollectionContainers.Add(Collection.Container, &bIsAlreadyInSet)
1384   Если (!bIsAlreadyInSet)
1386     Вызывает Collection.Container->OnAssetsAddedToCollection().AddSP(this, &SAssetView::OnAssetsAddedToCollection)
1387     Вызывает Collection.Container->OnAssetsRemovedFromCollection().AddSP(this, &SAssetView::OnAssetsRemovedFromCollection)
1388     Вызывает Collection.Container->OnCollectionRenamed().AddSP(this, &SAssetView::OnCollectionRenamed)
1389     Вызывает Collection.Container->OnCollectionUpdated().AddSP(this, &SAssetView::OnCollectionUpdated)
1392 Записывает в BackendFilter значение InArgs._InitialBackendFilter
1394 Записывает в FrontendFilters значение InArgs._FrontendFilters
1395 Если (FrontendFilters.IsValid())
1397   Вызывает FrontendFilters->OnChanged().AddSP(this, &SAssetView::OnFrontendFiltersChanged)
1399 Записывает в TextFilter значение InArgs._TextFilter
1400 Если (TextFilter.IsValid())
1402   Вызывает TextFilter->OnChanged().AddSP(this, &SAssetView::OnFrontendFiltersChanged)
1405 Записывает в OnShouldFilterAsset значение InArgs._OnShouldFilterAsset
1406 Записывает в OnShouldFilterItem значение InArgs._OnShouldFilterItem
1408 Записывает в OnNewItemRequested значение InArgs._OnNewItemRequested
1409 Записывает в OnItemSelectionChanged значение InArgs._OnItemSelectionChanged
1410 Записывает в OnItemsActivated значение InArgs._OnItemsActivated
1411 Записывает в OnItemsDragged значение InArgs._OnItemsDragged
1412 Записывает в OnGetItemContextMenu значение InArgs._OnGetItemContextMenu
1413 Записывает в OnItemRenameCommitted значение InArgs._OnItemRenameCommitted
1414 Записывает в OnAssetTagWantsToBeDisplayed значение InArgs._OnAssetTagWantsToBeDisplayed
1415 Записывает в OnIsAssetValidForCustomToolTip значение InArgs._OnIsAssetValidForCustomToolTip
1416 Записывает в OnGetCustomAssetToolTip значение InArgs._OnGetCustomAssetToolTip
1417 Записывает в OnVisualizeAssetToolTip значение InArgs._OnVisualizeAssetToolTip
1418 Записывает в OnAssetToolTipClosing значение InArgs._OnAssetToolTipClosing
1419 Записывает в OnGetCustomSourceAssets значение InArgs._OnGetCustomSourceAssets
1420 Записывает в HighlightedText значение InArgs._HighlightedText
1421 Записывает в ThumbnailLabel значение InArgs._ThumbnailLabel
1422 Записывает в AllowThumbnailHintLabel значение InArgs._AllowThumbnailHintLabel
1423 Записывает в InitialCategoryFilter значение InArgs._InitialCategoryFilter
1424 Записывает в AssetShowWarningText значение InArgs._AssetShowWarningText
1425 Записывает в AssetShowWarningTextJustification значение InArgs._AssetShowWarningTextJustification
1426 Записывает в AssetShowWarningTextSelectable значение InArgs._AssetShowWarningTextSelectable
1427 Записывает в bAllowDragging значение InArgs._AllowDragging
1428 Записывает в bAllowFocusOnSync значение InArgs._AllowFocusOnSync
1429 Записывает в HiddenColumnNames значение DefaultHiddenColumnNames = InArgs._HiddenColumnNames
1430 Записывает в ListHiddenColumnNames значение DefaultListHiddenColumnNames = InArgs._ListHiddenColumnNames
1431 Записывает в CustomColumns значение InArgs._CustomColumns
1432 Записывает в OnColumnVisibilityChanged значение InArgs._OnColumnVisibilityChanged
1433 Записывает в OnSearchOptionsChanged значение InArgs._OnSearchOptionsChanged
1434 Записывает в bShowPathViewFilters значение InArgs._bShowPathViewFilters
1435 Записывает в OnExtendAssetViewOptionsMenuContext значение InArgs._OnExtendAssetViewOptionsMenuContext
1436 Записывает в AssetViewOptionsProfile значение InArgs._AssetViewOptionsProfile
1438 Записывает в bPendingSortFilteredItems значение false
1439 Записывает в bQuickFrontendListRefreshRequested значение false
1440 Записывает в bSlowFullListRefreshRequested значение false
1441 Записывает в LastSortTime значение 0
1442 Записывает в SortDelaySeconds значение 8
1444 Записывает в bBulkSelecting значение false
1445 Записывает в bAllowThumbnailEditMode значение InArgs._AllowThumbnailEditMode
1446 Записывает в bThumbnailEditMode значение false
1447 Записывает в bUserSearching значение false
1448 Записывает в bPendingFocusOnSync значение false
1449 Записывает в bWereItemsRecursivelyFiltered значение false
1451 Записывает в OwningContentBrowser значение InArgs._OwningContentBrowser
1453 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1454 Записывает в AssetClassPermissionList значение AssetToolsModule.Get().GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)
1455 Записывает в FolderPermissionList значение AssetToolsModule.Get().GetFolderPermissionList()
1456 Записывает в WritableFolderPermissionList значение AssetToolsModule.Get().GetWritableFolderPermissionList()
1458 Если (InArgs._AllowCustomView)
1460   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1462   Если (ContentBrowserModule.GetContentBrowserViewExtender().IsBound())
1464     Записывает в ViewExtender значение ContentBrowserModule.GetContentBrowserViewExtender().Execute()
1467     Если (ViewExtender)
1469       Вызывает ViewExtender->OnSelectionChanged().BindSP(this, &SAssetView::AssetSelectionChanged)
1470       Вызывает ViewExtender->OnContextMenuOpened().BindSP(this, &SAssetView::OnGetContextMenuContent)
1471       Вызывает ViewExtender->OnItemScrolledIntoView().BindSP(this, &SAssetView::ItemScrolledIntoView)
1472       Вызывает ViewExtender->OnItemDoubleClicked().BindSP(this, &SAssetView::OnListMouseButtonDoubleClick)
1477 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
1478 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_Vertical);
1480 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
1482 Вызывает BindCommands()
1484 Операция — ChildSlot .Padding(0.0f) [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ VerticalBox ] ]
1496 Операция — VerticalBox->AddSlot() .FillHeight(1.f) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SBox ) .Visibility_Lambda([this] { return InitialNumAmortizedTasks > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) .HeightOverride( 2.f ) [ SNew( SProgressBar ) .Percent( this, &SAssetView::GetIsWorkingProgressBarState ) .BorderPadding( FVector2D(0,0) ) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ViewContainer, SBox) .Padding(UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FMargin(6.0f, 0.0f) : 6.0f) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(FMargin(0, 14, 0, 0)) [ SNew(SScrollBox) .Visibility( this, &SAssetView::IsAssetShowWarningTextVisible ) +SScrollBox::Slot() .Padding(8.f) [ // A warning to display when there are no assets to show, allow text copy SNew(SMultiLineEditableText) .IsReadOnly(true) .Justification(AssetShowWarningTextJustification) .Text(this, &SAssetView::GetAssetShowWarningText) .AutoWrapText(true) .IsEnabled(AssetShowWarningTextSelectable) ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(FMargin(24, 0, 24, 0)) [ // Asset discovery indicator AssetDiscoveryIndicator ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(8, 0)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ErrorReporting.EmptyBox")) .BorderBackgroundColor(this, &SAssetView::GetQuickJumpColor) .Visibility(this, &SAssetView::IsQuickJumpVisible) [ SNew(STextBlock) .Text(this, &SAssetView::GetQuickJumpTerm) ] ] ] ]
1574 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(0.f, 4.f) [ SNew(SBorder) .Visibility( this, &SAssetView::GetEditModeLabelVisibility ) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) .FillWidth(1.f) [ SNew(STextBlock) .Text(LOCTEXT("ThumbnailEditModeLabel", "Editing Thumbnails. Drag a thumbnail to rotate it if there is a 3D environment.")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Primary")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SPrimaryButton) .Text(LOCTEXT("EndThumbnailEditModeButton", "Done Editing")) .OnClicked(this, &SAssetView::EndThumbnailEditModeClicked) ] ] ]
1605 Если (InArgs._ShowBottomToolbar)
1607   Объявляет — const TSharedRef<SHorizontalBox> BottomToolBarBox = SNew(SHorizontalBox);
1609   Если (!UE::Editor::ContentBrowser::IsNewStyleEnabled())
1612     Операция — BottomToolBarBox->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(8, 5) [ SNew(STextBlock) .Text(this, &SAssetView::GetAssetCountText) ]
1623   Операция — BottomToolBarBox->AddSlot() .AutoWidth() [ SNew(SComboButton) .Visibility(InArgs._ShowViewOptions ? EVisibility::Visible : EVisibility::Collapsed) .ContentPadding(0.f) .ButtonStyle( FAppStyle::Get(), "ToggleButton" ) // Use the tool bar item style for this button .OnGetMenuContent( this, &SAssetView::GetViewButtonContent ) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image( FAppStyle::GetBrush("GenericViewButton") ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( LOCTEXT("ViewButton", "View Options") ) ] ] ]
1655   Операция — VerticalBox->AddSlot() .AutoHeight() [ BottomToolBarBox ]
1662 Вызывает CreateCurrentView()
1664 Если ( InArgs._InitialAssetSelection.IsValid() )
1667   Записывает в bShouldNotifyNextAssetSync значение false
1668   Вызывает SyncToLegacy( MakeArrayView(&InArgs._InitialAssetSelection, 1), TArrayView<const FString>() )
1675 Если (CurrentViewType == EAssetViewType::Column && bSortByPathInColumnView)
1677   Вызывает SortManager->SetSortColumnId(EColumnSortPriority::Primary, SortManager->PathColumnId)
1678   Вызывает SortManager->SetSortColumnId(EColumnSortPriority::Secondary, SortManager->NameColumnId)
1679   Вызывает SortManager->SetSortMode(EColumnSortPriority::Primary, EColumnSortMode::Ascending)
1680   Вызывает SortManager->SetSortMode(EColumnSortPriority::Secondary, EColumnSortMode::Ascending)
1681   Вызывает SortList()
```

<a id="sym-1016945"></a>

## SAssetView::Construct::__anon89cdee320f02

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1370 · function

```
SAssetView::Construct::__anon89cdee320f02(const FCollectionNameType& Collection)
```

Лямбда AST · строки 1370–1370

```
1370 Захват лямбды — []
1370 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-1016946"></a>

## SAssetView::Construct::__anon89cdee321002

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1505 · function

```
SAssetView::Construct::__anon89cdee321002
```

Лямбда AST · строки 1505–1505

```
1505 Захват лямбды — [this]
1505 Возвращает InitialNumAmortizedTasks > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1016947"></a>

## SAssetView::GetIsWorkingProgressBarState

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1685 · function

```
TOptional<float> SAssetView::GetIsWorkingProgressBarState() const
```

AST · строки 1685–1692

```
1687 Если (Items->HasItemsPendingFilter())
1689   Возвращает static_cast<float>(Items->GetFilterProgress()) / static_cast<float>(Items->Num())
1691 Возвращает 0.0f
```

<a id="sym-1016948"></a>

## SAssetView::SetContentSources

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1694 · function

```
void SAssetView::SetContentSources(const FAssetViewContentSources & InContentSources)
```

AST · строки 1694–1734

```
1696 Объявляет — TSet<TSharedPtr<ICollectionContainer>> OldCollectionContainers;
1697 Перебор — for (const FCollectionRef& Collection : ContentSources.GetCollections())
1699   Вызывает OldCollectionContainers.Add(Collection.Container)
1703 Записывает в ContentSources значение InContentSources
1705 Объявляет — TSet<TSharedPtr<ICollectionContainer>> NewCollectionContainers;
1706 Перебор — for (const FCollectionRef& Collection : ContentSources.GetCollections())
1708   Вызывает NewCollectionContainers.Add(Collection.Container)
1711 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : NewCollectionContainers)
1713   Если (OldCollectionContainers.Remove(CollectionContainer))
1715     Переходит к следующей итерации — continue;
1718   Вызывает CollectionContainer->OnAssetsAddedToCollection().AddSP(this, &SAssetView::OnAssetsAddedToCollection)
1719   Вызывает CollectionContainer->OnAssetsRemovedFromCollection().AddSP(this, &SAssetView::OnAssetsRemovedFromCollection)
1720   Вызывает CollectionContainer->OnCollectionRenamed().AddSP(this, &SAssetView::OnCollectionRenamed)
1721   Вызывает CollectionContainer->OnCollectionUpdated().AddSP(this, &SAssetView::OnCollectionUpdated)
1724 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : OldCollectionContainers)
1726   Вызывает CollectionContainer->OnAssetsAddedToCollection().RemoveAll(this)
1727   Вызывает CollectionContainer->OnAssetsRemovedFromCollection().RemoveAll(this)
1728   Вызывает CollectionContainer->OnCollectionRenamed().RemoveAll(this)
1729   Вызывает CollectionContainer->OnCollectionUpdated().RemoveAll(this)
1732 Вызывает RequestSlowFullListRefresh()
1733 Вызывает ClearSelection()
```

<a id="sym-1016949"></a>

## SAssetView::SetSourcesData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1736 · function

```
void SAssetView::SetSourcesData(const FSourcesData & InSourcesData)
```

AST с фрагментами · строки 1736–1755

```
1738 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FCollectionRef> Collections;
1741 Вызывает Collections.Reserve(InSourcesData.Collections.Num())
1742 Вызывает Algo::Transform( InSourcesData.Collections, Collections, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
1747 Объявляет — FAssetViewContentSources NewContentSources(InSourcesData.VirtualPaths, MoveTemp(Collections));
1749 Записывает в NewContentSources.OnEnumerateCustomSourceItemDatas значение InSourcesData.OnEnumerateCustomSourceItemDatas
1750 Записывает в NewContentSources.bIncludeVirtualPaths значение InSourcesData.IsIncludingVirtualPaths()
1752 Вызывает SetContentSources(NewContentSources)
1754 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1016950"></a>

## SAssetView::SetSourcesData::__anon89cdee321102

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1745 · function

```
SAssetView::SetSourcesData::__anon89cdee321102(const FCollectionNameType& Collection)
```

Лямбда AST · строки 1745–1745

```
1745 Захват лямбды — []
1745 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-1016951"></a>

## SAssetView::GetContentSources

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1757 · function

```
const FAssetViewContentSources & SAssetView::GetContentSources() const
```

Границы Ctags · строки 1757–1760

```
1759 Возвращает ContentSources
```

<a id="sym-1016952"></a>

## SAssetView::GetSourcesData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1762 · function

```
FSourcesData SAssetView::GetSourcesData() const
```

AST с фрагментами · строки 1762–1780

```
1764 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FSourcesData SourcesData;
1768 Записывает в SourcesData.VirtualPaths значение ContentSources.GetVirtualPaths()
1769 Вызывает Algo::TransformIf( ContentSources.GetCollections(), SourcesData.Collections, [](const FCollectionRef& Collection) { return Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(); }, [](const FCollectionRef& Collection) { return FCollectionNameType(Collection.Name, Collection.Type); })
1774 Записывает в SourcesData.OnEnumerateCustomSourceItemDatas значение ContentSources.OnEnumerateCustomSourceItemDatas
1775 Записывает в SourcesData.bIncludeVirtualPaths значение ContentSources.IsIncludingVirtualPaths()
1777 Возвращает SourcesData
1779 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1016953"></a>

## SAssetView::GetSourcesData::__anon89cdee321202

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1772 · function

```
SAssetView::GetSourcesData::__anon89cdee321202(const FCollectionRef& Collection)
```

Лямбда AST · строки 1772–1772

```
1772 Захват лямбды — []
1772 Возвращает Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer()
```

<a id="sym-1016954"></a>

## SAssetView::GetSourcesData::__anon89cdee321302

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1773 · function

```
SAssetView::GetSourcesData::__anon89cdee321302(const FCollectionRef& Collection)
```

Лямбда AST · строки 1773–1773

```
1773 Захват лямбды — []
1773 Возвращает FCollectionNameType(Collection.Name, Collection.Type)
```

<a id="sym-1016955"></a>

## SAssetView::IsAssetPathSelected

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1782 · function

```
bool SAssetView::IsAssetPathSelected() const
```

AST · строки 1782–1802

```
1784 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1786 Объявляет — TArray<FName> InternalPaths;
1787 Вызывает InternalPaths.Reserve(ContentSources.GetVirtualPaths().Num())
1788 Перебор — for (const FName& VirtualPath : ContentSources.GetVirtualPaths())
1790   Объявляет — FName ConvertedPath;
1791   Если (ContentBrowserData->TryConvertVirtualPath(VirtualPath, ConvertedPath) == EContentBrowserPathType::Internal)
1793     Вызывает InternalPaths.Add(ConvertedPath)
1797 Объявляет — int32 NumAssetPaths, NumClassPaths;
1798 Вызывает ContentBrowserUtils::CountPathTypes(InternalPaths, NumAssetPaths, NumClassPaths)
1801 Возвращает NumAssetPaths > 0 && NumClassPaths == 0
```

<a id="sym-1016956"></a>

## SAssetView::SetBackendFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1804 · function

```
void SAssetView::SetBackendFilter(const FARFilter & InBackendFilter,TArray<TSharedRef<const FPathPermissionList>> * InCustomPermissionLists)
```

AST · строки 1804–1824

```
1806 Объявляет — using namespace UE::AssetView;
1810 Если (AreBackendFiltersDifferent(BackendFilter, InBackendFilter) || AreCustomPermissionListsDifferent(InCustomPermissionLists, BackendCustomPathFilters))
1813   Записывает в BackendFilter значение InBackendFilter
1814   Если (InCustomPermissionLists)
1816     Записывает в BackendCustomPathFilters значение *InCustomPermissionLists
1818   Иначе
1820     Вызывает BackendCustomPathFilters.Reset()
1822   Вызывает RequestSlowFullListRefresh()
```

<a id="sym-1016957"></a>

## SAssetView::AppendBackendFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1826 · function

```
void SAssetView::AppendBackendFilter(FARFilter & FilterToAppendTo) const
```

Передаёт управление FilterToAppendTo.Append с аргументами BackendFilter. Сам вызов записан как отдельная инструкция.

AST · строки 1826–1829

```
1828 Вызывает FilterToAppendTo.Append(BackendFilter)
```

<a id="sym-1016958"></a>

## SAssetView::NewFolderItemRequested

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1831 · function

```
void SAssetView::NewFolderItemRequested(const FContentBrowserItemTemporaryContext & NewItemContext)
```

AST · строки 1831–1868

```
1834 Если (IsRenamingAsset())
1836   Завершает вызов без значения
1840 Если (!ensureAlwaysMsgf(!DeferredItemToCreate.IsValid(), TEXT("Deferred new asset folder creation while there is already a deferred item creation: %s"), *NewItemContext.GetItem().GetItemName().ToString()))
1842   Если (DeferredItemToCreate->bWasAddedToView)
1844     Объявляет — FContentBrowserItemKey ItemToRemoveKey(DeferredItemToCreate->ItemContext.GetItem());
1845     Вызывает FilteredAssetItems.RemoveAll([&ItemToRemoveKey](const TSharedPtr<FAssetViewItem>& InAssetViewItem) { return ItemToRemoveKey == FContentBrowserItemKey(InAssetViewItem->GetItem()); })
1846     Вызывает RefreshList()
1849   Вызывает DeferredItemToCreate.Reset()
1854 Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1855 Если (OwnerWindow.IsValid() && !OwnerWindow->HasAnyUserFocusOrFocusedDescendants())
1857   Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), AsShared(), EFocusCause::SetDirectly)
1861 Вызывает OnNewItemRequested.ExecuteIfBound(NewItemContext.GetItem())
1864 Записывает в DeferredItemToCreate значение MakeUnique<FCreateDeferredItemData>()
1865 Записывает в DeferredItemToCreate->ItemContext значение NewItemContext
1867 Вызывает UE_LOGF(LogContentBrowser, Log, "Deferred new asset folder creation: %ls", *NewItemContext.GetItem().GetItemName().ToString())
```

<a id="sym-1016959"></a>

## SAssetView::NewFolderItemRequested::__anon89cdee321402

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1845 · function

```
SAssetView::NewFolderItemRequested::__anon89cdee321402(const TSharedPtr<FAssetViewItem>& InAssetViewItem)
```

Лямбда AST · строки 1845–1845

```
1845 Захват лямбды — [&ItemToRemoveKey]
1845 Возвращает ItemToRemoveKey == FContentBrowserItemKey(InAssetViewItem->GetItem())
```

<a id="sym-1016960"></a>

## SAssetView::NewFileItemRequested

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1870 · function

```
void SAssetView::NewFileItemRequested(const FContentBrowserItemDataTemporaryContext & NewItemContext)
```

AST · строки 1870–1909

```
1873 Если (IsRenamingAsset())
1875   Завершает вызов без значения
1879 Если (!ensureAlwaysMsgf(!DeferredItemToCreate.IsValid(), TEXT("Deferred new asset file creation while there is already a deferred item creation: %s"), *NewItemContext.GetItemData().GetItemName().ToString()))
1881   Если (DeferredItemToCreate->bWasAddedToView)
1883     Объявляет — FContentBrowserItemKey ItemToRemoveKey(DeferredItemToCreate->ItemContext.GetItem());
1884     Вызывает FilteredAssetItems.RemoveAll([&ItemToRemoveKey](const TSharedPtr<FAssetViewItem>& InAssetViewItem){ return ItemToRemoveKey == FContentBrowserItemKey(InAssetViewItem->GetItem()); })
1885     Вызывает RefreshList()
1888   Вызывает DeferredItemToCreate.Reset()
1892 Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1893 Если (OwnerWindow.IsValid() && !OwnerWindow->HasAnyUserFocusOrFocusedDescendants())
1895   Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), AsShared(), EFocusCause::SetDirectly)
1899 Если (OnNewItemRequested.IsBound())
1901   Вызывает OnNewItemRequested.Execute(FContentBrowserItem(NewItemContext.GetItemData()))
1905 Записывает в DeferredItemToCreate значение MakeUnique<FCreateDeferredItemData>()
1906 Вызывает DeferredItemToCreate->ItemContext.AppendContext(CopyTemp(NewItemContext))
1908 Вызывает UE_LOGF(LogContentBrowser, Log, "Deferred new asset file creation: %ls", *NewItemContext.GetItemData().GetItemName().ToString())
```

<a id="sym-1016961"></a>

## SAssetView::NewFileItemRequested::__anon89cdee321502

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1884 · function

```
SAssetView::NewFileItemRequested::__anon89cdee321502(const TSharedPtr<FAssetViewItem>& InAssetViewItem)
```

Лямбда AST · строки 1884–1884

```
1884 Захват лямбды — [&ItemToRemoveKey]
1884 Возвращает ItemToRemoveKey == FContentBrowserItemKey(InAssetViewItem->GetItem())
```

<a id="sym-1016962"></a>

## SAssetView::BeginCreateDeferredItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1911 · function

```
void SAssetView::BeginCreateDeferredItem()
```

AST · строки 1911–1928

```
1913 Если (DeferredItemToCreate.IsValid() && !DeferredItemToCreate->bWasAddedToView)
1915   Объявляет — TSharedPtr<FAssetViewItem> NewItem = MakeShared<FAssetViewItem>(INDEX_NONE, DeferredItemToCreate->ItemContext.GetItem());
1916   Вызывает NewItem->ConfigureAssetPathText(Items->GetShowingContentVersePath())
1917   Записывает в AwaitingScrollIntoViewForRename значение NewItem
1918   Записывает в DeferredItemToCreate->bWasAddedToView значение true
1920   Вызывает FilteredAssetItems.Insert(NewItem, 0)
1921   Вызывает SortManager->SortList(FilteredAssetItems, MajorityAssetType, CustomColumns)
1923   Вызывает SetSelection(NewItem)
1924   Вызывает RequestScrollIntoView(NewItem)
1926   Вызывает UE_LOGF(LogContentBrowser, Log, "Creating deferred item: %ls", *NewItem->GetItem().GetItemName().ToString())
```

<a id="sym-1016963"></a>

## SAssetView::EndCreateDeferredItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1930 · function

```
FContentBrowserItem SAssetView::EndCreateDeferredItem(const TSharedPtr<FAssetViewItem> & InItem,const FString & InName,const bool bFinalize,FText & OutErrorText)
```

AST · строки 1930–1963

```
1932 Объявляет — FContentBrowserItem FinalizedItem;
1934 Если (DeferredItemToCreate.IsValid() && DeferredItemToCreate->bWasAddedToView)
1936   Вызывает checkf(FContentBrowserItemKey(InItem->GetItem()) == FContentBrowserItemKey(DeferredItemToCreate->ItemContext.GetItem()), TEXT("DeferredItemToCreate was still set when attempting to rename a different item!"))
1939   Вызывает Items->RemoveItem(InItem)
1940   Вызывает FilteredAssetItems.Remove(InItem)
1941   Вызывает RequestQuickFrontendListRefresh()
1942   Вызывает RefreshList()
1945   Если (bFinalize)
1947     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1948     Объявляет — FScopedSuppressContentBrowserDataTick TickSuppression(ContentBrowserData);
1950     Если (DeferredItemToCreate->ItemContext.ValidateItem(InName, &OutErrorText))
1952       Записывает в FinalizedItem значение DeferredItemToCreate->ItemContext.FinalizeItem(InName, &OutErrorText)
1958 Вызывает DeferredItemToCreate.Reset()
1960 Вызывает UE_LOGF(LogContentBrowser, Log, "End creating deferred item %ls", *InItem->GetItem().GetItemName().ToString())
1962 Возвращает FinalizedItem
```

<a id="sym-1016964"></a>

## SAssetView::CreateNewAsset

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1965 · function

```
void SAssetView::CreateNewAsset(const FString & DefaultAssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory)
```

AST · строки 1965–1968

```
1967 Вызывает ContentBrowserDataLegacyBridge::OnCreateNewAsset().ExecuteIfBound(*DefaultAssetName, *PackagePath, AssetClass, Factory, UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation::CreateSP(this, &SAssetView::NewFileItemRequested))
```

<a id="sym-1016965"></a>

## SAssetView::RenameItem

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1970 · function

```
void SAssetView::RenameItem(const FContentBrowserItem & ItemToRename)
```

AST · строки 1970–1981

```
1972 Если (const TSharedPtr<FAssetViewItem> Item = Items->FindItemForRename(ItemToRename))
1974   Вызывает CancelPendingRename()
1976   Записывает в AwaitingScrollIntoViewForRename значение Item
1978   Вызывает SetSelection(Item)
1979   Вызывает RequestScrollIntoView(Item)
```

<a id="sym-1016966"></a>

## SAssetView::SyncToItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1983 · function

```
void SAssetView::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bFocusOnSync)
```

AST · строки 1983–1993

```
1985 Вызывает PendingSyncItems.Reset()
1987 Перебор — for (const FContentBrowserItem& Item : ItemsToSync)
1989   Вызывает PendingSyncItems.SelectedVirtualPaths.Add(Item.GetVirtualPath())
1991 Вызывает InitDeferredPendingSyncItems()
1992 Записывает в bPendingFocusOnSync значение bFocusOnSync
```

<a id="sym-1016967"></a>

## SAssetView::SyncToVirtualPaths

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 1995 · function

```
void SAssetView::SyncToVirtualPaths(TArrayView<const FName> VirtualPathsToSync,const bool bFocusOnSync)
```

AST · строки 1995–2004

```
1997 Вызывает PendingSyncItems.Reset()
1998 Перебор — for (const FName& VirtualPathToSync : VirtualPathsToSync)
2000   Вызывает PendingSyncItems.SelectedVirtualPaths.Add(VirtualPathToSync)
2002 Вызывает InitDeferredPendingSyncItems()
2003 Записывает в bPendingFocusOnSync значение bFocusOnSync
```

<a id="sym-1016968"></a>

## SAssetView::SyncToLegacy

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2006 · function

```
void SAssetView::SyncToLegacy(TArrayView<const FAssetData> AssetDataList,TArrayView<const FString> FolderList,const bool bFocusOnSync)
```

AST · строки 2006–2009

```
2008 Вызывает SyncToItems(ContentBrowserUtils::ConvertLegacySelectionToItems(AssetDataList, FolderList), bFocusOnSync)
```

<a id="sym-1016969"></a>

## SAssetView::InitDeferredPendingSyncItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2011 · function

```
void SAssetView::InitDeferredPendingSyncItems()
```

AST · строки 2011–2015

```
2013 Вызывает DeferredPendingSyncItems.AddMissingVirtualPaths(PendingSyncItems)
2014 Записывает в DeferredSyncTimeoutFrames значение UE::AssetView::DeferredSyncTimeoutFramesCount
```

<a id="sym-1016970"></a>

## SAssetView::SyncToSelection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2017 · function

```
void SAssetView::SyncToSelection(const bool bFocusOnSync)
```

AST · строки 2017–2030

```
2019 Вызывает PendingSyncItems.Reset()
2021 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedItems = GetSelectedViewItems();
2022 Перебор — for (const TSharedPtr<FAssetViewItem>& Item : SelectedItems)
2024   Если (Item.IsValid())
2026     Вызывает PendingSyncItems.SelectedVirtualPaths.Add(Item->GetItem().GetVirtualPath())
2029 Записывает в bPendingFocusOnSync значение bFocusOnSync
```

<a id="sym-1016971"></a>

## SAssetView::ApplyHistoryData

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2032 · function

```
void SAssetView::ApplyHistoryData(const FHistoryData & History)
```

AST · строки 2032–2037

```
2034 Вызывает SetContentSources(History.ContentSources)
2035 Записывает в PendingSyncItems значение History.SelectionData
2036 Записывает в bPendingFocusOnSync значение true
```

<a id="sym-1016972"></a>

## SAssetView::GetSelectedViewItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2039 · function

```
TArray<TSharedPtr<FAssetViewItem>> SAssetView::GetSelectedViewItems() const
```

AST · строки 2039–2051

```
2041 Выбор ветви — switch (GetCurrentViewType())
2043   Ветка EAssetViewType::List
2043     Возвращает ListView->GetSelectedItems()
2044   Ветка EAssetViewType::Tile
2044     Возвращает TileView->GetSelectedItems()
2045   Ветка EAssetViewType::Column
2045     Возвращает ColumnView->GetSelectedItems()
2046   Ветка EAssetViewType::Custom
2046     Возвращает ViewExtender->GetSelectedItems()
2047   Ветка default
2048     Вызывает ensure(0)
2049     Возвращает TArray<TSharedPtr<FAssetViewItem>>()
```

<a id="sym-1016973"></a>

## SAssetView::GetSelectedItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2053 · function

```
TArray<FContentBrowserItem> SAssetView::GetSelectedItems() const
```

AST · строки 2053–2066

```
2055 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedViewItems = GetSelectedViewItems();
2057 Объявляет — TArray<FContentBrowserItem> SelectedItems;
2058 Перебор — for (const TSharedPtr<FAssetViewItem>& SelectedViewItem : SelectedViewItems)
2060   Если (!SelectedViewItem->IsTemporary())
2062     Вызывает SelectedItems.Emplace(SelectedViewItem->GetItem())
2065 Возвращает SelectedItems
```

<a id="sym-1016974"></a>

## SAssetView::GetSelectedFolderItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2068 · function

```
TArray<FContentBrowserItem> SAssetView::GetSelectedFolderItems() const
```

AST · строки 2068–2081

```
2070 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedViewItems = GetSelectedViewItems();
2072 Объявляет — TArray<FContentBrowserItem> SelectedFolders;
2073 Перебор — for (const TSharedPtr<FAssetViewItem>& SelectedViewItem : SelectedViewItems)
2075   Если (SelectedViewItem->IsFolder() && !SelectedViewItem->IsTemporary())
2077     Вызывает SelectedFolders.Emplace(SelectedViewItem->GetItem())
2080 Возвращает SelectedFolders
```

<a id="sym-1016975"></a>

## SAssetView::GetSelectedFileItems

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2083 · function

```
TArray<FContentBrowserItem> SAssetView::GetSelectedFileItems() const
```

AST · строки 2083–2096

```
2085 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedViewItems = GetSelectedViewItems();
2087 Объявляет — TArray<FContentBrowserItem> SelectedFiles;
2088 Перебор — for (const TSharedPtr<FAssetViewItem>& SelectedViewItem : SelectedViewItems)
2090   Если (SelectedViewItem->IsFile() && !SelectedViewItem->IsTemporary())
2092     Вызывает SelectedFiles.Emplace(SelectedViewItem->GetItem())
2095 Возвращает SelectedFiles
```

<a id="sym-1016976"></a>

## SAssetView::GetSelectedAssets

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2098 · function

```
TArray<FAssetData> SAssetView::GetSelectedAssets() const
```

AST · строки 2098–2114

```
2100 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedViewItems = GetSelectedViewItems();
2103 Объявляет — TArray<FAssetData> SelectedAssets;
2104 Перебор — for (const TSharedPtr<FAssetViewItem>& SelectedViewItem : SelectedViewItems)
2107   Объявляет — FAssetData ItemAssetData;
2108   Если (!SelectedViewItem->IsTemporary() && SelectedViewItem->IsFile() && SelectedViewItem->GetItem().Legacy_TryGetAssetData(ItemAssetData))
2110     Вызывает SelectedAssets.Add(MoveTemp(ItemAssetData))
2113 Возвращает SelectedAssets
```

<a id="sym-1016977"></a>

## SAssetView::GetSelectedFolders

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2116 · function

```
TArray<FString> SAssetView::GetSelectedFolders() const
```

AST · строки 2116–2130

```
2118 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectedViewItems = GetSelectedViewItems();
2121 Объявляет — TArray<FString> SelectedFolders;
2122 Перебор — for (const TSharedPtr<FAssetViewItem>& SelectedViewItem : SelectedViewItems)
2124   Если (SelectedViewItem->IsFolder())
2126     Вызывает SelectedFolders.Emplace(SelectedViewItem->GetItem().GetVirtualPath().ToString())
2129 Возвращает SelectedFolders
```

<a id="sym-1016978"></a>

## SAssetView::RequestSlowFullListRefresh

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2132 · function

```
void SAssetView::RequestSlowFullListRefresh()
```

Выполняет присваивание bSlowFullListRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2132–2135

```
2134 Записывает в bSlowFullListRefreshRequested значение true
```

<a id="sym-1016979"></a>

## SAssetView::RequestQuickFrontendListRefresh

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2137 · function

```
void SAssetView::RequestQuickFrontendListRefresh()
```

Выполняет присваивание bQuickFrontendListRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2137–2140

```
2139 Записывает в bQuickFrontendListRefreshRequested значение true
```

<a id="sym-1016980"></a>

## SAssetView::GetThumbnailScaleSettingPath

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2142 · function

```
FString SAssetView::GetThumbnailScaleSettingPath(const FString & SettingsString,const FString & InViewTypeString) const
```

AST · строки 2142–2145

```
2144 Возвращает SettingsString + TEXT(".ThumbnailSize") + InViewTypeString
```

<a id="sym-1016981"></a>

## SAssetView::LoadScaleSetting

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2147 · function

```
void SAssetView::LoadScaleSetting(const FString & IniFilename,const FString & IniSection,const FString & SettingsString,const FString & InViewTypeString,EThumbnailSize & OutThumbnailSize)
```

AST · строки 2147–2166

```
2149 Объявляет — int32 ThumbnailSizeConfig = (int32)EThumbnailSize::Medium;
2150 Если (GConfig->GetInt(*IniSection, *GetThumbnailScaleSettingPath(SettingsString, InViewTypeString), ThumbnailSizeConfig, IniFilename))
2153   Записывает в ThumbnailSizeConfig значение FMath::Clamp<int32>(ThumbnailSizeConfig, 0, (int32)EThumbnailSize::MAX-1)
2156   Если (!UE::Editor::ContentBrowser::IsNewStyleEnabled())
2158     Если ((EThumbnailSize)ThumbnailSizeConfig == EThumbnailSize::XLarge)
2160       Обновляет ThumbnailSizeConfig операцией -= с 1
2164   Записывает в OutThumbnailSize значение (EThumbnailSize)ThumbnailSizeConfig
```

<a id="sym-1016982"></a>

## SAssetView::GetCurrentViewTypeSettingPath

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2168 · function

```
FString SAssetView::GetCurrentViewTypeSettingPath(const FString & SettingsString) const
```

AST · строки 2168–2171

```
2170 Возвращает SettingsString + TEXT(".CurrentViewType")
```

<a id="sym-1016983"></a>

## SAssetView::SaveSettings

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2173 · function

```
void SAssetView::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 2173–2199

```
2176 Вызывает GConfig->SetInt(*IniSection, *GetThumbnailScaleSettingPath(SettingsString, GridViewSpecifier), (int32)ThumbnailSizes[EAssetViewType::Tile], IniFilename)
2177 Вызывает GConfig->SetInt(*IniSection, *GetThumbnailScaleSettingPath(SettingsString, ListViewSpecifier), (int32)ThumbnailSizes[EAssetViewType::List], IniFilename)
2178 Вызывает GConfig->SetInt(*IniSection, *GetThumbnailScaleSettingPath(SettingsString, CustomViewSpecifier), (int32)ThumbnailSizes[EAssetViewType::Custom], IniFilename)
2181 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
2183   Вызывает GConfig->SetInt(*IniSection, *GetThumbnailScaleSettingPath(SettingsString, ColumnViewSpecifier), (int32)ThumbnailSizes[EAssetViewType::Column], IniFilename)
2186 Вызывает GConfig->SetInt(*IniSection, *GetCurrentViewTypeSettingPath(SettingsString), CurrentViewType, IniFilename)
2187 Вызывает GConfig->SetFloat(*IniSection, *(SettingsString + TEXT(".ZoomScale")), ZoomScale, IniFilename)
2189 Вызывает GConfig->SetArray(*IniSection, *(SettingsString + TEXT(".HiddenColumns")), HiddenColumnNames, IniFilename)
2190 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
2193   Вызывает GConfig->SetBool(*IniSection, *(SettingsString + TEXT(".ListViewColumnsManuallyChangedOnce")), bListViewColumnsManuallyChangedOnce, IniFilename)
2194   Вызывает GConfig->SetBool(*IniSection, *(SettingsString + TEXT(".ColumnViewColumnsManuallyChangedOnce")), bColumnViewColumnsManuallyChangedOnce, IniFilename)
2197   Вызывает GConfig->SetArray(*IniSection, *(SettingsString + TEXT(".ListHiddenColumns")), ListHiddenColumnNames, IniFilename)
```

<a id="sym-1016984"></a>

## SAssetView::LoadSettings

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2201 · function

```
void SAssetView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 2201–2291

```
2204 Объявляет — TGuardValue<bool> ScopeGuard(bLoadingSettings, true);
2207 Вызывает LoadScaleSetting(IniFilename, *IniSection, SettingsString, GridViewSpecifier, ThumbnailSizes[EAssetViewType::Tile])
2208 Вызывает LoadScaleSetting(IniFilename, *IniSection, SettingsString, ListViewSpecifier, ThumbnailSizes[EAssetViewType::List])
2209 Вызывает LoadScaleSetting(IniFilename, *IniSection, SettingsString, CustomViewSpecifier, ThumbnailSizes[EAssetViewType::Custom])
2212 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
2214   Вызывает LoadScaleSetting(IniFilename, *IniSection, SettingsString, ColumnViewSpecifier, ThumbnailSizes[EAssetViewType::Column])
2217 Объявляет — int32 ViewType = EAssetViewType::Tile;
2218 Если (GConfig->GetInt(*IniSection, *GetCurrentViewTypeSettingPath(SettingsString), ViewType, IniFilename))
2221   Если (ViewType < 0 || ViewType >= EAssetViewType::MAX)
2223     Записывает в ViewType значение EAssetViewType::Tile
2226   Вызывает SetCurrentViewType((EAssetViewType::Type)ViewType)
2231 Вызывает UpdateThumbnailSizeValue()
2233 Объявляет — float Zoom = 0;
2234 Если ( GConfig->GetFloat(*IniSection, *(SettingsString + TEXT(".ZoomScale")), Zoom, IniFilename) )
2237   Записывает в ZoomScale значение FMath::Clamp<float>(Zoom, 0.f, 1.f)
2240 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
2242   Объявляет — bool bColumnChangedManually = false;
2243   Если (GConfig->GetBool(*IniSection, *(SettingsString + TEXT(".ColumnViewColumnsManuallyChangedOnce")), bColumnChangedManually, IniFilename) )
2246     Записывает в bColumnViewColumnsManuallyChangedOnce значение bColumnChangedManually
2250 Объявляет — TArray<FString> LoadedHiddenColumnNames;
2251 Вызывает GConfig->GetArray(*IniSection, *(SettingsString + TEXT(".HiddenColumns")), LoadedHiddenColumnNames, IniFilename)
2252 Если (LoadedHiddenColumnNames.Num() > 0 || bColumnViewColumnsManuallyChangedOnce)
2254   Записывает в HiddenColumnNames значение LoadedHiddenColumnNames
2257   Если (ColumnView)
2259     Перебор — for (const SHeaderRow::FColumn& Column : ColumnView->GetHeaderRow()->GetColumns())
2261       Вызывает ColumnView->GetHeaderRow()->SetShowGeneratedColumn(Column.ColumnId, !HiddenColumnNames.Contains(Column.ColumnId.ToString()))
2266 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
2268   Объявляет — bool bColumnChangedManually = false;
2269   Если ( GConfig->GetBool(*IniSection, *(SettingsString + TEXT(".ListViewColumnsManuallyChangedOnce")), bColumnChangedManually, IniFilename) )
2272     Записывает в bListViewColumnsManuallyChangedOnce значение bColumnChangedManually
2275   Объявляет — TArray<FString> LoadedListHiddenColumnNames;
2276   Вызывает GConfig->GetArray(*IniSection, *(SettingsString + TEXT(".ListHiddenColumns")), LoadedListHiddenColumnNames, IniFilename)
2277   Если (LoadedListHiddenColumnNames.Num() > 0 || bListViewColumnsManuallyChangedOnce)
2279     Записывает в ListHiddenColumnNames значение LoadedListHiddenColumnNames
2282     Если (ListView)
2284       Перебор — for (const SHeaderRow::FColumn& ListColumn : ListView->GetHeaderRow()->GetColumns())
2286         Вызывает ListView->GetHeaderRow()->SetShowGeneratedColumn(ListColumn.ColumnId, !ListHiddenColumnNames.Contains(ListColumn.ColumnId.ToString()))
```

<a id="sym-1016985"></a>

## SAssetView::AdjustActiveSelection

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2294 · function

```
void SAssetView::AdjustActiveSelection(int32 SelectionDelta)
```

AST · строки 2294–2331

```
2297 Объявляет — TArray<TSharedPtr<FAssetViewItem>> SelectionSet = GetSelectedViewItems();
2299 Объявляет — int32 SelectedSuggestion = INDEX_NONE;
2301 Если (SelectionSet.Num() > 0)
2303   Если (!FilteredAssetItems.Find(SelectionSet[0], /*out*/ SelectedSuggestion))
2306     Вызывает ensureMsgf(false, TEXT("SAssetView has a selected item that wasn't in the filtered list"))
2307     Завершает вызов без значения
2310 Иначе
2312   Записывает в SelectedSuggestion значение 0
2313   Записывает в SelectionDelta значение 0
2316 Если (FilteredAssetItems.Num() > 0)
2319   Записывает в SelectedSuggestion значение (SelectedSuggestion + SelectionDelta + FilteredAssetItems.Num()) % FilteredAssetItems.Num()
2322   Объявляет — const TSharedPtr<FAssetViewItem>& NewSelection = FilteredAssetItems[SelectedSuggestion];
2324   Вызывает RequestScrollIntoView(NewSelection)
2325   Вызывает SetSelection(NewSelection)
2327 Иначе
2329   Вызывает ClearSelection()
```

<a id="sym-1016986"></a>

## SAssetView::Tick

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2333 · function

```
void SAssetView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2333–2596

```
2335 Объявляет — using namespace UE::AssetView;
2337 Если (Items->UpdateShowingContentVersePath())
2340   Если (bShowPathInColumnView)
2342     Цикл — for (int32 PriorityIdx = 0; PriorityIdx < EColumnSortPriority::Max; PriorityIdx++)
2344       Если (SortManager->GetSortColumnId(static_cast<EColumnSortPriority::Type>(PriorityIdx)) == FAssetViewSortManager::PathColumnId)
2347         Вызывает SortList(!PendingSyncItems.Num())
2348         Выходит из ближайшего цикла или switch — break;
2354   Записывает в bQuickFrontendListRefreshRequested значение true
2358 Записывает в MinThumbnailScale значение (0.2f * ThumbnailScaleRangeScalar)/AllottedGeometry.Scale
2359 Записывает в MaxThumbnailScale значение (1.9f * ThumbnailScaleRangeScalar)/AllottedGeometry.Scale
2361 Вызывает CalculateFillScale( AllottedGeometry )
2363 Записывает в CurrentTime значение InCurrentTime
2365 Если (FSlateApplication::Get().GetActiveModalWindow().IsValid())
2368   Вызывает AssetThumbnailPool->Tick(InDeltaTime)
2371 Объявляет — const bool bNewShowRedirectors = bShowRedirectors.Get(false);
2372 Если (bNewShowRedirectors != bLastShowRedirectors)
2374   Записывает в bLastShowRedirectors значение bNewShowRedirectors
2375   Вызывает OnFrontendFiltersChanged()
2378 Вызывает CalculateThumbnailHintColorAndOpacity()
2382 Если (bPendingUpdateThumbnails && !IsPendingRefresh())
2384   Вызывает UpdateThumbnails()
2385   Записывает в bPendingUpdateThumbnails значение false
2388 Если (bSlowFullListRefreshRequested)
2390   Вызывает RefreshSourceItems()
2391   Записывает в bSlowFullListRefreshRequested значение false
2392   Записывает в bQuickFrontendListRefreshRequested значение true
2395 Объявляет — bool bForceViewUpdate = false;
2396 Если (bQuickFrontendListRefreshRequested)
2398   Вызывает ResetQuickJump()
2400   Вызывает RefreshFilteredItems()
2402   Записывает в bQuickFrontendListRefreshRequested значение false
2403   Записывает в bForceViewUpdate значение true
2406 Если (HasItemsPendingFilter() || bForceViewUpdate)
2408   Если (bForceViewUpdate)
2410     Вызывает RefreshList()
2413   Записывает в bForceViewUpdate значение false
2415   Объявляет — const double TickStartTime = FPlatformTime::Seconds();
2416   Объявляет — const bool bWasWorking = InitialNumAmortizedTasks > 0;
2419   Если (AmortizeStartTime == 0)
2421     Записывает в AmortizeStartTime значение FPlatformTime::Seconds()
2422     Записывает в InitialNumAmortizedTasks значение Items->Num()
2424     Записывает в CurrentFrontendFilterTelemetry значение { ViewCorrelationGuid, FilterSessionCorrelationGuid }
2425     Записывает в CurrentFrontendFilterTelemetry.FrontendFilters значение FrontendFilters
2426     Записывает в CurrentFrontendFilterTelemetry.TotalItemsToFilter значение Items->Num()
2427     Записывает в CurrentFrontendFilterTelemetry.PriorityItemsToFilter значение 0
2430   Объявляет — int32 PreviousFilteredAssetItems = FilteredAssetItems.Num();
2431   Вызывает ProcessItemsPendingFilter(TickStartTime)
2432   Если (PreviousFilteredAssetItems == 0 && FilteredAssetItems.Num() != 0)
2434     Записывает в CurrentFrontendFilterTelemetry.ResultLatency значение FPlatformTime::Seconds() - AmortizeStartTime
2436   Записывает в CurrentFrontendFilterTelemetry.TotalResults значение FilteredAssetItems.Num()
2438   Если (HasItemsPendingFilter())
2440     Если (bPendingSortFilteredItems && InCurrentTime > LastSortTime + SortDelaySeconds)
2443       Вызывает SortList(!PendingSyncItems.Num())
2446     Обновляет CurrentFrontendFilterTelemetry.WorkDuration операцией += с FPlatformTime::Seconds() - TickStartTime
2449     Завершает вызов без значения
2451   Иначе
2454     Если (CurrentViewType == EAssetViewType::Column)
2456       Объявляет — int32 HighestCount = 0;
2457       Объявляет — FName HighestType;
2458       Цикл — for (auto TypeIt = FilteredAssetItemTypeCounts.CreateConstIterator(); TypeIt; ++TypeIt)
2460         Если (TypeIt.Value() > HighestCount)
2462           Записывает в HighestType значение TypeIt.Key()
2463           Записывает в HighestCount значение TypeIt.Value()
2467       Вызывает SetMajorityAssetType(HighestType)
2470     Если (bPendingSortFilteredItems && (bWasWorking || (InCurrentTime > LastSortTime + SortDelaySeconds)))
2473       Вызывает SortList(!PendingSyncItems.Num())
2476     Обновляет CurrentFrontendFilterTelemetry.WorkDuration операцией += с FPlatformTime::Seconds() - TickStartTime
2478     Объявляет — double AmortizeDuration = FPlatformTime::Seconds() - AmortizeStartTime;
2479     Обновляет TotalAmortizeTime операцией += с AmortizeDuration
2480     Записывает в AmortizeStartTime значение 0
2481     Записывает в InitialNumAmortizedTasks значение 0
2483     Вызывает OnCompleteFiltering(AmortizeDuration)
2487 Если ( PendingSyncItems.Num() > 0 )
2489   Если (bPendingSortFilteredItems)
2492     Вызывает SortList(/*bSyncToSelection=*/false)
2495   Записывает в bBulkSelecting значение true
2496   Вызывает ClearSelection()
2497   Объявляет — bool bFoundScrollIntoViewTarget = false;
2499   Цикл — for ( auto ItemIt = FilteredAssetItems.CreateConstIterator(); ItemIt; ++ItemIt )
2501     Объявляет — const auto& Item = *ItemIt;
2502     Если (Item.IsValid())
2504       Объявляет — const FName ItemVirtualPath = Item->GetItem().GetVirtualPath();
2505       Если (PendingSyncItems.SelectedVirtualPaths.Contains(ItemVirtualPath))
2507         Вызывает DeferredPendingSyncItems.SelectedVirtualPaths.Remove(ItemVirtualPath)
2509         Вызывает SetItemSelection(Item, true, ESelectInfo::OnNavigation)
2512         Если ( !bFoundScrollIntoViewTarget )
2514           Вызывает RequestScrollIntoView(Item)
2515           Записывает в bFoundScrollIntoViewTarget значение true
2521   Записывает в bBulkSelecting значение false
2523   Если (DeferredSyncTimeoutFrames > 0)
2525     Операция — DeferredSyncTimeoutFrames--
2527     Если (DeferredSyncTimeoutFrames == 0)
2529       Вызывает DeferredPendingSyncItems.Reset()
2533   Если (DeferredPendingSyncItems.Num() == 0)
2535     Если (bShouldNotifyNextAssetSync && !bUserSearching)
2537       Вызывает AssetSelectionChanged(TSharedPtr<FAssetViewItem>(), ESelectInfo::Direct)
2541     Записывает в bShouldNotifyNextAssetSync значение true
2543     Вызывает PendingSyncItems.Reset()
2545     Если (bAllowFocusOnSync && bPendingFocusOnSync)
2547       Вызывает FocusList()
2552 Если ( IsHovered() )
2555   Записывает в LastSortTime значение CurrentTime
2557 Иначе
2557   Если ( bPendingSortFilteredItems && InCurrentTime > LastSortTime + SortDelaySeconds )
2559     Вызывает SortList()
2563 Вызывает BeginCreateDeferredItem()
2566 Если (QuickJumpData.bHasChangedSinceLastTick)
2568   Записывает в QuickJumpData.bHasChangedSinceLastTick значение false
2570   Объявляет — const bool bWasJumping = QuickJumpData.bIsJumping;
2571   Записывает в QuickJumpData.bIsJumping значение true
2573   Записывает в QuickJumpData.LastJumpTime значение InCurrentTime
2574   Записывает в QuickJumpData.bHasValidMatch значение PerformQuickJump(bWasJumping)
2576 Иначе
2576   Если (QuickJumpData.bIsJumping && InCurrentTime > QuickJumpData.LastJumpTime + JumpDelaySeconds)
2578     Вызывает ResetQuickJump()
2581 Объявляет — TSharedPtr<FAssetViewItem> AssetAwaitingRename = AwaitingRename.Pin();
2582 Если (AssetAwaitingRename.IsValid())
2584   Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
2585   Если (!OwnerWindow.IsValid())
2587     Записывает в AwaitingRename значение nullptr
2589   Иначе
2589     Если (OwnerWindow->HasAnyUserFocusOrFocusedDescendants())
2591       Вызывает CancelPendingRename()
2592       Вызывает AssetAwaitingRename->OnRenameRequested().ExecuteIfBound()
2593       Записывает в AwaitingRename значение nullptr
```

<a id="sym-1016987"></a>

## SAssetView::CalculateFillScale

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2598 · function

```
void SAssetView::CalculateFillScale(const FGeometry & AllottedGeometry)
```

AST · строки 2598–2627

```
2600 Если ( bFillEmptySpaceInTileView && CurrentViewType == EAssetViewType::Tile )
2602   Объявляет — float ItemWidth = GetTileViewItemBaseWidth();
2605   Объявляет — const float ScrollbarWidth = 16 + 1;
2606   Объявляет — float TotalWidth = AllottedGeometry.GetLocalSize().X -(ScrollbarWidth);
2607   Объявляет — float Coverage = TotalWidth / ItemWidth;
2608   Объявляет — int32 NumItems = (int)( TotalWidth / ItemWidth );
2611   Если ( NumItems > 0 )
2613     Объявляет — float GapSpace = ItemWidth * ( Coverage - (float)NumItems );
2614     Объявляет — float ExpandAmount = GapSpace / (float)NumItems;
2615     Записывает в FillScale значение ( ItemWidth + ExpandAmount ) / ItemWidth
2616     Записывает в FillScale значение FMath::Max( 1.0f, FillScale )
2618   Иначе
2620     Записывает в FillScale значение 1.0f
2623 Иначе
2625   Записывает в FillScale значение 1.0f
```

<a id="sym-1016988"></a>

## SAssetView::CalculateThumbnailHintColorAndOpacity

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2629 · function

```
void SAssetView::CalculateThumbnailHintColorAndOpacity()
```

AST · строки 2629–2662

```
2631 Если ( HighlightedText.Get().IsEmpty() )
2633   Если ( ThumbnailHintFadeInSequence.IsPlaying() )
2635     Если ( ThumbnailHintFadeInSequence.IsForward() )
2637       Вызывает ThumbnailHintFadeInSequence.Reverse()
2640   Иначе
2640     Если ( ThumbnailHintFadeInSequence.IsAtEnd() )
2642       Вызывает ThumbnailHintFadeInSequence.PlayReverse(this->AsShared())
2645 Иначе
2647   Если ( ThumbnailHintFadeInSequence.IsPlaying() )
2649     Если ( ThumbnailHintFadeInSequence.IsInReverse() )
2651       Вызывает ThumbnailHintFadeInSequence.Reverse()
2654   Иначе
2654     Если ( ThumbnailHintFadeInSequence.IsAtStart() )
2656       Вызывает ThumbnailHintFadeInSequence.Play(this->AsShared())
2660 Объявляет — const float Opacity = ThumbnailHintFadeInSequence.GetLerp();
2661 Записывает в ThumbnailHintColorAndOpacity значение FLinearColor( 1.0, 1.0, 1.0, Opacity )
```

<a id="sym-1016989"></a>

## SAssetView::HasItemsPendingFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2664 · function

```
bool SAssetView::HasItemsPendingFilter() const
```

AST с фрагментами · строки 2664–2673

```
2666 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (AssetSearchOverride.IsValid() && AssetSearchOverride->IsOverrideActive() && (AssetSearchOverride->HasPendingResults() || !AssetSearchOverride->GetInternalApi().PublishedResults.IsEmpty()))
2669 Возвращает true
2671 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return Items->HasItemsPendingFilter();
```

<a id="sym-1016990"></a>

## SAssetView::HasThumbnailsPendingUpdate

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2675 · function

```
bool SAssetView::HasThumbnailsPendingUpdate() const
```

AST · строки 2675–2678

```
2677 Возвращает bPendingUpdateThumbnails
```

<a id="sym-1016991"></a>

## SAssetView::HasDeferredItemToCreate

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2680 · function

```
bool SAssetView::HasDeferredItemToCreate() const
```

Возвращает результат DeferredItemToCreate.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2680–2683

```
2682 Возвращает DeferredItemToCreate.IsValid()
```

<a id="sym-1016992"></a>

## SAssetView::ProcessItemsPendingFilter

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2685 · function

```
void SAssetView::ProcessItemsPendingFilter(const double TickStartTime)
```

AST с фрагментами · строки 2685–2749

```
2687 Объявляет — const double ProcessItemsPendingFilterStartTime = FPlatformTime::Seconds();
2689 Объявляет — FAssetViewFrontendFilterHelper FrontendFilterHelper(this);
2690 Объявляет — const bool bFlushAllPendingItems = TickStartTime < 0;
2691 Объявляет — int32 OldCount = FilteredAssetItems.Num();
2692 Объявляет — TArray<TSharedPtr<FAssetViewItem>> FilterResults;
2694 Вызывает Items->UpdateItemFiltering(FrontendFilterHelper, bFlushAllPendingItems ? MAX_dbl : TickStartTime + MaxSecondsPerFrame, FilterResults)
2696 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (AssetSearchOverride.IsValid() && AssetSearchOverride->IsOverrideActive())
2699 Вызывает AssetSearchOverride->OnItemsAvailable(MakeArrayView(FilterResults))
2700 Вызывает FilterResults.Reset()
2702 Вызывает FilterResults.Append(MoveTemp(AssetSearchOverride->GetInternalApi().PublishedResults))
2703 Вызывает AssetSearchOverride->GetInternalApi().PublishedResults.Reset()
2705 Если (!Items->HasItemsPendingFilter())
2707   Вызывает AssetSearchOverride->GetInternalApi().OnAllKnownItemsAvailable()
2710 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS // exclude duplicates for (TSharedPtr<FAssetViewItem>& Result : FilterResults)
2716 Объявляет — bool bAlreadyAdded = false;
2717 Объявляет — const FContentBrowserItem& Item = Result->GetItem();
2719 Если (FSoftObjectPath ItemPath; Item.IsValid() && Item.GetItemAliasedPath(ItemPath))
2721   Вызывает AlreadyAddedOriginalAssets.Add(ItemPath, &bAlreadyAdded)
2723 Если (!bAlreadyAdded)
2725   Вызывает FilteredAssetItems.Add(MoveTemp(Result))
2729 Если (CurrentViewType == EAssetViewType::Column)
2731   Цикл — for (int32 i = OldCount; i < FilteredAssetItems.Num(); ++i)
2733     Объявляет — const TSharedPtr<FAssetViewItem>& Item = FilteredAssetItems[i];
2734     Объявляет — const FContentBrowserItemDataAttributeValue TypeNameValue = Item->GetItem().GetItemAttribute(ContentBrowserItemAttributes::ItemTypeName);
2735     Если (TypeNameValue.IsValid())
2737       Операция — FilteredAssetItemTypeCounts.FindOrAdd(TypeNameValue.GetValue<FName>())++
2742 Если (FilteredAssetItems.Num() > OldCount)
2744   Записывает в bPendingSortFilteredItems значение true
2745   Вызывает RefreshList()
2748 Вызывает UE_LOGF(LogContentBrowser, VeryVerbose, "AssetView - ProcessItemsPendingFilter completed in %0.4f seconds", FPlatformTime::Seconds() - ProcessItemsPendingFilterStartTime)
```

<a id="sym-1016993"></a>

## SAssetView::OnDragLeave

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2751 · function

```
void SAssetView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 2751–2773

```
2753 Объявляет — TSharedPtr< FAssetDragDropOp > AssetDragDropOp = DragDropEvent.GetOperationAs< FAssetDragDropOp >();
2754 Если ( AssetDragDropOp.IsValid() )
2756   Вызывает AssetDragDropOp->ResetToDefaultToolTip()
2759 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
2760 Если (DragDropOp.IsValid())
2763   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser");
2764   Объявляет — const TArray<FAssetViewDragAndDropExtender>& AssetViewDragAndDropExtenders = ContentBrowserModule.GetAssetViewDragAndDropExtenders();
2765   Перебор — for (const auto& AssetViewDragAndDropExtender : AssetViewDragAndDropExtenders)
2767     Если (AssetViewDragAndDropExtender.OnDragLeaveDelegate.IsBound() && AssetViewDragAndDropExtender.OnDragLeaveDelegate.Execute(FAssetViewDragAndDropExtender::FPayload(DragDropOp, ContentSources.GetVirtualPaths(), ContentSources.GetCollections())))
2769       Завершает вызов без значения
```

<a id="sym-1016994"></a>

## SAssetView::OnDragOver

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2775 · function

```
FReply SAssetView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2775–2852

```
2777 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
2778 Если (DragDropOp.IsValid())
2781   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser");
2782   Объявляет — const TArray<FAssetViewDragAndDropExtender>& AssetViewDragAndDropExtenders = ContentBrowserModule.GetAssetViewDragAndDropExtenders();
2783   Перебор — for (const auto& AssetViewDragAndDropExtender : AssetViewDragAndDropExtenders)
2785     Если (AssetViewDragAndDropExtender.OnDragOverDelegate.IsBound() && AssetViewDragAndDropExtender.OnDragOverDelegate.Execute(FAssetViewDragAndDropExtender::FPayload(DragDropOp, ContentSources.GetVirtualPaths(), ContentSources.GetCollections())))
2787       Возвращает FReply::Handled()
2792 Если (ContentSources.HasVirtualPaths())
2794   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2796   Объявляет — const FContentBrowserItem DropFolderItem = ContentBrowserData->GetItemAtPath(ContentSources.GetVirtualPaths()[0], EContentBrowserItemTypeFilter::IncludeFolders);
2797   Если (DropFolderItem.IsValid() && DragDropHandler::HandleDragOverItem(DropFolderItem, DragDropEvent))
2799     Возвращает FReply::Handled()
2802 Иначе
2802   Если (HasSingleCollectionSource())
2804     Объявляет — TArray<FSoftObjectPath> NewCollectionItems;
2806     Если (TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = DragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
2808       Перебор — for (const FContentBrowserItem& DraggedItem : ContentDragDropOp->GetDraggedFiles())
2810         Объявляет — FSoftObjectPath CollectionItemId;
2811         Если (DraggedItem.TryGetCollectionId(CollectionItemId))
2813           Вызывает NewCollectionItems.Add(CollectionItemId)
2817     Иначе
2819       Объявляет — const TArray<FAssetData> AssetDatas = AssetUtil::ExtractAssetDataFromDrag(DragDropEvent);
2820       Вызывает Algo::Transform(AssetDatas, NewCollectionItems, &FAssetData::GetSoftObjectPath)
2823     Если (NewCollectionItems.Num() > 0)
2825       Если (TSharedPtr<FAssetDragDropOp> AssetDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>())
2827         Объявляет — TArray<FSoftObjectPath> ObjectPaths;
2828         Объявляет — const FCollectionRef& Collection = ContentSources.GetCollections()[0];
2829         Вызывает Collection.Container->GetObjectsInCollection(Collection.Name, Collection.Type, ObjectPaths)
2831         Объявляет — bool IsValidDrop = false;
2832         Перебор — for (const FSoftObjectPath& NewCollectionItem : NewCollectionItems)
2834           Если (!ObjectPaths.Contains(NewCollectionItem))
2836             Записывает в IsValidDrop значение true
2837             Выходит из ближайшего цикла или switch — break;
2841         Если (IsValidDrop)
2843           Вызывает AssetDragDropOp->SetToolTip(NSLOCTEXT("AssetView", "OnDragOverCollection", "Add to Collection"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
2847       Возвращает FReply::Handled()
2851 Возвращает FReply::Unhandled()
```

<a id="sym-1016995"></a>

## SAssetView::OnDrop

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2854 · function

```
FReply SAssetView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2854–2912

```
2856 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
2857 Если (DragDropOp.IsValid())
2860   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser");
2861   Объявляет — const TArray<FAssetViewDragAndDropExtender>& AssetViewDragAndDropExtenders = ContentBrowserModule.GetAssetViewDragAndDropExtenders();
2862   Перебор — for (const auto& AssetViewDragAndDropExtender : AssetViewDragAndDropExtenders)
2864     Если (AssetViewDragAndDropExtender.OnDropDelegate.IsBound() && AssetViewDragAndDropExtender.OnDropDelegate.Execute(FAssetViewDragAndDropExtender::FPayload(DragDropOp, ContentSources.GetVirtualPaths(), ContentSources.GetCollections())))
2866       Возвращает FReply::Handled()
2871 Если (ContentSources.HasVirtualPaths())
2873   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2875   Объявляет — const FContentBrowserItem DropFolderItem = ContentBrowserData->GetItemAtPath(ContentSources.GetVirtualPaths()[0], EContentBrowserItemTypeFilter::IncludeFolders);
2876   Если (DropFolderItem.IsValid() && DragDropHandler::HandleDragDropOnItem(DropFolderItem, DragDropEvent, AsShared()))
2878     Возвращает FReply::Handled()
2881 Иначе
2881   Если (HasSingleCollectionSource())
2883     Объявляет — TArray<FSoftObjectPath> NewCollectionItems;
2885     Если (TSharedPtr<FContentBrowserDataDragDropOp> ContentDragDropOp = DragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
2887       Перебор — for (const FContentBrowserItem& DraggedItem : ContentDragDropOp->GetDraggedFiles())
2889         Объявляет — FSoftObjectPath CollectionItemId;
2890         Если (DraggedItem.TryGetCollectionId(CollectionItemId))
2892           Вызывает NewCollectionItems.Add(CollectionItemId)
2896     Иначе
2898       Объявляет — const TArray<FAssetData> AssetDatas = AssetUtil::ExtractAssetDataFromDrag(DragDropEvent);
2899       Вызывает Algo::Transform(AssetDatas, NewCollectionItems, &FAssetData::GetSoftObjectPath)
2902     Если (NewCollectionItems.Num() > 0)
2904       Объявляет — const FCollectionRef& Collection = ContentSources.GetCollections()[0];
2905       Вызывает Collection.Container->AddToCollection(Collection.Name, Collection.Type, NewCollectionItems)
2907       Возвращает FReply::Handled()
2911 Возвращает FReply::Unhandled()
```

<a id="sym-1016996"></a>

## SAssetView::OnKeyChar

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2914 · function

```
FReply SAssetView::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 2914–2928

```
2916 Объявляет — const bool bIsControlOrCommandDown = InCharacterEvent.IsControlDown() || InCharacterEvent.IsCommandDown();
2918 Объявляет — const bool bTestOnly = false;
2919 Если (HandleQuickJumpKeyDown(InCharacterEvent.GetCharacter(), bIsControlOrCommandDown, InCharacterEvent.IsAltDown(), bTestOnly).IsEventHandled())
2921   Возвращает FReply::Handled()
2925 Вызывает ResetQuickJump()
2927 Возвращает FReply::Unhandled()
```

<a id="sym-1016997"></a>

## SAssetView::OnKeyDown

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2930 · function

```
FReply SAssetView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2930–2946

```
2932 Объявляет — const bool bIsControlOrCommandDown = InKeyEvent.IsControlDown() || InKeyEvent.IsCommandDown();
2934 Если (Commands->ProcessCommandBindings(InKeyEvent))
2936   Возвращает FReply::Handled()
2940 Иначе
2940   Если (HandleQuickJumpKeyDown((TCHAR)InKeyEvent.GetCharacter(), bIsControlOrCommandDown, InKeyEvent.IsAltDown(), /*bTestOnly*/true).IsEventHandled())
2942     Возвращает FReply::Handled()
2945 Возвращает FReply::Unhandled()
```

<a id="sym-1016998"></a>

## SAssetView::OnMouseWheel

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 2948 · function

```
FReply SAssetView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2948–3037

```
2951 Если (MouseEvent.IsControlDown() && IsThumbnailScalingAllowed())
2953   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
2955     Объявляет — const int32 Delta = MouseEvent.GetWheelDelta() > 0 ? 1 : -1;
2956     Объявляет — bool IsLessThanMinSize = (int32)ThumbnailSizes[CurrentViewType] + Delta < 0;
2957     Объявляет — bool IsMoreThanMaxSize = (int32)ThumbnailSizes[CurrentViewType] + Delta == (int32)EThumbnailSize::MAX;
2958     Объявляет — bool bWasSizeSupposedToChange = false;
2960     Если (MouseEvent.IsShiftDown() || CurrentViewType != EAssetViewType::Tile)
2962       Записывает в bWasSizeSupposedToChange значение true
2963       Объявляет — EThumbnailSize DesiredThumbnailSize = (EThumbnailSize)FMath::Clamp<int32>((int32)ThumbnailSizes[CurrentViewType] + Delta, 0, (int32)EThumbnailSize::MAX - 1);
2965       Если (DesiredThumbnailSize != ThumbnailSizes[CurrentViewType])
2967         Вызывает OnThumbnailSizeChanged(DesiredThumbnailSize)
2970     Иначе
2972       Объявляет — const float NewDelta = (float)Delta * 0.4f;
2973       Если ((ZoomScale == 1.f && NewDelta > 0) || (ZoomScale == 0.f && NewDelta < 0))
2975         Записывает в bWasSizeSupposedToChange значение true
2976         Объявляет — const int32 Step = (int32)FMath::Sign(NewDelta);
2977         Объявляет — EThumbnailSize OldSize = ThumbnailSizes[CurrentViewType];
2978         Записывает в ThumbnailSizes[CurrentViewType] значение (EThumbnailSize)FMath::Clamp<int32>(((int32)ThumbnailSizes[CurrentViewType] + Step), 0, (int32)EThumbnailSize::MAX - 1)
2979         Если (OldSize != ThumbnailSizes[CurrentViewType])
2981           Вызывает OnThumbnailSizeChanged(ThumbnailSizes[CurrentViewType])
2982           Записывает в ZoomScale значение NewDelta > 0.f ? 0.f : 1.f
2985       Иначе
2987         Записывает в ZoomScale значение FMath::Clamp(ZoomScale + NewDelta, 0.f, 1.f)
2989         Вызывает RefreshList()
2994     Если (bWasSizeSupposedToChange && bEnableGridTileSwitch)
2996       Если (CurrentViewType == EAssetViewType::List && IsMoreThanMaxSize)
2998         Записывает в ZoomScale значение 0.f
2999         Вызывает SetCurrentViewType(EAssetViewType::Tile)
3000         Вызывает OnThumbnailSizeChanged(EThumbnailSize::Tiny)
3002       Иначе
3002         Если (CurrentViewType == EAssetViewType::Tile && IsLessThanMinSize)
3004           Вызывает SetCurrentViewType(EAssetViewType::List)
3005           Вызывает OnThumbnailSizeChanged(EThumbnailSize::Huge)
3009   Иначе
3013     Объявляет — const int32 Delta = MouseEvent.GetWheelDelta() > 0 ? 1 : -1;
3014     Объявляет — EThumbnailSize DesiredThumbnailSize = (EThumbnailSize)FMath::Clamp<int32>((int32)ThumbnailSizes[CurrentViewType] + Delta, 0, (int32)EThumbnailSize::MAX - 1);
3017     Если (DesiredThumbnailSize == EThumbnailSize::XLarge)
3019       Если (Delta > 0)
3021         Записывает в DesiredThumbnailSize значение EThumbnailSize::Huge
3023       Иначе
3025         Записывает в DesiredThumbnailSize значение EThumbnailSize::Large
3029     Если ( DesiredThumbnailSize != ThumbnailSizes[CurrentViewType] )
3031       Вызывает OnThumbnailSizeChanged(DesiredThumbnailSize)
3034   Возвращает FReply::Handled()
3036 Возвращает FReply::Unhandled()
```

<a id="sym-1016999"></a>

## SAssetView::OnFocusChanging

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3039 · function

```
void SAssetView::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

Передаёт управление ResetQuickJump без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3039–3042

```
3041 Вызывает ResetQuickJump()
```

<a id="sym-1017000"></a>

## SAssetView::CreateTileView

Source/Editor/ContentBrowser/Private/SAssetView.cpp, строка 3044 · function

```
TSharedRef<SAssetTileView> SAssetView::CreateTileView()
```

AST · строки 3044–3059

```
3046 Возвращает SNew(SAssetTileView) .SelectionMode( SelectionMode ) .ListItemsSource(&FilteredAssetItems) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile(this, &SAssetView::MakeTileViewWidget) .OnItemToString_Debug_Static(&FAssetViewItem::ItemToString_Debug) .OnItemScrolledIntoView(this, &SAssetView::ItemScrolledIntoView) .OnContextMenuOpening(this, &SAssetView::OnGetContextMenuContent) .OnMouseButtonDoubleClick(this, &SAssetView::OnListMouseButtonDoubleClick) .OnSelectionChanged(this, &SAssetView::AssetSelectionChanged) .ItemHeight(this, &SAssetView::GetTileViewItemHeight) .ItemWidth(this, &SAssetView::GetTileViewItemWidth) .ScrollbarVisibility(bForceHideScrollbar ? EVisibility::Collapsed : EVisibility::Visible)
```

