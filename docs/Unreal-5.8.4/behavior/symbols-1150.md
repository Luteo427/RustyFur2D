# Записи 1149001–1150000

[По модулям](README.md) · [Предыдущий том](symbols-1149.md) · [Следующий том](symbols-1151.md)

<a id="sym-1149001"></a>

## FWorldTileCollectionModel::AddLandscapeProxy_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1466 · function

```
void FWorldTileCollectionModel::AddLandscapeProxy_Executed(FWorldTileModel::EWorldDirections InWhere)
```

AST · строки 1466–1497

```
1468 Если (IsReadOnly() || !IsOneLevelSelected())
1470   Завершает вызов без значения
1474 Объявляет — TSharedPtr<FWorldTileModel> LandscapeTileModel = StaticCastSharedPtr<FWorldTileModel>(SelectedLevelsList[0]);
1475 Если (!LandscapeTileModel->IsLandscapeBased())
1477   Завершает вызов без значения
1481 Объявляет — TSharedPtr<FWorldTileModel> NewLevelModel = StaticCastSharedPtr<FWorldTileModel>(CreateNewEmptyLevel());
1483 Если (NewLevelModel.IsValid())
1486   Вызывает NewLevelModel->LoadLevel()
1488   Объявляет — FLevelModelList Levels;
1489   Вызывает Levels.Add(NewLevelModel)
1491   Объявляет — ALandscapeProxy* SourceLandscape = LandscapeTileModel->GetLandscape();
1493   Вызывает NewLevelModel->SetVisibleInEditor(false)
1494   Вызывает NewLevelModel->CreateAdjacentLandscapeProxy(SourceLandscape, InWhere)
1495   Вызывает ShowLevelsInEditor(Levels)
```

<a id="sym-1149002"></a>

## ReadHeightmapFile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1499 · function

```
bool ReadHeightmapFile(TArray<uint16> & Result,const FString & Filename,int32 ExpectedWidth,int32 ExpectedHeight)
```

AST · строки 1499–1519

```
1501 Объявляет — bool bResult = true;
1503 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
1504 Объявляет — const ILandscapeHeightmapFileFormat* HeightmapFormat = LandscapeEditorModule.GetHeightmapFormatByExtension(*FPaths::GetExtension(Filename, true));
1506 Объявляет — FLandscapeHeightmapImportData ImportData = HeightmapFormat->Import(*Filename, NAME_None, {(uint32)ExpectedWidth, (uint32)ExpectedHeight});
1507 Если (ImportData.ResultCode != ELandscapeImportResult::Error)
1509   Записывает в Result значение MoveTemp(ImportData.Data)
1511 Иначе
1513   Вызывает UE_LOGF(LogStreaming, Warning, "%ls", *ImportData.ErrorMessage.ToString())
1514   Вызывает Result.Empty()
1515   Записывает в bResult значение false
1518 Возвращает bResult
```

<a id="sym-1149003"></a>

## ReadWeightmapFile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1521 · function

```
bool ReadWeightmapFile(TArray<uint8> & Result,const FString & Filename,FName LayerName,int32 ExpectedWidth,int32 ExpectedHeight)
```

AST · строки 1521–1541

```
1523 Объявляет — bool bResult = true;
1525 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
1526 Объявляет — const ILandscapeWeightmapFileFormat* WeightmapFormat = LandscapeEditorModule.GetWeightmapFormatByExtension(*FPaths::GetExtension(Filename, true));
1528 Объявляет — FLandscapeWeightmapImportData ImportData = WeightmapFormat->Import(*Filename, LayerName, {(uint32)ExpectedWidth, (uint32)ExpectedHeight});
1529 Если (ImportData.ResultCode != ELandscapeImportResult::Error)
1531   Записывает в Result значение MoveTemp(ImportData.Data)
1533 Иначе
1535   Вызывает UE_LOGF(LogStreaming, Warning, "%ls", *ImportData.ErrorMessage.ToString())
1536   Вызывает Result.Empty()
1537   Записывает в bResult значение false
1540 Возвращает bResult
```

<a id="sym-1149004"></a>

## GetLandscapeLayerInfoObject

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1543 · function

```
ULandscapeLayerInfoObject * GetLandscapeLayerInfoObject(FName LayerName,const FString & ContentPath)
```

AST · строки 1543–1572

```
1546 Объявляет — FString LayerObjectName = FString::Printf(TEXT("%s_LayerInfo"), *LayerName.ToString());
1547 Объявляет — FString Path = ContentPath + TEXT("_sharedassets/");
1548 Если (Path.StartsWith("/Temp/"))
1550   Записывает в Path значение FString("/Game/") + Path.RightChop(FString("/Temp/").Len())
1553 Объявляет — FString PackageName = Path + LayerObjectName;
1554 Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
1555 Если (Package == nullptr)
1557   Записывает в Package значение CreatePackage( *PackageName)
1560 Объявляет — ULandscapeLayerInfoObject* LayerInfo = FindObject<ULandscapeLayerInfoObject>(Package, *LayerObjectName);
1561 Если (LayerInfo == nullptr)
1564   Записывает в LayerInfo значение UE::Landscape::CreateTargetLayerInfo(LayerName, Path, LayerObjectName)
1566   Объявляет — TArray<UPackage*> PackagesToSave;
1567   Вызывает PackagesToSave.Add(Package)
1568   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
1571 Возвращает LayerInfo
```

<a id="sym-1149005"></a>

## SetupLandscapeImportLayers

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1574 · function

```
void SetupLandscapeImportLayers(const FTiledLandscapeImportSettings & InImportSettings,const FString & ContentPath,int32 TileIndex,TArray<FLandscapeImportLayerInfo> & OutLayerInfo)
```

AST · строки 1574–1603

```
1576 Перебор — for (const auto& LayerSettings : InImportSettings.LandscapeLayerSettingsList)
1578   Объявляет — FLandscapeImportLayerInfo LayerImportInfo(LayerSettings.Name);
1581   Объявляет — const FString* WeightmapFile = nullptr;
1582   Если (InImportSettings.TileCoordinates.IsValidIndex(TileIndex))
1584     Объявляет — FIntPoint TileCoordinates = InImportSettings.TileCoordinates[TileIndex];
1585     Записывает в WeightmapFile значение LayerSettings.WeightmapFiles.Find(TileCoordinates)
1586     Если (WeightmapFile)
1588       Записывает в LayerImportInfo.SourceFilePath значение *WeightmapFile
1589       Вызывает ReadWeightmapFile(LayerImportInfo.LayerData, LayerImportInfo.SourceFilePath, LayerImportInfo.LayerName, InImportSettings.SizeX, InImportSettings.SizeX)
1593   Записывает в LayerImportInfo.LayerInfo значение GetLandscapeLayerInfoObject(LayerImportInfo.LayerName, ContentPath)
1594   Если (LayerImportInfo.LayerInfo == nullptr)
1596     Переходит к следующей итерации — continue;
1599   Вызывает LayerImportInfo.LayerInfo->SetBlendMethod(LayerSettings.bNoBlendWeight ? ELandscapeTargetLayerBlendMethod::None : ELandscapeTargetLayerBlendMethod::FinalWeightBlending, /*bInModify = */true)
1601   Вызывает OutLayerInfo.Add(LayerImportInfo)
```

<a id="sym-1149006"></a>

## FWorldTileCollectionModel::ImportTiledLandscape_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1605 · function

```
void FWorldTileCollectionModel::ImportTiledLandscape_Executed()
```

AST · строки 1605–1740

```
1608 Объявляет — TSharedRef<SWindow> ImportWindow = SNew(SWindow) .Title(LOCTEXT("TiledLandcapeImport_DialogTitle", "Import Tiled Landscape")) .SizingRule( ESizingRule::Autosized ) .SupportsMinimize(false) .SupportsMaximize(false);
1615 Объявляет — TSharedRef<STiledLandscapeImportDlg> ImportDialog = SNew(STiledLandscapeImportDlg, ImportWindow);
1616 Вызывает ImportWindow->SetContent(ImportDialog)
1619 Вызывает GEditor->EditorAddModalWindow(ImportWindow)
1621 Если (ImportDialog->ShouldImport() && ImportDialog->GetImportSettings().HeightmapFileList.Num())
1623   Объявляет — const FTiledLandscapeImportSettings& ImportSettings = ImportDialog->GetImportSettings();
1627   Объявляет — FString WorldRootPath = FPackageName::LongPackageNameToFilename(GetWorld()->WorldComposition->GetWorldRoot());
1629   Объявляет — FString FolderName = FPaths::GetBaseFilename(ImportSettings.HeightmapFileList[0]);
1630   Объявляет — int32 PrefixEnd = FolderName.Find(TEXT("_x"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1631   Вызывает FolderName.LeftInline(PrefixEnd, EAllowShrinking::No)
1632   Обновляет WorldRootPath операцией += с FolderName
1633   Обновляет WorldRootPath операцией += с TEXT("/")
1635   Вызывает GWarn->BeginSlowTask(LOCTEXT("ImportingLandscapeTilesBegin", "Importing landscape tiles"), true)
1639   Объявляет — FGuid LandscapeGuid = FGuid::NewGuid();
1641   Объявляет — ALandscape* Landscape = GetWorld()->SpawnActor<ALandscape>();
1642   Вызывает Landscape->SetActorTransform(FTransform(FQuat::Identity, FVector::ZeroVector, ImportSettings.Scale3D))
1645   Объявляет — TArray<FLandscapeImportLayerInfo> ImportLayers;
1646   Вызывает SetupLandscapeImportLayers(ImportSettings, GetWorld()->GetOutermost()->GetName(), INDEX_NONE, ImportLayers)
1649   Записывает в Landscape->LandscapeMaterial значение ImportSettings.LandscapeMaterial.Get()
1650   Записывает в Landscape->ComponentSizeQuads значение ImportSettings.QuadsPerSection*ImportSettings.SectionsPerComponent
1651   Записывает в Landscape->NumSubsections значение ImportSettings.SectionsPerComponent
1652   Записывает в Landscape->SubsectionSizeQuads значение ImportSettings.QuadsPerSection
1653   Вызывает Landscape->SetLandscapeGuid(LandscapeGuid)
1654   Перебор — for (const auto& ImportLayerInfo : ImportLayers)
1656     Вызывает Landscape->AddTargetLayer(ImportLayerInfo.LayerName, FLandscapeTargetLayerSettings(ImportLayerInfo.LayerInfo))
1658   Вызывает Landscape->CreateLandscapeInfo()
1662   Объявляет — int32 TileIndex = 0;
1663   Перебор — for (const FString& Filename : ImportSettings.HeightmapFileList)
1665     Вызывает check(LandscapeGuid.IsValid())
1667     Объявляет — FString TileName = FPaths::GetBaseFilename(Filename);
1668     Объявляет — FVector TileScale = ImportSettings.Scale3D;
1670     Вызывает GWarn->StatusUpdate(TileIndex, ImportSettings.HeightmapFileList.Num(), FText::Format(LOCTEXT("ImportingLandscapeTiles", "Importing landscape tiles: {0}"), FText::FromString(TileName)))
1672     Объявляет — FWorldTileModel::FLandscapeImportSettings TileImportSettings = {};
1673     Записывает в TileImportSettings.LandscapeGuid значение LandscapeGuid
1674     Записывает в TileImportSettings.LandscapeMaterial значение ImportSettings.LandscapeMaterial.Get()
1675     Записывает в TileImportSettings.ComponentSizeQuads значение ImportSettings.QuadsPerSection*ImportSettings.SectionsPerComponent
1676     Записывает в TileImportSettings.QuadsPerSection значение ImportSettings.QuadsPerSection
1677     Записывает в TileImportSettings.SectionsPerComponent значение ImportSettings.SectionsPerComponent
1678     Записывает в TileImportSettings.SizeX значение ImportSettings.SizeX
1679     Записывает в TileImportSettings.SizeY значение ImportSettings.SizeX
1680     Записывает в TileImportSettings.HeightmapFilename значение Filename
1681     Вызывает TileImportSettings.LandscapeTransform.SetScale3D(TileScale)
1684     Вызывает SetupLandscapeImportLayers(ImportSettings, GetWorld()->GetOutermost()->GetName(), TileIndex, TileImportSettings.ImportLayers)
1685     Записывает в TileImportSettings.ImportLayerType значение ELandscapeImportAlphamapType::Additive
1687     Если (ReadHeightmapFile(TileImportSettings.HeightData, Filename, TileImportSettings.SizeX, TileImportSettings.SizeY))
1689       Объявляет — FString MapFileName = WorldRootPath + TileName + FPackageName::GetMapPackageExtension();
1691       Объявляет — UWorld* NewWorld = UWorld::CreateWorld(EWorldType::None, false);
1692       Вызывает check(NewWorld)
1694       Объявляет — bool bSaved = FEditorFileUtils::SaveLevel(NewWorld->PersistentLevel, *MapFileName);
1695       Если (bSaved)
1698         Вызывает PopulateLevelsList()
1699         Объявляет — TSharedPtr<FWorldTileModel> NewTileModel = StaticCastSharedPtr<FWorldTileModel>(FindLevelModel(NewWorld->GetOutermost()->GetFName()));
1701         Вызывает NewTileModel->SetVisibleInEditor(false)
1704         Объявляет — ALandscapeProxy* NewLandscape = NewTileModel->ImportLandscapeTile(TileImportSettings);
1706         Если (NewLandscape)
1709           Записывает в NewTileModel->TileDetails->Bounds значение NewLandscape->GetComponentsBoundingBox()
1712           Объявляет — FIntRect NewLandscapeRect = NewLandscape->GetBoundingRect();
1713           Объявляет — float WidthX = NewLandscapeRect.Width()*TileScale.X;
1714           Объявляет — float WidthY = NewLandscapeRect.Height()*TileScale.Y;
1715           Объявляет — FIntPoint TileCoordinates = ImportSettings.TileCoordinates[TileIndex] + ImportSettings.TilesCoordinatesOffset;
1716           Объявляет — FIntPoint TileOffset = FIntPoint(TileCoordinates.X*WidthX, TileCoordinates.Y*WidthY);
1717           Если (ImportSettings.bFlipYAxis)
1719             Записывает в TileOffset.Y значение -(TileOffset.Y + WidthY)
1723           Вызывает NewTileModel->SetLevelPosition(FIntVector(TileOffset.X, TileOffset.Y, 0))
1726           Вызывает FEditorFileUtils::SaveLevel(NewWorld->PersistentLevel, *MapFileName)
1730         Вызывает NewWorld->DestroyWorld(false)
1731         Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
1735     Операция — TileIndex++
1738   Вызывает GWarn->EndSlowTask()
```

<a id="sym-1149007"></a>

## FWorldTileCollectionModel::ReimportTiledLandscape_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1742 · function

```
void FWorldTileCollectionModel::ReimportTiledLandscape_Executed(FName TargetLayer)
```

AST · строки 1742–1839

```
1745 Объявляет — TArray<TSharedPtr<FWorldTileModel>> TargetLandscapeTiles;
1746 Перебор — for (auto LevelModel : SelectedLevelsList)
1748   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(LevelModel);
1749   Если (TileModel->IsEditable() && TileModel->CanReimportHeightmap())
1751     Вызывает TargetLandscapeTiles.Add(TileModel)
1755 Если (TargetLandscapeTiles.Num() == 0)
1757   Завершает вызов без значения
1760 Объявляет — FScopedSlowTask Progress(TargetLandscapeTiles.Num(), LOCTEXT("LandscapeImportProgress", "Reimporting landscape tiles..."));
1761 Вызывает Progress.MakeDialog()
1763 Объявляет — TArray<bool> AllLevelsVisibilityState;
1765 Перебор — for (auto LevelModel : AllLevelsList)
1767   Вызывает AllLevelsVisibilityState.Add(LevelModel->IsVisibleInEditor())
1768   Если (!LevelModel->IsPersistent())
1770     Вызывает LevelModel->SetVisibleInEditor(false)
1775 Записывает в GetWorld()->WorldComposition->bTemporarilyDisableOriginTracking значение true
1778 Перебор — for (auto TileModel : TargetLandscapeTiles)
1780   Вызывает Progress.EnterProgressFrame()
1782   Вызывает TileModel->SetVisibleInEditor(true)
1784   Объявляет — ALandscapeProxy* Landscape = TileModel->GetLandscape();
1785   Объявляет — FIntRect LandscapeSize = Landscape->GetBoundingRect();
1786   Объявляет — int32 NumSamplesX = LandscapeSize.Width() + 1;
1787   Объявляет — int32 NumSamplesY = LandscapeSize.Height() + 1;
1789   Объявляет — ULandscapeLayerInfoObject* DataLayer = ALandscapeProxy::VisibilityLayer;
1791   Если (TargetLayer == HeightmapLayerName)
1793     Если (!Landscape->ReimportHeightmapFilePath.IsEmpty())
1795       Объявляет — TArray<uint16> RawData;
1796       Вызывает ReadHeightmapFile(RawData, *Landscape->ReimportHeightmapFilePath, NumSamplesX, NumSamplesY)
1797       Объявляет — FScopedSetLandscapeEditingLayer Scope(Landscape->GetLandscapeActor(), Landscape->ReimportDestinationLayerGuid);
1798       Вызывает LandscapeEditorUtils::SetHeightmapData(Landscape, RawData)
1801   Иначе
1803     Перебор — for (const TPair<FName, FLandscapeTargetLayerSettings>& Pair : Landscape->GetTargetLayers())
1805       Объявляет — const FLandscapeTargetLayerSettings& LayerSettings = Pair.Value;
1806       Если (LayerSettings.LayerInfoObj && (LayerSettings.LayerInfoObj->GetLayerName() == TargetLayer || TargetLayer == NAME_None))
1808         Если (!LayerSettings.ReimportLayerFilePath.IsEmpty())
1810           Объявляет — TArray<uint8> RawData;
1811           Вызывает ReadWeightmapFile(RawData, *LayerSettings.ReimportLayerFilePath, LayerSettings.LayerInfoObj->GetLayerName(), NumSamplesX, NumSamplesY)
1812           Объявляет — FScopedSetLandscapeEditingLayer Scope(Landscape->GetLandscapeActor(), Landscape->ReimportDestinationLayerGuid);
1813           Вызывает LandscapeEditorUtils::SetWeightmapData(Landscape, LayerSettings.LayerInfoObj, RawData)
1815           Если (TargetLayer != NAME_None)
1818             Выходит из ближайшего цикла или switch — break;
1825   Вызывает TileModel->SetVisibleInEditor(false)
1829 Записывает в GetWorld()->WorldComposition->bTemporarilyDisableOriginTracking значение false
1832 Цикл — for (int32 LevelIdx = 0; LevelIdx < AllLevelsList.Num(); ++LevelIdx)
1834   Если (AllLevelsVisibilityState[LevelIdx])
1836     Вызывает AllLevelsList[LevelIdx]->SetVisibleInEditor(true)
```

<a id="sym-1149008"></a>

## FWorldTileCollectionModel::OnToggleLockTilesLocation

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1841 · function

```
void FWorldTileCollectionModel::OnToggleLockTilesLocation()
```

AST · строки 1841–1845

```
1843 Объявляет — bool bEnabled = GetWorld()->WorldComposition->bLockTilesLocation;
1844 Записывает в GetWorld()->WorldComposition->bLockTilesLocation значение !bEnabled
```

<a id="sym-1149009"></a>

## FWorldTileCollectionModel::IsLockTilesLocationEnabled

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1847 · function

```
bool FWorldTileCollectionModel::IsLockTilesLocationEnabled()
```

AST · строки 1847–1850

```
1849 Возвращает GetWorld()->WorldComposition->bLockTilesLocation
```

<a id="sym-1149010"></a>

## FWorldTileCollectionModel::PostUndo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1852 · function

```
void FWorldTileCollectionModel::PostUndo(bool bSuccess)
```

AST · строки 1852–1858

```
1854 Если (!bIsSavingLevel)
1856   Вызывает RequestUpdateAllLevels()
```

<a id="sym-1149011"></a>

## FWorldTileCollectionModel::MoveWorldOrigin

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1860 · function

```
void FWorldTileCollectionModel::MoveWorldOrigin(const FIntPoint & InOrigin2D)
```

AST · строки 1860–1869

```
1862 Если (IsReadOnly())
1864   Завершает вызов без значения
1867 Вызывает GetWorld()->SetNewWorldOrigin(FIntVector(InOrigin2D.X, InOrigin2D.Y, 0))
1868 Вызывает RequestUpdateAllLevels()
```

<a id="sym-1149012"></a>

## FWorldTileCollectionModel::MoveWorldOrigin_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1871 · function

```
void FWorldTileCollectionModel::MoveWorldOrigin_Executed()
```

AST · строки 1871–1882

```
1873 Если (!IsOneLevelSelected() || !IsOriginRebasingEnabled())
1875   Завершает вызов без значения
1878 Объявляет — TSharedPtr<FWorldTileModel> TargetModel = StaticCastSharedPtr<FWorldTileModel>(SelectedLevelsList[0]);
1879 Объявляет — FIntVector IntOrigin = FIntVector(TargetModel->GetAbsoluteLevelPosition());
1880 Объявляет — FIntPoint IntOrign2D = FIntPoint(IntOrigin.X, IntOrigin.Y);
1881 Вызывает MoveWorldOrigin(IntOrign2D)
```

<a id="sym-1149013"></a>

## FWorldTileCollectionModel::ResetWorldOrigin_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1884 · function

```
void FWorldTileCollectionModel::ResetWorldOrigin_Executed()
```

AST · строки 1884–1893

```
1886 Если (IsOriginRebasingEnabled())
1888   Объявляет — FBox OriginArea = EditableWorldArea().ShiftBy(FVector(GetWorld()->OriginLocation));
1889   Вызывает Focus(OriginArea, OriginAtCenter)
1891   Вызывает MoveWorldOrigin(FIntPoint::ZeroValue)
```

<a id="sym-1149014"></a>

## FWorldTileCollectionModel::ResetLevelOrigin_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1895 · function

```
void FWorldTileCollectionModel::ResetLevelOrigin_Executed()
```

AST · строки 1895–1916

```
1897 Если (IsReadOnly())
1899   Завершает вызов без значения
1902 Цикл — for(auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1904   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
1906   Объявляет — FIntVector AbsolutePosition = TileModel->GetAbsoluteLevelPosition();
1907   Объявляет — FIntPoint AbsolutePosition2D = FIntPoint(AbsolutePosition.X, AbsolutePosition.Y);
1908   Если (AbsolutePosition2D != FIntPoint::ZeroValue)
1910     Объявляет — FLevelModelList LevelsToMove;
1910     Вызывает LevelsToMove.Add(TileModel)
1911     Вызывает TranslateLevels(LevelsToMove, FIntPoint::ZeroValue - AbsolutePosition2D, false)
1915 Вызывает RequestUpdateAllLevels()
```

<a id="sym-1149015"></a>

## FWorldTileCollectionModel::OnPreSaveWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1918 · function

```
void FWorldTileCollectionModel::OnPreSaveWorld(UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

Выполняет присваивание bIsSavingLevel из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1918–1923

```
1922 Записывает в bIsSavingLevel значение true
```

<a id="sym-1149016"></a>

## FWorldTileCollectionModel::OnPostSaveWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1925 · function

```
void FWorldTileCollectionModel::OnPostSaveWorld(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

Выполняет присваивание bIsSavingLevel из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1925–1928

```
1927 Записывает в bIsSavingLevel значение false
```

<a id="sym-1149017"></a>

## FWorldTileCollectionModel::OnNewCurrentLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1930 · function

```
void FWorldTileCollectionModel::OnNewCurrentLevel()
```

AST · строки 1930–1939

```
1932 Объявляет — TSharedPtr<FLevelModel> CurrentLevelModel = FindLevelModel(CurrentWorld->GetCurrentLevel());
1934 Если (CurrentLevelModel.IsValid())
1937   Вызывает Focus(CurrentLevelModel->GetLevelBounds(), FWorldTileCollectionModel::OriginAtCenter)
```

<a id="sym-1149018"></a>

## FWorldTileCollectionModel::HasMeshProxySupport

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1941 · function

```
bool FWorldTileCollectionModel::HasMeshProxySupport() const
```

AST · строки 1941–1944

```
1943 Возвращает bMeshProxyAvailable
```

<a id="sym-1149019"></a>

## FWorldTileCollectionModel::GenerateLODLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1946 · function

```
bool FWorldTileCollectionModel::GenerateLODLevels(FLevelModelList InLevelList,int32 TargetLODIndex)
```

AST · строки 1946–2302

```
1948 Объявляет — IMeshReductionModule& ReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionModule>("MeshReductionInterface");
1951 Объявляет — TArray<TSharedPtr<FWorldTileModel>> TilesToProcess;
1952 Объявляет — TArray<FString> LODPackageNames;
1953 Перебор — for (TSharedPtr<FLevelModel> LevelModel : InLevelList)
1955   Объявляет — ULevel* SourceLevel = LevelModel->GetLevelObject();
1956   Если (SourceLevel == nullptr)
1958     Переходит к следующей итерации — continue;
1961   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(LevelModel);
1962   Объявляет — FWorldTileInfo TileInfo = TileModel->TileDetails->GetInfo();
1963   Если (!TileInfo.LODList.IsValidIndex(TargetLODIndex))
1965     Переходит к следующей итерации — continue;
1968   Вызывает TilesToProcess.Add(TileModel)
1973 Вызывает GWarn->BeginSlowTask(LOCTEXT("GenerateLODLevel", "Generating LOD Levels"), true)
1975 Перебор — for (TSharedPtr<FWorldTileModel> TileModel : TilesToProcess)
1977   Объявляет — TArray<AActor*> Actors;
1978   Объявляет — TArray<ALandscapeProxy*> LandscapeActors;
1980   Перебор — for (AActor* Actor : TileModel->GetLevelObject()->Actors)
1982     Если (Actor)
1984       Объявляет — ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Actor);
1985       Если (LandscapeProxy)
1987         Вызывает LandscapeActors.Add(LandscapeProxy)
1989       Иначе
1989         Если (!Actor->IsA<AInstancedFoliageActor>())
1991           Вызывает Actors.Add(Actor)
1997   Объявляет — IMeshMerging* MeshMerging = ReductionModule.GetMeshMergingInterface();
1998   Если (MeshMerging == nullptr && LandscapeActors.Num() == 0)
2000     Переходит к следующей итерации — continue;
2004   Объявляет — const bool bVisibleLevel = TileModel->IsVisibleInEditor();
2005   Если (!bVisibleLevel)
2007     Записывает в GetWorld()->WorldComposition->bTemporarilyDisableOriginTracking значение true
2008     Вызывает TileModel->SetVisibleInEditor(true)
2011   Объявляет — FLevelSimplificationDetails SimplificationDetails = TileModel->GetLevelObject()->LevelSimplification[TargetLODIndex];
2014   Объявляет — FString SourceLongPackageName = TileModel->TileDetails->PackageName.ToString();
2015   Объявляет — FString SourceShortPackageName = FPackageName::GetShortName(SourceLongPackageName);
2017   Объявляет — const FString LODLevelPackageName = FString::Printf(TEXT("%sLOD/%s_LOD%d"), *SourceLongPackageName, *SourceShortPackageName, TargetLODIndex+1);
2020   Объявляет — UPackage* LODPackage = CreatePackage( *LODLevelPackageName);
2021   Вызывает LODPackage->FullyLoad()
2022   Вызывает LODPackage->Modify()
2024   Объявляет — FPackagePath LODLevelPackagePath = FPackagePath::FromPackageNameChecked(LODLevelPackageName);
2025   Вызывает LODLevelPackagePath.SetHeaderExtension(EPackageExtension::Map)
2026   Вызывает LODPackage->SetLoadedPath(LODLevelPackagePath)
2029   Объявляет — FVector ActorsOffset = FVector(TileModel->GetAbsoluteLevelPosition() - GetWorld()->OriginLocation);
2030   Если (GetWorld()->WorldComposition->bTemporarilyDisableOriginTracking)
2032     Записывает в ActorsOffset значение FVector::ZeroVector
2035   Операция — struct FAssetToSpawnInfo { FAssetToSpawnInfo(UStaticMesh* InStaticMesh, const FTransform& InTransform, ALandscapeProxy* InSourceLandscape = nullptr, int32 InLandscapeLOD = 0) : StaticMesh(InStaticMesh) , Transform(InTransform) , SourceLandscape(InSourceLandscape) , LandscapeLOD(InLandscapeLOD) {} UStaticMesh* StaticMesh; FTransform Transform; ALandscapeProxy* SourceLandscape; int32 LandscapeLOD; }
2050   Объявляет — TArray<FAssetToSpawnInfo> AssetsToSpawn;
2051   Объявляет — TArray<UObject*> GeneratedAssets;
2054   Объявляет — UPackage* AssetsOuter = SimplificationDetails.bCreatePackagePerAsset ? nullptr : LODPackage;
2056   Объявляет — const FString AssetsPath = SimplificationDetails.bCreatePackagePerAsset ? FPackageName::GetLongPackagePath(LODLevelPackageName) + TEXT("/") : TEXT("");
2059   Если (Actors.Num() && MeshMerging != nullptr)
2061     Вызывает GWarn->StatusUpdate(0, 10, LOCTEXT("GeneratingProxyMesh", "Generating Proxy Mesh"))
2063     Объявляет — FMeshProxySettings ProxySettings;
2064     Записывает в ProxySettings.ScreenSize значение ProxySettings.ScreenSize*(SimplificationDetails.DetailsPercentage/100.f)
2065     Записывает в ProxySettings.MaterialSettings значение SimplificationDetails.StaticMeshMaterialSettings
2067     Объявляет — FString ProxyPackageName = FString::Printf(TEXT("PROXY_%s_LOD%d"), *FPackageName::GetShortName(TileModel->TileDetails->PackageName), TargetLODIndex + 1);
2070     Объявляет — FCreateProxyDelegate ProxyDelegate;
2071     Вызывает ProxyDelegate.BindLambda( [&](const FGuid Guid, TArray<UObject*>& AssetsToSync) { //Update the asset registry that a new static mash and material has been created if (AssetsToSync.Num()) { UStaticMesh* ProxyMesh = nullptr; if (AssetsToSync.FindItemByClass(&ProxyMesh)) { new(AssetsToSpawn)FAssetToSpawnInfo(ProxyMesh, FTransform(-ActorsOffset)); } GeneratedAssets.Append(AssetsToSync); } })
2087     Объявляет — FGuid JobGuid = FGuid::NewGuid();
2089     Объявляет — const IMeshMergeUtilities& MergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
2090     Вызывает MergeUtilities.CreateProxyMesh(Actors, ProxySettings, AssetsOuter, AssetsPath + ProxyPackageName, JobGuid, ProxyDelegate)
2094   Объявляет — int32 LandscapeActorIndex = 0;
2095   Перебор — for (ALandscapeProxy* Landscape : LandscapeActors)
2097     Вызывает GWarn->StatusUpdate(LandscapeActorIndex, LandscapeActors.Num(), LOCTEXT("ExportingLandscape", "Exporting Landscape Actors"))
2099     Объявляет — FFlattenMaterial LandscapeFlattenMaterial;
2100     Объявляет — FVector LandscapeWorldLocation = Landscape->GetActorLocation();
2102     Объявляет — int32 LandscapeLOD = SimplificationDetails.LandscapeExportLOD;
2103     Если (!SimplificationDetails.bOverrideLandscapeExportLOD)
2105       Записывает в LandscapeLOD значение Landscape->MaxLODLevel >= 0 ? Landscape->MaxLODLevel : FMath::CeilLogTwo(Landscape->SubsectionSizeQuads + 1) - 1
2109     Объявляет — TSet<FPrimitiveComponentId> PrimitivesToHide;
2110     Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
2112       Объявляет — UPrimitiveComponent* PrimitiveComp = *It;
2113       Объявляет — UObject* PrimitiveOuter = PrimitiveComp->GetOuter();
2115       Объявляет — const bool bTargetPrim = (PrimitiveComp->GetOuter() == Landscape && !(!SimplificationDetails.bBakeGrassToLandscape && PrimitiveComp->IsA(UHierarchicalInstancedStaticMeshComponent::StaticClass()))) || (SimplificationDetails.bBakeFoliageToLandscape && PrimitiveOuter->IsA(AInstancedFoliageActor::StaticClass()));
2119       Если (!bTargetPrim && PrimitiveComp->IsRegistered() && PrimitiveComp->SceneProxy)
2121         Вызывает PrimitivesToHide.Add(PrimitiveComp->SceneProxy->GetPrimitiveComponentId())
2125     Если (SimplificationDetails.bBakeGrassToLandscape)
2128       Вызывает Landscape->FlushGrassComponents(nullptr, false)
2129       Объявляет — TArray<FVector> Cameras;
2130       Объявляет — int32 NumCompsCreated = 0;
2131       Вызывает Landscape->UpdateGrass(Cameras, NumCompsCreated, true)
2135     Вызывает LandscapeFlattenMaterial.SetPropertySize(EFlattenMaterialProperties::Diffuse, SimplificationDetails.LandscapeMaterialSettings.TextureSize)
2136     Вызывает LandscapeFlattenMaterial.SetPropertySize(EFlattenMaterialProperties::Normal, SimplificationDetails.LandscapeMaterialSettings.bNormalMap ? SimplificationDetails.LandscapeMaterialSettings.TextureSize : FIntPoint::ZeroValue)
2137     Вызывает LandscapeFlattenMaterial.SetPropertySize(EFlattenMaterialProperties::Metallic, SimplificationDetails.LandscapeMaterialSettings.bMetallicMap ? SimplificationDetails.LandscapeMaterialSettings.TextureSize : FIntPoint::ZeroValue)
2138     Вызывает LandscapeFlattenMaterial.SetPropertySize(EFlattenMaterialProperties::Roughness, SimplificationDetails.LandscapeMaterialSettings.bRoughnessMap ? SimplificationDetails.LandscapeMaterialSettings.TextureSize : FIntPoint::ZeroValue)
2139     Вызывает LandscapeFlattenMaterial.SetPropertySize(EFlattenMaterialProperties::Specular, SimplificationDetails.LandscapeMaterialSettings.bSpecularMap ? SimplificationDetails.LandscapeMaterialSettings.TextureSize : FIntPoint::ZeroValue)
2141     Вызывает FMaterialUtilities::ExportLandscapeMaterial(Landscape, PrimitivesToHide, LandscapeFlattenMaterial)
2143     Если (SimplificationDetails.bBakeGrassToLandscape)
2145       Вызывает Landscape->FlushGrassComponents()
2147     Объявляет — FString LandscapeBaseAssetName = FString::Printf(TEXT("%s_LOD%d"), *Landscape->GetName(), TargetLODIndex + 1);
2149     Объявляет — UMaterial* StaticLandscapeMaterial = FMaterialUtilities::CreateMaterial( LandscapeFlattenMaterial, AssetsOuter, *(AssetsPath + LandscapeBaseAssetName), RF_Public | RF_Standalone, SimplificationDetails.LandscapeMaterialSettings, GeneratedAssets);
2152     Записывает в StaticLandscapeMaterial->bTangentSpaceNormal значение false
2153     Вызывает StaticLandscapeMaterial->PostEditChange()
2156     Объявляет — FString LandscapeMeshAssetName = TEXT("SM_") + LandscapeBaseAssetName;
2157     Объявляет — UPackage* MeshOuter = AssetsOuter;
2158     Если (SimplificationDetails.bCreatePackagePerAsset)
2160       Записывает в MeshOuter значение CreatePackage( *(AssetsPath + LandscapeMeshAssetName))
2161       Вызывает MeshOuter->FullyLoad()
2162       Вызывает MeshOuter->Modify()
2165     Объявляет — auto StaticMesh = NewObject<UStaticMesh>(MeshOuter, *LandscapeMeshAssetName, RF_Public | RF_Standalone);
2167     Вызывает StaticMesh->InitResources()
2169     Вызывает StaticMesh->SetLightingGuid()
2172     Вызывает StaticMesh->SetLightMapResolution(64)
2173     Вызывает StaticMesh->SetLightMapCoordinateIndex(1)
2175     Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->AddSourceModel();
2177     Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
2178     Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
2179     Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение false
2180     Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
2181     Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение false
2184     Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(StaticLandscapeMaterial))
2187     Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
2189     Объявляет — FMeshDescription* LandscapeRawMesh = StaticMesh->CreateMeshDescription(0);
2190     Объявляет — FStaticMeshAttributes Attributes(*LandscapeRawMesh);
2192     Объявляет — ALandscapeProxy::FRawMeshExportParams ExportParams;
2193     Записывает в ExportParams.ExportLOD значение LandscapeLOD
2194     Вызывает Landscape->ExportToRawMesh(ExportParams, *LandscapeRawMesh)
2196     Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
2197     Перебор — for (const FVertexID VertexID : LandscapeRawMesh->Vertices().GetElementIDs())
2199       Обновляет VertexPositions[VertexID] операцией -= с (FVector3f)LandscapeWorldLocation
2204     Вызывает StaticMesh->CommitMeshDescription(0)
2205     Вызывает StaticMesh->Build()
2206     Вызывает StaticMesh->PostEditChange()
2209     Вызывает GeneratedAssets.Add(StaticMesh)
2210     Операция — new(AssetsToSpawn) FAssetToSpawnInfo(StaticMesh, FTransform(LandscapeWorldLocation - ActorsOffset), Landscape, LandscapeLOD)
2212     Операция — LandscapeActorIndex++
2216   Если (!bVisibleLevel)
2218     Вызывает TileModel->SetVisibleInEditor(false)
2219     Записывает в GetWorld()->WorldComposition->bTemporarilyDisableOriginTracking значение false
2222   Если (AssetsToSpawn.Num())
2225     Если (SimplificationDetails.bCreatePackagePerAsset && GeneratedAssets.Num())
2227       Объявляет — const bool bCheckDirty = false;
2228       Объявляет — const bool bPromptToSave = false;
2229       Объявляет — TArray<UPackage*> PackagesToSave;
2231       Перебор — for (UObject* Asset : GeneratedAssets)
2233         Вызывает FAssetRegistryModule::AssetCreated(Asset)
2234         Вызывает GEditor->BroadcastObjectReimported(Asset)
2235         Вызывает PackagesToSave.Add(Asset->GetOutermost())
2238       Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
2246     Объявляет — UWorld* LODWorld = UWorld::FindWorldInPackage(LODPackage);
2247     Если (LODWorld)
2249       Вызывает LODWorld->ClearFlags(RF_Public | RF_Standalone)
2250       Вызывает LODWorld->DestroyWorld(false)
2251       Вызывает LODWorld->Rename(nullptr, GetTransientPackage())
2255     Записывает в LODWorld значение UWorld::CreateWorld(EWorldType::None, false, FPackageName::GetShortFName(LODPackage->GetFName()), LODPackage)
2256     Вызывает LODWorld->SetFlags(RF_Public | RF_Standalone)
2258     Перебор — for (FAssetToSpawnInfo& AssetInfo : AssetsToSpawn)
2260       Объявляет — FVector Location = AssetInfo.Transform.GetLocation();
2261       Объявляет — FRotator Rotation(ForceInit);
2263       Если (AssetInfo.SourceLandscape != nullptr)
2265         Объявляет — ALandscapeMeshProxyActor* MeshActor = LODWorld->SpawnActor<ALandscapeMeshProxyActor>(Location, Rotation);
2266         Вызывает MeshActor->GetLandscapeMeshProxyComponent()->InitializeForLandscape(AssetInfo.SourceLandscape, AssetInfo.LandscapeLOD)
2267         Вызывает MeshActor->GetLandscapeMeshProxyComponent()->SetStaticMesh(AssetInfo.StaticMesh)
2268         Вызывает MeshActor->SetActorLabel(AssetInfo.SourceLandscape->GetName())
2270       Иначе
2272         Объявляет — AStaticMeshActor* MeshActor = LODWorld->SpawnActor<AStaticMeshActor>(Location, Rotation);
2273         Вызывает MeshActor->GetStaticMeshComponent()->SetStaticMesh(AssetInfo.StaticMesh)
2274         Вызывает MeshActor->SetActorLabel(AssetInfo.StaticMesh->GetName())
2279     Если (FEditorFileUtils::PromptToCheckoutLevels(false, LODWorld->PersistentLevel))
2281       Вызывает FEditorFileUtils::SaveLevel(LODWorld->PersistentLevel, LODLevelPackagePath.GetLocalFullPath())
2282       Вызывает FAssetRegistryModule::AssetCreated(LODWorld)
2286     Вызывает LODWorld->ClearFlags(RF_Public | RF_Standalone)
2287     Вызывает LODWorld->DestroyWorld(false)
2289     Перебор — for (UObject* Asset : GeneratedAssets)
2291       Вызывает Asset->ClearFlags(RF_Standalone)
2293     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
2298 Вызывает PopulateLevelsList()
2299 Вызывает GWarn->EndSlowTask()
2301 Возвращает true
```

<a id="sym-1149020"></a>

## FWorldTileCollectionModel::GenerateLODLevels::FAssetToSpawnInfo::FAssetToSpawnInfo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 2037 · function

```
FWorldTileCollectionModel::GenerateLODLevels::FAssetToSpawnInfo::FAssetToSpawnInfo(UStaticMesh * InStaticMesh,const FTransform & InTransform,ALandscapeProxy * InSourceLandscape=nullptr,int32 InLandscapeLOD=0)
```

AST · строки 2037–2042

```
2038 Инициализирует — : StaticMesh(InStaticMesh) , Transform(InTransform) , SourceLandscape(InSourceLandscape) , LandscapeLOD(InLandscapeLOD)
2042 Пустое тело функции.
```

<a id="sym-1149021"></a>

## FWorldTileCollectionModel::GenerateLODLevels::__anon23d93a540102

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 2073 · function

```
FWorldTileCollectionModel::GenerateLODLevels::__anon23d93a540102(const FGuid Guid, TArray<UObject*>& AssetsToSync)
```

Лямбда AST · строки 2073–2085

```
2072 Захват лямбды — [&]
2075 Если (AssetsToSync.Num())
2077   Объявляет — UStaticMesh* ProxyMesh = nullptr;
2078   Если (AssetsToSync.FindItemByClass(&ProxyMesh))
2080     Операция — new(AssetsToSpawn)FAssetToSpawnInfo(ProxyMesh, FTransform(-ActorsOffset))
2083   Вызывает GeneratedAssets.Append(AssetsToSync)
```

<a id="sym-1149022"></a>

## FWorldTileCollectionModel::~FWorldTileCollectionModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 21 · prototype

```
FWorldTileCollectionModel::~FWorldTileCollectionModel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148941)

Комментарий исходника

```
FWorldTileCollectionModel destructor
```

<a id="sym-1149023"></a>

## FWorldTileCollectionModel::Create

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 28 · function

```
TSharedRef<FWorldTileCollectionModel> FWorldTileCollectionModel::Create(UWorld * InWorld)
```

AST · строки 28–33

```
30 Объявляет — TSharedRef<FWorldTileCollectionModel> LevelCollectionModel(new FWorldTileCollectionModel());
31 Вызывает LevelCollectionModel->Initialize(InWorld)
32 Возвращает LevelCollectionModel
```

<a id="sym-1149024"></a>

## FWorldTileCollectionModel::UnloadLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 36 · prototype

```
void FWorldTileCollectionModel::UnloadLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148944)

Комментарий исходника

```
FLevelCollection interface
```

<a id="sym-1149025"></a>

## FWorldTileCollectionModel::TranslateLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 37 · prototype

```
void FWorldTileCollectionModel::TranslateLevels(const FLevelModelList & InList,FVector2D InAbsoluteDelta,bool bSnapDelta=true)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148947)

<a id="sym-1149026"></a>

## FWorldTileCollectionModel::SnapTranslationDelta

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 38 · prototype

```
FVector2D FWorldTileCollectionModel::SnapTranslationDelta(const FLevelModelList & InList,FVector2D InTranslationDelta,bool bBoundsSnapping,FVector2D::FReal InSnappingValue)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148987)

<a id="sym-1149027"></a>

## FWorldTileCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 39 · prototype

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FWorldTileCollectionModel::CreateDragDropOp() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148948)

<a id="sym-1149028"></a>

## FWorldTileCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 40 · prototype

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FWorldTileCollectionModel::CreateDragDropOp(const FLevelModelList & InLevels) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148949)

<a id="sym-1149029"></a>

## FWorldTileCollectionModel::PassesAllFilters

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 41 · prototype

```
bool FWorldTileCollectionModel::PassesAllFilters(const FLevelModel & InLevelModel) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148950)

<a id="sym-1149030"></a>

## FWorldTileCollectionModel::BuildHierarchyMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 42 · prototype

```
void FWorldTileCollectionModel::BuildHierarchyMenu(FMenuBuilder & InMenuBuilder,EBuildHierarchyMenuFlags Flags) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148952)

<a id="sym-1149031"></a>

## FWorldTileCollectionModel::CustomizeFileMainMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 43 · prototype

```
void FWorldTileCollectionModel::CustomizeFileMainMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148957)

<a id="sym-1149032"></a>

## FWorldTileCollectionModel::GetPlayerView

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 44 · prototype

```
bool FWorldTileCollectionModel::GetPlayerView(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148958)

<a id="sym-1149033"></a>

## FWorldTileCollectionModel::GetObserverView

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 45 · prototype

```
bool FWorldTileCollectionModel::GetObserverView(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148959)

<a id="sym-1149034"></a>

## FWorldTileCollectionModel::CompareLevelsZOrder

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 46 · prototype

```
bool FWorldTileCollectionModel::CompareLevelsZOrder(TSharedPtr<FLevelModel> InA,TSharedPtr<FLevelModel> InB) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148961)

<a id="sym-1149035"></a>

## FWorldTileCollectionModel::RegisterDetailsCustomization

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 47 · prototype

```
void FWorldTileCollectionModel::RegisterDetailsCustomization(class FPropertyEditorModule & PropertyModule,TSharedPtr<class IDetailsView> InDetailsView)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148962)

<a id="sym-1149036"></a>

## FWorldTileCollectionModel::UnregisterDetailsCustomization

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 48 · prototype

```
void FWorldTileCollectionModel::UnregisterDetailsCustomization(class FPropertyEditorModule & PropertyModule,TSharedPtr<class IDetailsView> InDetailsView)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148963)

<a id="sym-1149037"></a>

## FWorldTileCollectionModel::IsTileWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 49 · function

```
bool FWorldTileCollectionModel::IsTileWorld() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1149038"></a>

## FWorldTileCollectionModel::Tick

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 54 · prototype

```
void FWorldTileCollectionModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148943)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-1149039"></a>

## FWorldTileCollectionModel::Initialize

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 58 · prototype

```
void FWorldTileCollectionModel::Initialize(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148942)

Комментарий исходника

```
FLevelCollection interface
```

<a id="sym-1149040"></a>

## FWorldTileCollectionModel::BindCommands

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 59 · prototype

```
void FWorldTileCollectionModel::BindCommands()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148967)

<a id="sym-1149041"></a>

## FWorldTileCollectionModel::OnLevelsCollectionChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 60 · prototype

```
void FWorldTileCollectionModel::OnLevelsCollectionChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148968)

<a id="sym-1149042"></a>

## FWorldTileCollectionModel::OnLevelsSelectionChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 61 · prototype

```
void FWorldTileCollectionModel::OnLevelsSelectionChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148972)

<a id="sym-1149043"></a>

## FWorldTileCollectionModel::OnLevelsHierarchyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 62 · prototype

```
void FWorldTileCollectionModel::OnLevelsHierarchyChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148973)

<a id="sym-1149044"></a>

## FWorldTileCollectionModel::OnPreLoadLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 63 · prototype

```
void FWorldTileCollectionModel::OnPreLoadLevels(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148974)

<a id="sym-1149045"></a>

## FWorldTileCollectionModel::OnPreShowLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 64 · prototype

```
void FWorldTileCollectionModel::OnPreShowLevels(const FLevelModelList & InList)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148975)

<a id="sym-1149046"></a>

## FWorldTileCollectionModel::HasWorldRoot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 69 · prototype

```
bool FWorldTileCollectionModel::HasWorldRoot() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148966)

Комментарий исходника

```
@return	Whether world browser has world root opened
```

<a id="sym-1149047"></a>

## FWorldTileCollectionModel::GetWorldRootModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 72 · prototype

```
TSharedPtr<FWorldTileModel> FWorldTileCollectionModel::GetWorldRootModel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148964)

Комментарий исходника

```
Returns TileModel which is used as root for all tiles
```

<a id="sym-1149048"></a>

## FWorldTileCollectionModel::DeselectLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 75 · prototype

```
void FWorldTileCollectionModel::DeselectLevels(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148976)

Комментарий исходника

```
Removes selection from levels which belongs to provided Layer
```

<a id="sym-1149049"></a>

## FWorldTileCollectionModel::AreAnyLayersSelected

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 78 · prototype

```
bool FWorldTileCollectionModel::AreAnyLayersSelected() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148971)

Комментарий исходника

```
@return	whether at least one layer is selected
```

<a id="sym-1149050"></a>

## FWorldTileCollectionModel::ShelveLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 83 · prototype

```
void FWorldTileCollectionModel::ShelveLevels(const FWorldTileModelList & InLevels)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148980)

Комментарий исходника

```
Hide a levels from the editor and move them to original position 
Similar to unloading level, but does not removes it from the memory
```

<a id="sym-1149051"></a>

## FWorldTileCollectionModel::UnshelveLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 86 · prototype

```
void FWorldTileCollectionModel::UnshelveLevels(const FWorldTileModelList & InLevels)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148981)

Комментарий исходника

```
Show a levels in the editor and place them to actual world position
```

<a id="sym-1149052"></a>

## FWorldTileCollectionModel::AreAnySelectedLevelsHaveLandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 89 · prototype

```
bool FWorldTileCollectionModel::AreAnySelectedLevelsHaveLandscape() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148986)

Комментарий исходника

```
Whether any of the currently selected levels have landscape actor
```

<a id="sym-1149053"></a>

## FWorldTileCollectionModel::CreateNewEmptyLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 94 · prototype

```
TSharedPtr<FLevelModel> FWorldTileCollectionModel::CreateNewEmptyLevel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148982)

Комментарий исходника

```
Creates a new empty level 
@return LevelModel of a new empty level
```

<a id="sym-1149054"></a>

## FWorldTileCollectionModel::GetLayers

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 97 · prototype

```
TArray<FWorldTileLayer> & FWorldTileCollectionModel::GetLayers()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148989)

Комментарий исходника

```
Returns all layers found in the world
```

<a id="sym-1149055"></a>

## FWorldTileCollectionModel::AddLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 100 · prototype

```
void FWorldTileCollectionModel::AddLayer(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148990)

Комментарий исходника

```
Adds unique runtime layer to the world
```

<a id="sym-1149056"></a>

## FWorldTileCollectionModel::AddManagedLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 103 · prototype

```
void FWorldTileCollectionModel::AddManagedLayer(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148991)

Комментарий исходника

```
Adds unique managed layer to the world
```

<a id="sym-1149057"></a>

## FWorldTileCollectionModel::SetSelectedLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 106 · prototype

```
void FWorldTileCollectionModel::SetSelectedLayer(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148992)

Комментарий исходника

```
Sets provided layer as selected
```

<a id="sym-1149058"></a>

## FWorldTileCollectionModel::SetSelectedLayers

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 109 · prototype

```
void FWorldTileCollectionModel::SetSelectedLayers(const TArray<FWorldTileLayer> & InLayers)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148993)

Комментарий исходника

```
Sets provided layers list as selected
```

<a id="sym-1149059"></a>

## FWorldTileCollectionModel::ToggleLayerSelection

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 112 · prototype

```
void FWorldTileCollectionModel::ToggleLayerSelection(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148994)

Комментарий исходника

```
Toggles provided layer selection
```

<a id="sym-1149060"></a>

## FWorldTileCollectionModel::IsLayerSelected

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 115 · prototype

```
bool FWorldTileCollectionModel::IsLayerSelected(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148995)

Комментарий исходника

```
Return whether provides layer is selected or not
```

<a id="sym-1149061"></a>

## FWorldTileCollectionModel::OnLevelLoadedFromDisk

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 118 · prototype

```
void FWorldTileCollectionModel::OnLevelLoadedFromDisk(TSharedPtr<FWorldTileModel> InLevel)
```

Комментарий исходника

```
Notification that level object was loaded from disk
```

<a id="sym-1149062"></a>

## FWorldTileCollectionModel::UpdateStreamingPreview

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 121 · prototype

```
void FWorldTileCollectionModel::UpdateStreamingPreview(FVector2D InPreviewLocation,bool bEnabled)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148978)

Комментарий исходника

```
Notification that "view point" for streaming levels visibility preview was changed
```

<a id="sym-1149063"></a>

## FWorldTileCollectionModel::GetPreviewStreamingLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 124 · prototype

```
const TMap<FName,int32> & FWorldTileCollectionModel::GetPreviewStreamingLevels() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148977)

Комментарий исходника

```
Returns list of visible streaming levels for current preview location
```

<a id="sym-1149064"></a>

## FWorldTileCollectionModel::SnapTranslationDeltaLandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 127 · prototype

```
FVector2D FWorldTileCollectionModel::SnapTranslationDeltaLandscape(const TSharedPtr<FWorldTileModel> & LandscapeTile,FVector2D InAbsoluteDelta,float SnappingDistance)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148988)

Комментарий исходника

```
Calculates snapped moving delta based on specified landscape tile
```

<a id="sym-1149065"></a>

## FWorldTileCollectionModel::PostUndo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 132 · prototype

```
void FWorldTileCollectionModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149010)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1149066"></a>

## FWorldTileCollectionModel::PostRedo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 133 · function

```
void FWorldTileCollectionModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает PostUndo(bSuccess)
```

<a id="sym-1149067"></a>

## FWorldTileCollectionModel::Focus

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 147 · prototype

```
void FWorldTileCollectionModel::Focus(FBox InArea,FocusStrategy InStaragegy)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148983)

Комментарий исходника

```
Tell the browser that user is focusing on this area in world  
 This may cause world origin shifting and subsequent shelving/unshelving operations
```

<a id="sym-1149068"></a>

## FWorldTileCollectionModel::BuildWorldCompositionMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 152 · prototype

```
void FWorldTileCollectionModel::BuildWorldCompositionMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148951)

Комментарий исходника

```
Builds context menu for a world composition
```

<a id="sym-1149069"></a>

## FWorldTileCollectionModel::FWorldTileCollectionModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 155 · prototype

```
FWorldTileCollectionModel::FWorldTileCollectionModel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148940)

<a id="sym-1149070"></a>

## FWorldTileCollectionModel::SetupParentChildLinks

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 158 · prototype

```
void FWorldTileCollectionModel::SetupParentChildLinks()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148970)

Комментарий исходника

```
Setups parent->child links between tiles
```

<a id="sym-1149071"></a>

## FWorldTileCollectionModel::OnPreSaveWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 161 · prototype

```
void FWorldTileCollectionModel::OnPreSaveWorld(class UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149015)

Комментарий исходника

```
Called before saving world into package file
```

<a id="sym-1149072"></a>

## FWorldTileCollectionModel::OnPostSaveWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 164 · prototype

```
void FWorldTileCollectionModel::OnPostSaveWorld(class UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149016)

Комментарий исходника

```
Called right after world was saved into package file
```

<a id="sym-1149073"></a>

## FWorldTileCollectionModel::OnNewCurrentLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 167 · prototype

```
void FWorldTileCollectionModel::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149017)

Комментарий исходника

```
Called when world has new current level
```

<a id="sym-1149074"></a>

## FWorldTileCollectionModel::GetCorrespondingModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 170 · prototype

```
TSharedPtr<FWorldTileModel> FWorldTileCollectionModel::GetCorrespondingModel(ULevel * InLevel)
```

Комментарий исходника

```
@return shared pointer to FStreamingLevelModel associated with provided ULevel object
```

<a id="sym-1149075"></a>

## FWorldTileCollectionModel::PrepareToLoadLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 175 · prototype

```
void FWorldTileCollectionModel::PrepareToLoadLevels(FWorldTileModelList & InLevels)
```

Комментарий исходника

```
Moves world origin closer to levels which are going to be loaded 
 and unloads levels which are far enough from new world origin
```

<a id="sym-1149076"></a>

## FWorldTileCollectionModel::PreWorldOriginOffset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 178 · prototype

```
void FWorldTileCollectionModel::PreWorldOriginOffset(UWorld * InWorld,FIntVector InSrcOrigin,FIntVector InDstOrigin)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148984)

Комментарий исходника

```
Delegate callback: the world origin is going to be moved.
```

<a id="sym-1149077"></a>

## FWorldTileCollectionModel::PostWorldOriginOffset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 181 · prototype

```
void FWorldTileCollectionModel::PostWorldOriginOffset(UWorld * InWorld,FIntVector InSrcOrigin,FIntVector InDstOrigin)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148985)

Комментарий исходника

```
Delegate callback: the world origin has been moved.
```

<a id="sym-1149078"></a>

## FWorldTileCollectionModel::PopulateLayersList

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 184 · prototype

```
void FWorldTileCollectionModel::PopulateLayersList()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148969)

Комментарий исходника

```
Update list layers
```

<a id="sym-1149079"></a>

## FWorldTileCollectionModel::MoveWorldOrigin

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 187 · prototype

```
void FWorldTileCollectionModel::MoveWorldOrigin(const FIntPoint & InOrigin2D)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149011)

Комментарий исходника

```
Scrolls world origin to specified position
```

<a id="sym-1149080"></a>

## FWorldTileCollectionModel::AddLevelToTheWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 192 · prototype

```
bool FWorldTileCollectionModel::AddLevelToTheWorld(const TSharedPtr<FWorldTileModel> & InLevel)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148979)

Комментарий исходника

```
Adds a loaded level to the world and makes it visible if possible 
@return Whether level was added to the world
```

<a id="sym-1149081"></a>

## FWorldTileCollectionModel::FillLayersSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 195 · prototype

```
void FWorldTileCollectionModel::FillLayersSubMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148953)

Комментарий исходника

```
Fills Layers sub-menu
```

<a id="sym-1149082"></a>

## FWorldTileCollectionModel::FillAdjacentLandscapeSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 198 · prototype

```
void FWorldTileCollectionModel::FillAdjacentLandscapeSubMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148954)

Комментарий исходника

```
Fills adjacent landscape sub-menu
```

<a id="sym-1149083"></a>

## FWorldTileCollectionModel::FillReimportTiledLandscapeSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 201 · prototype

```
void FWorldTileCollectionModel::FillReimportTiledLandscapeSubMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148955)

Комментарий исходника

```
Fills reimport tiled landscape sub-menu
```

<a id="sym-1149084"></a>

## FWorldTileCollectionModel::FillWeightmapsSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 204 · prototype

```
void FWorldTileCollectionModel::FillWeightmapsSubMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148956)

Комментарий исходника

```
Fills reimport weightmaps sub_menu
```

<a id="sym-1149085"></a>

## FWorldTileCollectionModel::CreateNewLevel_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 208 · prototype

```
void FWorldTileCollectionModel::CreateNewLevel_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148996)

Комментарий исходника

```
Creates a new level; prompts for level save location
```

<a id="sym-1149086"></a>

## FWorldTileCollectionModel::MoveWorldOrigin_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 211 · prototype

```
void FWorldTileCollectionModel::MoveWorldOrigin_Executed()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149012)

Комментарий исходника

```
Moves world origin to selected level position
```

<a id="sym-1149087"></a>

## FWorldTileCollectionModel::ResetWorldOrigin_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 214 · prototype

```
void FWorldTileCollectionModel::ResetWorldOrigin_Executed()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149013)

Комментарий исходника

```
Reset world origin offset
```

<a id="sym-1149088"></a>

## FWorldTileCollectionModel::ResetLevelOrigin_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 217 · prototype

```
void FWorldTileCollectionModel::ResetLevelOrigin_Executed()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149014)

Комментарий исходника

```
Reset world origin offset
```

<a id="sym-1149089"></a>

## FWorldTileCollectionModel::ClearParentLink_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 220 · prototype

```
void FWorldTileCollectionModel::ClearParentLink_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148998)

Комментарий исходника

```
Clear parent links fro selected levels
```

<a id="sym-1149090"></a>

## FWorldTileCollectionModel::AddLandscapeProxy_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 226 · prototype

```
void FWorldTileCollectionModel::AddLandscapeProxy_Executed(FWorldTileModel::EWorldDirections InWhere)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149001)

Комментарий исходника

```
Creates a new Level with landscape proxy in it
@param InWhere  Defines on which side of currently selected landscape level
```

<a id="sym-1149091"></a>

## FWorldTileCollectionModel::CanAddLandscapeProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 229 · prototype

```
bool FWorldTileCollectionModel::CanAddLandscapeProxy(FWorldTileModel::EWorldDirections InWhere) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148999)

Комментарий исходника

```
@return whether it is possible to add a level with landscape proxy at specified location
```

<a id="sym-1149092"></a>

## FWorldTileCollectionModel::CanReimportTiledlandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 232 · prototype

```
bool FWorldTileCollectionModel::CanReimportTiledlandscape() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1149000)

Комментарий исходника

```
@return Whether selection contains tiles with tiled landscape
```

<a id="sym-1149093"></a>

## FWorldTileCollectionModel::ImportTiledLandscape_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 235 · prototype

```
void FWorldTileCollectionModel::ImportTiledLandscape_Executed()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149006)

<a id="sym-1149094"></a>

## FWorldTileCollectionModel::ReimportTiledLandscape_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 238 · prototype

```
void FWorldTileCollectionModel::ReimportTiledLandscape_Executed(FName TargetLayer)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149007)

<a id="sym-1149095"></a>

## FWorldTileCollectionModel::OnToggleLockTilesLocation

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 241 · prototype

```
void FWorldTileCollectionModel::OnToggleLockTilesLocation()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149008)

Комментарий исходника

```
Tiles location locking
```

<a id="sym-1149096"></a>

## FWorldTileCollectionModel::IsLockTilesLocationEnabled

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 243 · prototype

```
bool FWorldTileCollectionModel::IsLockTilesLocationEnabled()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149009)

<a id="sym-1149097"></a>

## FWorldTileCollectionModel::HasMeshProxySupport

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 247 · prototype

```
bool FWorldTileCollectionModel::HasMeshProxySupport() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149018)

Комментарий исходника

```
Whether Editor has support for generating static mesh proxies
```

<a id="sym-1149098"></a>

## FWorldTileCollectionModel::GenerateLODLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 254 · prototype

```
bool FWorldTileCollectionModel::GenerateLODLevels(FLevelModelList InLevelList,int32 TargetLODIndex)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149019)

Комментарий исходника

```
Generates simplified versions of a specified levels. Levels has to be loaded.
Currently all static meshes found inside one level will be merged into one proxy mesh using Simplygon ProxyLOD
Landscape actors will be converted into static meshes using highest landscape LOD entry
```

<a id="sym-1149099"></a>

## FWorldTileCollectionModel::AssignSelectedLevelsToLayer_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.h, строка 257 · prototype

```
void FWorldTileCollectionModel::AssignSelectedLevelsToLayer_Executed(FWorldTileLayer InLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148997)

Комментарий исходника

```
Assign selected levels to current layer
```

<a id="sym-1149100"></a>

## FTileLODEntryDetails::FTileLODEntryDetails

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.cpp, строка 18 · function

```
FTileLODEntryDetails::FTileLODEntryDetails()
```

AST · строки 18–23

```
20 Инициализирует — : LODIndex(0) , RelativeDistance(FWorldTileLODInfo().RelativeStreamingDistance)
22 Пустое тело функции.
```

<a id="sym-1149101"></a>

## UWorldTileDetails::UWorldTileDetails

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.cpp, строка 27 · function

```
UWorldTileDetails::UWorldTileDetails(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–34

```
28 Инициализирует — : Super(ObjectInitializer)
30 Записывает в LOD1.LODIndex значение 0
31 Записывает в LOD2.LODIndex значение 1
32 Записывает в LOD3.LODIndex значение 2
33 Записывает в LOD4.LODIndex значение 3
```

<a id="sym-1149102"></a>

## UWorldTileDetails::SetInfo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.cpp, строка 36 · function

```
void UWorldTileDetails::SetInfo(const FWorldTileInfo & Info,ULevel * Level)
```

AST · строки 36–63

```
38 Записывает в ParentPackageName значение FName(*Info.ParentTilePackageName)
39 Записывает в Position значение Info.Position
40 Записывает в AbsolutePosition значение Info.AbsolutePosition
41 Записывает в Layer значение Info.Layer
42 Записывает в Bounds значение Info.Bounds
43 Записывает в ZOrder значение Info.ZOrder
44 Записывает в bHideInTileView значение Info.bHideInTileView
47 Записывает в NumLOD значение Info.LODList.Num()
48 Объявляет — FTileLODEntryDetails* LODEntries[WORLDTILE_LOD_MAX_INDEX] = {&LOD1, &LOD2, &LOD3, &LOD4};
50 Цикл — for (int32 i = 0; i < WORLDTILE_LOD_MAX_INDEX; ++i)
52   Если (Info.LODList.IsValidIndex(i))
54     Записывает в LODEntries[i]->RelativeDistance значение Info.LODList[i].RelativeStreamingDistance
55     Записывает в LODEntries[i]->SimplificationDetails значение Level ? Level->LevelSimplification[i] : FLevelSimplificationDetails()
57   Иначе
59     Записывает в LODEntries[i]->RelativeDistance значение FWorldTileLODInfo().RelativeStreamingDistance
60     Записывает в LODEntries[i]->SimplificationDetails значение FLevelSimplificationDetails()
```

<a id="sym-1149103"></a>

## UWorldTileDetails::GetInfo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.cpp, строка 65 · function

```
FWorldTileInfo UWorldTileDetails::GetInfo() const
```

AST · строки 65–86

```
67 Объявляет — FWorldTileInfo Info;
69 Записывает в Info.ParentTilePackageName значение ParentPackageName.ToString()
70 Записывает в Info.Position значение Position
71 Записывает в Info.AbsolutePosition значение AbsolutePosition
72 Записывает в Info.Layer значение Layer
73 Записывает в Info.Bounds значение Bounds
74 Записывает в Info.ZOrder значение ZOrder
75 Записывает в Info.bHideInTileView значение bHideInTileView
78 Вызывает Info.LODList.SetNum(FMath::Clamp(NumLOD, 0, WORLDTILE_LOD_MAX_INDEX))
79 Объявляет — const FTileLODEntryDetails* LODEntries[WORLDTILE_LOD_MAX_INDEX] = {&LOD1, &LOD2, &LOD3, &LOD4};
80 Цикл — for (int32 i = 0; i < Info.LODList.Num(); ++i)
82   Записывает в Info.LODList[i].RelativeStreamingDistance значение LODEntries[i]->RelativeDistance
85 Возвращает Info
```

<a id="sym-1149104"></a>

## UWorldTileDetails::PostEditChangeProperty

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.cpp, строка 88 · function

```
void UWorldTileDetails::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 88–136

```
90 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
92 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
93 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
95 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, Position) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, Position))
98   Вызывает PositionChangedEvent.Broadcast()
100 Иначе
100   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, ParentPackageName))
102     Вызывает ParentPackageNameChangedEvent.Broadcast()
104   Иначе
104     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, NumLOD))
106       Вызывает LODSettingsChangedEvent.Broadcast()
108     Иначе
108       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD1) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD1))
111         Вызывает LODSettingsChangedEvent.Broadcast()
113       Иначе
113         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD2) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD2))
116           Вызывает LODSettingsChangedEvent.Broadcast()
118         Иначе
118           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD3) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD3))
121             Вызывает LODSettingsChangedEvent.Broadcast()
123           Иначе
123             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD4) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD4))
126               Вызывает LODSettingsChangedEvent.Broadcast()
128             Иначе
128               Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, ZOrder))
130                 Вызывает ZOrderChangedEvent.Broadcast()
132               Иначе
132                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWorldTileDetails, bHideInTileView))
134                   Вызывает HideInTileViewChangedEvent.Broadcast()
```

<a id="sym-1149105"></a>

## UWorldTileDetails::PostEditUndo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.cpp, строка 138 · function

```
void UWorldTileDetails::PostEditUndo()
```

AST · строки 138–143

```
140 Вызывает Super::PostEditUndo()
142 Вызывает PostUndoEvent.Broadcast()
```

<a id="sym-1149106"></a>

## FTileLODEntryDetails::GENERATED_USTRUCT_BODY

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 24 · prototype

```
FTileLODEntryDetails::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1149107"></a>

## FTileLODEntryDetails::FTileLODEntryDetails

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 37 · prototype

```
FTileLODEntryDetails::FTileLODEntryDetails()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149100)

<a id="sym-1149108"></a>

## UWorldTileDetails::DECLARE_EVENT

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 105 · prototype

```
UWorldTileDetails::DECLARE_EVENT(UWorldTileDetails,FTilePropertyChanged)
```

Явное объявление · строки 105–105

```
Объявляет событие. Аргументы объявления — (UWorldTileDetails,FTilePropertyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1149109"></a>

## UWorldTileDetails::PostEditChangeProperty

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 115 · prototype

```
void UWorldTileDetails::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149104)

Комментарий исходника

```
UObject interface
```

<a id="sym-1149110"></a>

## UWorldTileDetails::PostEditUndo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 116 · prototype

```
void UWorldTileDetails::PostEditUndo()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149105)

<a id="sym-1149111"></a>

## UWorldTileDetails::SetInfo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 120 · prototype

```
void UWorldTileDetails::SetInfo(const FWorldTileInfo & Info,ULevel * Level)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149102)

Комментарий исходника

```
Initialize tile details with values stored in FWorldTileInfo object
```

<a id="sym-1149112"></a>

## UWorldTileDetails::GetInfo

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetails.h, строка 123 · prototype

```
FWorldTileInfo UWorldTileDetails::GetInfo() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149103)

Комментарий исходника

```
Gets the initialized FWorldTileInfo from this details values
```

<a id="sym-1149113"></a>

## GetWorldRoot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 23 · function

```
FString GetWorldRoot(TWeakPtr<FWorldTileCollectionModel> WorldModel)
```

AST · строки 23–34

```
25 Объявляет — auto PinnedWorldData = WorldModel.Pin();
26 Если (PinnedWorldData.IsValid())
28   Возвращает PinnedWorldData->GetWorld()->WorldComposition->GetWorldRoot()
30 Иначе
32   Возвращает FPackageName::FilenameToLongPackageName(FPaths::ProjectContentDir())
```

<a id="sym-1149114"></a>

## HasLODSuffix

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 36 · function

```
bool HasLODSuffix(const FString & InPackageName)
```

Возвращает результат InPackageName.Contains с аргументами WORLDTILE_LOD_PACKAGE_SUFFIX, ESearchCase::IgnoreCase, ESearchDir::FromEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает InPackageName.Contains(WORLDTILE_LOD_PACKAGE_SUFFIX, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
```

<a id="sym-1149115"></a>

## IsPersistentLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 41 · function

```
bool IsPersistentLevel(const FString & InPackageName,const TSharedPtr<FWorldTileCollectionModel> & InWorldData)
```

AST · строки 41–52

```
43 Если (InWorldData.IsValid() && InWorldData->GetWorld())
45   Если (InWorldData->GetWorld()->GetOutermost()->GetName() == InPackageName)
47     Возвращает true
51 Возвращает false
```

<a id="sym-1149116"></a>

## FWorldTileDetailsCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 56 · function

```
TSharedRef<IDetailCustomization> FWorldTileDetailsCustomization::MakeInstance(TSharedRef<FWorldTileCollectionModel> InWorldModel)
```

AST · строки 56–61

```
58 Объявляет — TSharedRef<FWorldTileDetailsCustomization> Instance = MakeShareable(new FWorldTileDetailsCustomization());
59 Записывает в Instance->WorldModel значение InWorldModel
60 Возвращает Instance
```

<a id="sym-1149117"></a>

## FWorldTileDetailsCustomization::CustomizeDetails

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 63 · function

```
void FWorldTileDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 63–138

```
66 Объявляет — TAttribute<bool> IsPropertyEnabled = TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateSP(this, &FWorldTileDetailsCustomization::IsPropertyEditable) );
70 Объявляет — IDetailCategoryBuilder& TileCategory = DetailLayoutBuilder.EditCategory("Tile");
75 Вызывает TileCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, PackageName))
79 Объявляет — auto ParentPackagePropertyHandle = DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, ParentPackageName));
80 Операция — TileCategory.AddProperty(ParentPackagePropertyHandle) .IsEnabled(IsPropertyEnabled) .CustomWidget() .NameContent() [ ParentPackagePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(LevelPackageWidgetMinDesiredWidth) [ SNew(SPropertyEditorLevelPackage, ParentPackagePropertyHandle) .RootPath(GetWorldRoot(WorldModel)) .SortAlphabetically(true) .OnShouldFilterPackage(this, &FWorldTileDetailsCustomization::OnShouldFilterParentPackage) ]
98 Вызывает TileCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, Position)) .IsEnabled(IsPropertyEnabled)
102 Вызывает TileCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, AbsolutePosition)) .IsEnabled(false)
106 Вызывает TileCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, ZOrder)) .IsEnabled(IsPropertyEnabled)
110 Вызывает TileCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, bHideInTileView)) .IsEnabled(IsPropertyEnabled)
114 Записывает в TileEditableHandle значение DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, bTileEditable))
115 Вызывает TileCategory.AddProperty(TileEditableHandle) .Visibility(EVisibility::Hidden)
120 Объявляет — IDetailCategoryBuilder& LODSettingsCategory = DetailLayoutBuilder.EditCategory("LODSettings");
122 Записывает в NumLODHandle значение DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, NumLOD))
123 Вызывает LODSettingsCategory.AddProperty(NumLODHandle) .IsEnabled(IsPropertyEnabled)
126 Вызывает LODSettingsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD1)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FWorldTileDetailsCustomization::GetLODPropertyVisibility, 1)))
129 Вызывает LODSettingsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD2)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FWorldTileDetailsCustomization::GetLODPropertyVisibility, 2)))
132 Вызывает LODSettingsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD3)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FWorldTileDetailsCustomization::GetLODPropertyVisibility, 3)))
135 Вызывает LODSettingsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UWorldTileDetails, LOD4)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FWorldTileDetailsCustomization::GetLODPropertyVisibility, 4)))
```

<a id="sym-1149118"></a>

## FWorldTileDetailsCustomization::IsPropertyEditable

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 140 · function

```
bool FWorldTileDetailsCustomization::IsPropertyEditable() const
```

AST · строки 140–150

```
143 Объявляет — bool bTileEditable = true;
144 Если (TileEditableHandle->GetValue(bTileEditable) != FPropertyAccess::Fail)
146   Возвращает bTileEditable
149 Возвращает false
```

<a id="sym-1149119"></a>

## FWorldTileDetailsCustomization::GetLODPropertyVisibility

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 152 · function

```
EVisibility FWorldTileDetailsCustomization::GetLODPropertyVisibility(int LODIndex) const
```

AST · строки 152–161

```
154 Объявляет — int32 NumLOD = MAX_int32;
155 Если (NumLODHandle->GetValue(NumLOD) != FPropertyAccess::Fail)
157   Возвращает (NumLOD >= LODIndex ? EVisibility::Visible : EVisibility::Hidden)
160 Возвращает EVisibility::Hidden
```

<a id="sym-1149120"></a>

## FWorldTileDetailsCustomization::OnShouldFilterParentPackage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 163 · function

```
bool FWorldTileDetailsCustomization::OnShouldFilterParentPackage(const FString & InPackageName)
```

AST · строки 163–172

```
166 Если (HasLODSuffix(InPackageName) || IsPersistentLevel(InPackageName, WorldModel.Pin()))
168   Возвращает true
171 Возвращает false
```

<a id="sym-1149121"></a>

## FStreamingLevelDetailsCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 176 · function

```
TSharedRef<IPropertyTypeCustomization> FStreamingLevelDetailsCustomization::MakeInstance(TSharedRef<FWorldTileCollectionModel> InWorldData)
```

AST · строки 176–181

```
178 Объявляет — TSharedRef<FStreamingLevelDetailsCustomization> Instance = MakeShareable(new FStreamingLevelDetailsCustomization());
179 Записывает в Instance->WorldModel значение InWorldData
180 Возвращает Instance
```

<a id="sym-1149122"></a>

## FStreamingLevelDetailsCustomization::CustomizeHeader

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 183 · function

```
void FStreamingLevelDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 183–192

```
187 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1149123"></a>

## FStreamingLevelDetailsCustomization::CustomizeChildren

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 194 · function

```
void FStreamingLevelDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 194–218

```
198 Объявляет — TSharedPtr<IPropertyHandle> StreamingModeProperty = StructPropertyHandle->GetChildHandle(TEXT("StreamingMode"));
199 Объявляет — TSharedPtr<IPropertyHandle> PackageNameProperty = StructPropertyHandle->GetChildHandle(TEXT("PackageName"));
201 Вызывает ChildBuilder.AddProperty(StreamingModeProperty.ToSharedRef())
203 Операция — ChildBuilder.AddProperty(PackageNameProperty.ToSharedRef()) .CustomWidget() .NameContent() [ PackageNameProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(LevelPackageWidgetMinDesiredWidth) [ SNew(SPropertyEditorLevelPackage, PackageNameProperty) .RootPath(GetWorldRoot(WorldModel)) .SortAlphabetically(true) .OnShouldFilterPackage(this, &FStreamingLevelDetailsCustomization::OnShouldFilterStreamingPackage) ]
```

<a id="sym-1149124"></a>

## FStreamingLevelDetailsCustomization::OnShouldFilterStreamingPackage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 220 · function

```
bool FStreamingLevelDetailsCustomization::OnShouldFilterStreamingPackage(const FString & InPackageName) const
```

AST · строки 220–229

```
223 Если (HasLODSuffix(InPackageName) || IsPersistentLevel(InPackageName, WorldModel.Pin()))
225   Возвращает true
228 Возвращает false
```

<a id="sym-1149125"></a>

## FTileLODEntryDetailsCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 234 · function

```
TSharedRef<IPropertyTypeCustomization> FTileLODEntryDetailsCustomization::MakeInstance(TSharedRef<FWorldTileCollectionModel> InWorldData)
```

AST · строки 234–239

```
236 Объявляет — TSharedRef<FTileLODEntryDetailsCustomization> Instance = MakeShareable(new FTileLODEntryDetailsCustomization());
237 Записывает в Instance->WorldModel значение InWorldData
238 Возвращает Instance
```

<a id="sym-1149126"></a>

## FTileLODEntryDetailsCustomization::CustomizeHeader

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 241 · function

```
void FTileLODEntryDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 241–262

```
245 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew( SBox ) .HAlign( HAlign_Center ) [ SNew(SButton) .Text(LOCTEXT("Generate", "Generate")) .OnClicked(this, &FTileLODEntryDetailsCustomization::OnGenerateTile) .IsEnabled(this, &FTileLODEntryDetailsCustomization::IsGenerateTileEnabled) .ToolTipText(LOCTEXT("GenerateLODToolTip", "Creates simplified sub-level by merging geometry into static mesh proxy (requires Simplygon) and exporting landscapes into static meshes")) ] ]
```

<a id="sym-1149127"></a>

## FTileLODEntryDetailsCustomization::CustomizeChildren

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 264 · function

```
void FTileLODEntryDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 264–288

```
268 Записывает в LODIndexHandle значение StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FTileLODEntryDetails, LODIndex) )
272 Объявляет — TSharedPtr<IPropertyHandle> DistanceProperty = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FTileLODEntryDetails, RelativeDistance) );
276 Объявляет — TSharedPtr<IPropertyHandle> SimplificationDetails = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FTileLODEntryDetails, SimplificationDetails) );
280 Вызывает ChildBuilder.AddProperty(LODIndexHandle.ToSharedRef()) .Visibility(EVisibility::Hidden)
283 Вызывает ChildBuilder.AddProperty(DistanceProperty.ToSharedRef()) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FTileLODEntryDetailsCustomization::IsLODDistanceEnabled)))
286 Вызывает ChildBuilder.AddProperty(SimplificationDetails.ToSharedRef()) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FTileLODEntryDetailsCustomization::IsGenerateTileEnabled)))
```

<a id="sym-1149128"></a>

## FTileLODEntryDetailsCustomization::OnGenerateTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 290 · function

```
FReply FTileLODEntryDetailsCustomization::OnGenerateTile()
```

AST · строки 290–304

```
292 Объявляет — int32 LODIndex;
293 Если (LODIndexHandle->GetValue(LODIndex) == FPropertyAccess::Success)
295   Объявляет — TSharedPtr<FWorldTileCollectionModel> PinnedWorldModel = WorldModel.Pin();
296   Если (PinnedWorldModel.IsValid())
298     Объявляет — FLevelModelList LevelsList = PinnedWorldModel->GetSelectedLevels();
299     Вызывает PinnedWorldModel->GenerateLODLevels(LevelsList, LODIndex)
303 Возвращает FReply::Handled()
```

<a id="sym-1149129"></a>

## FTileLODEntryDetailsCustomization::IsGenerateTileEnabled

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 306 · function

```
bool FTileLODEntryDetailsCustomization::IsGenerateTileEnabled() const
```

AST · строки 306–315

```
308 Объявляет — TSharedPtr<FWorldTileCollectionModel> PinnedWorldModel = WorldModel.Pin();
309 Если (PinnedWorldModel.IsValid())
311   Возвращает PinnedWorldModel->AreAnySelectedLevelsLoaded() && (PinnedWorldModel->HasMeshProxySupport() || PinnedWorldModel->AreAnySelectedLevelsHaveLandscape())
314 Возвращает false
```

<a id="sym-1149130"></a>

## FTileLODEntryDetailsCustomization::IsLODDistanceEnabled

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.cpp, строка 317 · function

```
bool FTileLODEntryDetailsCustomization::IsLODDistanceEnabled() const
```

AST · строки 317–326

```
319 Объявляет — TSharedPtr<FWorldTileCollectionModel> PinnedWorldModel = WorldModel.Pin();
320 Если (PinnedWorldModel.IsValid())
322   Возвращает PinnedWorldModel->AreAnySelectedLevelsEditable()
325 Возвращает false
```

<a id="sym-1149131"></a>

## FWorldTileDetailsCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FWorldTileDetailsCustomization::MakeInstance(TSharedRef<FWorldTileCollectionModel> InWorldData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149116)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1149132"></a>

## FWorldTileDetailsCustomization::CustomizeDetails

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 23 · prototype

```
void FWorldTileDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149117)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149133"></a>

## FWorldTileDetailsCustomization::IsPropertyEditable

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 27 · prototype

```
bool FWorldTileDetailsCustomization::IsPropertyEditable() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149118)

Комментарий исходника

```
Whether property should be editable (depends on level load status and level lock status)
```

<a id="sym-1149134"></a>

## FWorldTileDetailsCustomization::GetLODPropertyVisibility

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 30 · prototype

```
EVisibility FWorldTileDetailsCustomization::GetLODPropertyVisibility(int LODIndex) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149119)

Комментарий исходника

```
Whether LOD entry property should be visible (depends on LOD entries num)
```

<a id="sym-1149135"></a>

## FWorldTileDetailsCustomization::OnShouldFilterParentPackage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 33 · prototype

```
bool FWorldTileDetailsCustomization::OnShouldFilterParentPackage(const FString & PackageName)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149120)

Комментарий исходника

```
Whether a particular package should be filtered out from a parent level package property editor
```

<a id="sym-1149136"></a>

## FStreamingLevelDetailsCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 46 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStreamingLevelDetailsCustomization::MakeInstance(TSharedRef<FWorldTileCollectionModel> InWorldData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149121)

<a id="sym-1149137"></a>

## FStreamingLevelDetailsCustomization::CustomizeHeader

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 49 · prototype

```
void FStreamingLevelDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149122)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1149138"></a>

## FStreamingLevelDetailsCustomization::CustomizeChildren

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 50 · prototype

```
void FStreamingLevelDetailsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149123)

<a id="sym-1149139"></a>

## FStreamingLevelDetailsCustomization::OnShouldFilterStreamingPackage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 53 · prototype

```
bool FStreamingLevelDetailsCustomization::OnShouldFilterStreamingPackage(const FString & InPackageName) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149124)

<a id="sym-1149140"></a>

## FTileLODEntryDetailsCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 64 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTileLODEntryDetailsCustomization::MakeInstance(TSharedRef<FWorldTileCollectionModel> InWorldData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149125)

<a id="sym-1149141"></a>

## FTileLODEntryDetailsCustomization::CustomizeHeader

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 67 · prototype

```
void FTileLODEntryDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149126)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1149142"></a>

## FTileLODEntryDetailsCustomization::CustomizeChildren

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 68 · prototype

```
void FTileLODEntryDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149127)

<a id="sym-1149143"></a>

## FTileLODEntryDetailsCustomization::OnGenerateTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 71 · prototype

```
FReply FTileLODEntryDetailsCustomization::OnGenerateTile()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149128)

<a id="sym-1149144"></a>

## FTileLODEntryDetailsCustomization::IsGenerateTileEnabled

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 72 · prototype

```
bool FTileLODEntryDetailsCustomization::IsGenerateTileEnabled() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149129)

<a id="sym-1149145"></a>

## FTileLODEntryDetailsCustomization::IsLODDistanceEnabled

Source/Editor/WorldBrowser/Private/Tiles/WorldTileDetailsCustomization.h, строка 73 · prototype

```
bool FTileLODEntryDetailsCustomization::IsLODDistanceEnabled() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149130)

<a id="sym-1149146"></a>

## FWorldTileModel::FWorldTileModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 30 · function

```
FWorldTileModel::FWorldTileModel(FWorldTileCollectionModel & InWorldModel,int32 InTileIdx)
```

AST · строки 30–93

```
31 Инициализирует — : FLevelModel(InWorldModel) , TileIdx(InTileIdx) , TileDetails(NULL) , bWasShelved(false)
36 Объявляет — UWorldComposition* WorldComposition = LevelCollectionModel.GetWorld()->WorldComposition;
39 Записывает в TileDetails значение NewObject<UWorldTileDetails>(GetTransientPackage(), NAME_None, RF_Transient)
40 Вызывает TileDetails->AddToRoot()
42 Вызывает TileDetails->SetFlags(RF_Transactional)
46 Вызывает TileDetails->PostUndoEvent.AddRaw(this, &FWorldTileModel::OnPostUndoEvent)
47 Вызывает TileDetails->PositionChangedEvent.AddRaw(this, &FWorldTileModel::OnPositionPropertyChanged)
48 Вызывает TileDetails->ParentPackageNameChangedEvent.AddRaw(this, &FWorldTileModel::OnParentPackageNamePropertyChanged)
49 Вызывает TileDetails->LODSettingsChangedEvent.AddRaw(this, &FWorldTileModel::OnLODSettingsPropertyChanged)
50 Вызывает TileDetails->ZOrderChangedEvent.AddRaw(this, &FWorldTileModel::OnZOrderPropertyChanged)
51 Вызывает TileDetails->HideInTileViewChangedEvent.AddRaw(this, &FWorldTileModel::OnHideInTileViewChanged)
54 Если (WorldComposition->GetTilesList().IsValidIndex(TileIdx))
56   Объявляет — FWorldCompositionTile& Tile = WorldComposition->GetTilesList()[TileIdx];
58   Записывает в TileDetails->PackageName значение Tile.PackageName
59   Записывает в TileDetails->bPersistentLevel значение false
62   Вызывает SetAssetName(Tile.PackageName)
64   Объявляет — FString AssetNameString = FString::Printf(TEXT("%s %s"), *UPackage::StaticClass()->GetName(), *Tile.PackageName.ToString());
65   Записывает в AssetName значение FName(*AssetNameString)
68   Объявляет — UPackage* LevelPackage = Cast<UPackage>(StaticFindObjectFast( UPackage::StaticClass(), NULL, Tile.PackageName) );
69   Если (LevelPackage)
72     Объявляет — UWorld* World = UWorld::FindWorldInPackage(LevelPackage);
73     Если (IsValid(World))
75       Записывает в LoadedLevel значение World->PersistentLevel
77       Записывает в TileDetails->bTileEditable значение true
78       Если (World->PersistentLevel->bIsVisible)
80         Вызывает LoadedLevel.Get()->LevelBoundsActorUpdated().AddRaw(this, &FWorldTileModel::OnLevelBoundsActorUpdated)
85   Вызывает TileDetails->SetInfo(Tile.Info, LoadedLevel.Get())
87 Иначе
89   Записывает в TileDetails->PackageName значение LevelCollectionModel.GetWorld()->GetOutermost()->GetFName()
90   Записывает в TileDetails->bPersistentLevel значение true
91   Записывает в LoadedLevel значение LevelCollectionModel.GetWorld()->PersistentLevel
```

<a id="sym-1149147"></a>

## FWorldTileModel::~FWorldTileModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 95 · function

```
FWorldTileModel::~FWorldTileModel()
```

AST · строки 95–114

```
97 Если (TileDetails)
99   Вызывает TileDetails->PostUndoEvent.RemoveAll(this)
100   Вызывает TileDetails->PositionChangedEvent.RemoveAll(this)
101   Вызывает TileDetails->ParentPackageNameChangedEvent.RemoveAll(this)
102   Вызывает TileDetails->LODSettingsChangedEvent.RemoveAll(this)
103   Вызывает TileDetails->ZOrderChangedEvent.RemoveAll(this)
104   Вызывает TileDetails->HideInTileViewChangedEvent.RemoveAll(this)
106   Вызывает TileDetails->RemoveFromRoot()
107   Вызывает TileDetails->MarkAsGarbage()
110 Если (LoadedLevel.IsValid())
112   Вызывает LoadedLevel.Get()->LevelBoundsActorUpdated().RemoveAll(this)
```

<a id="sym-1149148"></a>

## FWorldTileModel::GetNodeObject

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 116 · function

```
UObject * FWorldTileModel::GetNodeObject()
```

AST · строки 116–120

```
119 Возвращает TileDetails
```

<a id="sym-1149149"></a>

## FWorldTileModel::GetLevelObject

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 122 · function

```
ULevel * FWorldTileModel::GetLevelObject() const
```

Возвращает результат LoadedLevel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает LoadedLevel.Get()
```

<a id="sym-1149150"></a>

## FWorldTileModel::IsRootTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 127 · function

```
bool FWorldTileModel::IsRootTile() const
```

AST · строки 127–130

```
129 Возвращает TileDetails->bPersistentLevel
```

<a id="sym-1149151"></a>

## FWorldTileModel::SetAssetName

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 132 · function

```
void FWorldTileModel::SetAssetName(const FName & PackageName)
```

AST · строки 132–136

```
134 Объявляет — FString AssetNameString = FString::Printf(TEXT("%s %s"), *UPackage::StaticClass()->GetName(), *PackageName.ToString());
135 Записывает в AssetName значение FName(*AssetNameString)
```

<a id="sym-1149152"></a>

## FWorldTileModel::GetAssetName

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 138 · function

```
FName FWorldTileModel::GetAssetName() const
```

AST · строки 138–141

```
140 Возвращает AssetName
```

<a id="sym-1149153"></a>

## FWorldTileModel::GetLongPackageName

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 143 · function

```
FName FWorldTileModel::GetLongPackageName() const
```

AST · строки 143–146

```
145 Возвращает TileDetails->PackageName
```

<a id="sym-1149154"></a>

## FWorldTileModel::UpdateAsset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 148 · function

```
void FWorldTileModel::UpdateAsset(const FAssetData & AssetData)
```

AST · строки 148–168

```
150 Вызывает check(TileDetails != nullptr)
151 Объявляет — const FName OldPackageName = TileDetails->PackageName;
154 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : LevelCollectionModel.GetAllLevels())
156   Объявляет — TSharedPtr<FWorldTileModel> WorldTileModel = StaticCastSharedPtr<FWorldTileModel>(LevelModel);
158   Вызывает check(WorldTileModel->TileDetails != nullptr)
159   Если (WorldTileModel->TileDetails->ParentPackageName == OldPackageName)
161     Записывает в WorldTileModel->TileDetails->ParentPackageName значение AssetData.PackageName
165 Объявляет — const FName PackageName = AssetData.PackageName;
166 Вызывает SetAssetName(PackageName)
167 Записывает в TileDetails->PackageName значение PackageName
```

<a id="sym-1149155"></a>

## FWorldTileModel::GetLevelPosition2D

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 170 · function

```
FVector2D FWorldTileModel::GetLevelPosition2D() const
```

AST · строки 170–180

```
172 Если (TileDetails->Bounds.IsValid && !TileDetails->bHideInTileView)
174   Объявляет — FVector LevelPosition = GetLevelCurrentPosition();
175   Объявляет — FVector2D LevelPosition2D = FVector2D(LevelPosition);
176   Возвращает LevelPosition2D - FVector2D(TileDetails->Bounds.GetExtent()) + GetLevelTranslationDelta()
179 Возвращает FVector2D(0, 0)
```

<a id="sym-1149156"></a>

## FWorldTileModel::GetLevelSize2D

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 182 · function

```
FVector2D FWorldTileModel::GetLevelSize2D() const
```

AST · строки 182–191

```
184 Если (TileDetails->Bounds.IsValid && !TileDetails->bHideInTileView)
186   Объявляет — FVector LevelSize = TileDetails->Bounds.GetSize();
187   Возвращает FVector2D(LevelSize.X, LevelSize.Y)
190 Возвращает FVector2D(-1, -1)
```

<a id="sym-1149157"></a>

## FWorldTileModel::OnDrop

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 193 · function

```
void FWorldTileModel::OnDrop(const TSharedPtr<FLevelDragDropOp> & Op)
```

AST · строки 193–212

```
195 Объявляет — FLevelModelList LevelModelList;
197 Цикл — for (auto It = Op->LevelsToDrop.CreateConstIterator(); It; ++It)
199   Объявляет — ULevel* Level = (*It).Get();
200   Объявляет — TSharedPtr<FLevelModel> LevelModel = LevelCollectionModel.FindLevelModel(Level);
201   Если (LevelModel.IsValid())
203     Вызывает LevelModelList.Add(LevelModel)
207 Если (LevelModelList.Num())
209   Объявляет — const FScopedTransaction AssignParentTransaction(LOCTEXT("AssignParentTransaction", "Assign Parent Level"));
210   Вызывает LevelCollectionModel.AssignParent(LevelModelList, this->AsShared())
```

<a id="sym-1149158"></a>

## FWorldTileModel::IsGoodToDrop

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 214 · function

```
bool FWorldTileModel::IsGoodToDrop(const TSharedPtr<FLevelDragDropOp> & Op) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–217

```
216 Возвращает true
```

<a id="sym-1149159"></a>

## FWorldTileModel::ShouldBeVisible

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 219 · function

```
bool FWorldTileModel::ShouldBeVisible(FBox EditableArea) const
```

AST · строки 219–259

```
221 Если (IsRootTile())
223   Возвращает true
227 Если (!LevelCollectionModel.IsOriginRebasingEnabled())
229   Возвращает true
233 Если (LevelCollectionModel.GetWorld()->WorldComposition->bTemporarilyDisableOriginTracking)
235   Возвращает true
238 Объявляет — FBox LevelBBox = GetLevelBounds();
241 Если (!LevelBBox.IsValid)
243   Возвращает true
247 Если (EditableArea.IsInsideXY(LevelBBox))
249   Возвращает true
253 Если (LevelBBox.IntersectXY(EditableArea))
255   Возвращает true
258 Возвращает false
```

<a id="sym-1149160"></a>

## FWorldTileModel::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 261 · function

```
void FWorldTileModel::SetVisibleInEditor(bool bVisible)
```

AST · строки 261–303

```
263 Если (LevelCollectionModel.IsReadOnly())
265   Завершает вызов без значения
268 Объявляет — ULevel* Level = GetLevelObject();
270 Если (Level == NULL)
272   Завершает вызов без значения
276 Если (IsVisibleInEditor() == bVisible)
278   Завершает вызов без значения
282 Если (bVisible && !ShouldBeVisible(LevelCollectionModel.EditableWorldArea()))
284   Завершает вызов без значения
288 Записывает в bWasShelved значение false
291 Объявляет — FScopedTransaction Transaction( LOCTEXT("ToggleVisibility", "Toggle Level Visibility") );
294 Вызывает EditorLevelUtils::SetLevelVisibility( Level, bVisible, true )
297 Вызывает check(GetLevelObject()->bIsVisible == bVisible)
301 Вызывает Transaction.Cancel()
```

<a id="sym-1149161"></a>

## FWorldTileModel::IsShelved

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 305 · function

```
bool FWorldTileModel::IsShelved() const
```

AST · строки 305–308

```
307 Возвращает (GetLevelObject() == NULL || bWasShelved)
```

<a id="sym-1149162"></a>

## FWorldTileModel::Shelve

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 310 · function

```
void FWorldTileModel::Shelve()
```

AST · строки 310–320

```
312 Если (LevelCollectionModel.IsReadOnly() || IsShelved() || IsRootTile() || !LevelCollectionModel.IsOriginRebasingEnabled())
314   Завершает вызов без значения
318 Вызывает SetVisibleInEditor(false)
319 Записывает в bWasShelved значение true
```

<a id="sym-1149163"></a>

## FWorldTileModel::Unshelve

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 322 · function

```
void FWorldTileModel::Unshelve()
```

AST · строки 322–332

```
324 Если (LevelCollectionModel.IsReadOnly() || !IsShelved())
326   Завершает вызов без значения
330 Вызывает SetVisibleInEditor(true)
331 Записывает в bWasShelved значение false
```

<a id="sym-1149164"></a>

## FWorldTileModel::IsLandscapeBased

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 334 · function

```
bool FWorldTileModel::IsLandscapeBased() const
```

Возвращает результат Landscape.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает Landscape.IsValid()
```

<a id="sym-1149165"></a>

## FWorldTileModel::IsTiledLandscapeBased

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 339 · function

```
bool FWorldTileModel::IsTiledLandscapeBased() const
```

Возвращает результат CanReimportHeightmap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает CanReimportHeightmap()
```

<a id="sym-1149166"></a>

## FWorldTileModel::CanReimportHeightmap

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 344 · function

```
bool FWorldTileModel::CanReimportHeightmap() const
```

AST · строки 344–369

```
346 Если (IsLandscapeBased() && !GetLandscape()->ReimportHeightmapFilePath.IsEmpty())
349   Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
350   Объявляет — const FString TargetExtension = FPaths::GetExtension(GetLandscape()->ReimportHeightmapFilePath, true);
351   Объявляет — const ILandscapeHeightmapFileFormat* HeightmapFormat = LandscapeEditorModule.GetHeightmapFormatByExtension(*TargetExtension);
353   Объявляет — FLandscapeFileInfo HeightmapInfo = HeightmapFormat->Validate(*GetLandscape()->ReimportHeightmapFilePath, NAME_None);
354   Если (HeightmapInfo.ResultCode != ELandscapeImportResult::Error)
356     Объявляет — FIntRect ComponentsRect = GetLandscape()->GetBoundingRect();
358     Перебор — for (FLandscapeFileResolution& PossibleResolution: HeightmapInfo.PossibleResolutions)
360       Если ((PossibleResolution.Width == (ComponentsRect.Width() + 1)) && (PossibleResolution.Height == (ComponentsRect.Height() + 1)))
362         Возвращает true
368 Возвращает false
```

<a id="sym-1149167"></a>

## FWorldTileModel::IsLandscapeProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 371 · function

```
bool FWorldTileModel::IsLandscapeProxy() const
```

Возвращает результат IsLandscapeStreamingProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает IsLandscapeStreamingProxy()
```

<a id="sym-1149168"></a>

## FWorldTileModel::IsLandscapeStreamingProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 376 · function

```
bool FWorldTileModel::IsLandscapeStreamingProxy() const
```

AST · строки 376–379

```
378 Возвращает (Landscape.IsValid() && Landscape.Get()->IsA(ALandscapeStreamingProxy::StaticClass()))
```

<a id="sym-1149169"></a>

## FWorldTileModel::IsInLayersList

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 381 · function

```
bool FWorldTileModel::IsInLayersList(const TArray<FWorldTileLayer> & InLayerList) const
```

AST · строки 381–389

```
383 Если (InLayerList.Num() > 0)
385   Возвращает InLayerList.Contains(TileDetails->Layer)
388 Возвращает true
```

<a id="sym-1149170"></a>

## FWorldTileModel::GetLandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 391 · function

```
ALandscapeProxy * FWorldTileModel::GetLandscape() const
```

Возвращает результат Landscape.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает Landscape.Get()
```

<a id="sym-1149171"></a>

## FWorldTileModel::AssignToLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 396 · function

```
void FWorldTileModel::AssignToLayer(const FWorldTileLayer & InLayer)
```

AST · строки 396–408

```
398 Если (LevelCollectionModel.IsReadOnly())
400   Завершает вызов без значения
403 Если (!IsRootTile() && IsLoaded())
405   Записывает в TileDetails->Layer значение InLayer
406   Вызывает OnLevelInfoUpdated()
```

<a id="sym-1149172"></a>

## FWorldTileModel::GetLevelBounds

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 410 · function

```
FBox FWorldTileModel::GetLevelBounds() const
```

AST · строки 410–426

```
413 Объявляет — FBox Bounds = TileDetails->Bounds;
415 Если (Bounds.IsValid)
418   Объявляет — FVector LevelPosition = GetLevelCurrentPosition();
419   Объявляет — FVector LevelExtent = Bounds.GetExtent();
421   Записывает в Bounds.Min значение LevelPosition - LevelExtent
422   Записывает в Bounds.Max значение LevelPosition + LevelExtent
425 Возвращает Bounds
```

<a id="sym-1149173"></a>

## FWorldTileModel::CalcAbsoluteLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 428 · function

```
FIntVector FWorldTileModel::CalcAbsoluteLevelPosition() const
```

AST · строки 428–437

```
430 Объявляет — TSharedPtr<FWorldTileModel> ParentModel = StaticCastSharedPtr<FWorldTileModel>(GetParent());
431 Если (ParentModel.IsValid())
433   Возвращает TileDetails->Position + ParentModel->CalcAbsoluteLevelPosition()
436 Возвращает IsRootTile() ? FIntVector::ZeroValue : TileDetails->Position
```

<a id="sym-1149174"></a>

## FWorldTileModel::GetAbsoluteLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 439 · function

```
FIntVector FWorldTileModel::GetAbsoluteLevelPosition() const
```

AST · строки 439–442

```
441 Возвращает IsRootTile() ? FIntVector::ZeroValue : TileDetails->AbsolutePosition
```

<a id="sym-1149175"></a>

## FWorldTileModel::GetRelativeLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 444 · function

```
FIntVector FWorldTileModel::GetRelativeLevelPosition() const
```

AST · строки 444–447

```
446 Возвращает IsRootTile() ? FIntVector::ZeroValue : TileDetails->Position
```

<a id="sym-1149176"></a>

## FWorldTileModel::GetLevelCurrentPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 449 · function

```
FVector FWorldTileModel::GetLevelCurrentPosition() const
```

AST · строки 449–462

```
451 Если (TileDetails->Bounds.IsValid)
453   Объявляет — UWorld* CurrentWorld = (LevelCollectionModel.IsSimulating() ? LevelCollectionModel.GetSimulationWorld() : LevelCollectionModel.GetWorld());
455   Объявляет — FVector LevelLocalPosition(TileDetails->Bounds.GetCenter());
456   Объявляет — FIntVector LevelOffset = GetAbsoluteLevelPosition();
458   Возвращает LevelLocalPosition + FVector(LevelOffset - CurrentWorld->OriginLocation)
461 Возвращает FVector::ZeroVector
```

<a id="sym-1149177"></a>

## FWorldTileModel::SetLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 464 · function

```
void FWorldTileModel::SetLevelPosition(const FIntVector & InPosition,const FIntPoint * InLandscapeSectionOffset)
```

AST · строки 464–524

```
467 Объявляет — TSharedPtr<FWorldTileModel> ParentModel = StaticCastSharedPtr<FWorldTileModel>(GetParent());
468 Объявляет — FIntVector ParentAbsolutePostion = ParentModel.IsValid() ? ParentModel->GetAbsoluteLevelPosition() : FIntVector::ZeroValue;
471 Объявляет — FIntVector Offset = InPosition - TileDetails->AbsolutePosition;
472 Объявляет — FIntPoint LandscapeOffset = InLandscapeSectionOffset ? *InLandscapeSectionOffset : FIntPoint(Offset.X, Offset.Y);
474 Вызывает TileDetails->Modify()
477 Записывает в TileDetails->AbsolutePosition значение InPosition
480 Записывает в TileDetails->Position значение TileDetails->AbsolutePosition - ParentAbsolutePostion
483 Вызывает OnLevelInfoUpdated()
486 Объявляет — ULevel* Level = GetLevelObject();
487 Если (Level != nullptr && Level->bIsVisible)
490   Если (!ShouldBeVisible(LevelCollectionModel.EditableWorldArea()))
492     Вызывает Shelve()
496   Если (Offset != FIntVector::ZeroValue)
498     Вызывает Level->ApplyWorldOffset(FVector(Offset), false)
500     Перебор — for (AActor* Actor : Level->Actors)
502       Если (Actor != nullptr)
504         Вызывает GEditor->BroadcastOnActorMoved(Actor)
510 Если (IsLandscapeBased())
512   Вызывает UpdateLandscapeSectionsOffset(LandscapeOffset)
513   Объявляет — bool bShowWarnings = true;
514   Вызывает ULandscapeInfo::RecreateLandscapeInfo(LevelCollectionModel.GetWorld(), bShowWarnings)
518 Цикл — for (auto It = AllChildren.CreateIterator(); It; ++It)
520   Объявляет — TSharedPtr<FWorldTileModel> ChildModel = StaticCastSharedPtr<FWorldTileModel>(*It);
521   Объявляет — FIntVector ChildPosition = TileDetails->AbsolutePosition + ChildModel->GetRelativeLevelPosition();
522   Вызывает ChildModel->SetLevelPosition(ChildPosition)
```

<a id="sym-1149178"></a>

## FWorldTileModel::UpdateLandscapeSectionsOffset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 526 · function

```
void FWorldTileModel::UpdateLandscapeSectionsOffset(FIntPoint LevelOffset)
```

AST · строки 526–538

```
528 Объявляет — ALandscapeProxy* LandscapeProxy = GetLandscape();
529 Если (LandscapeProxy)
532   Объявляет — FVector DrawScale = LandscapeProxy->GetRootComponent()->GetRelativeScale3D();
533   Объявляет — FIntPoint QuadsSpaceOffset;
534   Записывает в QuadsSpaceOffset.X значение FMath::RoundToInt(LevelOffset.X / DrawScale.X)
535   Записывает в QuadsSpaceOffset.Y значение FMath::RoundToInt(LevelOffset.Y / DrawScale.Y)
536   Вызывает LandscapeProxy->SetSectionBase(QuadsSpaceOffset + LandscapeProxy->GetSectionBase())
```

<a id="sym-1149179"></a>

## FWorldTileModel::Update

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 540 · function

```
void FWorldTileModel::Update()
```

AST · строки 540–588

```
542 Если (!IsRootTile())
544   Записывает в Landscape значение NULL
546   Объявляет — ULevel* Level = GetLevelObject();
548   Объявляет — FWorldTileInfo Info = LevelCollectionModel.GetWorld()->WorldComposition->GetTileInfo(TileDetails->PackageName);
549   Вызывает TileDetails->SetInfo(Info, Level)
551   Если (Level != nullptr && Level->bIsVisible)
553     Если (Level->LevelBoundsActor.IsValid())
555       Записывает в TileDetails->Bounds значение Level->LevelBoundsActor.Get()->GetComponentsBoundingBox()
559     Если (TileDetails->Bounds.IsValid)
561       Объявляет — FBox LevelWorldBounds = TileDetails->Bounds;
562       Объявляет — FIntVector LevelAbolutePosition = GetAbsoluteLevelPosition();
563       Объявляет — FIntVector LevelOffset = LevelAbolutePosition - LevelCollectionModel.GetWorld()->OriginLocation;
565       Записывает в TileDetails->Bounds значение LevelWorldBounds.ShiftBy(-FVector(LevelOffset))
568     Вызывает OnLevelInfoUpdated()
571     Цикл — for (int32 ActorIndex = 0; ActorIndex < Level->Actors.Num() ; ++ActorIndex)
573       Объявляет — AActor* Actor = Level->Actors[ActorIndex];
574       Если (Actor)
576         Объявляет — ALandscapeProxy* LandscapeActor = Cast<ALandscapeProxy>(Actor);
577         Если (LandscapeActor)
579           Записывает в Landscape значение LandscapeActor
580           Выходит из ближайшего цикла или switch — break;
587 Вызывает FLevelModel::Update()
```

<a id="sym-1149180"></a>

## FWorldTileModel::LoadLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 590 · function

```
void FWorldTileModel::LoadLevel()
```

AST · строки 590–684

```
593 Если (bLoadingLevel || LoadedLevel.IsValid())
595   Завершает вызов без значения
599 Объявляет — ULevelStreaming* LevelStreaming = GetAssociatedStreamingLevel();
601 Вызывает check(LevelStreaming && LevelStreaming->GetLoadedLevel() == nullptr)
603 Записывает в bLoadingLevel значение true
607 Объявляет — FName LevelPackageName = LevelStreaming->GetWorldAssetPackageFName();
609 Вызывает ULevel::StreamedLevelsOwningWorld.Add(LevelPackageName, LevelCollectionModel.GetWorld())
610 Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd(LevelPackageName) значение LevelCollectionModel.GetWorld()->WorldType
612 Объявляет — UPackage* LevelPackage = LoadPackage(nullptr, *LevelPackageName.ToString(), LOAD_None);
614 Вызывает ULevel::StreamedLevelsOwningWorld.Remove(LevelPackageName)
615 Вызывает UWorld::WorldTypePreLoadMap.Remove(LevelPackageName)
618 Объявляет — UWorld* LevelWorld = UWorld::FindWorldInPackage(LevelPackage);
620 Если (LevelWorld == nullptr)
622   Записывает в LevelWorld значение UWorld::FollowWorldRedirectorInPackage(LevelPackage)
625 Если (LevelWorld && LevelWorld->PersistentLevel)
628   Записывает в LevelStreaming->LevelColor значение LevelWorld->PersistentLevel->LevelColor
630   Ветка препроцессора — #if WITH_EDITOR
633     Если (LevelWorld->PersistentLevel->bIsVisible && LevelWorld->PersistentLevel->OwningWorld != LevelCollectionModel.GetWorld())
635       Если (UWorldComposition* OldWorldComposition = LevelWorld->WorldComposition)
637         Вызывает OldWorldComposition->OnLevelRemovedFromWorld(LevelWorld->PersistentLevel)
640       Вызывает OnLevelInfoUpdated()
642       Если (UWorldComposition* NewWorldComposition = LevelCollectionModel.GetWorld()->WorldComposition)
644         Вызывает NewWorldComposition->OnLevelAddedToWorld(LevelWorld->PersistentLevel)
652 Вызывает LevelStreaming->SetShouldBeLoaded(true)
653 Вызывает LevelStreaming->SetShouldBeVisible(false)
654 Вызывает LevelStreaming->SetShouldBeVisibleInEditor(false)
655 Вызывает LevelCollectionModel.GetWorld()->FlushLevelStreaming()
657 Записывает в LoadedLevel значение LevelStreaming->GetLoadedLevel()
659 Записывает в bWasShelved значение false
661 Если (LoadedLevel.IsValid())
665   Объявляет — FUnmodifiableObject ImmuneLevel(LoadedLevel.Get());
668   Объявляет — const bool bShouldBeVisible = ShouldBeVisible(LevelCollectionModel.EditableWorldArea());
669   Вызывает EditorLevelUtils::SetLevelVisibility(LoadedLevel.Get(), bShouldBeVisible, true)
672   Записывает в bWasShelved значение !bShouldBeVisible
675 Записывает в bLoadingLevel значение false
678 Записывает в TileDetails->bTileEditable значение LoadedLevel.IsValid()
680 Если ((GEditor != nullptr) && (GEditor->Trans != nullptr))
682   Вызывает GEditor->Trans->Reset(LOCTEXT("Loaded", "Discard undo history."))
```

<a id="sym-1149181"></a>

## FWorldTileModel::GetAssociatedStreamingLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 686 · function

```
ULevelStreaming * FWorldTileModel::GetAssociatedStreamingLevel()
```

AST · строки 686–718

```
688 Объявляет — FName PackageName = TileDetails->PackageName;
689 Объявляет — UWorld* PersistentWorld = LevelCollectionModel.GetWorld();
692 Объявляет — auto Predicate = [&](ULevelStreaming* StreamingLevel) { return (StreamingLevel && StreamingLevel->GetWorldAssetPackageFName() == PackageName && StreamingLevel->HasAnyFlags(RF_Transient)); };
697 Объявляет — ULevelStreaming* AssociatedStreamingLevel = nullptr;
699 Если (ULevelStreaming*const* FoundStreamingLevel = PersistentWorld->GetStreamingLevels().FindByPredicate(Predicate))
701   Записывает в AssociatedStreamingLevel значение *FoundStreamingLevel
704 Если (AssociatedStreamingLevel == nullptr)
707   Записывает в AssociatedStreamingLevel значение NewObject<ULevelStreamingDynamic>(PersistentWorld, NAME_None, RF_Transient)
709   Вызывает AssociatedStreamingLevel->SetWorldAssetByPackageName(PackageName)
710   Записывает в AssociatedStreamingLevel->LevelColor значение GetLevelColor()
711   Записывает в AssociatedStreamingLevel->LevelTransform значение FTransform::Identity
712   Записывает в AssociatedStreamingLevel->PackageNameToLoad значение PackageName
714   Вызывает PersistentWorld->AddStreamingLevel(AssociatedStreamingLevel)
717 Возвращает AssociatedStreamingLevel
```

<a id="sym-1149182"></a>

## FWorldTileModel::GetAssociatedStreamingLevel::__anona4b113280102

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 693 · function

```
FWorldTileModel::GetAssociatedStreamingLevel::__anona4b113280102(ULevelStreaming* StreamingLevel)
```

Лямбда AST · строки 693–695

```
692 Захват лямбды — [&]
694 Возвращает (StreamingLevel && StreamingLevel->GetWorldAssetPackageFName() == PackageName && StreamingLevel->HasAnyFlags(RF_Transient))
```

<a id="sym-1149183"></a>

## FWorldTileModel::OnLevelAddedToWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 720 · function

```
void FWorldTileModel::OnLevelAddedToWorld(ULevel * InLevel)
```

AST · строки 720–735

```
722 Если (!LoadedLevel.IsValid())
724   Записывает в LoadedLevel значение InLevel
727 Вызывает FLevelModel::OnLevelAddedToWorld(InLevel)
729 Вызывает EnsureLevelHasBoundsActor()
732 Вызывает Update()
734 Вызывает LoadedLevel.Get()->LevelBoundsActorUpdated().AddRaw(this, &FWorldTileModel::OnLevelBoundsActorUpdated)
```

<a id="sym-1149184"></a>

## FWorldTileModel::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 737 · function

```
void FWorldTileModel::OnLevelRemovedFromWorld()
```

AST · строки 737–746

```
739 Вызывает FLevelModel::OnLevelRemovedFromWorld()
741 Объявляет — ULevel* ThisLevel = LoadedLevel.Get();
742 Если (ThisLevel)
744   Вызывает ThisLevel->LevelBoundsActorUpdated().RemoveAll(this)
```

<a id="sym-1149185"></a>

## FWorldTileModel::OnParentChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 748 · function

```
void FWorldTileModel::OnParentChanged()
```

AST · строки 748–768

```
750 Вызывает TileDetails->Modify()
753 Записывает в TileDetails->Position значение GetAbsoluteLevelPosition()
755 Записывает в TileDetails->ParentPackageName значение NAME_None
758 Объявляет — TSharedPtr<FWorldTileModel> NewParentTileModel = StaticCastSharedPtr<FWorldTileModel>(GetParent());
759 Если (!NewParentTileModel->IsRootTile())
762   Обновляет TileDetails->Position операцией -= с NewParentTileModel->GetAbsoluteLevelPosition()
764   Записывает в TileDetails->ParentPackageName значение NewParentTileModel->TileDetails->PackageName
767 Вызывает OnLevelInfoUpdated()
```

<a id="sym-1149186"></a>

## FWorldTileModel::IsVisibleInCompositionView

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 770 · function

```
bool FWorldTileModel::IsVisibleInCompositionView() const
```

AST · строки 770–773

```
772 Возвращает !TileDetails->bHideInTileView && LevelCollectionModel.PassesAllFilters(*this)
```

<a id="sym-1149187"></a>

## FWorldTileModel::GetLevelColor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 775 · function

```
FLinearColor FWorldTileModel::GetLevelColor() const
```

AST · строки 775–786

```
777 Объявляет — ULevel* LevelObject = GetLevelObject();
778 Если (LevelObject)
780   Возвращает LevelObject->LevelColor
782 Иначе
784   Возвращает FLevelModel::GetLevelColor()
```

<a id="sym-1149188"></a>

## FWorldTileModel::SetLevelColor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 788 · function

```
void FWorldTileModel::SetLevelColor(FLinearColor InColor)
```

AST · строки 788–802

```
790 Объявляет — ULevel* LevelObject = GetLevelObject();
791 Если (LevelObject)
793   Объявляет — ULevelStreaming* StreamingLevel = GetAssociatedStreamingLevel();
794   Если (StreamingLevel)
796     Вызывает LevelObject->MarkPackageDirty()
797     Записывает в LevelObject->LevelColor значение InColor
798     Записывает в StreamingLevel->LevelColor значение InColor
799     Вызывает LevelObject->MarkLevelComponentsRenderStateDirty()
```

<a id="sym-1149189"></a>

## FWorldTileModel::OnLevelBoundsActorUpdated

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 804 · function

```
void FWorldTileModel::OnLevelBoundsActorUpdated()
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 804–807

```
806 Вызывает Update()
```

<a id="sym-1149190"></a>

## FWorldTileModel::EnsureLevelHasBoundsActor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 809 · function

```
void FWorldTileModel::EnsureLevelHasBoundsActor()
```

AST · строки 809–819

```
811 Объявляет — ULevel* Level = GetLevelObject();
812 Если (Level && !Level->LevelBoundsActor.IsValid())
814   Объявляет — FActorSpawnParameters SpawnParameters;
815   Записывает в SpawnParameters.OverrideLevel значение Level
817   Вызывает LevelCollectionModel.GetWorld()->SpawnActor<ALevelBounds>(SpawnParameters)
```

<a id="sym-1149191"></a>

## FWorldTileModel::SortRecursive

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 821 · function

```
void FWorldTileModel::SortRecursive()
```

AST · строки 821–830

```
823 Вызывает AllChildren.Sort(FCompareByLongPackageName())
824 Вызывает FilteredChildren.Sort(FCompareByLongPackageName())
826 Цикл — for (auto It = AllChildren.CreateIterator(); It; ++It)
828   Вызывает StaticCastSharedPtr<FWorldTileModel>(*It)->SortRecursive()
```

<a id="sym-1149192"></a>

## FWorldTileModel::OnLevelInfoUpdated

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 832 · function

```
void FWorldTileModel::OnLevelInfoUpdated()
```

AST · строки 832–856

```
834 Если (!IsRootTile())
836   Вызывает LevelCollectionModel.GetWorld()->WorldComposition->OnTileInfoUpdated(TileDetails->PackageName, TileDetails->GetInfo())
837   Объявляет — ULevel* Level = GetLevelObject();
838   Если (Level)
840     Объявляет — bool bMarkDirty = false;
841     Обновляет bMarkDirty операцией |= с !(Level->LevelSimplification[0] == TileDetails->LOD1.SimplificationDetails)
842     Обновляет bMarkDirty операцией |= с !(Level->LevelSimplification[1] == TileDetails->LOD2.SimplificationDetails)
843     Обновляет bMarkDirty операцией |= с !(Level->LevelSimplification[2] == TileDetails->LOD3.SimplificationDetails)
844     Обновляет bMarkDirty операцией |= с !(Level->LevelSimplification[3] == TileDetails->LOD4.SimplificationDetails)
846     Если (bMarkDirty)
848       Записывает в Level->LevelSimplification[0] значение TileDetails->LOD1.SimplificationDetails
849       Записывает в Level->LevelSimplification[1] значение TileDetails->LOD2.SimplificationDetails
850       Записывает в Level->LevelSimplification[2] значение TileDetails->LOD3.SimplificationDetails
851       Записывает в Level->LevelSimplification[3] значение TileDetails->LOD4.SimplificationDetails
852       Вызывает Level->MarkPackageDirty()
```

<a id="sym-1149193"></a>

## FWorldTileModel::OnPostUndoEvent

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 858 · function

```
void FWorldTileModel::OnPostUndoEvent()
```

AST · строки 858–881

```
860 Объявляет — FWorldTileInfo Info = LevelCollectionModel.GetWorld()->WorldComposition->GetTileInfo(TileDetails->PackageName);
861 Если (GetLevelObject())
864   Объявляет — FIntVector NewAbsolutePosition = TileDetails->AbsolutePosition;
865   Если (Info.AbsolutePosition != NewAbsolutePosition)
868     Записывает в TileDetails->AbsolutePosition значение Info.AbsolutePosition
869     Вызывает SetLevelPosition(NewAbsolutePosition)
873   Объявляет — FName NewParentName = TileDetails->ParentPackageName;
874   Если (Info.ParentTilePackageName != NewParentName.ToString())
876     Вызывает OnParentPackageNamePropertyChanged()
880 Вызывает OnLevelInfoUpdated()
```

<a id="sym-1149194"></a>

## FWorldTileModel::OnPositionPropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 883 · function

```
void FWorldTileModel::OnPositionPropertyChanged()
```

AST · строки 883–903

```
885 Объявляет — FWorldTileInfo Info = LevelCollectionModel.GetWorld()->WorldComposition->GetTileInfo(TileDetails->PackageName);
887 Если (GetLevelObject())
890   Объявляет — FIntVector Delta = TileDetails->Position - Info.Position;
893   Объявляет — FLevelModelList LevelsList;
893   Вызывает LevelsList.Add(this->AsShared())
894   Объявляет — FVector2D SnappedDelta2D = LevelCollectionModel.SnapTranslationDelta(LevelsList, FVector2D(Delta.X, Delta.Y), false, 0.f);
897   Вызывает SetLevelPosition(Info.AbsolutePosition + FIntVector(SnappedDelta2D.X, SnappedDelta2D.Y, Delta.Z))
898   Завершает вызов без значения
902 Записывает в TileDetails->Position значение Info.Position
```

<a id="sym-1149195"></a>

## FWorldTileModel::OnParentPackageNamePropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 905 · function

```
void FWorldTileModel::OnParentPackageNamePropertyChanged()
```

AST · строки 905–924

```
907 Если (GetLevelObject())
909   Объявляет — TSharedPtr<FLevelModel> NewParent = LevelCollectionModel.FindLevelModel(TileDetails->ParentPackageName);
911   Если (!NewParent.IsValid() || NewParent.Get() == this)
913     Записывает в NewParent значение static_cast<FWorldTileCollectionModel&>(LevelCollectionModel).GetWorldRootModel()
916   Объявляет — FLevelModelList LevelList;
916   Вызывает LevelList.Add(this->AsShared())
917   Вызывает LevelCollectionModel.AssignParent(LevelList, NewParent)
918   Завершает вызов без значения
922 Объявляет — FWorldTileInfo Info = LevelCollectionModel.GetWorld()->WorldComposition->GetTileInfo(TileDetails->PackageName);
923 Записывает в TileDetails->ParentPackageName значение FName(*Info.ParentTilePackageName)
```

<a id="sym-1149196"></a>

## FWorldTileModel::OnLODSettingsPropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 926 · function

```
void FWorldTileModel::OnLODSettingsPropertyChanged()
```

Передаёт управление OnLevelInfoUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 926–929

```
928 Вызывает OnLevelInfoUpdated()
```

<a id="sym-1149197"></a>

## FWorldTileModel::OnZOrderPropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 931 · function

```
void FWorldTileModel::OnZOrderPropertyChanged()
```

Передаёт управление OnLevelInfoUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 931–934

```
933 Вызывает OnLevelInfoUpdated()
```

<a id="sym-1149198"></a>

## FWorldTileModel::OnHideInTileViewChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 936 · function

```
void FWorldTileModel::OnHideInTileViewChanged()
```

Передаёт управление OnLevelInfoUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает OnLevelInfoUpdated()
```

<a id="sym-1149199"></a>

## FWorldTileModel::CreateAdjacentLandscapeProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 941 · function

```
bool FWorldTileModel::CreateAdjacentLandscapeProxy(ALandscapeProxy * SourceLandscape,FWorldTileModel::EWorldDirections InWhere)
```

AST · строки 941–1020

```
943 Если (!IsLoaded())
945   Возвращает false
949 Объявляет — FBox SourceLandscapeBounds = SourceLandscape->GetComponentsBoundingBox(true);
950 Объявляет — FVector SourceLandscapeScale = SourceLandscape->GetRootComponent()->GetComponentToWorld().GetScale3D();
951 Объявляет — FIntRect SourceLandscapeRect = SourceLandscape->GetBoundingRect();
952 Объявляет — FIntPoint SourceLandscapeSize = SourceLandscapeRect.Size();
953 Объявляет — FIntPoint LandscapeSectionOffset = FIntPoint((SourceLandscape->GetSectionBase().X+SourceLandscapeRect.Min.X)*SourceLandscapeScale.X, (SourceLandscape->GetSectionBase().Y+SourceLandscapeRect.Min.Y)*SourceLandscapeScale.Y);
956 Объявляет — FLandscapeImportSettings ImportSettings = {};
957 Записывает в ImportSettings.LandscapeGuid значение SourceLandscape->GetLandscapeGuid()
958 Записывает в ImportSettings.LandscapeMaterial значение SourceLandscape->GetLandscapeMaterial()
959 Записывает в ImportSettings.ComponentSizeQuads значение SourceLandscape->ComponentSizeQuads
960 Записывает в ImportSettings.QuadsPerSection значение SourceLandscape->SubsectionSizeQuads
961 Записывает в ImportSettings.SectionsPerComponent значение SourceLandscape->NumSubsections
962 Записывает в ImportSettings.SizeX значение SourceLandscapeRect.Width() + 1
963 Записывает в ImportSettings.SizeY значение SourceLandscapeRect.Height() + 1
966 Вызывает ImportSettings.HeightData.AddUninitialized(ImportSettings.SizeX * ImportSettings.SizeY)
967 Перебор — for (auto& HeightSample : ImportSettings.HeightData)
969   Записывает в HeightSample значение 32768
973 Вызывает ImportSettings.LandscapeTransform.SetLocation(FVector(0.f, 0.f, SourceLandscape->GetActorLocation().Z))
974 Вызывает ImportSettings.LandscapeTransform.SetScale3D(SourceLandscapeScale)
977 Объявляет — ALandscapeProxy* AdjacentLandscape = ImportLandscapeTile(ImportSettings);
978 Если (AdjacentLandscape)
981   Вызывает AdjacentLandscape->CopySharedProperties(SourceLandscape)
984   Объявляет — FBox AdjacentLandscapeBounds = AdjacentLandscape->GetComponentsBoundingBox(true);
985   Записывает в TileDetails->Bounds значение AdjacentLandscapeBounds
988   Объявляет — FVector ProxyOffset(SourceLandscapeBounds.GetCenter() - AdjacentLandscapeBounds.GetCenter());
991   Выбор ветви — switch (InWhere)
993     Ветка FWorldTileModel::XNegative
994       Обновляет LandscapeSectionOffset операцией += с FIntPoint(-SourceLandscapeScale.X*SourceLandscapeSize.X, 0)
995       Обновляет ProxyOffset операцией += с FVector(-SourceLandscapeScale.X*SourceLandscapeSize.X, 0.f, 0.f)
996       Выходит из ближайшего цикла или switch — break;
997     Ветка FWorldTileModel::XPositive
998       Обновляет LandscapeSectionOffset операцией += с FIntPoint(+SourceLandscapeScale.X*SourceLandscapeSize.X, 0)
999       Обновляет ProxyOffset операцией += с FVector(+SourceLandscapeScale.X*SourceLandscapeSize.X, 0.f, 0.f)
1000       Выходит из ближайшего цикла или switch — break;
1001     Ветка FWorldTileModel::YNegative
1002       Обновляет LandscapeSectionOffset операцией += с FIntPoint(0, -SourceLandscapeScale.Y*SourceLandscapeSize.Y)
1003       Обновляет ProxyOffset операцией += с FVector(0.f, -SourceLandscapeScale.Y*SourceLandscapeSize.Y, 0.f)
1004       Выходит из ближайшего цикла или switch — break;
1005     Ветка FWorldTileModel::YPositive
1006       Обновляет LandscapeSectionOffset операцией += с FIntPoint(0, +SourceLandscapeScale.Y*SourceLandscapeSize.Y)
1007       Обновляет ProxyOffset операцией += с FVector(0.f, +SourceLandscapeScale.Y*SourceLandscapeSize.Y, 0.f)
1008       Выходит из ближайшего цикла или switch — break;
1012   Объявляет — FIntVector IntOffset = FIntVector(ProxyOffset) + LevelCollectionModel.GetWorld()->OriginLocation;
1015   Вызывает SetLevelPosition(IntOffset, &LandscapeSectionOffset)
1016   Возвращает true
1019 Возвращает false
```

<a id="sym-1149200"></a>

## FWorldTileModel::ImportLandscapeTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.cpp, строка 1022 · function

```
ALandscapeProxy * FWorldTileModel::ImportLandscapeTile(const FLandscapeImportSettings & Settings)
```

AST с фрагментами · строки 1022–1061

```
1024 Если (!IsLoaded())
1026   Возвращает nullptr
1029 Вызывает check(Settings.LandscapeGuid.IsValid())
1031 Объявляет — ALandscapeProxy* LandscapeProxy = Cast<UWorld>(LoadedLevel->GetOuter())->SpawnActor<ALandscapeStreamingProxy>();
1032 Вызывает LandscapeProxy->SetActorTransform(Settings.LandscapeTransform)
1034 Если (Settings.LandscapeMaterial)
1036   Записывает в LandscapeProxy->LandscapeMaterial значение Settings.LandscapeMaterial
1040 Записывает в Landscape значение LandscapeProxy
1042 Объявляет — TMap<FGuid, TArray<uint16>> HeightmapDataPerLayers;
1043 Объявляет — TMap<FGuid, TArray<FLandscapeImportLayerInfo>> MaterialLayerDataPerLayer;
1045 Вызывает HeightmapDataPerLayers.Add(FGuid(), Settings.HeightData)
1046 Вызывает MaterialLayerDataPerLayer.Add(FGuid(), Settings.ImportLayers)
1049 Вызывает LandscapeProxy->Import( Settings.LandscapeGuid, 0, 0, Settings.SizeX - 1, Settings.SizeY - 1, Settings.SectionsPerComponent, Settings.QuadsPerSection, HeightmapDataPerLayers, *Settings.HeightmapFilename, MaterialLayerDataPerLayer, Settings.ImportLayerType, TArrayView<const FLandscapeLayer>())
1052 Перебор — for (const FLandscapeImportLayerInfo& ImportLayerInfo : Settings.ImportLayers)
1054   Если (ImportLayerInfo.LayerInfo != nullptr)
1056     Вызывает LandscapeProxy->AddTargetLayer(ImportLayerInfo.LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(ImportLayerInfo.LayerInfo, ImportLayerInfo.SourceFilePath))
1060 Возвращает LandscapeProxy
```

<a id="sym-1149201"></a>

## FWorldTileModel::FCompareByLongPackageName::operator ()

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 34 · function

```
bool FWorldTileModel::FCompareByLongPackageName::operator ()(const TSharedPtr<FLevelModel> & A,const TSharedPtr<FLevelModel> & B) const
```

AST · строки 34–38

```
37 Возвращает A->GetLongPackageName().LexicalLess(B->GetLongPackageName())
```

<a id="sym-1149202"></a>

## FWorldTileModel::FWorldTileModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 76 · prototype

```
UE_API FWorldTileModel::FWorldTileModel(FWorldTileCollectionModel & InWorldData,int32 TileIdx)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149146)

Комментарий исходника

```
FWorldTileModel Constructor

@param	InWorldData		WorldBrowser world data
@param	TileIdx			Tile index in world composition tiles list
```

<a id="sym-1149203"></a>

## FWorldTileModel::~FWorldTileModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 77 · prototype

```
UE_API FWorldTileModel::~FWorldTileModel()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149147)

<a id="sym-1149204"></a>

## FWorldTileModel::GetNodeObject

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 81 · prototype

```
UE_API UObject * FWorldTileModel::GetNodeObject()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149148)

Комментарий исходника

```
FLevelModel interface
```

<a id="sym-1149205"></a>

## FWorldTileModel::GetLevelObject

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 82 · prototype

```
UE_API ULevel * FWorldTileModel::GetLevelObject() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149149)

<a id="sym-1149206"></a>

## FWorldTileModel::GetAssetName

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 83 · prototype

```
UE_API FName FWorldTileModel::GetAssetName() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149152)

<a id="sym-1149207"></a>

## FWorldTileModel::GetLongPackageName

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 84 · prototype

```
UE_API FName FWorldTileModel::GetLongPackageName() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149153)

<a id="sym-1149208"></a>

## FWorldTileModel::Update

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 85 · prototype

```
UE_API void FWorldTileModel::Update()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149179)

<a id="sym-1149209"></a>

## FWorldTileModel::UpdateAsset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 86 · prototype

```
UE_API void FWorldTileModel::UpdateAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149154)

<a id="sym-1149210"></a>

## FWorldTileModel::LoadLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 87 · prototype

```
UE_API void FWorldTileModel::LoadLevel()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149180)

<a id="sym-1149211"></a>

## FWorldTileModel::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 88 · prototype

```
UE_API void FWorldTileModel::SetVisibleInEditor(bool bVisible)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149160)

<a id="sym-1149212"></a>

## FWorldTileModel::GetLevelPosition2D

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 89 · prototype

```
UE_API FVector2D FWorldTileModel::GetLevelPosition2D() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149155)

<a id="sym-1149213"></a>

## FWorldTileModel::GetLevelSize2D

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 90 · prototype

```
UE_API FVector2D FWorldTileModel::GetLevelSize2D() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149156)

<a id="sym-1149214"></a>

## FWorldTileModel::OnDrop

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 91 · prototype

```
UE_API void FWorldTileModel::OnDrop(const TSharedPtr<FLevelDragDropOp> & Op)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149157)

<a id="sym-1149215"></a>

## FWorldTileModel::IsGoodToDrop

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 92 · prototype

```
UE_API bool FWorldTileModel::IsGoodToDrop(const TSharedPtr<FLevelDragDropOp> & Op) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149158)

<a id="sym-1149216"></a>

## FWorldTileModel::OnLevelAddedToWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 93 · prototype

```
UE_API void FWorldTileModel::OnLevelAddedToWorld(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149183)

<a id="sym-1149217"></a>

## FWorldTileModel::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 94 · prototype

```
UE_API void FWorldTileModel::OnLevelRemovedFromWorld()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149184)

<a id="sym-1149218"></a>

## FWorldTileModel::OnParentChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 95 · prototype

```
UE_API void FWorldTileModel::OnParentChanged()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149185)

<a id="sym-1149219"></a>

## FWorldTileModel::IsVisibleInCompositionView

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 96 · prototype

```
UE_API bool FWorldTileModel::IsVisibleInCompositionView() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149186)

<a id="sym-1149220"></a>

## FWorldTileModel::GetLevelColor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 97 · prototype

```
UE_API FLinearColor FWorldTileModel::GetLevelColor() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149187)

<a id="sym-1149221"></a>

## FWorldTileModel::SetLevelColor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 98 · prototype

```
UE_API void FWorldTileModel::SetLevelColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149188)

<a id="sym-1149222"></a>

## FWorldTileModel::AddStreamingLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 102 · prototype

```
UE_API void FWorldTileModel::AddStreamingLevel(UClass * InStreamingClass,const FName & InPackageName)
```

Комментарий исходника

```
Adds new streaming level
```

<a id="sym-1149223"></a>

## FWorldTileModel::AssignToLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 105 · prototype

```
UE_API void FWorldTileModel::AssignToLayer(const FWorldTileLayer & InLayer)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149171)

Комментарий исходника

```
Assigns level to provided layer
```

<a id="sym-1149224"></a>

## FWorldTileModel::IsRootTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 108 · prototype

```
UE_API bool FWorldTileModel::IsRootTile() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149150)

Комментарий исходника

```
@return Whether tile is root of hierarchy
```

<a id="sym-1149225"></a>

## FWorldTileModel::ShouldBeVisible

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 111 · prototype

```
UE_API bool FWorldTileModel::ShouldBeVisible(FBox EditableArea) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149159)

Комментарий исходника

```
Whether level should be visible in given area
```

<a id="sym-1149226"></a>

## FWorldTileModel::IsShelved

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 114 · prototype

```
UE_API bool FWorldTileModel::IsShelved() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149161)

Комментарий исходника

```
@return Whether level is shelved
```

<a id="sym-1149227"></a>

## FWorldTileModel::Shelve

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 117 · prototype

```
UE_API void FWorldTileModel::Shelve()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149162)

Комментарий исходника

```
Hide a level from the editor
```

<a id="sym-1149228"></a>

## FWorldTileModel::Unshelve

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 120 · prototype

```
UE_API void FWorldTileModel::Unshelve()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149163)

Комментарий исходника

```
Show a level in the editor
```

<a id="sym-1149229"></a>

## FWorldTileModel::IsLandscapeBased

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 123 · prototype

```
UE_API bool FWorldTileModel::IsLandscapeBased() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149164)

Комментарий исходника

```
Whether this level landscape based or not
```

<a id="sym-1149230"></a>

## FWorldTileModel::IsTiledLandscapeBased

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 126 · prototype

```
UE_API bool FWorldTileModel::IsTiledLandscapeBased() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149165)

<a id="sym-1149231"></a>

## FWorldTileModel::CanReimportHeightmap

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 129 · prototype

```
UE_API bool FWorldTileModel::CanReimportHeightmap() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149166)

Комментарий исходника

```
Whether this level has a heightmap that can be reimported or not
```

<a id="sym-1149232"></a>

## FWorldTileModel::IsLandscapeProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 132 · prototype

```
UE_API bool FWorldTileModel::IsLandscapeProxy() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149167)

<a id="sym-1149233"></a>

## FWorldTileModel::IsLandscapeStreamingProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 135 · prototype

```
UE_API bool FWorldTileModel::IsLandscapeStreamingProxy() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149168)

Комментарий исходника

```
Whether this level has ALandscapeStreamingProxy or not
```

<a id="sym-1149234"></a>

## FWorldTileModel::GetLandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 138 · prototype

```
UE_API ALandscapeProxy * FWorldTileModel::GetLandscape() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149170)

Комментарий исходника

```
@return The landscape actor in case this level is landscape based
```

<a id="sym-1149235"></a>

## FWorldTileModel::IsInLayersList

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 141 · prototype

```
UE_API bool FWorldTileModel::IsInLayersList(const TArray<FWorldTileLayer> & InLayerList) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149169)

Комментарий исходника

```
Whether this level in provided layers list
```

<a id="sym-1149236"></a>

## FWorldTileModel::GetLevelCurrentPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 144 · prototype

```
UE_API FVector FWorldTileModel::GetLevelCurrentPosition() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149176)

Комментарий исходника

```
@return Level position in shifted space
```

<a id="sym-1149237"></a>

## FWorldTileModel::GetRelativeLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 147 · prototype

```
UE_API FIntVector FWorldTileModel::GetRelativeLevelPosition() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149175)

Комментарий исходника

```
@return Level relative position
```

<a id="sym-1149238"></a>

## FWorldTileModel::GetAbsoluteLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 150 · prototype

```
UE_API FIntVector FWorldTileModel::GetAbsoluteLevelPosition() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149174)

Комментарий исходника

```
@return Level absolute position in non shifted space
```

<a id="sym-1149239"></a>

## FWorldTileModel::CalcAbsoluteLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 153 · prototype

```
UE_API FIntVector FWorldTileModel::CalcAbsoluteLevelPosition() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149173)

Комментарий исходника

```
@return Calculates Level absolute position in non shifted space based on relative position
```

<a id="sym-1149240"></a>

## FWorldTileModel::GetLevelBounds

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 156 · prototype

```
UE_API FBox FWorldTileModel::GetLevelBounds() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149172)

Комментарий исходника

```
@return ULevel bounding box in shifted space
```

<a id="sym-1149241"></a>

## FWorldTileModel::SetLevelPosition

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 159 · prototype

```
UE_API void FWorldTileModel::SetLevelPosition(const FIntVector & InPosition,const FIntPoint * InLandscapeSectionOffset=nullptr)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149177)

Комментарий исходника

```
Translate level center to new position
```

<a id="sym-1149242"></a>

## FWorldTileModel::SortRecursive

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 162 · prototype

```
UE_API void FWorldTileModel::SortRecursive()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149191)

Комментарий исходника

```
Recursively sort all children by name
```

<a id="sym-1149243"></a>

## FWorldTileModel::GetAssociatedStreamingLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 168 · prototype

```
UE_API ULevelStreaming * FWorldTileModel::GetAssociatedStreamingLevel()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149181)

Комментарий исходника

```
@return associated streaming level object for this tile
Creates a new object in case it does not exists in a persistent world
```

<a id="sym-1149244"></a>

## FWorldTileModel::GetAssosiatedStreamingLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 171 · function

```
ULevelStreaming * FWorldTileModel::GetAssosiatedStreamingLevel()
```

Возвращает результат GetAssociatedStreamingLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает GetAssociatedStreamingLevel()
```

<a id="sym-1149245"></a>

## FWorldTileModel::CreateAdjacentLandscapeProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 174 · prototype

```
UE_API bool FWorldTileModel::CreateAdjacentLandscapeProxy(ALandscapeProxy * SourceLandscape,FWorldTileModel::EWorldDirections InWhere)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149199)

<a id="sym-1149246"></a>

## FWorldTileModel::ImportLandscapeTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 177 · prototype

```
UE_API ALandscapeProxy * FWorldTileModel::ImportLandscapeTile(const FLandscapeImportSettings & Settings)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149200)

<a id="sym-1149247"></a>

## FWorldTileModel::OnLevelInfoUpdated

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 181 · prototype

```
UE_API void FWorldTileModel::OnLevelInfoUpdated()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149192)

Комментарий исходника

```
Flush world info to package and level objects
```

<a id="sym-1149248"></a>

## FWorldTileModel::FixupStreamingObjects

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 184 · prototype

```
UE_API void FWorldTileModel::FixupStreamingObjects()
```

Комментарий исходника

```
Fixup invalid streaming objects inside level
```

<a id="sym-1149249"></a>

## FWorldTileModel::UpdateLandscapeSectionsOffset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 187 · prototype

```
UE_API void FWorldTileModel::UpdateLandscapeSectionsOffset(FIntPoint LevelOffset)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149178)

Комментарий исходника

```
When level with landscape is moved we need to update internal landscape coordinates to match landscape component grid
```

<a id="sym-1149250"></a>

## FWorldTileModel::OnLevelBoundsActorUpdated

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 190 · prototype

```
UE_API void FWorldTileModel::OnLevelBoundsActorUpdated()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149189)

Комментарий исходника

```
Handler for LevelBoundsActorUpdated event
```

<a id="sym-1149251"></a>

## FWorldTileModel::EnsureLevelHasBoundsActor

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 193 · prototype

```
UE_API void FWorldTileModel::EnsureLevelHasBoundsActor()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149190)

Комментарий исходника

```
Spawns AlevelBounds actor in the level in case it doesn't has one
```

<a id="sym-1149252"></a>

## FWorldTileModel::OnPostUndoEvent

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 196 · prototype

```
UE_API void FWorldTileModel::OnPostUndoEvent()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149193)

Комментарий исходника

```
Handler for PostEditUndo
```

<a id="sym-1149253"></a>

## FWorldTileModel::OnPositionPropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 199 · prototype

```
UE_API void FWorldTileModel::OnPositionPropertyChanged()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149194)

Комментарий исходника

```
Handler for PositionChanged event from Tile details object
```

<a id="sym-1149254"></a>

## FWorldTileModel::OnParentPackageNamePropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 202 · prototype

```
UE_API void FWorldTileModel::OnParentPackageNamePropertyChanged()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149195)

Комментарий исходника

```
Handler for ParentPackageName event from Tile details object
```

<a id="sym-1149255"></a>

## FWorldTileModel::OnLODSettingsPropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 205 · prototype

```
UE_API void FWorldTileModel::OnLODSettingsPropertyChanged()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149196)

Комментарий исходника

```
Handler for LOD settings changes event from Tile details object
```

<a id="sym-1149256"></a>

## FWorldTileModel::OnZOrderPropertyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 208 · prototype

```
UE_API void FWorldTileModel::OnZOrderPropertyChanged()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149197)

Комментарий исходника

```
Handler for ZOrder changes event from Tile details object
```

<a id="sym-1149257"></a>

## FWorldTileModel::OnHideInTileViewChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 211 · prototype

```
UE_API void FWorldTileModel::OnHideInTileViewChanged()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149198)

Комментарий исходника

```
Handler for bHideInTileView changes event from Tile details object
```

<a id="sym-1149258"></a>

## FWorldTileModel::SetAssetName

Source/Editor/WorldBrowser/Private/Tiles/WorldTileModel.h, строка 214 · prototype

```
UE_API void FWorldTileModel::SetAssetName(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149151)

Комментарий исходника

```
Set the asset name based on the passed in package name
```

<a id="sym-1149259"></a>

## ThumbnailDefaultBrush

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 19 · prototype

```
const FSlateColorBrush ThumbnailDefaultBrush(FLinearColor::White)
```

Реализация для этой записи пока не установлена.

<a id="sym-1149260"></a>

## FTileThumbnail::FTileThumbnail

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 25 · function

```
FTileThumbnail::FTileThumbnail(FSlateTextureRenderTarget2DResource * InThumbnailRenderTarget,const FWorldTileModel & InTileModel,const FIntPoint & InSlotAllocation)
```

AST · строки 25–30

```
26 Инициализирует — : TileModel(InTileModel) , ThumbnailRenderTarget(InThumbnailRenderTarget) , SlotAllocation(InSlotAllocation)
29 Пустое тело функции.
```

<a id="sym-1149261"></a>

## FTileThumbnail::GetThumbnailSlotAllocation

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 32 · function

```
FIntPoint FTileThumbnail::GetThumbnailSlotAllocation() const
```

AST · строки 32–35

```
34 Возвращает SlotAllocation
```

<a id="sym-1149262"></a>

## FTileThumbnail::UpdateThumbnail

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 37 · function

```
FSlateTextureDataPtr FTileThumbnail::UpdateThumbnail()
```

AST · строки 37–88

```
40 Если (TileModel.IsPersistent())
42   Возвращает ToSlateTextureData(nullptr)
46 Если (!TileModel.IsVisibleInEditor() || TileModel.IsSimulating())
48   Объявляет — const FName LevelAssetName = TileModel.GetAssetName();
49   Объявляет — TSet<FName> ObjectFullNames;
50   Вызывает ObjectFullNames.Add(LevelAssetName)
51   Объявляет — FThumbnailMap ThumbnailMap;
53   Если (ThumbnailTools::ConditionallyLoadThumbnailsFromPackage(TileModel.GetPackageFileName(), ObjectFullNames, ThumbnailMap))
55     Объявляет — const FObjectThumbnail* ObjectThumbnail = ThumbnailMap.Find(LevelAssetName);
56     Возвращает ToSlateTextureData(ObjectThumbnail)
60 Иначе
62   Объявляет — ULevel* TargetLevel = TileModel.GetLevelObject();
63   Если (TargetLevel)
65     Объявляет — FIntPoint RTSize = ThumbnailRenderTarget->GetSizeXY();
68     Объявляет — FUnmodifiableObject ImmuneWorld(TargetLevel->OwningWorld);
70     Объявляет — FObjectThumbnail NewThumbnail;
72     Вызывает ThumbnailTools::RenderThumbnail( TargetLevel, RTSize.X, RTSize.Y, ThumbnailTools::EThumbnailTextureFlushMode::NeverFlush, ThumbnailRenderTarget, &NewThumbnail )
81     Объявляет — UPackage* MyOutermostPackage = TargetLevel->GetOutermost();
82     Вызывает ThumbnailTools::CacheThumbnail(TileModel.GetAssetName().ToString(), &NewThumbnail, MyOutermostPackage)
83     Возвращает ToSlateTextureData(&NewThumbnail)
87 Возвращает ToSlateTextureData(nullptr)
```

<a id="sym-1149263"></a>

## FTileThumbnail::ToSlateTextureData

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 90 · function

```
FSlateTextureDataPtr FTileThumbnail::ToSlateTextureData(const FObjectThumbnail * ObjectThumbnail) const
```

AST · строки 90–109

```
92 Объявляет — FSlateTextureDataPtr Result;
94 Если (ObjectThumbnail)
96   Объявляет — FIntPoint ImageSize(ObjectThumbnail->GetImageWidth(), ObjectThumbnail->GetImageHeight());
97   Объявляет — FIntPoint TargetSize = ThumbnailRenderTarget->GetSizeXY();
98   Если (TargetSize == ImageSize)
100     Объявляет — FImageView Image = ObjectThumbnail->GetImage();
101     Если ( Image.GetNumPixels() > 0 )
103       Записывает в Result значение MakeShareable(new FSlateTextureData(Image))
108 Возвращает Result
```

<a id="sym-1149264"></a>

## FTileAtlasPage::FTileAtlasPage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 116 · function

```
FTileAtlasPage::FTileAtlasPage()
```

AST · строки 116–142

```
118 Записывает в AtlasTexture значение UTexture2DDynamic::Create(TileThumbnailAtlasSize, TileThumbnailAtlasSize, FTexture2DDynamicCreateInfo(PF_B8G8R8A8, false))
119 Вызывает AtlasTexture->AddToRoot()
121 Объявляет — static int32 NextPageUniqueID = 1;
122 Объявляет — FName AtlasPageName = *FString::Printf(TEXT("WorldCompositionAtlasPage_%d"), NextPageUniqueID++);
124 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(AtlasSlots); ++i)
126   Объявляет — FTileAtlasSlot& Slot = AtlasSlots[i];
128   Записывает в Slot.bOccupied значение false
129   Записывает в Slot.SlotBrush значение new FSlateDynamicImageBrush( AtlasTexture, FVector2D(TileThumbnailAtlasSize, TileThumbnailAtlasSize), AtlasPageName )
135   Объявляет — int32 SlotOffsetX = i % TileThumbnailAtlasDim;
136   Объявляет — int32 SlotOffsetY = i / TileThumbnailAtlasDim;
137   Объявляет — FVector2D StartUV = FVector2D(SlotOffsetX, SlotOffsetY)/TileThumbnailAtlasDim;
138   Объявляет — FVector2D SizeUV = FVector2D(1.0f, 1.0f)/TileThumbnailAtlasDim;
140   Вызывает Slot.SlotBrush->SetUVRegion(FBox2D(StartUV, StartUV+SizeUV))
```

<a id="sym-1149265"></a>

## FTileAtlasPage::~FTileAtlasPage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 144 · function

```
FTileAtlasPage::~FTileAtlasPage()
```

AST · строки 144–156

```
146 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(AtlasSlots); ++i)
148   Объявляет — FTileAtlasSlot& Slot = AtlasSlots[i];
149   Операция — delete Slot.SlotBrush
150   Записывает в Slot.SlotBrush значение nullptr
153 Вызывает AtlasTexture->RemoveFromRoot()
154 Вызывает AtlasTexture->MarkAsGarbage()
155 Записывает в AtlasTexture значение nullptr
```

<a id="sym-1149266"></a>

## FTileAtlasPage::SetOccupied

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 158 · function

```
void FTileAtlasPage::SetOccupied(int32 SlotIdx,bool bOccupied)
```

AST · строки 158–161

```
160 Записывает в AtlasSlots[SlotIdx].bOccupied значение bOccupied
```

<a id="sym-1149267"></a>

## FTileAtlasPage::HasOccupiedSlots

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 163 · function

```
bool FTileAtlasPage::HasOccupiedSlots() const
```

AST · строки 163–174

```
165 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(AtlasSlots); ++i)
167   Если (AtlasSlots[i].bOccupied)
169     Возвращает true
173 Возвращает false
```

<a id="sym-1149268"></a>

## FTileAtlasPage::GetFreeSlotIndex

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 176 · function

```
int32 FTileAtlasPage::GetFreeSlotIndex() const
```

AST · строки 176–187

```
178 Объявляет — int32 Result = INDEX_NONE;
179 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(AtlasSlots); ++i)
181   Если (!AtlasSlots[i].bOccupied)
183     Записывает в Result значение i
186 Возвращает Result
```

<a id="sym-1149269"></a>

## FTileAtlasPage::GetSlotBrush

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 189 · function

```
const FSlateBrush * FTileAtlasPage::GetSlotBrush(int32 SlotIdx) const
```

AST · строки 189–192

```
191 Возвращает AtlasSlots[SlotIdx].SlotBrush
```

<a id="sym-1149270"></a>

## FTileAtlasPage::UpdateSlotImageData

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 194 · function

```
void FTileAtlasPage::UpdateSlotImageData(int32 SlotIdx,FSlateTextureDataPtr ImageData)
```

AST · строки 194–229

```
196 Если (AtlasTexture && AtlasTexture->GetResource())
198   Объявляет — int32 SlotX = (SlotIdx % TileThumbnailAtlasDim)*TileThumbnailSize;
199   Объявляет — int32 SlotY = (SlotIdx / TileThumbnailAtlasDim)*TileThumbnailSize;
201   Объявляет — const FUpdateTextureRegion2D UpdateRegion( SlotX, SlotY, // Dest X, Y 0, 0, // Source X, Y TileThumbnailSize, // Width TileThumbnailSize);
207   Объявляет — struct FSlotUpdateContext { FTextureRHIRef TextureRHI; FSlateTextureDataPtr ImageData; uint32 SourcePitch; FUpdateTextureRegion2D Region; } Context = { AtlasTexture->GetResource()->TextureRHI, ImageData, TileThumbnailSize*4, UpdateRegion };
222   Вызывает ENQUEUE_RENDER_COMMAND(UpdateSlotImageData)( [Context](FRHICommandList& RHICmdList) { FRHITexture* RHITexture2D = (FRHITexture*)Context.TextureRHI.GetReference(); RHICmdList.UpdateTexture2D(RHITexture2D, 0, Context.Region, Context.SourcePitch, Context.ImageData->GetRawBytesPtr()); })
```

<a id="sym-1149271"></a>

## FTileAtlasPage::UpdateSlotImageData::__anoncb19094e0102

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 224 · function

```
FTileAtlasPage::UpdateSlotImageData::__anoncb19094e0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — [Context]
225 Объявляет — FRHITexture* RHITexture2D = (FRHITexture*)Context.TextureRHI.GetReference();
226 Вызывает RHICmdList.UpdateTexture2D(RHITexture2D, 0, Context.Region, Context.SourcePitch, Context.ImageData->GetRawBytesPtr())
```

<a id="sym-1149272"></a>

## FTileThumbnailCollection::FTileThumbnailCollection

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 235 · function

```
FTileThumbnailCollection::FTileThumbnailCollection()
```

AST · строки 235–246

```
236 Инициализирует — : LastThumbnailUpdateTime(0.0)
238 Записывает в SharedThumbnailRT значение new FSlateTextureRenderTarget2DResource( FLinearColor::Black, TileThumbnailSize, TileThumbnailSize, PF_B8G8R8A8, SF_Bilinear, TA_Wrap, TA_Wrap, 0.0f )
245 Вызывает BeginInitResource(SharedThumbnailRT)
```

<a id="sym-1149273"></a>

## FTileThumbnailCollection::~FTileThumbnailCollection

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 248 · function

```
FTileThumbnailCollection::~FTileThumbnailCollection()
```

AST · строки 248–261

```
250 Цикл — for (int32 i = 0; i < AtlasPages.Num(); ++i)
252   Операция — delete AtlasPages[i]
253   Записывает в AtlasPages[i] значение nullptr
256 Вызывает TileThumbnailsMap.Reset()
258 Вызывает BeginReleaseResource(SharedThumbnailRT)
259 Вызывает FlushRenderingCommands()
260 Операция — delete SharedThumbnailRT
```

<a id="sym-1149274"></a>

## FTileThumbnailCollection::RegisterTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 263 · function

```
void FTileThumbnailCollection::RegisterTile(const FWorldTileModel & InTileModel)
```

AST · строки 263–269

```
265 Объявляет — FName TileName = InTileModel.GetLongPackageName();
266 Объявляет — FIntPoint SlotAllocation = AllocateSlot();
268 Вызывает TileThumbnailsMap.Add(TileName, FTileThumbnail(SharedThumbnailRT, InTileModel, SlotAllocation))
```

<a id="sym-1149275"></a>

## FTileThumbnailCollection::UnregisterTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 271 · function

```
void FTileThumbnailCollection::UnregisterTile(const FWorldTileModel & InTileModel)
```

AST · строки 271–281

```
273 Объявляет — FName TileName = InTileModel.GetLongPackageName();
275 Объявляет — const FTileThumbnail* TileThumbnail = TileThumbnailsMap.Find(TileName);
276 Если (TileThumbnail)
278   Вызывает ReleaseSlot(TileThumbnail->GetThumbnailSlotAllocation())
279   Вызывает TileThumbnailsMap.Remove(TileName)
```

<a id="sym-1149276"></a>

## FTileThumbnailCollection::UpdateTileThumbnail

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 283 · function

```
const FSlateBrush * FTileThumbnailCollection::UpdateTileThumbnail(const FWorldTileModel & InTileModel)
```

AST · строки 283–302

```
285 Объявляет — FName TileName = InTileModel.GetLongPackageName();
286 Объявляет — FTileThumbnail* TileThumbnail = TileThumbnailsMap.Find(TileName);
288 Если (TileThumbnail)
290   Объявляет — auto ImageData = TileThumbnail->UpdateThumbnail();
291   Если (ImageData.IsValid())
293     Записывает в LastThumbnailUpdateTime значение FPlatformTime::Seconds()
295     Объявляет — FIntPoint SlotAllocation = TileThumbnail->GetThumbnailSlotAllocation();
296     Вызывает AtlasPages[SlotAllocation.X]->UpdateSlotImageData(SlotAllocation.Y, ImageData)
297     Возвращает AtlasPages[SlotAllocation.X]->GetSlotBrush(SlotAllocation.Y)
301 Возвращает &ThumbnailDefaultBrush
```

<a id="sym-1149277"></a>

## FTileThumbnailCollection::GetTileBrush

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 304 · function

```
const FSlateBrush * FTileThumbnailCollection::GetTileBrush(const FWorldTileModel & InTileModel) const
```

AST · строки 304–316

```
306 Объявляет — FName TileName = InTileModel.GetLongPackageName();
307 Объявляет — const FTileThumbnail* TileThumbnail = TileThumbnailsMap.Find(TileName);
309 Если (TileThumbnail)
311   Объявляет — FIntPoint SlotAllocation = TileThumbnail->GetThumbnailSlotAllocation();
312   Возвращает AtlasPages[SlotAllocation.X]->GetSlotBrush(SlotAllocation.Y)
315 Возвращает &ThumbnailDefaultBrush
```

<a id="sym-1149278"></a>

## FTileThumbnailCollection::IsOnCooldown

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 318 · function

```
bool FTileThumbnailCollection::IsOnCooldown() const
```

AST · строки 318–328

```
320 Вызывает CA_SUPPRESS(6326)
321 Если (TileThumbnailUpdateCooldown > 0.0)
323   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
324   Возвращает ((CurrentTime - LastThumbnailUpdateTime) < TileThumbnailUpdateCooldown)
327 Возвращает false
```

<a id="sym-1149279"></a>

## FTileThumbnailCollection::AllocateSlot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 330 · function

```
FIntPoint FTileThumbnailCollection::AllocateSlot()
```

AST · строки 330–356

```
332 Объявляет — int32 PageIndex = INDEX_NONE;
333 Объявляет — int32 SlotIndex = INDEX_NONE;
335 Цикл — for (int32 i = 0; i < AtlasPages.Num(); ++i)
337   Записывает в SlotIndex значение AtlasPages[i]->GetFreeSlotIndex()
338   Если (SlotIndex != INDEX_NONE)
340     Записывает в PageIndex значение i
341     Выходит из ближайшего цикла или switch — break;
346 Если (SlotIndex == INDEX_NONE)
348   Записывает в PageIndex значение AtlasPages.Add(new FTileAtlasPage())
349   Записывает в SlotIndex значение AtlasPages[PageIndex]->GetFreeSlotIndex()
352 Вызывает check(PageIndex!= INDEX_NONE && SlotIndex != INDEX_NONE)
353 Вызывает AtlasPages[PageIndex]->SetOccupied(SlotIndex, true)
355 Возвращает FIntPoint(PageIndex, SlotIndex)
```

<a id="sym-1149280"></a>

## FTileThumbnailCollection::ReleaseSlot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.cpp, строка 358 · function

```
void FTileThumbnailCollection::ReleaseSlot(const FIntPoint & InSlotAllocation)
```

AST · строки 358–361

```
360 Вызывает AtlasPages[InSlotAllocation.X]->SetOccupied(InSlotAllocation.Y, false)
```

<a id="sym-1149281"></a>

## FTileThumbnail::FTileThumbnail

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 30 · prototype

```
FTileThumbnail::FTileThumbnail(FSlateTextureRenderTarget2DResource * InThumbnailRenderTarget,const FWorldTileModel & InTileModel,const FIntPoint & InSlotAllocation)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149260)

<a id="sym-1149282"></a>

## FTileThumbnail::UpdateThumbnail

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 33 · prototype

```
FSlateTextureDataPtr FTileThumbnail::UpdateThumbnail()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149262)

Комментарий исходника

```
Redraw thumbnail
```

<a id="sym-1149283"></a>

## FTileThumbnail::GetThumbnailSlotAllocation

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 34 · prototype

```
FIntPoint FTileThumbnail::GetThumbnailSlotAllocation() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149261)

<a id="sym-1149284"></a>

## FTileThumbnail::ToSlateTextureData

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 37 · prototype

```
FSlateTextureDataPtr FTileThumbnail::ToSlateTextureData(const FObjectThumbnail * ObjectThumbnail) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149263)

<a id="sym-1149285"></a>

## FTileAtlasPage::FTileAtlasPage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 53 · prototype

```
FTileAtlasPage::FTileAtlasPage()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149264)

<a id="sym-1149286"></a>

## FTileAtlasPage::~FTileAtlasPage

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 54 · prototype

```
FTileAtlasPage::~FTileAtlasPage()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149265)

<a id="sym-1149287"></a>

## FTileAtlasPage::SetOccupied

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 56 · prototype

```
void FTileAtlasPage::SetOccupied(int32 SlotIdx,bool bOccupied)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149266)

<a id="sym-1149288"></a>

## FTileAtlasPage::HasOccupiedSlots

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 57 · prototype

```
bool FTileAtlasPage::HasOccupiedSlots() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149267)

<a id="sym-1149289"></a>

## FTileAtlasPage::GetFreeSlotIndex

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 58 · prototype

```
int32 FTileAtlasPage::GetFreeSlotIndex() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149268)

<a id="sym-1149290"></a>

## FTileAtlasPage::GetSlotBrush

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 59 · prototype

```
const FSlateBrush * FTileAtlasPage::GetSlotBrush(int32 SlotIdx) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149269)

<a id="sym-1149291"></a>

## FTileAtlasPage::UpdateSlotImageData

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 60 · prototype

```
void FTileAtlasPage::UpdateSlotImageData(int32 SlotIdx,FSlateTextureDataPtr ImageData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149270)

<a id="sym-1149292"></a>

## FTileThumbnailCollection::FTileThumbnailCollection

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 80 · prototype

```
FTileThumbnailCollection::FTileThumbnailCollection()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149272)

<a id="sym-1149293"></a>

## FTileThumbnailCollection::~FTileThumbnailCollection

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 81 · prototype

```
FTileThumbnailCollection::~FTileThumbnailCollection()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149273)

<a id="sym-1149294"></a>

## FTileThumbnailCollection::RegisterTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 83 · prototype

```
void FTileThumbnailCollection::RegisterTile(const FWorldTileModel & InTileModel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149274)

<a id="sym-1149295"></a>

## FTileThumbnailCollection::UnregisterTile

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 84 · prototype

```
void FTileThumbnailCollection::UnregisterTile(const FWorldTileModel & InTileModel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149275)

<a id="sym-1149296"></a>

## FTileThumbnailCollection::UpdateTileThumbnail

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 85 · prototype

```
const FSlateBrush * FTileThumbnailCollection::UpdateTileThumbnail(const FWorldTileModel & InTileModel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149276)

<a id="sym-1149297"></a>

## FTileThumbnailCollection::GetTileBrush

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 86 · prototype

```
const FSlateBrush * FTileThumbnailCollection::GetTileBrush(const FWorldTileModel & InTileModel) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149277)

<a id="sym-1149298"></a>

## FTileThumbnailCollection::IsOnCooldown

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 88 · prototype

```
bool FTileThumbnailCollection::IsOnCooldown() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149278)

<a id="sym-1149299"></a>

## FTileThumbnailCollection::AllocateSlot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 91 · prototype

```
FIntPoint FTileThumbnailCollection::AllocateSlot()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149279)

<a id="sym-1149300"></a>

## FTileThumbnailCollection::ReleaseSlot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileThumbnails.h, строка 92 · prototype

```
void FTileThumbnailCollection::ReleaseSlot(const FIntPoint & InSlotAllocation)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149280)

<a id="sym-1149301"></a>

## UWorldBrowserConfig::Initialize

Source/Editor/WorldBrowser/Private/WorldBrowserConfig.cpp, строка 9 · function

```
void UWorldBrowserConfig::Initialize()
```

AST · строки 9–17

```
11 Если (!Instance)
13   Записывает в Instance значение NewObject<UWorldBrowserConfig>()
14   Вызывает Instance->AddToRoot()
15   Вызывает Instance->LoadEditorConfig()
```

<a id="sym-1149302"></a>

## UWorldBrowserConfig::Initialize

Source/Editor/WorldBrowser/Private/WorldBrowserConfig.h, строка 35 · prototype

```
void UWorldBrowserConfig::Initialize()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149301)

<a id="sym-1149303"></a>

## UWorldBrowserConfig::Get

Source/Editor/WorldBrowser/Private/WorldBrowserConfig.h, строка 36 · function

```
UWorldBrowserConfig * UWorldBrowserConfig::Get()
```

AST · строки 36–36

```
36 Возвращает Instance
```

<a id="sym-1149304"></a>

## WorldHierarchy::CreateDragDropOperation

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.cpp, строка 12 · function

```
TSharedPtr<FDragDropOperation> WorldHierarchy::CreateDragDropOperation(const TArray<FWorldTreeItemPtr> & InTreeItems)
```

AST · строки 12–56

```
14 Объявляет — TSharedPtr<FDragDropOperation> Operation;
16 Если (InTreeItems.Num() > 0)
19   Объявляет — TSharedPtr<FLevelCollectionModel> WorldModel = InTreeItems[0]->WorldModel.Pin();
21   Если (WorldModel.IsValid())
23     Объявляет — FDragDropPayload Payload;
24     Записывает в Payload.DraggedTreeItems значение InTreeItems
27     Объявляет — FLevelModelList AffectedModels;
29     Перебор — for (FWorldTreeItemPtr Item : InTreeItems)
32       Если (Item->GetAsFolderTreeItem() != nullptr)
34         Вызывает AffectedModels.Append(Item->GetLevelModels())
36       Иначе
38         Вызывает AffectedModels.Append(Item->GetModel())
42     Объявляет — TSharedPtr<FWorldBrowserDragDropOp> OutlinerOp = WorldModel->CreateDragDropOp(AffectedModels);
43     Если (OutlinerOp.IsValid())
45       Вызывает OutlinerOp->Init(&Payload)
46       Если (AffectedModels.Num() == 0)
48         Вызывает OutlinerOp->Construct()
50       Записывает в Operation значение OutlinerOp
55 Возвращает Operation
```

<a id="sym-1149305"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::FWorldBrowserDragDropOp

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.cpp, строка 59 · function

```
WorldHierarchy::FWorldBrowserDragDropOp::FWorldBrowserDragDropOp()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1149306"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::Init

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.cpp, строка 63 · function

```
void WorldHierarchy::FWorldBrowserDragDropOp::Init(const FDragDropPayload * Payload)
```

AST · строки 63–83

```
65 Вызывает FLevelDragDropOp::Init()
67 Если (Payload != nullptr)
69   Записывает в DraggedItems значение Payload->DraggedTreeItems
70   Записывает в CurrentIconBrush значение DraggedItems.Num() > 0 ? DraggedItems[0]->GetHierarchyItemBrush() : nullptr
72   Если (DraggedItems.Num() == 1)
74     Записывает в CurrentHoverText значение FText::FromString(DraggedItems[0]->GetDisplayString())
76   Иначе
78     Записывает в CurrentHoverText значение FText::Format(LOCTEXT("WorldHierarchyDragDrop_Default", "{0} Items"), FText::AsNumber(DraggedItems.Num()))
81   Вызывает SetupDefaults()
```

<a id="sym-1149307"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::GetDefaultDecorator

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.cpp, строка 85 · function

```
TSharedPtr<SWidget> WorldHierarchy::FWorldBrowserDragDropOp::GetDefaultDecorator() const
```

AST · строки 85–115

```
87 Объявляет — TSharedRef<SVerticalBox> Decorator = SNew(SVerticalBox);
89 Операция — Decorator->AddSlot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) [ SNew(SImage) .Image(this, &FDecoratedDragDropOp::GetIcon) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FDecoratedDragDropOp::GetHoverText) ] ] ]
114 Возвращает Decorator
```

<a id="sym-1149308"></a>

## WorldHierarchy::FValidationInfo::FValidationInfo

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 18 · function

```
WorldHierarchy::FValidationInfo::FValidationInfo()
```

AST · строки 18–21

```
19 Инициализирует — : bValid(true)
20 Пустое тело функции.
```

<a id="sym-1149309"></a>

## WorldHierarchy::CreateDragDropOperation

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 36 · prototype

```
TSharedPtr<FDragDropOperation> WorldHierarchy::CreateDragDropOperation(const TArray<WorldHierarchy::FWorldTreeItemPtr> & InTreeItems)
```

Комментарий исходника

```
Construct a new drag and drop operation for the world hierarchy
```

<a id="sym-1149310"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 43 · prototype

```
WorldHierarchy::FWorldBrowserDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWorldBrowserDragDropOp,FLevelDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1149311"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::FWorldBrowserDragDropOp

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 45 · prototype

```
WorldHierarchy::FWorldBrowserDragDropOp::FWorldBrowserDragDropOp()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149305)

<a id="sym-1149312"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::GetDraggedItems

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 49 · function

```
TArray<FWorldTreeItemPtr> WorldHierarchy::FWorldBrowserDragDropOp::GetDraggedItems() const
```

AST · строки 49–49

```
49 Возвращает DraggedItems
```

<a id="sym-1149313"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::Init

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 52 · prototype

```
void WorldHierarchy::FWorldBrowserDragDropOp::Init(const FDragDropPayload * Payload)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149306)

Комментарий исходника

```
Initializes the operation with the specified payload
```

<a id="sym-1149314"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::GetDefaultDecorator

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 54 · prototype

```
TSharedPtr<SWidget> WorldHierarchy::FWorldBrowserDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149307)

<a id="sym-1149315"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::New

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 57 · function

```
TSharedRef<FWorldBrowserDragDropOp> WorldHierarchy::FWorldBrowserDragDropOp::New(const TArray<TWeakObjectPtr<ULevel>> & Levels)
```

AST · строки 57–64

```
59 Объявляет — TSharedRef<FWorldBrowserDragDropOp> Op = MakeShareable(new FWorldBrowserDragDropOp);
60 Вызывает Op->LevelsToDrop.Append(Levels)
61 Вызывает Op->Init(nullptr)
62 Вызывает Op->Construct()
63 Возвращает Op
```

<a id="sym-1149316"></a>

## WorldHierarchy::FWorldBrowserDragDropOp::New

Source/Editor/WorldBrowser/Private/WorldBrowserDragDrop.h, строка 67 · function

```
TSharedRef<FWorldBrowserDragDropOp> WorldHierarchy::FWorldBrowserDragDropOp::New(const TArray<TWeakObjectPtr<ULevelStreaming>> & StreamingLevels)
```

AST · строки 67–74

```
69 Объявляет — TSharedRef<FWorldBrowserDragDropOp> Op = MakeShareable(new FWorldBrowserDragDropOp);
70 Вызывает Op->StreamingLevelsToDrop.Append(StreamingLevels)
71 Вызывает Op->Init(nullptr)
72 Вызывает Op->Construct()
73 Возвращает Op
```

<a id="sym-1149317"></a>

## IMPLEMENT_MODULE

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FWorldBrowserModule,WorldBrowser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1149318"></a>

## FWorldBrowserModule::BindLevelMenu

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 30 · function

```
TSharedRef<FExtender> FWorldBrowserModule::BindLevelMenu(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 30–35

```
32 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
33 Вызывает Extender->AddMenuExtension("LevelListing", EExtensionHook::Before, CommandList, FMenuExtensionDelegate::CreateRaw(this, &FWorldBrowserModule::BuildLevelMenu))
34 Возвращает Extender
```

<a id="sym-1149319"></a>

## FWorldBrowserModule::BuildLevelMenu

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 38 · function

```
void FWorldBrowserModule::BuildLevelMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 38–53

```
40 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
41 Объявляет — TSharedPtr<FLevelCollectionModel> Model = SharedWorldModel(EditorWorld);
42 Если (Model.IsValid())
44   Объявляет — FLevelModelList ModelList = Model->GetFilteredLevels();
45   Перебор — for (TSharedPtr<FLevelModel> LevelModel : ModelList)
47     Объявляет — FUIAction Action(FExecuteAction::CreateRaw(this, &FWorldBrowserModule::SetCurrentSublevel, LevelModel), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FWorldBrowserModule::IsCurrentSublevel, LevelModel));
50     Вызывает MenuBuilder.AddMenuEntry(FText::FromString(LevelModel->GetDisplayName()), FText::GetEmpty(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-1149320"></a>

## FWorldBrowserModule::IsCurrentSublevel

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 55 · function

```
bool FWorldBrowserModule::IsCurrentSublevel(TSharedPtr<FLevelModel> InLevelModel)
```

Возвращает результат InLevelModel->IsCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает InLevelModel->IsCurrent()
```

<a id="sym-1149321"></a>

## FWorldBrowserModule::SetCurrentSublevel

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 60 · function

```
void FWorldBrowserModule::SetCurrentSublevel(TSharedPtr<FLevelModel> InLevelModel)
```

Передаёт управление InLevelModel->MakeLevelCurrent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает InLevelModel->MakeLevelCurrent()
```

<a id="sym-1149322"></a>

## FWorldBrowserModule::StartupModule

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 65 · function

```
void FWorldBrowserModule::StartupModule()
```

AST · строки 65–96

```
67 Вызывает FLevelCollectionCommands::Register()
70 Вызывает FEditorModeRegistry::Get().RegisterMode<FStreamingLevelEdMode>( FBuiltinEditorModes::EM_StreamingLevel, NSLOCTEXT("WorldBrowser", "StreamingLevelMode", "Level Transform Editing"))
74 Если (ensure(GEngine))
76   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FWorldBrowserModule::OnWorldCreated)
77   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FWorldBrowserModule::OnWorldDestroyed)
80 Вызывает UWorldComposition::WorldCompositionChangedEvent.AddRaw(this, &FWorldBrowserModule::OnWorldCompositionChanged)
85 Если (GIsEditor)
88   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
89   Записывает в LevelMenuExtender значение FLevelEditorModule::FLevelEditorMenuExtender::CreateRaw(this, &FWorldBrowserModule::BindLevelMenu)
90   Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelEditorLevelMenuExtenders();
91   Вызывает MenuExtenders.Add(LevelMenuExtender)
92   Записывает в LevelMenuExtenderHandle значение MenuExtenders.Last().GetHandle()
95 Вызывает FLevelFolders::Init()
```

<a id="sym-1149323"></a>

## FWorldBrowserModule::ShutdownModule

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 98 · function

```
void FWorldBrowserModule::ShutdownModule()
```

AST · строки 98–119

```
100 Вызывает OnBrowseWorld.Broadcast(nullptr)
102 Вызывает ReleaseWorldModel()
103 Вызывает ShutdownDelegate.Broadcast()
105 Вызывает FLevelFolders::Cleanup()
107 Если (GEngine)
109   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
110   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
113 Вызывает UWorldComposition::WorldCompositionChangedEvent.RemoveAll(this)
115 Вызывает FLevelCollectionCommands::Unregister()
118 Вызывает FEditorModeRegistry::Get().UnregisterMode(FBuiltinEditorModes::EM_StreamingLevel)
```

<a id="sym-1149324"></a>

## FWorldBrowserModule::ReleaseWorldModel

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 121 · function

```
void FWorldBrowserModule::ReleaseWorldModel()
```

AST · строки 121–129

```
123 Если (WorldModel)
126   Вызывает check(WorldModel.IsUnique())
127   Вызывает WorldModel.Reset()
```

<a id="sym-1149325"></a>

## FWorldBrowserModule::CreateWorldBrowserHierarchy

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 131 · function

```
TSharedRef<SWidget> FWorldBrowserModule::CreateWorldBrowserHierarchy()
```

AST · строки 131–134

```
133 Возвращает CreateWorldBrowserHierarchyWidget()->GetWidget()
```

<a id="sym-1149326"></a>

## FWorldBrowserModule::CreateWorldBrowserHierarchyWidget

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 136 · function

```
TSharedRef<UE::WorldHierarchy::IWorldHierarchy> FWorldBrowserModule::CreateWorldBrowserHierarchyWidget()
```

AST · строки 136–140

```
138 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
139 Возвращает SNew(SWorldHierarchy).InWorld(EditorWorld)
```

<a id="sym-1149327"></a>

## FWorldBrowserModule::CreateWorldBrowserDetails

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 142 · function

```
TSharedRef<SWidget> FWorldBrowserModule::CreateWorldBrowserDetails()
```

AST · строки 142–146

```
144 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
145 Возвращает SNew(SWorldDetails).InWorld(EditorWorld)
```

<a id="sym-1149328"></a>

## FWorldBrowserModule::CreateWorldBrowserComposition

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 148 · function

```
TSharedRef<SWidget> FWorldBrowserModule::CreateWorldBrowserComposition()
```

AST · строки 148–152

```
150 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
151 Возвращает SNew(SWorldComposition).InWorld(EditorWorld)
```

<a id="sym-1149329"></a>

## FWorldBrowserModule::OnWorldCreated

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 154 · function

```
void FWorldBrowserModule::OnWorldCreated(UWorld * InWorld)
```

AST · строки 154–161

```
156 Если (InWorld && InWorld->WorldType == EWorldType::Editor)
159   Вызывает OnBrowseWorld.Broadcast(InWorld)
```

<a id="sym-1149330"></a>

## FWorldBrowserModule::OnWorldCompositionChanged

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 163 · function

```
void FWorldBrowserModule::OnWorldCompositionChanged(UWorld * InWorld)
```

AST · строки 163–173

```
165 Если (InWorld && InWorld->WorldType == EWorldType::Editor)
168   Вызывает OnBrowseWorld.Broadcast(NULL)
170   Вызывает ReleaseWorldModel()
171   Вызывает OnBrowseWorld.Broadcast(InWorld)
```

<a id="sym-1149331"></a>

## FWorldBrowserModule::OnWorldDestroyed

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 175 · function

```
void FWorldBrowserModule::OnWorldDestroyed(UWorld * InWorld)
```

AST · строки 175–189

```
178 Если (WorldModel.IsValid())
180   Объявляет — UWorld* ManagedWorld = WorldModel->GetWorld(/*bEvenIfPendingKill*/true);
182   Если (ManagedWorld == InWorld)
185     Вызывает OnBrowseWorld.Broadcast(NULL)
186     Вызывает ReleaseWorldModel()
```

<a id="sym-1149332"></a>

## FWorldBrowserModule::SharedWorldModel

Source/Editor/WorldBrowser/Private/WorldBrowserModule.cpp, строка 191 · function

```
TSharedPtr<FLevelCollectionModel> FWorldBrowserModule::SharedWorldModel(UWorld * InWorld)
```

AST · строки 191–209

```
193 Если (!WorldModel.IsValid() || WorldModel->GetWorld() != InWorld)
195   Если (InWorld)
197     Если (InWorld->WorldComposition)
199       Записывает в WorldModel значение FWorldTileCollectionModel::Create(InWorld)
201     Иначе
203       Записывает в WorldModel значение FStreamingLevelCollectionModel::Create(InWorld)
208 Возвращает WorldModel
```

<a id="sym-1149333"></a>

## WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 24 · function

```
WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID()
```

AST · строки 24–24

```
24 Инициализирует — : Type(EType::Null), CachedHash(0)
24 Пустое тело функции.
```

<a id="sym-1149334"></a>

## WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 27 · function

```
WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID(const UObject * InObject,FName ItemName)
```

AST · строки 27–38

```
27 Инициализирует — : Type(EType::Object)
29 Если (InObject != nullptr)
31   Операция — new (Data) FObjectKey(InObject)
32   Записывает в CachedHash значение CalculateTypeHash()
34 Иначе
36   Вызывает CreateAsMissing(ItemName)
```

<a id="sym-1149335"></a>

## WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 39 · function

```
WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID(const FObjectKey & InKey)
```

AST · строки 39–43

```
39 Инициализирует — : Type(EType::Object)
41 Операция — new (Data) FObjectKey(InKey)
42 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1149336"></a>

## WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 46 · function

```
WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID(const FName & InFolder)
```

AST · строки 46–50

```
46 Инициализирует — : Type(EType::Folder)
48 Операция — new (Data) FName(InFolder)
49 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1149337"></a>

## WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 53 · function

```
WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID(const FWorldTreeItemID & Other)
```

AST · строки 53–56

```
55 Записывает в *this значение Other
```

<a id="sym-1149338"></a>

## WorldHierarchy::FWorldTreeItemID::operator =

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 57 · function

```
FWorldTreeItemID & WorldHierarchy::FWorldTreeItemID::operator =(const FWorldTreeItemID & Other)
```

Границы Ctags · строки 57–75

```
59 Записывает в Type значение Other.Type
60 Выбор ветви — switch (Type)
62   Ветка EType::Object
63     Операция — new (Data) FObjectKey(Other.GetAsObjectKey())
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EType::Folder
66   Ветка EType::MissingObject
67     Операция — new (Data) FName(Other.GetAsNameRef())
68     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Выходит из ближайшего цикла или switch — break;
73 Записывает в CachedHash значение CalculateTypeHash()
74 Возвращает *this
```

<a id="sym-1149339"></a>

## WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 78 · function

```
WorldHierarchy::FWorldTreeItemID::FWorldTreeItemID(FWorldTreeItemID && Other)
```

AST · строки 78–81

```
80 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1149340"></a>

## WorldHierarchy::FWorldTreeItemID::operator =

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 82 · function

```
FWorldTreeItemID & WorldHierarchy::FWorldTreeItemID::operator =(FWorldTreeItemID && Other)
```

Границы Ctags · строки 82–86

```
84 Вызывает Swap(*this, Other)
85 Возвращает *this
```

<a id="sym-1149341"></a>

## WorldHierarchy::FWorldTreeItemID::~FWorldTreeItemID

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 88 · function

```
WorldHierarchy::FWorldTreeItemID::~FWorldTreeItemID()
```

AST · строки 88–102

```
90 Выбор ветви — switch (Type)
92   Ветка EType::Object
93     Вызывает GetAsObjectKey().~FObjectKey()
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EType::Folder
96   Ветка EType::MissingObject
97     Вызывает GetAsNameRef().~FName()
98     Выходит из ближайшего цикла или switch — break;
99   Ветка default
100     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1149342"></a>

## WorldHierarchy::operator ==

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 104 · function

```
bool WorldHierarchy::operator ==(const FWorldTreeItemID & One,const FWorldTreeItemID & Other)
```

Возвращает результат One.Compare с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает One.Compare(Other)
```

<a id="sym-1149343"></a>

## WorldHierarchy::operator !=

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 109 · function

```
bool WorldHierarchy::operator !=(const FWorldTreeItemID & One,const FWorldTreeItemID & Other)
```

AST · строки 109–112

```
111 Возвращает !One.Compare(Other)
```

<a id="sym-1149344"></a>

## WorldHierarchy::FWorldTreeItemID::CalculateTypeHash

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 114 · function

```
uint32 WorldHierarchy::FWorldTreeItemID::CalculateTypeHash() const
```

AST · строки 114–131

```
116 Объявляет — uint32 Hash = 0;
117 Выбор ветви — switch (Type)
119   Ветка EType::Object
120     Записывает в Hash значение GetTypeHash(GetAsObjectKey())
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EType::Folder
123   Ветка EType::MissingObject
124     Записывает в Hash значение GetTypeHash(GetAsNameRef())
125     Выходит из ближайшего цикла или switch — break;
126   Ветка default
127     Выходит из ближайшего цикла или switch — break;
130 Возвращает HashCombine((uint8)Type, Hash)
```

<a id="sym-1149345"></a>

## WorldHierarchy::GetTypeHash

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 133 · function

```
uint32 WorldHierarchy::GetTypeHash(const FWorldTreeItemID & ItemID)
```

AST · строки 133–136

```
135 Возвращает ItemID.CachedHash
```

<a id="sym-1149346"></a>

## WorldHierarchy::FWorldTreeItemID::CreateAsMissing

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 140 · function

```
void WorldHierarchy::FWorldTreeItemID::CreateAsMissing(FName ObjectName)
```

AST · строки 140–145

```
142 Записывает в Type значение EType::MissingObject
143 Операция — new (Data) FName(ObjectName)
144 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1149347"></a>

## WorldHierarchy::FWorldTreeItemID::GetAsObjectKey

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 147 · function

```
FObjectKey & WorldHierarchy::FWorldTreeItemID::GetAsObjectKey() const
```

Границы Ctags · строки 147–147

```
147 Возвращает *reinterpret_cast<FObjectKey*>(Data)
```

<a id="sym-1149348"></a>

## WorldHierarchy::FWorldTreeItemID::GetAsNameRef

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 148 · function

```
FName & WorldHierarchy::FWorldTreeItemID::GetAsNameRef() const
```

Границы Ctags · строки 148–148

```
148 Возвращает *reinterpret_cast<FName*>(Data)
```

<a id="sym-1149349"></a>

## WorldHierarchy::FWorldTreeItemID::Compare

Source/Editor/WorldBrowser/Private/WorldBrowserPrivateTypes.h, строка 151 · function

```
bool WorldHierarchy::FWorldTreeItemID::Compare(const FWorldTreeItemID & Other) const
```

AST · строки 151–176

```
153 Объявляет — bool bSame = false;
155 Если (Type == Other.Type && CachedHash == Other.CachedHash)
157   Выбор ветви — switch (Type)
159     Ветка EType::Object
160       Записывает в bSame значение GetAsObjectKey() == Other.GetAsObjectKey()
161       Выходит из ближайшего цикла или switch — break;
162     Ветка EType::Folder
163     Ветка EType::MissingObject
164       Записывает в bSame значение GetAsNameRef() == Other.GetAsNameRef()
165       Выходит из ближайшего цикла или switch — break;
166     Ветка EType::Null
167       Записывает в bSame значение true
168       Выходит из ближайшего цикла или switch — break;
169     Ветка default
170       Вызывает check(false)
171       Выходит из ближайшего цикла или switch — break;
175 Возвращает bSame
```

<a id="sym-1149350"></a>

## WorldBrowser::FWorldBrowserStyle::FWorldBrowserStyle

Source/Editor/WorldBrowser/Private/WorldBrowserStyle.cpp, строка 9 · function

```
WorldBrowser::FWorldBrowserStyle::FWorldBrowserStyle()
```

AST · строки 9–20

```
10 Инициализирует — : FSlateStyleSet("WorldBrowserStyle")
12 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
13 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
14 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
16 Вызывает Set("WorldBrowser.VisibleInGame", new CORE_IMAGE_BRUSH_SVG("Starship/Common/VisibleInGame", Icon16x16))
17 Вызывает Set("WorldBrowser.HiddenInGame", new CORE_IMAGE_BRUSH_SVG("Starship/Common/HiddenInGame", Icon16x16))
19 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1149351"></a>

## WorldBrowser::FWorldBrowserStyle::FWorldBrowserStyle

Source/Editor/WorldBrowser/Private/WorldBrowserStyle.h, строка 14 · prototype

```
WorldBrowser::FWorldBrowserStyle::FWorldBrowserStyle()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149350)

<a id="sym-1149352"></a>

## WorldBrowser::FWorldBrowserStyle::~FWorldBrowserStyle

Source/Editor/WorldBrowser/Private/WorldBrowserStyle.h, строка 15 · function

```
WorldBrowser::FWorldBrowserStyle::~FWorldBrowserStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 15–15

```
15 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1149353"></a>

## WorldBrowser::FWorldBrowserStyle::Get

Source/Editor/WorldBrowser/Private/WorldBrowserStyle.h, строка 17 · function

```
FWorldBrowserStyle & WorldBrowser::FWorldBrowserStyle::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FWorldBrowserStyle Inst;
20 Возвращает Inst
```

<a id="sym-1149354"></a>

## WorldHierarchy::GetPathLeafName

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 25 · function

```
FName WorldHierarchy::GetPathLeafName(const FName & InPath)
```

AST · строки 25–35

```
27 Объявляет — FString PathString = InPath.ToString();
28 Объявляет — FName LeafName = InPath;
29 Объявляет — int32 LeafIndex = 0;
30 Если (PathString.FindLastChar(TCHAR('/'), LeafIndex))
32   Записывает в LeafName значение FName(*PathString.RightChop(LeafIndex + 1))
34 Возвращает LeafName
```

<a id="sym-1149355"></a>

## WorldHierarchy::GetWorldAssetsFromDrag

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 38 · function

```
bool WorldHierarchy::GetWorldAssetsFromDrag(TSharedPtr<FDragDropOperation> DragOp,TArray<FAssetData> & OutWorlds)
```

AST · строки 38–51

```
40 Объявляет — TArray<FAssetData> AssetList = AssetUtil::ExtractAssetDataFromDrag(DragOp);
42 Перебор — for (const FAssetData& Asset : AssetList)
44   Если (Asset.AssetClassPath == UWorld::StaticClass()->GetClassPathName())
46     Вызывает OutWorlds.Add(Asset)
50 Возвращает OutWorlds.Num() > 0
```

<a id="sym-1149356"></a>

## WorldHierarchy::IsInPie

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 53 · function

```
bool WorldHierarchy::IsInPie()
```

AST · строки 53–56

```
55 Возвращает GEditor && GEditor->GetPlayInEditorSessionInfo().IsSet()
```

<a id="sym-1149357"></a>

## WorldHierarchy::FLevelModelTreeItem::FLevelModelTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 63 · function

```
WorldHierarchy::FLevelModelTreeItem::FLevelModelTreeItem(TSharedRef<FLevelModel> InLevelModel)
```

AST · строки 63–69

```
64 Инициализирует — : LevelModel(InLevelModel) , bPersistentLevel(InLevelModel->IsPersistent()) , ID(InLevelModel->GetLevelObject(), *InLevelModel->GetDisplayName())
68 Записывает в Flags.bExpanded значение InLevelModel->GetLevelExpansionFlag()
```

<a id="sym-1149358"></a>

## WorldHierarchy::FLevelModelTreeItem::GetModel

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 71 · function

```
FLevelModelList WorldHierarchy::FLevelModelTreeItem::GetModel() const
```

AST · строки 71–80

```
73 Объявляет — FLevelModelList Models;
74 Если (LevelModel.IsValid())
76   Вызывает Models.Add(LevelModel.Pin())
79 Возвращает Models
```

<a id="sym-1149359"></a>

## WorldHierarchy::FLevelModelTreeItem::GetID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 82 · function

```
FWorldTreeItemID WorldHierarchy::FLevelModelTreeItem::GetID() const
```

AST · строки 82–85

```
84 Возвращает ID
```

<a id="sym-1149360"></a>

## WorldHierarchy::FLevelModelTreeItem::CreateParent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 87 · function

```
FWorldTreeItemPtr WorldHierarchy::FLevelModelTreeItem::CreateParent() const
```

AST · строки 87–104

```
89 Объявляет — FWorldTreeItemPtr ParentPtr;
90 Объявляет — TSharedPtr<FLevelModel> Model = LevelModel.Pin();
92 Если (Model->GetFolderPath() != NAME_None)
94   Записывает в ParentPtr значение MakeShareable(new FFolderTreeItem(Model->GetFolderPath()))
95   Записывает в ParentPtr->WorldModel значение WorldModel
97 Иначе
97   Если (Model->GetParent().IsValid())
99     Записывает в ParentPtr значение MakeShareable(new FLevelModelTreeItem(Model->GetParent().ToSharedRef()))
100     Записывает в ParentPtr->WorldModel значение WorldModel
103 Возвращает ParentPtr
```

<a id="sym-1149361"></a>

## WorldHierarchy::FLevelModelTreeItem::GetDisplayString

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 106 · function

```
FString WorldHierarchy::FLevelModelTreeItem::GetDisplayString() const
```

AST · строки 106–109

```
108 Возвращает LevelModel.IsValid() ? LevelModel.Pin()->GetDisplayName() : FString()
```

<a id="sym-1149362"></a>

## WorldHierarchy::FLevelModelTreeItem::GetToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 111 · function

```
FText WorldHierarchy::FLevelModelTreeItem::GetToolTipText() const
```

AST · строки 111–122

```
113 Объявляет — FString PackageName = LevelModel.IsValid() ? LevelModel.Pin()->GetLongPackageName().ToString() : FString();
114 Если (FPackageName::DoesPackageExist(PackageName))
116   Возвращает FText::FromString(PackageName)
118 Иначе
120   Возвращает LOCTEXT("UnsavedLevel", "Unsaved Level")
```

<a id="sym-1149363"></a>

## WorldHierarchy::FLevelModelTreeItem::GetLockToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 124 · function

```
FText WorldHierarchy::FLevelModelTreeItem::GetLockToolTipText() const
```

AST · строки 124–139

```
126 Объявляет — FText LockToolTip;
128 Если (GEngine && GEngine->bLockReadOnlyLevels)
130   Если (LevelModel.IsValid() && LevelModel.Pin()->IsFileReadOnly())
132     Записывает в LockToolTip значение LOCTEXT("ReadOnly_LockButtonToolTip", "Read-Only levels are locked!")
136 Записывает в LockToolTip значение LOCTEXT("LockButtonToolTip", "Toggle Level Lock")
138 Возвращает LockToolTip
```

<a id="sym-1149364"></a>

## WorldHierarchy::FLevelModelTreeItem::GetEditorVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 141 · function

```
FText WorldHierarchy::FLevelModelTreeItem::GetEditorVisibilityToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "EditorVisibilityButtonToolTip", "Toggle whether Level is visible in the editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает LOCTEXT("EditorVisibilityButtonToolTip", "Toggle whether Level is visible in the editor")
```

<a id="sym-1149365"></a>

## WorldHierarchy::FLevelModelTreeItem::GetGameVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 146 · function

```
FText WorldHierarchy::FLevelModelTreeItem::GetGameVisibilityToolTipText() const
```

AST · строки 146–159

```
148 Если (IsPersistentLevel())
150   Возвращает LOCTEXT("LevelModel.LevelGameVisibilityButtonToolTip.PersistentLevel", "Game visibility cannot be toggled for persistent level.")
153 Если (IsInPie())
155   Возвращает LOCTEXT("LevelModel.LevelGameVisibilityButtonToolTip.Pie", "Game visibility cannot be toggled during PIE.")
158 Возвращает LOCTEXT("LevelModel.GameVisibilityButtonToolTip.Normal", "Toggle whether Level is visible in-game")
```

<a id="sym-1149366"></a>

## WorldHierarchy::FLevelModelTreeItem::GetSaveToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 161 · function

```
FText WorldHierarchy::FLevelModelTreeItem::GetSaveToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SaveButtonToolTip", "Save Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает LOCTEXT("SaveButtonToolTip", "Save Level")
```

<a id="sym-1149367"></a>

## WorldHierarchy::FLevelModelTreeItem::GetPackageFileName

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 166 · function

```
FString WorldHierarchy::FLevelModelTreeItem::GetPackageFileName() const
```

AST · строки 166–169

```
168 Возвращает IsLoaded() ? LevelModel.Pin()->GetPackageFileName() : FString()
```

<a id="sym-1149368"></a>

## WorldHierarchy::FLevelModelTreeItem::GetParentID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 171 · function

```
FWorldTreeItemID WorldHierarchy::FLevelModelTreeItem::GetParentID() const
```

AST · строки 171–190

```
173 Объявляет — FWorldTreeItemID ParentID;
174 Объявляет — TSharedPtr<FLevelModel> Model = LevelModel.Pin();
176 Если (Parent.IsValid())
178   Записывает в ParentID значение Parent->GetID()
180 Иначе
180   Если (!Model->GetFolderPath().IsNone())
182     Записывает в ParentID значение Model->GetFolderPath()
184   Иначе
184     Если (Model->GetParent().IsValid())
186       Записывает в ParentID значение FWorldTreeItemID(Model->GetParent()->GetLevelObject(), *Model->GetParent()->GetDisplayName())
189 Возвращает ParentID
```

<a id="sym-1149369"></a>

## WorldHierarchy::FLevelModelTreeItem::CanHaveChildren

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 192 · function

```
bool WorldHierarchy::FLevelModelTreeItem::CanHaveChildren() const
```

AST · строки 192–196

```
194 Объявляет — TSharedPtr<FLevelModel> Model = LevelModel.Pin();
195 Возвращает Model.IsValid() && !Model->GetParent().IsValid()
```

<a id="sym-1149370"></a>

## WorldHierarchy::FLevelModelTreeItem::SetParentPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 198 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetParentPath(const FName & InParentPath)
```

AST · строки 198–204

```
200 Если (LevelModel.IsValid())
202   Вызывает LevelModel.Pin()->SetFolderPath(InParentPath)
```

<a id="sym-1149371"></a>

## WorldHierarchy::FLevelModelTreeItem::SetExpansion

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 206 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetExpansion(bool bExpanded)
```

AST · строки 206–214

```
208 Вызывает IWorldTreeItem::SetExpansion(bExpanded)
210 Если (LevelModel.IsValid())
212   Вызывает LevelModel.Pin()->SetLevelExpansionFlag(bExpanded)
```

<a id="sym-1149372"></a>

## WorldHierarchy::FLevelModelTreeItem::HasModel

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 216 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasModel(TSharedPtr<FLevelModel> InLevelModel) const
```

AST · строки 216–219

```
218 Возвращает InLevelModel.IsValid() && LevelModel.Pin().Get() == InLevelModel.Get()
```

<a id="sym-1149373"></a>

## WorldHierarchy::FLevelModelTreeItem::GetAncestorPaths

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 221 · function

```
TSet<FName> WorldHierarchy::FLevelModelTreeItem::GetAncestorPaths() const
```

AST · строки 221–237

```
223 Объявляет — TSet<FName> Ancestors;
225 Если (LevelModel.IsValid())
227   Объявляет — FName CurrentPath = LevelModel.Pin()->GetFolderPath();
229   Цикл с условием — while (!CurrentPath.IsNone())
231     Вызывает Ancestors.Add(CurrentPath)
232     Записывает в CurrentPath значение GetParentPath(CurrentPath)
236 Возвращает Ancestors
```

<a id="sym-1149374"></a>

## WorldHierarchy::FLevelModelTreeItem::CanSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 239 · function

```
bool WorldHierarchy::FLevelModelTreeItem::CanSave() const
```

Возвращает результат IsLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает IsLoaded()
```

<a id="sym-1149375"></a>

## WorldHierarchy::FLevelModelTreeItem::HasLightingControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 244 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasLightingControls() const
```

Возвращает результат IsLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает IsLoaded()
```

<a id="sym-1149376"></a>

## WorldHierarchy::FLevelModelTreeItem::HasLockControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 249 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasLockControls() const
```

Возвращает результат IsLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает IsLoaded()
```

<a id="sym-1149377"></a>

## WorldHierarchy::FLevelModelTreeItem::HasEditorVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 254 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasEditorVisibilityControls() const
```

Возвращает результат IsLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает IsLoaded()
```

<a id="sym-1149378"></a>

## WorldHierarchy::FLevelModelTreeItem::HasGameVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 259 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasGameVisibilityControls() const
```

AST · строки 259–265

```
261 Возвращает HasEditorVisibilityControls() // Unreal generally does not allow hiding the persistent level (root level) - so no controls if this item is the persistent level. && !IsPersistentLevel() && !IsInPie()
```

<a id="sym-1149379"></a>

## WorldHierarchy::FLevelModelTreeItem::HasColorButtonControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 267 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasColorButtonControls() const
```

AST · строки 267–271

```
270 Возвращает IsLoaded() && Parent.IsValid()
```

<a id="sym-1149380"></a>

## WorldHierarchy::FLevelModelTreeItem::HasKismet

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 273 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasKismet() const
```

AST · строки 273–276

```
275 Возвращает LevelModel.IsValid() && LevelModel.Pin()->HasKismet()
```

<a id="sym-1149381"></a>

## WorldHierarchy::FLevelModelTreeItem::IsCurrent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 278 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsCurrent() const
```

AST · строки 278–281

```
280 Возвращает LevelModel.IsValid() && LevelModel.Pin()->IsCurrent()
```

<a id="sym-1149382"></a>

## WorldHierarchy::FLevelModelTreeItem::MakeCurrent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 283 · function

```
void WorldHierarchy::FLevelModelTreeItem::MakeCurrent()
```

AST · строки 283–289

```
285 Если (LevelModel.IsValid())
287   Вызывает LevelModel.Pin()->MakeLevelCurrent()
```

<a id="sym-1149383"></a>

## WorldHierarchy::FLevelModelTreeItem::HasValidPackage

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 291 · function

```
bool WorldHierarchy::FLevelModelTreeItem::HasValidPackage() const
```

AST · строки 291–294

```
293 Возвращает LevelModel.IsValid() && LevelModel.Pin()->HasValidPackage()
```

<a id="sym-1149384"></a>

## WorldHierarchy::FLevelModelTreeItem::IsDirty

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 296 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsDirty() const
```

AST · строки 296–299

```
298 Возвращает LevelModel.IsValid() && LevelModel.Pin()->IsDirty()
```

<a id="sym-1149385"></a>

## WorldHierarchy::FLevelModelTreeItem::IsLoaded

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 301 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsLoaded() const
```

AST · строки 301–304

```
303 Возвращает LevelModel.IsValid() && LevelModel.Pin()->IsLoaded()
```

<a id="sym-1149386"></a>

## WorldHierarchy::FLevelModelTreeItem::GetDrawColor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 306 · function

```
FLinearColor WorldHierarchy::FLevelModelTreeItem::GetDrawColor() const
```

AST · строки 306–309

```
308 Возвращает LevelModel.IsValid() ? LevelModel.Pin()->GetLevelColor() : FLinearColor::White
```

<a id="sym-1149387"></a>

## WorldHierarchy::FLevelModelTreeItem::SetDrawColor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 311 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetDrawColor(const FLinearColor & Color)
```

AST · строки 311–317

```
313 Если (LevelModel.IsValid())
315   Вызывает LevelModel.Pin()->SetLevelColor(Color)
```

<a id="sym-1149388"></a>

## WorldHierarchy::FLevelModelTreeItem::IsVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 319 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsVisibleInEditor() const
```

AST · строки 319–322

```
321 Возвращает LevelModel.IsValid() ? LevelModel.Pin()->IsVisibleInEditor() : false
```

<a id="sym-1149389"></a>

## WorldHierarchy::FLevelModelTreeItem::IsVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 324 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsVisibleInGame() const
```

AST · строки 324–327

```
326 Возвращает LevelModel.IsValid() ? LevelModel.Pin()->IsVisibleInGame() : false
```

<a id="sym-1149390"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 329 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleEditorVisibility()
```

AST · строки 329–335

```
331 Если (LevelModel.IsValid())
333   Вызывает SetVisibleInEditor(!LevelModel.Pin()->IsVisibleInEditor())
```

<a id="sym-1149391"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInEditorOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 337 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInEditorOnlySelected()
```

AST · строки 337–341

```
339 Вызывает SetSelectedLevelsToPopulatedList()
340 Вызывает WorldModel.Pin()->ShowInEditorOnlySelectedLevels()
```

<a id="sym-1149392"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInEditorAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 343 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInEditorAllButSelected()
```

AST · строки 343–347

```
345 Вызывает SetSelectedLevelsToPopulatedList()
346 Вызывает WorldModel.Pin()->ShowInEditorAllButSelectedLevels()
```

<a id="sym-1149393"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 349 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleGameVisibility()
```

AST · строки 349–355

```
351 Если (LevelModel.IsValid())
353   Вызывает SetVisibleInGame(!LevelModel.Pin()->IsVisibleInGame())
```

<a id="sym-1149394"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInGameOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 357 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInGameOnlySelected()
```

AST · строки 357–361

```
359 Вызывает SetSelectedLevelsToPopulatedList()
360 Вызывает WorldModel.Pin()->ShowInGameOnlySelectedLevels()
```

<a id="sym-1149395"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInGameAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 363 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInGameAllButSelected()
```

AST · строки 363–367

```
365 Вызывает SetSelectedLevelsToPopulatedList()
366 Вызывает WorldModel.Pin()->ShowInGameAllButSelectedLevels()
```

<a id="sym-1149396"></a>

## WorldHierarchy::FLevelModelTreeItem::PopulateLevelModelList

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 369 · function

```
void WorldHierarchy::FLevelModelTreeItem::PopulateLevelModelList(FLevelModelList & InModelList)
```

AST · строки 369–375

```
371 Если (LevelModel.IsValid())
373   Вызывает InModelList.Add(LevelModel.Pin())
```

<a id="sym-1149397"></a>

## WorldHierarchy::FLevelModelTreeItem::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 377 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetVisibleInEditor(bool bVisible)
```

AST · строки 377–394

```
379 Объявляет — FLevelModelList LevelModels;
381 Если (LevelModel.IsValid())
383   Вызывает LevelModels.Add(LevelModel.Pin())
386 Если (bVisible)
388   Вызывает WorldModel.Pin()->ShowLevelsInEditor(LevelModels)
390 Иначе
392   Вызывает WorldModel.Pin()->HideLevelsInEditor(LevelModels)
```

<a id="sym-1149398"></a>

## WorldHierarchy::FLevelModelTreeItem::SetVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 396 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetVisibleInGame(bool bVisible)
```

AST · строки 396–413

```
398 Объявляет — FLevelModelList LevelModels;
400 Если (LevelModel.IsValid())
402   Вызывает LevelModels.Add(LevelModel.Pin())
405 Если (bVisible)
407   Вызывает WorldModel.Pin()->ShowLevelsInGame(LevelModels)
409 Иначе
411   Вызывает WorldModel.Pin()->HideLevelsInGame(LevelModels)
```

<a id="sym-1149399"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleLightingScenario

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 415 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleLightingScenario()
```

AST · строки 415–422

```
417 Объявляет — TSharedPtr<FLevelModel> Model = LevelModel.Pin();
418 Если (Model.IsValid())
420   Вызывает Model->SetIsLightingScenario(!Model->IsLightingScenario())
```

<a id="sym-1149400"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleLock

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 424 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleLock()
```

AST · строки 424–430

```
426 Если (LevelModel.IsValid())
428   Вызывает SetLocked(!LevelModel.Pin()->IsLocked())
```

<a id="sym-1149401"></a>

## WorldHierarchy::FLevelModelTreeItem::OnLockOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 432 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnLockOnlySelected()
```

AST · строки 432–436

```
434 Вызывает SetSelectedLevelsToPopulatedList()
435 Вызывает WorldModel.Pin()->LockOnlySelectedLevels()
```

<a id="sym-1149402"></a>

## WorldHierarchy::FLevelModelTreeItem::OnLockAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 438 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnLockAllButSelected()
```

AST · строки 438–442

```
440 Вызывает SetSelectedLevelsToPopulatedList()
441 Вызывает WorldModel.Pin()->LockAllButSelectedLevels()
```

<a id="sym-1149403"></a>

## WorldHierarchy::FLevelModelTreeItem::IsLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 444 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsLocked() const
```

AST · строки 444–447

```
446 Возвращает IsLoaded() && LevelModel.Pin()->IsLocked()
```

<a id="sym-1149404"></a>

## WorldHierarchy::FLevelModelTreeItem::IsReadOnly

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 449 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsReadOnly() const
```

AST · строки 449–452

```
451 Возвращает IsLoaded() && LevelModel.Pin()->IsFileReadOnly()
```

<a id="sym-1149405"></a>

## WorldHierarchy::FLevelModelTreeItem::IsTransient

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 454 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsTransient() const
```

AST · строки 454–457

```
456 Возвращает (LevelModel.IsValid() && LevelModel.Pin()->IsTransient())
```

<a id="sym-1149406"></a>

## WorldHierarchy::FLevelModelTreeItem::SetLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 459 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetLocked(bool bLocked)
```

AST · строки 459–476

```
461 Объявляет — FLevelModelList LevelModels;
463 Если (LevelModel.IsValid())
465   Вызывает LevelModels.Add(LevelModel.Pin())
468 Если (bLocked)
470   Вызывает WorldModel.Pin()->LockLevels(LevelModels)
472 Иначе
474   Вызывает WorldModel.Pin()->UnlockLevels(LevelModels)
```

<a id="sym-1149407"></a>

## WorldHierarchy::FLevelModelTreeItem::OnSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 478 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnSave()
```

AST · строки 478–488

```
480 Объявляет — FLevelModelList LevelModels;
482 Если (LevelModel.IsValid())
484   Вызывает LevelModels.Add(LevelModel.Pin())
487 Вызывает WorldModel.Pin()->SaveLevels(LevelModels)
```

<a id="sym-1149408"></a>

## WorldHierarchy::FLevelModelTreeItem::OnOpenKismet

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 490 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnOpenKismet()
```

AST · строки 490–496

```
492 Если (LevelModel.IsValid())
494   Вызывает LevelModel.Pin()->OpenKismet()
```

<a id="sym-1149409"></a>

## WorldHierarchy::FLevelModelTreeItem::GetLevelSelectionFlag

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 498 · function

```
bool WorldHierarchy::FLevelModelTreeItem::GetLevelSelectionFlag() const
```

AST · строки 498–501

```
500 Возвращает LevelModel.IsValid() && LevelModel.Pin()->GetLevelSelectionFlag()
```

<a id="sym-1149410"></a>

## WorldHierarchy::FLevelModelTreeItem::IsLightingScenario

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 503 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsLightingScenario() const
```

AST · строки 503–506

```
505 Возвращает LevelModel.IsValid() && LevelModel.Pin()->IsLightingScenario()
```

<a id="sym-1149411"></a>

## WorldHierarchy::FLevelModelTreeItem::GetHierarchyItemBrush

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 508 · function

```
const FSlateBrush * WorldHierarchy::FLevelModelTreeItem::GetHierarchyItemBrush() const
```

AST · строки 508–523

```
510 Объявляет — UClass* StreamingClass = LevelModel.IsValid() ? LevelModel.Pin()->GetStreamingClass() : nullptr;
512 Если (StreamingClass == ULevelStreamingDynamic::StaticClass())
514   Возвращает FAppStyle::GetBrush("WorldBrowser.LevelStreamingBlueprint")
517 Если (StreamingClass == ULevelStreamingAlwaysLoaded::StaticClass())
519   Возвращает FAppStyle::GetBrush("WorldBrowser.LevelStreamingAlwaysLoaded")
522 Возвращает nullptr
```

<a id="sym-1149412"></a>

## WorldHierarchy::FLevelModelTreeItem::CanChangeParents

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 525 · function

```
bool WorldHierarchy::FLevelModelTreeItem::CanChangeParents() const
```

AST · строки 525–528

```
527 Возвращает Parent.IsValid() && LevelModel.IsValid() && LevelModel.Pin()->IsUserManaged()
```

<a id="sym-1149413"></a>

## WorldHierarchy::FLevelModelTreeItem::GenerateContextMenu

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 530 · function

```
void WorldHierarchy::FLevelModelTreeItem::GenerateContextMenu(UToolMenu * Menu,const SWorldHierarchyImpl & Hierarchy)
```

AST · строки 530–543

```
532 Если (!Parent.IsValid() && WorldModel.Pin()->HasFolderSupport())
535   Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.NewFolderIcon");
537   Объявляет — FName RootPath = LevelModel.Pin()->GetFolderPath();
538   Объявляет — auto NewFolderAction = FExecuteAction::CreateSP(const_cast<SWorldHierarchyImpl*>(&Hierarchy), &SWorldHierarchyImpl::CreateFolder, LevelModel.Pin(), RootPath, /*bMoveSelection*/ false);
540   Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
541   Вызывает Section.AddMenuEntry("CreateFolder", LOCTEXT("CreateFolder", "Create Folder"), FText(), NewFolderIcon, FUIAction(NewFolderAction))
```

<a id="sym-1149414"></a>

## WorldHierarchy::FLevelModelTreeItem::ValidateDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 545 · function

```
FValidationInfo WorldHierarchy::FLevelModelTreeItem::ValidateDrop(const FDragDropEvent & DragEvent) const
```

AST · строки 545–607

```
547 Объявляет — FValidationInfo ValidationInfo;
549 Объявляет — TSharedPtr<FWorldBrowserDragDropOp> HierarchyOp = DragEvent.GetOperationAs<FWorldBrowserDragDropOp>();
551 Если (HierarchyOp.IsValid())
553   Объявляет — TArray<FWorldTreeItemPtr> SelectedItems = HierarchyOp->GetDraggedItems();
555   Если (SelectedItems.Contains(AsShared()))
557     Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_CannotAttachToSelf", "Selection cannot be attached to itself")
558     Записывает в ValidationInfo.bValid значение false
560   Иначе
562     Объявляет — TSet<FName> Ancestors = GetAncestorPaths();
564     Перебор — for (FWorldTreeItemPtr Item : SelectedItems)
566       Объявляет — FWorldTreeItemPtr ItemParent = Item->GetParent();
568       Если (!Item->CanChangeParents())
570         Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_ItemCannotMove", "Cannot move selection")
571         Записывает в ValidationInfo.bValid значение false
573       Иначе
573         Если (ItemParent.IsValid() && ItemParent.Get() == this)
575           Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_ItemAlreadyAttached", "Selection is already attached to this item")
576           Записывает в ValidationInfo.bValid значение false
578         Иначе
578           Если (FFolderTreeItem* Folder = Item->GetAsFolderTreeItem())
580             Если (Ancestors.Contains(Folder->GetFullPath()))
582               Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_CannotBeChildOfSelf", "Selection cannot become a child of itself")
583               Записывает в ValidationInfo.bValid значение false
587       Если (!ValidationInfo.bValid)
589         Выходит из ближайшего цикла или switch — break;
594 Иначе
596   Объявляет — TArray<FAssetData> WorldAssets;
597   Записывает в ValidationInfo.bValid значение GetWorldAssetsFromDrag(DragEvent.GetOperation(), WorldAssets)
600 Если (ValidationInfo.bValid && ValidationInfo.ValidationText.IsEmpty())
602   Объявляет — FString ModelString = LevelModel.IsValid() ? LevelModel.Pin()->GetDisplayName() : TEXT("level");
603   Записывает в ValidationInfo.ValidationText значение FText::Format(LOCTEXT("DropValid_MoveSelectionToLevel", "Drop selection on {0}"), FText::FromString(ModelString))
606 Возвращает ValidationInfo
```

<a id="sym-1149415"></a>

## WorldHierarchy::FLevelModelTreeItem::OnDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 609 · function

```
void WorldHierarchy::FLevelModelTreeItem::OnDrop(const FDragDropEvent & DragEvent,TSharedRef<SWorldHierarchyImpl> Hierarchy)
```

AST · строки 609–626

```
611 Объявляет — TSharedPtr<FWorldBrowserDragDropOp> HierarchyOp = DragEvent.GetOperationAs<FWorldBrowserDragDropOp>();
613 Если (HierarchyOp.IsValid() && LevelModel.IsValid())
615   Вызывает Hierarchy->MoveDroppedItems(HierarchyOp->GetDraggedItems(), LevelModel.Pin()->GetFolderPath())
616   Вызывает LevelModel.Pin()->OnDrop(DragEvent.GetOperationAs<FLevelDragDropOp>())
618 Иначе
620   Объявляет — TArray<FAssetData> Worlds;
621   Если (GetWorldAssetsFromDrag(DragEvent.GetOperation(), Worlds))
623     Вызывает Hierarchy->AddDroppedLevelsToFolder(Worlds, NAME_None)
```

<a id="sym-1149416"></a>

## WorldHierarchy::FLevelModelTreeItem::SetSelectedLevelsToPopulatedList

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 628 · function

```
void WorldHierarchy::FLevelModelTreeItem::SetSelectedLevelsToPopulatedList()
```

AST · строки 628–638

```
630 Объявляет — FLevelModelList LevelsToChange;
631 Вызывает PopulateLevelModelList(LevelsToChange)
632 Если (GetLevelSelectionFlag())
634   Объявляет — FLevelModelList CurrentLevels = WorldModel.Pin()->GetSelectedLevels();
635   Вызывает LevelsToChange.Append(CurrentLevels)
637 Вызывает WorldModel.Pin()->SetSelectedLevels(LevelsToChange)
```

<a id="sym-1149417"></a>

## WorldHierarchy::FLevelModelTreeItem::IsPersistentLevel

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 640 · function

```
bool WorldHierarchy::FLevelModelTreeItem::IsPersistentLevel() const
```

AST · строки 640–644

```
642 Объявляет — const TSharedPtr<FLevelModel> LevelModelPin = LevelModel.Pin();
643 Возвращает LevelModelPin && LevelModelPin->IsPersistent()
```

<a id="sym-1149418"></a>

## WorldHierarchy::FFolderTreeItem::FFolderTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 651 · function

```
WorldHierarchy::FFolderTreeItem::FFolderTreeItem(FName InPath)
```

AST · строки 651–655

```
652 Инициализирует — : Path(InPath) , LeafName(GetPathLeafName(InPath))
654 Пустое тело функции.
```

<a id="sym-1149419"></a>

## WorldHierarchy::FFolderTreeItem::GetID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 657 · function

```
FWorldTreeItemID WorldHierarchy::FFolderTreeItem::GetID() const
```

Возвращает результат FWorldTreeItemID с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает FWorldTreeItemID(Path)
```

<a id="sym-1149420"></a>

## WorldHierarchy::FFolderTreeItem::CreateParent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 662 · function

```
FWorldTreeItemPtr WorldHierarchy::FFolderTreeItem::CreateParent() const
```

AST · строки 662–688

```
664 Объявляет — FWorldTreeItemPtr ParentPtr;
667 Объявляет — const FName ParentPath(GetParentPath(Path));
668 Если ( !ParentPath.IsNone() )
670   Записывает в ParentPtr значение MakeShareable(new FFolderTreeItem(ParentPath))
671   Записывает в ParentPtr->WorldModel значение WorldModel
675 Если ( !ParentPtr.IsValid() && WorldModel.IsValid() )
677   Объявляет — FLevelModelList& RootLevels = WorldModel.Pin()->GetRootLevelList();
679   Если (RootLevels.Num() > 0)
682     Записывает в ParentPtr значение MakeShareable((new FLevelModelTreeItem(RootLevels[0].ToSharedRef())))
683     Записывает в ParentPtr->WorldModel значение WorldModel
687 Возвращает ParentPtr
```

<a id="sym-1149421"></a>

## WorldHierarchy::FFolderTreeItem::GetParentID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 690 · function

```
FWorldTreeItemID WorldHierarchy::FFolderTreeItem::GetParentID() const
```

AST · строки 690–715

```
692 Объявляет — FWorldTreeItemID ParentID;
694 Если (Parent.IsValid())
696   Записывает в ParentID значение Parent->GetID()
698 Иначе
698   Если (!GetParentPath(Path).IsNone())
700     Записывает в ParentID значение GetParentPath(Path)
702   Иначе
702     Если (WorldModel.IsValid())
704       Объявляет — FLevelModelList& RootLevels = WorldModel.Pin()->GetRootLevelList();
706       Если (RootLevels.Num() > 0)
709         Объявляет — TSharedPtr<FLevelModel> Root = RootLevels[0];
710         Записывает в ParentID значение FWorldTreeItemID(Root->GetLevelObject(), *Root->GetDisplayName())
714 Возвращает ParentID
```

<a id="sym-1149422"></a>

## WorldHierarchy::FFolderTreeItem::GetAncestorPaths

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 717 · function

```
TSet<FName> WorldHierarchy::FFolderTreeItem::GetAncestorPaths() const
```

AST · строки 717–730

```
719 Объявляет — TSet<FName> Ancestors;
721 Объявляет — FName CurrentPath = GetParentPath(GetFullPath());
723 Цикл с условием — while (!CurrentPath.IsNone())
725   Вызывает Ancestors.Add(CurrentPath)
726   Записывает в CurrentPath значение GetParentPath(CurrentPath)
729 Возвращает Ancestors
```

<a id="sym-1149423"></a>

## WorldHierarchy::FFolderTreeItem::GetDisplayString

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 732 · function

```
FString WorldHierarchy::FFolderTreeItem::GetDisplayString() const
```

Возвращает результат LeafName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает LeafName.ToString()
```

<a id="sym-1149424"></a>

## WorldHierarchy::FFolderTreeItem::GetToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 737 · function

```
FText WorldHierarchy::FFolderTreeItem::GetToolTipText() const
```

Возвращает результат FText::FromName с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает FText::FromName(Path)
```

<a id="sym-1149425"></a>

## WorldHierarchy::FFolderTreeItem::GetLockToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 742 · function

```
FText WorldHierarchy::FFolderTreeItem::GetLockToolTipText() const
```

AST · строки 742–756

```
744 Объявляет — FText LockToolTip;
746 Если (IsLocked())
748   Записывает в LockToolTip значение LOCTEXT("FolderUnlockAllLevels_ToolTip", "Unlock All Levels")
750 Иначе
752   Записывает в LockToolTip значение LOCTEXT("FolderLockAllLevels_ToolTip", "Lock All Levels")
755 Возвращает LockToolTip
```

<a id="sym-1149426"></a>

## WorldHierarchy::FFolderTreeItem::GetEditorVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 758 · function

```
FText WorldHierarchy::FFolderTreeItem::GetEditorVisibilityToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FolderEditorVisibilityButtonToolTip", "Toggle Editor Visibility for All Levels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает LOCTEXT("FolderEditorVisibilityButtonToolTip", "Toggle Editor Visibility for All Levels")
```

<a id="sym-1149427"></a>

## WorldHierarchy::FFolderTreeItem::GetGameVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 763 · function

```
FText WorldHierarchy::FFolderTreeItem::GetGameVisibilityToolTipText() const
```

AST · строки 763–771

```
765 Если (IsInPie())
767   Возвращает LOCTEXT("FolderModel.GameVisibilityButtonToolTip.Pie", "Game visibility cannot be toggled during PIE.")
770 Возвращает LOCTEXT("FolderModel.FolderGameVisibilityButtonToolTip", "Toggle Game Visibility for All Levels")
```

<a id="sym-1149428"></a>

## WorldHierarchy::FFolderTreeItem::GetSaveToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 773 · function

```
FText WorldHierarchy::FFolderTreeItem::GetSaveToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FolderSaveButtonToolTip", "Save All Levels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает LOCTEXT("FolderSaveButtonToolTip", "Save All Levels")
```

<a id="sym-1149429"></a>

## WorldHierarchy::FFolderTreeItem::SetNewPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 778 · function

```
void WorldHierarchy::FFolderTreeItem::SetNewPath(FName NewPath)
```

AST · строки 778–782

```
780 Записывает в Path значение NewPath
781 Записывает в LeafName значение GetPathLeafName(NewPath)
```

<a id="sym-1149430"></a>

## WorldHierarchy::FFolderTreeItem::SetParentPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 784 · function

```
void WorldHierarchy::FFolderTreeItem::SetParentPath(const FName & InParentPath)
```

AST · строки 784–787

```
786 Записывает в Path значение FName(*(InParentPath.ToString() + LeafName.ToString()))
```

<a id="sym-1149431"></a>

## WorldHierarchy::FFolderTreeItem::CanSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 789 · function

```
bool WorldHierarchy::FFolderTreeItem::CanSave() const
```

Возвращает результат IsAnyChildLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает IsAnyChildLoaded()
```

<a id="sym-1149432"></a>

## WorldHierarchy::FFolderTreeItem::HasLockControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 794 · function

```
bool WorldHierarchy::FFolderTreeItem::HasLockControls() const
```

AST · строки 794–798

```
797 Возвращает GetLevelModels().Num() == 0 || IsAnyChildLoaded()
```

<a id="sym-1149433"></a>

## WorldHierarchy::FFolderTreeItem::HasEditorVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 800 · function

```
bool WorldHierarchy::FFolderTreeItem::HasEditorVisibilityControls() const
```

AST · строки 800–804

```
803 Возвращает GetLevelModels().Num() == 0 || IsAnyChildLoaded()
```

<a id="sym-1149434"></a>

## WorldHierarchy::FFolderTreeItem::HasGameVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 806 · function

```
bool WorldHierarchy::FFolderTreeItem::HasGameVisibilityControls() const
```

AST · строки 806–810

```
808 Возвращает HasEditorVisibilityControls() && !IsInPie()
```

<a id="sym-1149435"></a>

## WorldHierarchy::FFolderTreeItem::HasValidPackage

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 812 · function

```
bool WorldHierarchy::FFolderTreeItem::HasValidPackage() const
```

AST · строки 812–827

```
815 Объявляет — bool bAllValid = true;
816 Перебор — for (const auto& Child : Children)
818   Записывает в bAllValid значение Child->HasValidPackage()
820   Если (!bAllValid)
822     Выходит из ближайшего цикла или switch — break;
826 Возвращает bAllValid
```

<a id="sym-1149436"></a>

## WorldHierarchy::FFolderTreeItem::IsDirty

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 829 · function

```
bool WorldHierarchy::FFolderTreeItem::IsDirty() const
```

AST · строки 829–837

```
831 Объявляет — FLevelModelList LevelModels = GetLevelModels();
833 Возвращает LevelModels.ContainsByPredicate([](const TSharedPtr<FLevelModel>& LevelModel) -> bool { return LevelModel.IsValid() && LevelModel->IsDirty(); })
```

<a id="sym-1149437"></a>

## WorldHierarchy::FFolderTreeItem::IsDirty::__anond661274d0102

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 834 · function

```
bool WorldHierarchy::FFolderTreeItem::IsDirty::__anond661274d0102(const TSharedPtr<FLevelModel>& LevelModel)
```

Лямбда AST · строки 834–836

```
833 Захват лямбды — []
835 Возвращает LevelModel.IsValid() && LevelModel->IsDirty()
```

<a id="sym-1149438"></a>

## WorldHierarchy::FFolderTreeItem::IsAnyChildLoaded

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 839 · function

```
bool WorldHierarchy::FFolderTreeItem::IsAnyChildLoaded() const
```

AST · строки 839–847

```
841 Объявляет — FLevelModelList LevelModels = GetLevelModels();
843 Возвращает LevelModels.ContainsByPredicate([](const TSharedPtr<FLevelModel>& LevelModel) -> bool { return LevelModel.IsValid() && LevelModel->IsLoaded(); })
```

<a id="sym-1149439"></a>

## WorldHierarchy::FFolderTreeItem::IsAnyChildLoaded::__anond661274d0202

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 844 · function

```
bool WorldHierarchy::FFolderTreeItem::IsAnyChildLoaded::__anond661274d0202(const TSharedPtr<FLevelModel>& LevelModel)
```

Лямбда AST · строки 844–846

```
843 Захват лямбды — []
845 Возвращает LevelModel.IsValid() && LevelModel->IsLoaded()
```

<a id="sym-1149440"></a>

## WorldHierarchy::FFolderTreeItem::SetSelectionToFolderChildren

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 849 · function

```
FLevelModelList WorldHierarchy::FFolderTreeItem::SetSelectionToFolderChildren()
```

AST · строки 849–864

```
852 Объявляет — FLevelModelList LevelsToChange;
853 Перебор — for (auto& Child : Children)
855   Вызывает Child->PopulateLevelModelList(LevelsToChange)
857 Если (GetLevelSelectionFlag())
859   Объявляет — FLevelModelList CurrentLevels = WorldModel.Pin()->GetSelectedLevels();
860   Вызывает LevelsToChange.Append(CurrentLevels)
862 Вызывает WorldModel.Pin()->SetSelectedLevels(LevelsToChange)
863 Возвращает LevelsToChange
```

<a id="sym-1149441"></a>

## WorldHierarchy::FFolderTreeItem::IsVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 866 · function

```
bool WorldHierarchy::FFolderTreeItem::IsVisibleInEditor() const
```

AST · строки 866–877

```
868 Перебор — for (FWorldTreeItemPtr Child : Children)
870   Если (Child->IsVisibleInEditor())
872     Возвращает true
876 Возвращает false
```

<a id="sym-1149442"></a>

## WorldHierarchy::FFolderTreeItem::IsVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 879 · function

```
bool WorldHierarchy::FFolderTreeItem::IsVisibleInGame() const
```

AST · строки 879–889

```
881 Перебор — for (FWorldTreeItemPtr Child : Children)
883   Если (Child->IsVisibleInGame())
885     Возвращает true
888 Возвращает false
```

<a id="sym-1149443"></a>

## WorldHierarchy::FFolderTreeItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 891 · function

```
void WorldHierarchy::FFolderTreeItem::OnToggleEditorVisibility()
```

AST · строки 891–894

```
893 Вызывает SetVisibleInEditor(!IsVisibleInEditor())
```

<a id="sym-1149444"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInEditorOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 896 · function

```
void WorldHierarchy::FFolderTreeItem::OnShowInEditorOnlySelected()
```

AST · строки 896–900

```
898 Вызывает SetSelectionToFolderChildren()
899 Вызывает WorldModel.Pin()->ShowInEditorOnlySelectedLevels()
```

<a id="sym-1149445"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInEditorAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 902 · function

```
void WorldHierarchy::FFolderTreeItem::OnShowInEditorAllButSelected()
```

AST · строки 902–906

```
904 Вызывает SetSelectionToFolderChildren()
905 Вызывает WorldModel.Pin()->ShowInEditorAllButSelectedLevels()
```

<a id="sym-1149446"></a>

## WorldHierarchy::FFolderTreeItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 908 · function

```
void WorldHierarchy::FFolderTreeItem::OnToggleGameVisibility()
```

AST · строки 908–911

```
910 Вызывает SetVisibleInGame(!IsVisibleInGame())
```

<a id="sym-1149447"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInGameOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 913 · function

```
void WorldHierarchy::FFolderTreeItem::OnShowInGameOnlySelected()
```

AST · строки 913–917

```
915 Вызывает SetSelectionToFolderChildren()
916 Вызывает WorldModel.Pin()->ShowInGameOnlySelectedLevels()
```

<a id="sym-1149448"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInGameAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 919 · function

```
void WorldHierarchy::FFolderTreeItem::OnShowInGameAllButSelected()
```

AST · строки 919–923

```
921 Вызывает SetSelectionToFolderChildren()
922 Вызывает WorldModel.Pin()->ShowInGameAllButSelectedLevels()
```

<a id="sym-1149449"></a>

## WorldHierarchy::FFolderTreeItem::PopulateLevelModelList

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 925 · function

```
void WorldHierarchy::FFolderTreeItem::PopulateLevelModelList(FLevelModelList & InModelList)
```

AST · строки 925–931

```
927 Перебор — for (auto& Child : Children)
929   Вызывает Child->PopulateLevelModelList(InModelList)
```

<a id="sym-1149450"></a>

## WorldHierarchy::FFolderTreeItem::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 933 · function

```
void WorldHierarchy::FFolderTreeItem::SetVisibleInEditor(bool bVisible)
```

AST · строки 933–939

```
935 Перебор — for (auto& Child : Children)
937   Вызывает Child->SetVisibleInEditor(bVisible)
```

<a id="sym-1149451"></a>

## WorldHierarchy::FFolderTreeItem::SetVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 941 · function

```
void WorldHierarchy::FFolderTreeItem::SetVisibleInGame(bool bVisible)
```

AST · строки 941–947

```
943 Перебор — for (auto& Child : Children)
945   Вызывает Child->SetVisibleInGame(bVisible)
```

<a id="sym-1149452"></a>

## WorldHierarchy::FFolderTreeItem::IsLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 949 · function

```
bool WorldHierarchy::FFolderTreeItem::IsLocked() const
```

AST · строки 949–960

```
951 Перебор — for (FWorldTreeItemPtr Child : Children)
953   Если (Child->IsLocked())
955     Возвращает true
959 Возвращает false
```

<a id="sym-1149453"></a>

## WorldHierarchy::FFolderTreeItem::OnToggleLock

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 962 · function

```
void WorldHierarchy::FFolderTreeItem::OnToggleLock()
```

AST · строки 962–965

```
964 Вызывает SetLocked(!IsLocked())
```

<a id="sym-1149454"></a>

## WorldHierarchy::FFolderTreeItem::OnLockOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 967 · function

```
void WorldHierarchy::FFolderTreeItem::OnLockOnlySelected()
```

AST · строки 967–971

```
969 Вызывает SetSelectionToFolderChildren()
970 Вызывает WorldModel.Pin()->LockOnlySelectedLevels()
```

<a id="sym-1149455"></a>

## WorldHierarchy::FFolderTreeItem::OnLockAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 973 · function

```
void WorldHierarchy::FFolderTreeItem::OnLockAllButSelected()
```

AST · строки 973–977

```
975 Вызывает SetSelectionToFolderChildren()
976 Вызывает WorldModel.Pin()->LockAllButSelectedLevels()
```

<a id="sym-1149456"></a>

## WorldHierarchy::FFolderTreeItem::SetLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 979 · function

```
void WorldHierarchy::FFolderTreeItem::SetLocked(bool bLocked)
```

AST · строки 979–985

```
981 Перебор — for (auto& Child : Children)
983   Вызывает Child->SetLocked(bLocked)
```

<a id="sym-1149457"></a>

## WorldHierarchy::FFolderTreeItem::OnSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 987 · function

```
void WorldHierarchy::FFolderTreeItem::OnSave()
```

AST · строки 987–990

```
989 Вызывает WorldModel.Pin()->SaveLevels(GetLevelModels())
```

<a id="sym-1149458"></a>

## WorldHierarchy::FFolderTreeItem::GetHierarchyItemBrush

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 992 · function

```
const FSlateBrush * WorldHierarchy::FFolderTreeItem::GetHierarchyItemBrush() const
```

AST · строки 992–1000

```
994 Если (Children.Num() > 0 && Flags.bExpanded)
996   Возвращает FAppStyle::Get().GetBrush("Icons.FolderOpen")
999 Возвращает FAppStyle::Get().GetBrush("Icons.FolderClosed")
```

<a id="sym-1149459"></a>

## WorldHierarchy::FFolderTreeItem::GenerateContextMenu

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 1002 · function

```
void WorldHierarchy::FFolderTreeItem::GenerateContextMenu(UToolMenu * Menu,const SWorldHierarchyImpl & Hierarchy)
```

AST · строки 1002–1019

```
1005 Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.NewFolderIcon");
1007 Объявляет — TSharedPtr<FLevelModel> RootLevel = GetRootItem();
1008 Объявляет — TArray<FWorldTreeItemPtr> Folders;
1009 Вызывает Folders.Add(AsShared())
1011 Объявляет — auto NewFolderAction = FExecuteAction::CreateSP(const_cast<SWorldHierarchyImpl*>(&Hierarchy), &SWorldHierarchyImpl::CreateFolder, RootLevel, Path, /*bMoveSelected*/ false);
1012 Объявляет — auto RenameFolderAction = FExecuteAction::CreateSP(const_cast<SWorldHierarchyImpl*>(&Hierarchy), &SWorldHierarchyImpl::InitiateRename, AsShared());
1013 Объявляет — auto DeleteFolderAction = FExecuteAction::CreateSP(const_cast<SWorldHierarchyImpl*>(&Hierarchy), &SWorldHierarchyImpl::DeleteFolders, Folders, /*bTransactional*/ true);
1015 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
1016 Вызывает Section.AddMenuEntry("CreateSubFolder", LOCTEXT("CreateSubFolder", "Create Subfolder"), FText(), NewFolderIcon, FUIAction(NewFolderAction))
1017 Вызывает Section.AddMenuEntry("RenameFolder", LOCTEXT("RenameFolder", "Rename"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Rename"), FUIAction(RenameFolderAction))
1018 Вызывает Section.AddMenuEntry("DeleteFolder", LOCTEXT("DeleteFolder", "Delete"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Delete"), FUIAction(DeleteFolderAction))
```

<a id="sym-1149460"></a>

## WorldHierarchy::FFolderTreeItem::ValidateDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 1021 · function

```
FValidationInfo WorldHierarchy::FFolderTreeItem::ValidateDrop(const FDragDropEvent & DragEvent) const
```

AST · строки 1021–1086

```
1023 Объявляет — FValidationInfo ValidationInfo;
1025 Объявляет — TSharedPtr<FWorldBrowserDragDropOp> HierarchyOp = DragEvent.GetOperationAs<FWorldBrowserDragDropOp>();
1027 Если (HierarchyOp.IsValid())
1029   Объявляет — TSet<FName> Ancestors = GetAncestorPaths();
1031   Перебор — for (FWorldTreeItemPtr Item : HierarchyOp->GetDraggedItems())
1033     Если (FFolderTreeItem* Folder = Item->GetAsFolderTreeItem())
1035       Если (Path == Folder->GetFullPath())
1037         Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_CannotAttachToSelf", "Selection cannot be attached to itself")
1038         Записывает в ValidationInfo.bValid значение false
1040       Иначе
1040         Если (Children.Contains(Item))
1042           Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_AlreadyInFolder", "Selection is already in folder")
1043           Записывает в ValidationInfo.bValid значение false
1045         Иначе
1045           Если (Ancestors.Contains(Folder->GetFullPath()))
1047             Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_CannotBeChildOfSelf", "Selection cannot become a child of itself")
1048             Записывает в ValidationInfo.bValid значение false
1051     Иначе
1051       Если (FLevelModelTreeItem* ModelItem = Item->GetAsLevelModelTreeItem())
1053         Перебор — for (TSharedPtr<FLevelModel> Model : ModelItem->GetModel())
1055           Если (Model->GetFolderPath() == Path)
1057             Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_AlreadyInFolder", "Selection is already in folder")
1058             Записывает в ValidationInfo.bValid значение false
1060           Иначе
1060             Если (!Model->HasFolderSupport())
1062               Записывает в ValidationInfo.ValidationText значение LOCTEXT("DropInvalid_NoFolderSupport", "Selected levels cannot be added to folders")
1063               Записывает в ValidationInfo.bValid значение false
1068     Если (!ValidationInfo.bValid)
1070       Выходит из ближайшего цикла или switch — break;
1074 Иначе
1076   Объявляет — TArray<FAssetData> Worlds;
1077   Записывает в ValidationInfo.bValid значение GetWorldAssetsFromDrag(DragEvent.GetOperation(), Worlds)
1080 Если (ValidationInfo.bValid && ValidationInfo.ValidationText.IsEmpty())
1082   Записывает в ValidationInfo.ValidationText значение FText::Format(LOCTEXT("DropValid_MoveToFolder", "Move selection to {0}"), FText::FromName(LeafName))
1085 Возвращает ValidationInfo
```

<a id="sym-1149461"></a>

## WorldHierarchy::FFolderTreeItem::OnDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.cpp, строка 1088 · function

```
void WorldHierarchy::FFolderTreeItem::OnDrop(const FDragDropEvent & DragEvent,TSharedRef<SWorldHierarchyImpl> Hierarchy)
```

AST · строки 1088–1104

```
1090 Объявляет — TSharedPtr<FWorldBrowserDragDropOp> HierarchyOp = DragEvent.GetOperationAs<FWorldBrowserDragDropOp>();
1092 Если (HierarchyOp.IsValid())
1094   Вызывает Hierarchy->MoveDroppedItems(HierarchyOp->GetDraggedItems(), Path)
1096 Иначе
1098   Объявляет — TArray<FAssetData> Worlds;
1099   Если (GetWorldAssetsFromDrag(DragEvent.GetOperation(), Worlds))
1101     Вызывает Hierarchy->AddDroppedLevelsToFolder(Worlds, Path)
```

<a id="sym-1149462"></a>

## WorldHierarchy::IsInPie

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 13 · prototype

```
bool WorldHierarchy::IsInPie()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149356)

Комментарий исходника

```
@return Whether currently playing in editor.
```

<a id="sym-1149463"></a>

## WorldHierarchy::FLevelModelTreeItem::FLevelModelTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 20 · prototype

```
WorldHierarchy::FLevelModelTreeItem::FLevelModelTreeItem(TSharedRef<FLevelModel> InLevelModel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149357)

<a id="sym-1149464"></a>

## WorldHierarchy::FLevelModelTreeItem::GetID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 22 · prototype

```
FWorldTreeItemID WorldHierarchy::FLevelModelTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149359)

<a id="sym-1149465"></a>

## WorldHierarchy::FLevelModelTreeItem::CreateParent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 24 · prototype

```
FWorldTreeItemPtr WorldHierarchy::FLevelModelTreeItem::CreateParent() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149360)

<a id="sym-1149466"></a>

## WorldHierarchy::FLevelModelTreeItem::GetModel

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 26 · prototype

```
FLevelModelList WorldHierarchy::FLevelModelTreeItem::GetModel() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149358)

<a id="sym-1149467"></a>

## WorldHierarchy::FLevelModelTreeItem::GetDisplayString

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 28 · prototype

```
FString WorldHierarchy::FLevelModelTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149361)

<a id="sym-1149468"></a>

## WorldHierarchy::FLevelModelTreeItem::GetToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 30 · prototype

```
FText WorldHierarchy::FLevelModelTreeItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149362)

<a id="sym-1149469"></a>

## WorldHierarchy::FLevelModelTreeItem::GetLockToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 31 · prototype

```
FText WorldHierarchy::FLevelModelTreeItem::GetLockToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149363)

<a id="sym-1149470"></a>

## WorldHierarchy::FLevelModelTreeItem::GetEditorVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 32 · prototype

```
FText WorldHierarchy::FLevelModelTreeItem::GetEditorVisibilityToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149364)

<a id="sym-1149471"></a>

## WorldHierarchy::FLevelModelTreeItem::GetGameVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 33 · prototype

```
FText WorldHierarchy::FLevelModelTreeItem::GetGameVisibilityToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149365)

<a id="sym-1149472"></a>

## WorldHierarchy::FLevelModelTreeItem::GetSaveToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 34 · prototype

```
FText WorldHierarchy::FLevelModelTreeItem::GetSaveToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149366)

<a id="sym-1149473"></a>

## WorldHierarchy::FLevelModelTreeItem::GetPackageFileName

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 35 · prototype

```
FString WorldHierarchy::FLevelModelTreeItem::GetPackageFileName() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149367)

<a id="sym-1149474"></a>

## WorldHierarchy::FLevelModelTreeItem::GetParentID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 37 · prototype

```
FWorldTreeItemID WorldHierarchy::FLevelModelTreeItem::GetParentID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149368)

<a id="sym-1149475"></a>

## WorldHierarchy::FLevelModelTreeItem::CanHaveChildren

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 39 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::CanHaveChildren() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149369)

<a id="sym-1149476"></a>

## WorldHierarchy::FLevelModelTreeItem::SetExpansion

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 41 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetExpansion(bool bExpanded)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149371)

<a id="sym-1149477"></a>

## WorldHierarchy::FLevelModelTreeItem::HasModel

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 43 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasModel(TSharedPtr<FLevelModel> InLevelModel) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149372)

<a id="sym-1149478"></a>

## WorldHierarchy::FLevelModelTreeItem::GetAncestorPaths

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 45 · prototype

```
TSet<FName> WorldHierarchy::FLevelModelTreeItem::GetAncestorPaths() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149373)

<a id="sym-1149479"></a>

## WorldHierarchy::FLevelModelTreeItem::SetParentPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 47 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetParentPath(const FName & InParentPath)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149370)

<a id="sym-1149480"></a>

## WorldHierarchy::FLevelModelTreeItem::GetSortPriority

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 49 · function

```
int32 WorldHierarchy::FLevelModelTreeItem::GetSortPriority() const
```

AST · строки 49–49

```
49 Возвращает LevelModelSortPriority
```

<a id="sym-1149481"></a>

## WorldHierarchy::FLevelModelTreeItem::IsVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 51 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsVisibleInEditor() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149388)

<a id="sym-1149482"></a>

## WorldHierarchy::FLevelModelTreeItem::IsVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 52 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsVisibleInGame() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149389)

<a id="sym-1149483"></a>

## WorldHierarchy::FLevelModelTreeItem::IsLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 53 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsLocked() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149403)

<a id="sym-1149484"></a>

## WorldHierarchy::FLevelModelTreeItem::IsTransient

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 54 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsTransient() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149405)

<a id="sym-1149485"></a>

## WorldHierarchy::FLevelModelTreeItem::IsReadOnly

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 55 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149404)

<a id="sym-1149486"></a>

## WorldHierarchy::FLevelModelTreeItem::CanSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 58 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::CanSave() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149374)

<a id="sym-1149487"></a>

## WorldHierarchy::FLevelModelTreeItem::HasLightingControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 59 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasLightingControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149375)

<a id="sym-1149488"></a>

## WorldHierarchy::FLevelModelTreeItem::HasLockControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 60 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasLockControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149376)

<a id="sym-1149489"></a>

## WorldHierarchy::FLevelModelTreeItem::HasEditorVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 61 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasEditorVisibilityControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149377)

<a id="sym-1149490"></a>

## WorldHierarchy::FLevelModelTreeItem::HasGameVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 62 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasGameVisibilityControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149378)

<a id="sym-1149491"></a>

## WorldHierarchy::FLevelModelTreeItem::HasColorButtonControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 63 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasColorButtonControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149379)

<a id="sym-1149492"></a>

## WorldHierarchy::FLevelModelTreeItem::HasKismet

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 64 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasKismet() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149380)

<a id="sym-1149493"></a>

## WorldHierarchy::FLevelModelTreeItem::IsCurrent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 66 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsCurrent() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149381)

<a id="sym-1149494"></a>

## WorldHierarchy::FLevelModelTreeItem::CanBeCurrent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 67 · function

```
bool WorldHierarchy::FLevelModelTreeItem::CanBeCurrent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1149495"></a>

## WorldHierarchy::FLevelModelTreeItem::MakeCurrent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 68 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::MakeCurrent()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149382)

<a id="sym-1149496"></a>

## WorldHierarchy::FLevelModelTreeItem::HasValidPackage

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 69 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::HasValidPackage() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149383)

<a id="sym-1149497"></a>

## WorldHierarchy::FLevelModelTreeItem::IsDirty

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 70 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsDirty() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149384)

<a id="sym-1149498"></a>

## WorldHierarchy::FLevelModelTreeItem::IsLoaded

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 71 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsLoaded() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149385)

<a id="sym-1149499"></a>

## WorldHierarchy::FLevelModelTreeItem::GetDrawColor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 73 · prototype

```
FLinearColor WorldHierarchy::FLevelModelTreeItem::GetDrawColor() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149386)

<a id="sym-1149500"></a>

## WorldHierarchy::FLevelModelTreeItem::SetDrawColor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 74 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetDrawColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149387)

<a id="sym-1149501"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 76 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleEditorVisibility()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149390)

<a id="sym-1149502"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInEditorOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 77 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInEditorOnlySelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149391)

<a id="sym-1149503"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInEditorAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 78 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInEditorAllButSelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149392)

<a id="sym-1149504"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 79 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleGameVisibility()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149393)

<a id="sym-1149505"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInGameOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 80 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInGameOnlySelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149394)

<a id="sym-1149506"></a>

## WorldHierarchy::FLevelModelTreeItem::OnShowInGameAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 81 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnShowInGameAllButSelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149395)

<a id="sym-1149507"></a>

## WorldHierarchy::FLevelModelTreeItem::PopulateLevelModelList

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 82 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::PopulateLevelModelList(FLevelModelList & InModelList)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149396)

<a id="sym-1149508"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleLightingScenario

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 83 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleLightingScenario()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149399)

<a id="sym-1149509"></a>

## WorldHierarchy::FLevelModelTreeItem::OnToggleLock

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 84 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnToggleLock()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149400)

<a id="sym-1149510"></a>

## WorldHierarchy::FLevelModelTreeItem::OnLockOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 85 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnLockOnlySelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149401)

<a id="sym-1149511"></a>

## WorldHierarchy::FLevelModelTreeItem::OnLockAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 86 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnLockAllButSelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149402)

<a id="sym-1149512"></a>

## WorldHierarchy::FLevelModelTreeItem::OnSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 87 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnSave()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149407)

<a id="sym-1149513"></a>

## WorldHierarchy::FLevelModelTreeItem::OnOpenKismet

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 88 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnOpenKismet()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149408)

<a id="sym-1149514"></a>

## WorldHierarchy::FLevelModelTreeItem::GetLevelSelectionFlag

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 90 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::GetLevelSelectionFlag() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149409)

<a id="sym-1149515"></a>

## WorldHierarchy::FLevelModelTreeItem::IsLightingScenario

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 91 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsLightingScenario() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149410)

<a id="sym-1149516"></a>

## WorldHierarchy::FLevelModelTreeItem::GetHierarchyItemBrush

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 92 · prototype

```
const FSlateBrush * WorldHierarchy::FLevelModelTreeItem::GetHierarchyItemBrush() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149411)

<a id="sym-1149517"></a>

## WorldHierarchy::FLevelModelTreeItem::CanChangeParents

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 94 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::CanChangeParents() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149412)

<a id="sym-1149518"></a>

## WorldHierarchy::FLevelModelTreeItem::GenerateContextMenu

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 95 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::GenerateContextMenu(UToolMenu * Menu,const SWorldHierarchyImpl & Hierarchy)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149413)

<a id="sym-1149519"></a>

## WorldHierarchy::FLevelModelTreeItem::GetAsLevelModelTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 98 · function

```
FLevelModelTreeItem * WorldHierarchy::FLevelModelTreeItem::GetAsLevelModelTreeItem() const
```

AST · строки 98–98

```
98 Возвращает const_cast<FLevelModelTreeItem*>(this)
```

<a id="sym-1149520"></a>

## WorldHierarchy::FLevelModelTreeItem::GetAsFolderTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 99 · function

```
FFolderTreeItem * WorldHierarchy::FLevelModelTreeItem::GetAsFolderTreeItem() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–99

```
99 Возвращает nullptr
```

<a id="sym-1149521"></a>

## WorldHierarchy::FLevelModelTreeItem::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 101 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetVisibleInEditor(bool bVisible)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149397)

<a id="sym-1149522"></a>

## WorldHierarchy::FLevelModelTreeItem::SetVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 102 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetVisibleInGame(bool bVisible)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149398)

<a id="sym-1149523"></a>

## WorldHierarchy::FLevelModelTreeItem::SetLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 103 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetLocked(bool bLocked)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149406)

<a id="sym-1149524"></a>

## WorldHierarchy::FLevelModelTreeItem::ValidateDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 107 · prototype

```
FValidationInfo WorldHierarchy::FLevelModelTreeItem::ValidateDrop(const FDragDropEvent & DragEvent) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149414)

Комментарий исходника

```
~ IDropTarget
```

<a id="sym-1149525"></a>

## WorldHierarchy::FLevelModelTreeItem::OnDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 108 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::OnDrop(const FDragDropEvent & DragEvent,TSharedRef<SWorldHierarchyImpl> Hierarchy)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149415)

<a id="sym-1149526"></a>

## WorldHierarchy::FLevelModelTreeItem::SetSelectedLevelsToPopulatedList

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 118 · prototype

```
void WorldHierarchy::FLevelModelTreeItem::SetSelectedLevelsToPopulatedList()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149416)

<a id="sym-1149527"></a>

## WorldHierarchy::FLevelModelTreeItem::IsPersistentLevel

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 120 · prototype

```
bool WorldHierarchy::FLevelModelTreeItem::IsPersistentLevel() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149417)

<a id="sym-1149528"></a>

## WorldHierarchy::FFolderTreeItem::FFolderTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 129 · prototype

```
WorldHierarchy::FFolderTreeItem::FFolderTreeItem(FName InPath)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149418)

<a id="sym-1149529"></a>

## WorldHierarchy::FFolderTreeItem::GetID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 133 · prototype

```
FWorldTreeItemID WorldHierarchy::FFolderTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149419)

<a id="sym-1149530"></a>

## WorldHierarchy::FFolderTreeItem::CreateParent

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 135 · prototype

```
FWorldTreeItemPtr WorldHierarchy::FFolderTreeItem::CreateParent() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149420)

<a id="sym-1149531"></a>

## WorldHierarchy::FFolderTreeItem::GetDisplayString

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 137 · prototype

```
FString WorldHierarchy::FFolderTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149423)

<a id="sym-1149532"></a>

## WorldHierarchy::FFolderTreeItem::GetToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 139 · prototype

```
FText WorldHierarchy::FFolderTreeItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149424)

<a id="sym-1149533"></a>

## WorldHierarchy::FFolderTreeItem::GetLockToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 140 · prototype

```
FText WorldHierarchy::FFolderTreeItem::GetLockToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149425)

<a id="sym-1149534"></a>

## WorldHierarchy::FFolderTreeItem::GetEditorVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 141 · prototype

```
FText WorldHierarchy::FFolderTreeItem::GetEditorVisibilityToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149426)

<a id="sym-1149535"></a>

## WorldHierarchy::FFolderTreeItem::GetGameVisibilityToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 142 · prototype

```
FText WorldHierarchy::FFolderTreeItem::GetGameVisibilityToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149427)

<a id="sym-1149536"></a>

## WorldHierarchy::FFolderTreeItem::GetSaveToolTipText

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 143 · prototype

```
FText WorldHierarchy::FFolderTreeItem::GetSaveToolTipText() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149428)

<a id="sym-1149537"></a>

## WorldHierarchy::FFolderTreeItem::GetParentID

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 145 · prototype

```
FWorldTreeItemID WorldHierarchy::FFolderTreeItem::GetParentID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149421)

<a id="sym-1149538"></a>

## WorldHierarchy::FFolderTreeItem::SetParentPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 147 · prototype

```
void WorldHierarchy::FFolderTreeItem::SetParentPath(const FName & InParentPath)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149430)

<a id="sym-1149539"></a>

## WorldHierarchy::FFolderTreeItem::GetAncestorPaths

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 149 · prototype

```
TSet<FName> WorldHierarchy::FFolderTreeItem::GetAncestorPaths() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149422)

<a id="sym-1149540"></a>

## WorldHierarchy::FFolderTreeItem::CanHaveChildren

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 151 · function

```
bool WorldHierarchy::FFolderTreeItem::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-1149541"></a>

## WorldHierarchy::FFolderTreeItem::GetSortPriority

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 153 · function

```
int32 WorldHierarchy::FFolderTreeItem::GetSortPriority() const
```

AST · строки 153–153

```
153 Возвращает FolderSortPriority
```

<a id="sym-1149542"></a>

## WorldHierarchy::FFolderTreeItem::IsVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 155 · prototype

```
bool WorldHierarchy::FFolderTreeItem::IsVisibleInEditor() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149441)

<a id="sym-1149543"></a>

## WorldHierarchy::FFolderTreeItem::IsVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 156 · prototype

```
bool WorldHierarchy::FFolderTreeItem::IsVisibleInGame() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149442)

<a id="sym-1149544"></a>

## WorldHierarchy::FFolderTreeItem::IsLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 157 · prototype

```
bool WorldHierarchy::FFolderTreeItem::IsLocked() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149452)

<a id="sym-1149545"></a>

## WorldHierarchy::FFolderTreeItem::CanSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 159 · prototype

```
bool WorldHierarchy::FFolderTreeItem::CanSave() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149431)

<a id="sym-1149546"></a>

## WorldHierarchy::FFolderTreeItem::HasLockControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 160 · prototype

```
bool WorldHierarchy::FFolderTreeItem::HasLockControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149432)

<a id="sym-1149547"></a>

## WorldHierarchy::FFolderTreeItem::HasEditorVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 161 · prototype

```
bool WorldHierarchy::FFolderTreeItem::HasEditorVisibilityControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149433)

<a id="sym-1149548"></a>

## WorldHierarchy::FFolderTreeItem::HasGameVisibilityControls

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 162 · prototype

```
bool WorldHierarchy::FFolderTreeItem::HasGameVisibilityControls() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149434)

<a id="sym-1149549"></a>

## WorldHierarchy::FFolderTreeItem::HasValidPackage

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 163 · prototype

```
bool WorldHierarchy::FFolderTreeItem::HasValidPackage() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149435)

<a id="sym-1149550"></a>

## WorldHierarchy::FFolderTreeItem::IsDirty

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 164 · prototype

```
bool WorldHierarchy::FFolderTreeItem::IsDirty() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149436)

<a id="sym-1149551"></a>

## WorldHierarchy::FFolderTreeItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 166 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnToggleEditorVisibility()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149443)

<a id="sym-1149552"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInEditorOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 167 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnShowInEditorOnlySelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149444)

<a id="sym-1149553"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInEditorAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 168 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnShowInEditorAllButSelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149445)

<a id="sym-1149554"></a>

## WorldHierarchy::FFolderTreeItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 169 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnToggleGameVisibility()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149446)

<a id="sym-1149555"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInGameOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 170 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnShowInGameOnlySelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149447)

<a id="sym-1149556"></a>

## WorldHierarchy::FFolderTreeItem::OnShowInGameAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 171 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnShowInGameAllButSelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149448)

<a id="sym-1149557"></a>

## WorldHierarchy::FFolderTreeItem::PopulateLevelModelList

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 172 · prototype

```
void WorldHierarchy::FFolderTreeItem::PopulateLevelModelList(FLevelModelList & InModelList)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149449)

<a id="sym-1149558"></a>

## WorldHierarchy::FFolderTreeItem::OnToggleLock

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 173 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnToggleLock()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149453)

<a id="sym-1149559"></a>

## WorldHierarchy::FFolderTreeItem::OnLockOnlySelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 174 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnLockOnlySelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149454)

<a id="sym-1149560"></a>

## WorldHierarchy::FFolderTreeItem::OnLockAllButSelected

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 175 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnLockAllButSelected()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149455)

<a id="sym-1149561"></a>

## WorldHierarchy::FFolderTreeItem::OnSave

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 176 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnSave()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149457)

<a id="sym-1149562"></a>

## WorldHierarchy::FFolderTreeItem::GetHierarchyItemBrush

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 177 · prototype

```
const FSlateBrush * WorldHierarchy::FFolderTreeItem::GetHierarchyItemBrush() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149458)

<a id="sym-1149563"></a>

## WorldHierarchy::FFolderTreeItem::GetHierarchyItemBrushWidth

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 178 · function

```
float WorldHierarchy::FFolderTreeItem::GetHierarchyItemBrushWidth() const
```

AST · строки 178–178

```
178 Возвращает 16.0f
```

<a id="sym-1149564"></a>

## WorldHierarchy::FFolderTreeItem::CanChangeParents

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 180 · function

```
bool WorldHierarchy::FFolderTreeItem::CanChangeParents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-1149565"></a>

## WorldHierarchy::FFolderTreeItem::GenerateContextMenu

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 181 · prototype

```
void WorldHierarchy::FFolderTreeItem::GenerateContextMenu(UToolMenu * Menu,const SWorldHierarchyImpl & Hierarchy)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149459)

<a id="sym-1149566"></a>

## WorldHierarchy::FFolderTreeItem::SetNewPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 184 · prototype

```
void WorldHierarchy::FFolderTreeItem::SetNewPath(FName NewPath)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149429)

Комментарий исходника

```
Sets the new path of the folder. This includes the leaf name. This will not rename any children in this folder
```

<a id="sym-1149567"></a>

## WorldHierarchy::FFolderTreeItem::GetAsLevelModelTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 187 · function

```
FLevelModelTreeItem * WorldHierarchy::FFolderTreeItem::GetAsLevelModelTreeItem() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 187–187

```
187 Возвращает nullptr
```

<a id="sym-1149568"></a>

## WorldHierarchy::FFolderTreeItem::GetAsFolderTreeItem

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 188 · function

```
FFolderTreeItem * WorldHierarchy::FFolderTreeItem::GetAsFolderTreeItem() const
```

AST · строки 188–188

```
188 Возвращает const_cast<FFolderTreeItem*>(this)
```

<a id="sym-1149569"></a>

## WorldHierarchy::FFolderTreeItem::GetFullPath

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 190 · function

```
FName WorldHierarchy::FFolderTreeItem::GetFullPath() const
```

AST · строки 190–190

```
190 Возвращает Path
```

<a id="sym-1149570"></a>

## WorldHierarchy::FFolderTreeItem::GetLeafName

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 191 · function

```
FName WorldHierarchy::FFolderTreeItem::GetLeafName() const
```

AST · строки 191–191

```
191 Возвращает LeafName
```

<a id="sym-1149571"></a>

## WorldHierarchy::FFolderTreeItem::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 193 · prototype

```
void WorldHierarchy::FFolderTreeItem::SetVisibleInEditor(bool bVisible)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149450)

<a id="sym-1149572"></a>

## WorldHierarchy::FFolderTreeItem::SetVisibleInGame

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 194 · prototype

```
void WorldHierarchy::FFolderTreeItem::SetVisibleInGame(bool bVisible)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149451)

<a id="sym-1149573"></a>

## WorldHierarchy::FFolderTreeItem::SetLocked

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 195 · prototype

```
void WorldHierarchy::FFolderTreeItem::SetLocked(bool bLocked)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149456)

<a id="sym-1149574"></a>

## WorldHierarchy::FFolderTreeItem::ValidateDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 199 · prototype

```
FValidationInfo WorldHierarchy::FFolderTreeItem::ValidateDrop(const FDragDropEvent & DragEvent) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149460)

Комментарий исходника

```
~ IDropTarget
```

<a id="sym-1149575"></a>

## WorldHierarchy::FFolderTreeItem::OnDrop

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 200 · prototype

```
void WorldHierarchy::FFolderTreeItem::OnDrop(const FDragDropEvent & DragEvent,TSharedRef<SWorldHierarchyImpl> Hierarchy)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149461)

<a id="sym-1149576"></a>

## WorldHierarchy::FFolderTreeItem::IsAnyChildLoaded

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 204 · prototype

```
bool WorldHierarchy::FFolderTreeItem::IsAnyChildLoaded() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149438)

<a id="sym-1149577"></a>

## WorldHierarchy::FFolderTreeItem::SetSelectionToFolderChildren

Source/Editor/WorldBrowser/Private/WorldTreeItemTypes.h, строка 206 · prototype

```
FLevelModelList WorldHierarchy::FFolderTreeItem::SetSelectionToFolderChildren()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149440)

<a id="sym-1149578"></a>

## UE::WorldHierarchy::IWorldHierarchy::GetWidget

Source/Editor/WorldBrowser/Public/IWorldHierarchy.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::WorldHierarchy::IWorldHierarchy::GetWidget()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149579"></a>

## UE::WorldHierarchy::IWorldHierarchy::IsColumnVisible

Source/Editor/WorldBrowser/Public/IWorldHierarchy.h, строка 24 · prototype

```
bool UE::WorldHierarchy::IWorldHierarchy::IsColumnVisible(FName Column) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149580"></a>

## UE::WorldHierarchy::IWorldHierarchy::SetColumnVisible

Source/Editor/WorldBrowser/Public/IWorldHierarchy.h, строка 29 · prototype

```
void UE::WorldHierarchy::IWorldHierarchy::SetColumnVisible(FName Column,bool bVisible)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149581"></a>

## UE::WorldHierarchy::IWorldHierarchy::~IWorldHierarchy

Source/Editor/WorldBrowser/Public/IWorldHierarchy.h, строка 31 · prototype

```
UE::WorldHierarchy::IWorldHierarchy::~IWorldHierarchy()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1149582"></a>

## WorldHierarchy::IDropTarget::ValidateDrop

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 25 · prototype

```
FValidationInfo WorldHierarchy::IDropTarget::ValidateDrop(const FDragDropEvent & DragEvent) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149583"></a>

## WorldHierarchy::IDropTarget::OnDrop

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 28 · prototype

```
void WorldHierarchy::IDropTarget::OnDrop(const FDragDropEvent & DragEvent,TSharedRef<SWorldHierarchyImpl> Hierarchy)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149584"></a>

## WorldHierarchy::IWorldTreeItem::FlagsType::FlagsType

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 51 · function

```
WorldHierarchy::IWorldTreeItem::FlagsType::FlagsType()
```

AST · строки 51–57

```
52 Инициализирует — : bExpanded(1) , bFilteredOut(0) , bChildrenRequiresSort(1) , bVisible(1) , bLocked(0)
57 Пустое тело функции.
```

<a id="sym-1149585"></a>

## WorldHierarchy::IWorldTreeItem::DECLARE_DELEGATE

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 64 · prototype

```
WorldHierarchy::IWorldTreeItem::DECLARE_DELEGATE(FOnRenameRequest)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1149586"></a>

## WorldHierarchy::IWorldTreeItem::IWorldTreeItem

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 72 · function

```
WorldHierarchy::IWorldTreeItem::IWorldTreeItem()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1149587"></a>

## WorldHierarchy::IWorldTreeItem::~IWorldTreeItem

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 73 · prototype

```
WorldHierarchy::IWorldTreeItem::~IWorldTreeItem()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1149588"></a>

## WorldHierarchy::IWorldTreeItem::GetParent

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 82 · function

```
FWorldTreeItemPtr WorldHierarchy::IWorldTreeItem::GetParent() const
```

AST · строки 82–85

```
84 Возвращает Parent
```

<a id="sym-1149589"></a>

## WorldHierarchy::IWorldTreeItem::GetRootItem

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 87 · function

```
TSharedPtr<FLevelModel> WorldHierarchy::IWorldTreeItem::GetRootItem() const
```

AST · строки 87–98

```
89 Объявляет — const IWorldTreeItem* Ancestor = this;
91 Цикл с условием — while (Ancestor->GetParent().IsValid())
93   Записывает в Ancestor значение Ancestor->GetParent().Get()
97 Возвращает Ancestor->GetModel()[0]
```

<a id="sym-1149590"></a>

## WorldHierarchy::IWorldTreeItem::AddChild

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 100 · function

```
void WorldHierarchy::IWorldTreeItem::AddChild(FWorldTreeItemRef Child)
```

AST · строки 100–104

```
102 Записывает в Child->Parent значение AsShared()
103 Вызывает Children.Add(MoveTemp(Child))
```

<a id="sym-1149591"></a>

## WorldHierarchy::IWorldTreeItem::RemoveChild

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 106 · function

```
void WorldHierarchy::IWorldTreeItem::RemoveChild(const FWorldTreeItemRef & Child)
```

AST · строки 106–112

```
108 Если (Children.Remove(Child))
110   Записывает в Child->Parent значение nullptr
```

<a id="sym-1149592"></a>

## WorldHierarchy::IWorldTreeItem::GetChildren

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 114 · function

```
const TArray<FWorldTreeItemPtr> & WorldHierarchy::IWorldTreeItem::GetChildren() const
```

Границы Ctags · строки 114–117

```
116 Возвращает Children
```

<a id="sym-1149593"></a>

## WorldHierarchy::IWorldTreeItem::RemoveAllChildren

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 119 · function

```
void WorldHierarchy::IWorldTreeItem::RemoveAllChildren()
```

Передаёт управление Children.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Children.Reset()
```

<a id="sym-1149594"></a>

## WorldHierarchy::IWorldTreeItem::GetLevelModels

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 125 · function

```
FLevelModelList WorldHierarchy::IWorldTreeItem::GetLevelModels() const
```

AST · строки 125–131

```
127 Объявляет — FLevelModelList Models;
128 Вызывает AppendLevelModels(Models)
130 Возвращает Models
```

<a id="sym-1149595"></a>

## WorldHierarchy::IWorldTreeItem::AppendLevelModels

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 134 · function

```
void WorldHierarchy::IWorldTreeItem::AppendLevelModels(FLevelModelList & OutLevelModels) const
```

AST · строки 134–142

```
136 Вызывает OutLevelModels.Append(GetModel())
138 Перебор — for (const FWorldTreeItemPtr& Child : Children)
140   Вызывает Child->AppendLevelModels(OutLevelModels)
```

<a id="sym-1149596"></a>

## WorldHierarchy::IWorldTreeItem::GetModel

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 145 · function

```
FLevelModelList WorldHierarchy::IWorldTreeItem::GetModel() const
```

Возвращает результат FLevelModelList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает FLevelModelList()
```

<a id="sym-1149597"></a>

## WorldHierarchy::IWorldTreeItem::GetAncestorPaths

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 148 · prototype

```
TSet<FName> WorldHierarchy::IWorldTreeItem::GetAncestorPaths() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149598"></a>

## WorldHierarchy::IWorldTreeItem::GetID

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 153 · prototype

```
FWorldTreeItemID WorldHierarchy::IWorldTreeItem::GetID() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149599"></a>

## WorldHierarchy::IWorldTreeItem::CreateParent

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 156 · prototype

```
FWorldTreeItemPtr WorldHierarchy::IWorldTreeItem::CreateParent() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149600"></a>

## WorldHierarchy::IWorldTreeItem::GetDisplayString

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 159 · prototype

```
FString WorldHierarchy::IWorldTreeItem::GetDisplayString() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149601"></a>

## WorldHierarchy::IWorldTreeItem::GetToolTipText

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 162 · prototype

```
FText WorldHierarchy::IWorldTreeItem::GetToolTipText() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149602"></a>

## WorldHierarchy::IWorldTreeItem::GetLockToolTipText

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 165 · prototype

```
FText WorldHierarchy::IWorldTreeItem::GetLockToolTipText() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149603"></a>

## WorldHierarchy::IWorldTreeItem::GetEditorVisibilityToolTipText

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 168 · prototype

```
FText WorldHierarchy::IWorldTreeItem::GetEditorVisibilityToolTipText() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149604"></a>

## WorldHierarchy::IWorldTreeItem::GetGameVisibilityToolTipText

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 171 · prototype

```
FText WorldHierarchy::IWorldTreeItem::GetGameVisibilityToolTipText() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149605"></a>

## WorldHierarchy::IWorldTreeItem::GetSaveToolTipText

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 174 · prototype

```
FText WorldHierarchy::IWorldTreeItem::GetSaveToolTipText() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149606"></a>

## WorldHierarchy::IWorldTreeItem::GetPackageFileName

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 177 · function

```
FString WorldHierarchy::IWorldTreeItem::GetPackageFileName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает FString()
```

<a id="sym-1149607"></a>

## WorldHierarchy::IWorldTreeItem::GetParentID

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 180 · prototype

```
FWorldTreeItemID WorldHierarchy::IWorldTreeItem::GetParentID() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149608"></a>

## WorldHierarchy::IWorldTreeItem::CanHaveChildren

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 183 · prototype

```
bool WorldHierarchy::IWorldTreeItem::CanHaveChildren() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149609"></a>

## WorldHierarchy::IWorldTreeItem::SetExpansion

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 186 · function

```
void WorldHierarchy::IWorldTreeItem::SetExpansion(bool bExpanded)
```

Выполняет присваивание Flags.bExpanded из bExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в Flags.bExpanded значение bExpanded
```

<a id="sym-1149610"></a>

## WorldHierarchy::IWorldTreeItem::HasModel

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 192 · function

```
bool WorldHierarchy::IWorldTreeItem::HasModel(TSharedPtr<FLevelModel> InLevelModel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-1149611"></a>

## WorldHierarchy::IWorldTreeItem::SetParentPath

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 195 · prototype

```
void WorldHierarchy::IWorldTreeItem::SetParentPath(const FName & InParentPath)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149612"></a>

## WorldHierarchy::IWorldTreeItem::GetSortPriority

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 198 · prototype

```
int32 WorldHierarchy::IWorldTreeItem::GetSortPriority() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149613"></a>

## WorldHierarchy::IWorldTreeItem::GetAsLevelModelTreeItem

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 202 · prototype

```
FLevelModelTreeItem * WorldHierarchy::IWorldTreeItem::GetAsLevelModelTreeItem() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149614"></a>

## WorldHierarchy::IWorldTreeItem::GetAsFolderTreeItem

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 203 · prototype

```
FFolderTreeItem * WorldHierarchy::IWorldTreeItem::GetAsFolderTreeItem() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149615"></a>

## WorldHierarchy::IWorldTreeItem::IsVisibleInEditor

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 207 · prototype

```
bool WorldHierarchy::IWorldTreeItem::IsVisibleInEditor() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149616"></a>

## WorldHierarchy::IWorldTreeItem::IsVisibleInGame

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 208 · prototype

```
bool WorldHierarchy::IWorldTreeItem::IsVisibleInGame() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149617"></a>

## WorldHierarchy::IWorldTreeItem::IsLocked

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 209 · prototype

```
bool WorldHierarchy::IWorldTreeItem::IsLocked() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149618"></a>

## WorldHierarchy::IWorldTreeItem::CanSave

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 212 · function

```
bool WorldHierarchy::IWorldTreeItem::CanSave() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–212

```
212 Возвращает false
```

<a id="sym-1149619"></a>

## WorldHierarchy::IWorldTreeItem::HasLightingControls

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 215 · function

```
bool WorldHierarchy::IWorldTreeItem::HasLightingControls() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–215

```
215 Возвращает false
```

<a id="sym-1149620"></a>

## WorldHierarchy::IWorldTreeItem::HasLockControls

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 218 · function

```
bool WorldHierarchy::IWorldTreeItem::HasLockControls() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–218

```
218 Возвращает true
```

<a id="sym-1149621"></a>

## WorldHierarchy::IWorldTreeItem::HasEditorVisibilityControls

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 221 · function

```
bool WorldHierarchy::IWorldTreeItem::HasEditorVisibilityControls() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-1149622"></a>

## WorldHierarchy::IWorldTreeItem::HasGameVisibilityControls

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 224 · function

```
bool WorldHierarchy::IWorldTreeItem::HasGameVisibilityControls() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–224

```
224 Возвращает true
```

<a id="sym-1149623"></a>

## WorldHierarchy::IWorldTreeItem::HasColorButtonControls

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 227 · function

```
bool WorldHierarchy::IWorldTreeItem::HasColorButtonControls() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–227

```
227 Возвращает false
```

<a id="sym-1149624"></a>

## WorldHierarchy::IWorldTreeItem::HasKismet

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 230 · function

```
bool WorldHierarchy::IWorldTreeItem::HasKismet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1149625"></a>

## WorldHierarchy::IWorldTreeItem::IsCurrent

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 233 · function

```
bool WorldHierarchy::IWorldTreeItem::IsCurrent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-1149626"></a>

## WorldHierarchy::IWorldTreeItem::CanBeCurrent

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 236 · function

```
bool WorldHierarchy::IWorldTreeItem::CanBeCurrent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-1149627"></a>

## WorldHierarchy::IWorldTreeItem::MakeCurrent

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 239 · function

```
void WorldHierarchy::IWorldTreeItem::MakeCurrent()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1149628"></a>

## WorldHierarchy::IWorldTreeItem::HasValidPackage

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 242 · function

```
bool WorldHierarchy::IWorldTreeItem::HasValidPackage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–242

```
242 Возвращает false
```

<a id="sym-1149629"></a>

## WorldHierarchy::IWorldTreeItem::IsDirty

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 245 · function

```
bool WorldHierarchy::IWorldTreeItem::IsDirty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-1149630"></a>

## WorldHierarchy::IWorldTreeItem::IsLoaded

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 248 · function

```
bool WorldHierarchy::IWorldTreeItem::IsLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–248

```
248 Возвращает true
```

<a id="sym-1149631"></a>

## WorldHierarchy::IWorldTreeItem::IsReadOnly

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 251 · function

```
bool WorldHierarchy::IWorldTreeItem::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–251

```
251 Возвращает false
```

<a id="sym-1149632"></a>

## WorldHierarchy::IWorldTreeItem::IsTransient

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 254 · function

```
bool WorldHierarchy::IWorldTreeItem::IsTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–254

```
254 Возвращает false
```

<a id="sym-1149633"></a>

## WorldHierarchy::IWorldTreeItem::GetDrawColor

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 257 · function

```
FLinearColor WorldHierarchy::IWorldTreeItem::GetDrawColor() const
```

AST · строки 257–257

```
257 Возвращает FLinearColor::White
```

<a id="sym-1149634"></a>

## WorldHierarchy::IWorldTreeItem::SetDrawColor

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 258 · function

```
void WorldHierarchy::IWorldTreeItem::SetDrawColor(const FLinearColor & Color)
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-1149635"></a>

## WorldHierarchy::IWorldTreeItem::GetLevelSelectionFlag

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 260 · function

```
bool WorldHierarchy::IWorldTreeItem::GetLevelSelectionFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 260–260

```
260 Возвращает false
```

<a id="sym-1149636"></a>

## WorldHierarchy::IWorldTreeItem::IsLightingScenario

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 261 · function

```
bool WorldHierarchy::IWorldTreeItem::IsLightingScenario() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 261–261

```
261 Возвращает false
```

<a id="sym-1149637"></a>

## WorldHierarchy::IWorldTreeItem::GetHierarchyItemBrush

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 262 · function

```
const FSlateBrush * WorldHierarchy::IWorldTreeItem::GetHierarchyItemBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 262–262

```
262 Возвращает nullptr
```

<a id="sym-1149638"></a>

## WorldHierarchy::IWorldTreeItem::GetHierarchyItemBrushWidth

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 263 · function

```
float WorldHierarchy::IWorldTreeItem::GetHierarchyItemBrushWidth() const
```

AST · строки 263–263

```
263 Возвращает 7.0f
```

<a id="sym-1149639"></a>

## WorldHierarchy::IWorldTreeItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 265 · function

```
void WorldHierarchy::IWorldTreeItem::OnToggleEditorVisibility()
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1149640"></a>

## WorldHierarchy::IWorldTreeItem::OnShowInEditorOnlySelected

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 266 · function

```
void WorldHierarchy::IWorldTreeItem::OnShowInEditorOnlySelected()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1149641"></a>

## WorldHierarchy::IWorldTreeItem::OnShowInEditorAllButSelected

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 267 · function

```
void WorldHierarchy::IWorldTreeItem::OnShowInEditorAllButSelected()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1149642"></a>

## WorldHierarchy::IWorldTreeItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 268 · function

```
void WorldHierarchy::IWorldTreeItem::OnToggleGameVisibility()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1149643"></a>

## WorldHierarchy::IWorldTreeItem::OnShowInGameOnlySelected

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 269 · function

```
void WorldHierarchy::IWorldTreeItem::OnShowInGameOnlySelected()
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-1149644"></a>

## WorldHierarchy::IWorldTreeItem::OnShowInGameAllButSelected

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 270 · function

```
void WorldHierarchy::IWorldTreeItem::OnShowInGameAllButSelected()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1149645"></a>

## WorldHierarchy::IWorldTreeItem::PopulateLevelModelList

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 271 · function

```
void WorldHierarchy::IWorldTreeItem::PopulateLevelModelList(FLevelModelList & InModelList)
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-1149646"></a>

## WorldHierarchy::IWorldTreeItem::OnToggleLightingScenario

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 272 · function

```
void WorldHierarchy::IWorldTreeItem::OnToggleLightingScenario()
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1149647"></a>

## WorldHierarchy::IWorldTreeItem::OnLockOnlySelected

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 273 · function

```
void WorldHierarchy::IWorldTreeItem::OnLockOnlySelected()
```

AST · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-1149648"></a>

## WorldHierarchy::IWorldTreeItem::OnLockAllButSelected

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 274 · function

```
void WorldHierarchy::IWorldTreeItem::OnLockAllButSelected()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-1149649"></a>

## WorldHierarchy::IWorldTreeItem::OnToggleLock

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 275 · function

```
void WorldHierarchy::IWorldTreeItem::OnToggleLock()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1149650"></a>

## WorldHierarchy::IWorldTreeItem::OnSave

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 276 · function

```
void WorldHierarchy::IWorldTreeItem::OnSave()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1149651"></a>

## WorldHierarchy::IWorldTreeItem::OnOpenKismet

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 277 · function

```
void WorldHierarchy::IWorldTreeItem::OnOpenKismet()
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1149652"></a>

## WorldHierarchy::IWorldTreeItem::CanChangeParents

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 280 · prototype

```
bool WorldHierarchy::IWorldTreeItem::CanChangeParents() const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149653"></a>

## WorldHierarchy::IWorldTreeItem::GenerateContextMenu

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 283 · function

```
void WorldHierarchy::IWorldTreeItem::GenerateContextMenu(UToolMenu * Menu,const SWorldHierarchyImpl & Hierarchy)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1149654"></a>

## WorldHierarchy::IWorldTreeItem::SetVisibleInEditor

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 286 · prototype

```
void WorldHierarchy::IWorldTreeItem::SetVisibleInEditor(bool bVisible)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149655"></a>

## WorldHierarchy::IWorldTreeItem::SetVisibleInGame

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 288 · prototype

```
void WorldHierarchy::IWorldTreeItem::SetVisibleInGame(bool bVisible)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149656"></a>

## WorldHierarchy::IWorldTreeItem::SetLocked

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 291 · prototype

```
void WorldHierarchy::IWorldTreeItem::SetLocked(bool bLocked)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1149657"></a>

## WorldHierarchy::GetParentPath

Source/Editor/WorldBrowser/Public/IWorldTreeItem.h, строка 295 · function

```
FName WorldHierarchy::GetParentPath(const FName & InPath)
```

AST · строки 295–298

```
297 Возвращает FName(*FPaths::GetPath(InPath.ToString()))
```

<a id="sym-1149658"></a>

## FWorldBrowserModule::StartupModule

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 23 · prototype

```
void FWorldBrowserModule::StartupModule()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149322)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1149659"></a>

## FWorldBrowserModule::ShutdownModule

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 28 · prototype

```
void FWorldBrowserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149323)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1149660"></a>

## FWorldBrowserModule::CreateWorldBrowserHierarchy

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 34 · prototype

```
TSharedRef<SWidget> FWorldBrowserModule::CreateWorldBrowserHierarchy()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149325)

Комментарий исходника

```
Creates a levels hierarchy widget
```

<a id="sym-1149661"></a>

## FWorldBrowserModule::CreateWorldBrowserHierarchyWidget

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 36 · prototype

```
TSharedRef<UE::WorldHierarchy::IWorldHierarchy> FWorldBrowserModule::CreateWorldBrowserHierarchyWidget()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149326)

Комментарий исходника

```
Creates a levels hierarchy widget
```

<a id="sym-1149662"></a>

## FWorldBrowserModule::CreateWorldBrowserDetails

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 41 · prototype

```
TSharedRef<class SWidget> FWorldBrowserModule::CreateWorldBrowserDetails()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149327)

Комментарий исходника

```
Creates a levels details widget
```

<a id="sym-1149663"></a>

## FWorldBrowserModule::CreateWorldBrowserComposition

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 46 · prototype

```
TSharedRef<class SWidget> FWorldBrowserModule::CreateWorldBrowserComposition()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149328)

Комментарий исходника

```
Creates a levels composition widget
```

<a id="sym-1149664"></a>

## FWorldBrowserModule::SharedWorldModel

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 51 · prototype

```
TSharedPtr<class FLevelCollectionModel> FWorldBrowserModule::SharedWorldModel(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149332)

Комментарий исходника

```
@return world model shared between all World Browser editors
```

<a id="sym-1149665"></a>

## FWorldBrowserModule::DECLARE_EVENT_OneParam

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 56 · prototype

```
FWorldBrowserModule::DECLARE_EVENT_OneParam(FWorldBrowserModule,FOnBrowseWorld,UWorld *)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (FWorldBrowserModule,FOnBrowseWorld,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1149666"></a>

## FWorldBrowserModule::DECLARE_MULTICAST_DELEGATE

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 60 · prototype

```
FWorldBrowserModule::DECLARE_MULTICAST_DELEGATE(FOnWorldBrowserModuleShutdown)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldBrowserModuleShutdown). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1149667"></a>

## FWorldBrowserModule::OnShutdown

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 61 · function

```
FOnWorldBrowserModuleShutdown & FWorldBrowserModule::OnShutdown()
```

Границы Ctags · строки 61–61

```
61 Возвращает ShutdownDelegate
```

<a id="sym-1149668"></a>

## FWorldBrowserModule::OnWorldCreated

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 64 · prototype

```
void FWorldBrowserModule::OnWorldCreated(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149329)

<a id="sym-1149669"></a>

## FWorldBrowserModule::OnWorldDestroyed

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 65 · prototype

```
void FWorldBrowserModule::OnWorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149331)

<a id="sym-1149670"></a>

## FWorldBrowserModule::OnWorldCompositionChanged

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 66 · prototype

```
void FWorldBrowserModule::OnWorldCompositionChanged(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149330)

<a id="sym-1149671"></a>

## FWorldBrowserModule::BindLevelMenu

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 69 · prototype

```
TSharedRef<FExtender> FWorldBrowserModule::BindLevelMenu(const TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149318)

Комментарий исходника

```
Bind world browser command delegate to the level viewport
```

<a id="sym-1149672"></a>

## FWorldBrowserModule::BuildLevelMenu

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 72 · prototype

```
void FWorldBrowserModule::BuildLevelMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149319)

Комментарий исходника

```
Fill out the level menu with entries for level operations
```

<a id="sym-1149673"></a>

## FWorldBrowserModule::IsCurrentSublevel

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 74 · prototype

```
bool FWorldBrowserModule::IsCurrentSublevel(TSharedPtr<class FLevelModel> InLevelModel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149320)

<a id="sym-1149674"></a>

## FWorldBrowserModule::SetCurrentSublevel

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 75 · prototype

```
void FWorldBrowserModule::SetCurrentSublevel(TSharedPtr<class FLevelModel> InLevelModel)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149321)

<a id="sym-1149675"></a>

## FWorldBrowserModule::ReleaseWorldModel

Source/Editor/WorldBrowser/Public/WorldBrowserModule.h, строка 77 · prototype

```
void FWorldBrowserModule::ReleaseWorldModel()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149324)

<a id="sym-1149676"></a>

## UContentBundleEditingSubmodule::DoInitialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 33 · function

```
void UContentBundleEditingSubmodule::DoInitialize()
```

AST · строки 33–55

```
35 Вызывает check(GEditor)
36 Вызывает UActorEditorContextSubsystem::Get()->RegisterClient(this)
38 Вызывает GEditor->OnLevelActorAdded().AddUObject(this, &UContentBundleEditingSubmodule::ApplyContext)
40 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
41   Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(NAME_ContentBundleColor, LOCTEXT("ContentBundleColor", "Content Bundle Color"), [](const UPrimitiveComponent* InPrimitiveComponent) -> FLinearColor { if (AActor* Actor = InPrimitiveComponent->GetOwner()) { if (Actor->GetContentBundleGuid().IsValid()) { return FLinearColor::MakeRandomSeededColor(GetTypeHash(Actor->GetContentBundleGuid())); } } return FLinearColor::Gray; }, [](){}, LOCTEXT("ContentBundleColor_ToolTip", "Colorize actor using a random color per content bundle, the rest is Gray.") )
```

<a id="sym-1149677"></a>

## UContentBundleEditingSubmodule::DoInitialize::__anon461504ee0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 42 · function

```
FLinearColor UContentBundleEditingSubmodule::DoInitialize::__anon461504ee0102(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 42–51

```
41 Захват лямбды — []
43 Если (AActor* Actor = InPrimitiveComponent->GetOwner())
45   Если (Actor->GetContentBundleGuid().IsValid())
47     Возвращает FLinearColor::MakeRandomSeededColor(GetTypeHash(Actor->GetContentBundleGuid()))
50 Возвращает FLinearColor::Gray
```

<a id="sym-1149678"></a>

## UContentBundleEditingSubmodule::DoInitialize::__anon461504ee0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 52 · function

```
UContentBundleEditingSubmodule::DoInitialize::__anon461504ee0202()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Пустое тело функции.
```

<a id="sym-1149679"></a>

## UContentBundleEditingSubmodule::DoDenitialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 57 · function

```
void UContentBundleEditingSubmodule::DoDenitialize()
```

AST · строки 57–76

```
59 Если (GEditor)
61   Вызывает UActorEditorContextSubsystem::Get()->UnregisterClient(this)
62   Вызывает GEditor->OnLevelActorAdded().RemoveAll(this)
65 Вызывает EditingContentBundleGuid.Invalidate()
66 Если (GEngine)
68   Вызывает UContentBundleEngineSubsystem::Get()->SetEditingContentBundleGuid(EditingContentBundleGuid)
71 Вызывает EditingContentBundlesStack.Empty()
73 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
74   Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(NAME_ContentBundleColor)
```

<a id="sym-1149680"></a>

## UContentBundleEditingSubmodule::PreEditUndo

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 78 · function

```
void UContentBundleEditingSubmodule::PreEditUndo()
```

AST · строки 78–83

```
80 Вызывает Super::PreEditUndo()
82 Записывает в PreUndoRedoEditingContentBundleGuid значение EditingContentBundleGuid
```

<a id="sym-1149681"></a>

## UContentBundleEditingSubmodule::PostEditUndo

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 85 · function

```
void UContentBundleEditingSubmodule::PostEditUndo()
```

AST · строки 85–104

```
87 Вызывает Super::PostEditUndo()
89 Если (PreUndoRedoEditingContentBundleGuid != EditingContentBundleGuid)
91   Если (TSharedPtr<FContentBundleEditor> OldEditingContentBundle = GetEditorContentBundle(PreUndoRedoEditingContentBundleGuid))
93     Вызывает StopEditing(OldEditingContentBundle)
95   Если (TSharedPtr<FContentBundleEditor> NewEditingContentBundle = GetEditorContentBundle(EditingContentBundleGuid))
97     Вызывает StartEditing(NewEditingContentBundle)
100   Вызывает UContentBundleEngineSubsystem::Get()->SetEditingContentBundleGuid(EditingContentBundleGuid)
103 Вызывает PreUndoRedoEditingContentBundleGuid.Invalidate()
```

<a id="sym-1149682"></a>

## UContentBundleEditingSubmodule::ApplyContext

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 106 · function

```
void UContentBundleEditingSubmodule::ApplyContext(AActor * InActor)
```

AST · строки 106–123

```
108 Если (GIsReinstancing || !InActor || (InActor->GetWorld() != GetWorld()) || InActor->HasAnyFlags(RF_Transient) || InActor->IsChildActor() || !EditingContentBundleGuid.IsValid() || (InActor->GetContentBundleGuid() == EditingContentBundleGuid))
110   Завершает вызов без значения
114 Если (const UExternalDataLayerInstance* SpawningExternalDataLayerInstance = ULevel::GetOverrideSpawningLevelMountPointObject() ? UDataLayerEditorSubsystem::Get()->GetActorSpawningExternalDataLayerInstance(InActor) : nullptr)
116   Завершает вызов без значения
119 Если (TSharedPtr<FContentBundleEditor> EditingContentBundle = GetEditorContentBundle(EditingContentBundleGuid))
121   Вызывает EditingContentBundle->AddActor(InActor)
```

<a id="sym-1149683"></a>

## UContentBundleEditingSubmodule::OnExecuteActorEditorContextAction

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 125 · function

```
void UContentBundleEditingSubmodule::OnExecuteActorEditorContextAction(UWorld * InWorld,const EActorEditorContextAction & InType,AActor * InActor)
```

AST · строки 125–157

```
127 Выбор ветви — switch (InType)
129   Ветка EActorEditorContextAction::ApplyContext
131     Выходит из ближайшего цикла или switch — break;
132   Ветка EActorEditorContextAction::ResetContext
133     Если (TSharedPtr<FContentBundleEditor> EditingContentBundle = GetEditorContentBundle(EditingContentBundleGuid))
135       Вызывает DeactivateCurrentContentBundleEditing()
137     Выходит из ближайшего цикла или switch — break;
138   Ветка EActorEditorContextAction::PushContext
139   Ветка EActorEditorContextAction::PushDuplicateContext
140     Вызывает PushContentBundleEditing(InType == EActorEditorContextAction::PushDuplicateContext)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка EActorEditorContextAction::PopContext
143     Вызывает PopContentBundleEditing()
144     Выходит из ближайшего цикла или switch — break;
145   Ветка EActorEditorContextAction::InitializeContextFromActor
147     Если (InActor->GetContentBundleGuid().IsValid())
149       Если (TSharedPtr<FContentBundleEditor> EditingContentBundle = GetEditorContentBundle(InActor->GetContentBundleGuid()))
151         Вызывает ActivateContentBundleEditing(EditingContentBundle)
155     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1149684"></a>

## UContentBundleEditingSubmodule::CaptureActorEditorContextState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 159 · function

```
void UContentBundleEditingSubmodule::CaptureActorEditorContextState(UWorld * InWorld,UActorEditorContextStateCollection * InStateCollection) const
```

AST · строки 159–167

```
161 Если (EditingContentBundleGuid.IsValid())
163   Объявляет — UActorEditorContextContentBundleState* State = NewObject<UActorEditorContextContentBundleState>(InStateCollection);
164   Записывает в State->ContentBundleGuid значение EditingContentBundleGuid
165   Вызывает InStateCollection->AddState(State)
```

<a id="sym-1149685"></a>

## UContentBundleEditingSubmodule::RestoreActorEditorContextState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 169 · function

```
void UContentBundleEditingSubmodule::RestoreActorEditorContextState(UWorld * InWorld,const UActorEditorContextStateCollection * InStateCollection)
```

AST · строки 169–186

```
171 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleToActivate;
173 Если (const UActorEditorContextContentBundleState* State = InStateCollection->GetState<UActorEditorContextContentBundleState>())
175   Записывает в ContentBundleToActivate значение GetEditorContentBundle(State->ContentBundleGuid)
178 Если (ContentBundleToActivate.IsValid())
180   Вызывает ActivateContentBundleEditing(ContentBundleToActivate)
182 Иначе
184   Вызывает DeactivateCurrentContentBundleEditing()
```

<a id="sym-1149686"></a>

## UContentBundleEditingSubmodule::GetActorEditorContextDisplayInfo

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 188 · function

```
bool UContentBundleEditingSubmodule::GetActorEditorContextDisplayInfo(UWorld * InWorld,FActorEditorContextClientDisplayInfo & OutDiplayInfo) const
```

AST · строки 188–199

```
190 Если (EditingContentBundleGuid.IsValid())
192   Объявляет — constexpr TCHAR PLACEHOLDER_ContentBundle_Brush[] = TEXT("DataLayer.Editor");
193   Записывает в OutDiplayInfo.Title значение TEXT("Content Bundle")
194   Записывает в OutDiplayInfo.Brush значение FAppStyle::GetBrush(PLACEHOLDER_ContentBundle_Brush)
195   Возвращает true
198 Возвращает false
```

<a id="sym-1149687"></a>

## UContentBundleEditingSubmodule::GetActorEditorContextWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 201 · function

```
TSharedRef<SWidget> UContentBundleEditingSubmodule::GetActorEditorContextWidget(UWorld * World) const
```

AST · строки 201–250

```
203 Объявляет — constexpr TCHAR PLACEHOLDER_ContentBundle_ColorIcon[] = TEXT("DataLayer.ColorIcon");
205 Объявляет — TSharedRef<SVerticalBox> OutWidget = SNew(SVerticalBox);
207 Если (EditingContentBundleGuid.IsValid())
209   Операция — OutWidget->AddSlot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 1.0f, 1.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { if (TSharedPtr<FContentBundleEditor> ContentBundleEditor = GetEditorContentBundle(EditingContentBundleGuid)) { return ContentBundleEditor->GetDebugColor(); } return FColor::Black; }) .Image(FAppStyle::Get().GetBrush(PLACEHOLDER_ContentBundle_ColorIcon)) .DesiredSizeOverride(FVector2D(8, 8)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 1.0f, 1.0f, 1.0f) [ SNew(STextBlock) .Text_Lambda([this]() { if (TSharedPtr<FContentBundleEditor> ContentBundleEditor = GetEditorContentBundle(EditingContentBundleGuid)) { if (!ContentBundleEditor->GetDisplayName().IsEmpty()) { return FText::FromString(ContentBundleEditor->GetDisplayName()); } } return FText::FromString(TEXT("Unset Display Name")); }) ] ]
249 Возвращает OutWidget
```

<a id="sym-1149688"></a>

## UContentBundleEditingSubmodule::GetActorEditorContextWidget::__anon461504ee0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 219 · function

```
UContentBundleEditingSubmodule::GetActorEditorContextWidget::__anon461504ee0302()
```

Лямбда AST · строки 219–225

```
218 Захват лямбды — [this]
220 Если (TSharedPtr<FContentBundleEditor> ContentBundleEditor = GetEditorContentBundle(EditingContentBundleGuid))
222   Возвращает ContentBundleEditor->GetDebugColor()
224 Возвращает FColor::Black
```

<a id="sym-1149689"></a>

## UContentBundleEditingSubmodule::GetActorEditorContextWidget::__anon461504ee0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 235 · function

```
UContentBundleEditingSubmodule::GetActorEditorContextWidget::__anon461504ee0402()
```

Лямбда AST · строки 235–244

```
234 Захват лямбды — [this]
236 Если (TSharedPtr<FContentBundleEditor> ContentBundleEditor = GetEditorContentBundle(EditingContentBundleGuid))
238   Если (!ContentBundleEditor->GetDisplayName().IsEmpty())
240     Возвращает FText::FromString(ContentBundleEditor->GetDisplayName())
243 Возвращает FText::FromString(TEXT("Unset Display Name"))
```

<a id="sym-1149690"></a>

## UContentBundleEditingSubmodule::ActivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 252 · function

```
bool UContentBundleEditingSubmodule::ActivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

AST · строки 252–271

```
254 Вызывает Modify()
256 Объявляет — EContentBundleStatus ContentBundleStatus = ContentBundleEditor->GetStatus();
257 Объявляет — bool bCanActivateEditing = ContentBundleStatus == EContentBundleStatus::ContentInjected || ContentBundleStatus == EContentBundleStatus::ReadyToInject;
258 Если (bCanActivateEditing && !ContentBundleEditor->IsBeingEdited())
260   Если (IsEditingContentBundle())
262     Вызывает check(!IsEditingContentBundle(ContentBundleEditor))
263     Вызывает DeactivateCurrentContentBundleEditing()
265   Записывает в EditingContentBundleGuid значение ContentBundleEditor->GetDescriptor()->GetGuid()
266   Вызывает UContentBundleEngineSubsystem::Get()->SetEditingContentBundleGuid(EditingContentBundleGuid)
267   Вызывает StartEditing(ContentBundleEditor)
268   Возвращает true
270 Возвращает false
```

<a id="sym-1149691"></a>

## UContentBundleEditingSubmodule::DeactivateCurrentContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 273 · function

```
bool UContentBundleEditingSubmodule::DeactivateCurrentContentBundleEditing()
```

AST · строки 273–280

```
275 Если (TSharedPtr<FContentBundleEditor> ContentBundleToDeactivate = GetEditorContentBundle(EditingContentBundleGuid))
277   Возвращает DeactivateContentBundleEditing(ContentBundleToDeactivate)
279 Возвращает false
```

<a id="sym-1149692"></a>

## UContentBundleEditingSubmodule::DeactivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 282 · function

```
bool UContentBundleEditingSubmodule::DeactivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

AST · строки 282–296

```
284 Вызывает Modify()
286 Если (IsEditingContentBundle(ContentBundleEditor))
288   Вызывает check(EditingContentBundleGuid == ContentBundleEditor->GetDescriptor()->GetGuid())
289   Вызывает EditingContentBundleGuid.Invalidate()
290   Вызывает UContentBundleEngineSubsystem::Get()->SetEditingContentBundleGuid(EditingContentBundleGuid)
291   Вызывает StopEditing(ContentBundleEditor)
292   Возвращает true
295 Возвращает false
```

<a id="sym-1149693"></a>

## UContentBundleEditingSubmodule::StartEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 298 · function

```
void UContentBundleEditingSubmodule::StartEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

AST · строки 298–306

```
300 Вызывает check(ContentBundleEditor.IsValid())
301 Вызывает check(!ContentBundleEditor->IsBeingEdited())
302 Вызывает ContentBundleEditor->StartEditing()
303 Вызывает ActorEditorContextClientChanged.Broadcast(this)
304 Вызывает GetSubsystem()->NotifyContentBundleChanged(ContentBundleEditor.Get())
305 Вызывает UE_LOGF(LogContentBundle, Log, "[CB: %ls] Content Bundle is being edited", *ContentBundleEditor->GetDescriptor()->GetDisplayName())
```

<a id="sym-1149694"></a>

## UContentBundleEditingSubmodule::StopEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 308 · function

```
void UContentBundleEditingSubmodule::StopEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

AST · строки 308–316

```
310 Вызывает check(ContentBundleEditor.IsValid())
311 Вызывает check(ContentBundleEditor->IsBeingEdited())
312 Вызывает ContentBundleEditor->StopEditing()
313 Вызывает ActorEditorContextClientChanged.Broadcast(this)
314 Вызывает GetSubsystem()->NotifyContentBundleChanged(ContentBundleEditor.Get())
315 Вызывает UE_LOGF(LogContentBundle, Log, "[CB: %ls] Content Bundle is no longer being edited", *ContentBundleEditor->GetDescriptor()->GetDisplayName())
```

<a id="sym-1149695"></a>

## UContentBundleEditingSubmodule::PushContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 318 · function

```
void UContentBundleEditingSubmodule::PushContentBundleEditing(bool bDuplicateContext)
```

AST · строки 318–327

```
320 Вызывает Modify()
322 Вызывает EditingContentBundlesStack.Add(EditingContentBundleGuid)
323 Если (!bDuplicateContext)
325   Вызывает DeactivateCurrentContentBundleEditing()
```

<a id="sym-1149696"></a>

## UContentBundleEditingSubmodule::PopContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 329 · function

```
void UContentBundleEditingSubmodule::PopContentBundleEditing()
```

AST · строки 329–339

```
331 Вызывает Modify()
333 Вызывает DeactivateCurrentContentBundleEditing()
334 Объявляет — const FGuid ContentBundleGuidToActivate = EditingContentBundlesStack.Pop();
335 Если (TSharedPtr<FContentBundleEditor> ContentBundleToActivate = GetEditorContentBundle(ContentBundleGuidToActivate))
337   Вызывает ActivateContentBundleEditing(ContentBundleToActivate)
```

<a id="sym-1149697"></a>

## UContentBundleEditingSubmodule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 341 · function

```
bool UContentBundleEditingSubmodule::IsEditingContentBundle() const
```

Возвращает результат IsEditingContentBundle с аргументами EditingContentBundleGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает IsEditingContentBundle(EditingContentBundleGuid)
```

<a id="sym-1149698"></a>

## UContentBundleEditingSubmodule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 346 · function

```
bool UContentBundleEditingSubmodule::IsEditingContentBundle(const TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

AST · строки 346–349

```
348 Возвращает ContentBundleEditor.IsValid() && IsEditingContentBundle(ContentBundleEditor->GetDescriptor()->GetGuid())
```

<a id="sym-1149699"></a>

## UContentBundleEditingSubmodule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 351 · function

```
bool UContentBundleEditingSubmodule::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

AST · строки 351–354

```
353 Возвращает ContentBundleGuid.IsValid() && (ContentBundleGuid == EditingContentBundleGuid) && GetEditorContentBundle(ContentBundleGuid)
```

<a id="sym-1149700"></a>

## UContentBundleEditingSubmodule::GetEditorContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 356 · function

```
TSharedPtr<FContentBundleEditor> UContentBundleEditingSubmodule::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

AST · строки 356–359

```
358 Возвращает GetSubsystem()->GetEditorContentBundle(ContentBundleGuid)
```

<a id="sym-1149701"></a>

## UContentBundleEditorSubsystem::Initialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 361 · function

```
void UContentBundleEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 361–371

```
363 Вызывает Collection.InitializeDependency<UActorEditorContextSubsystem>()
365 Записывает в ContentBundleEditingSubModule значение NewObject<UContentBundleEditingSubmodule>(this, NAME_None, RF_Transactional)
366 Вызывает ContentBundleEditingSubModule->Initialize()
368 Записывает в LevelExternalActorsPathsProviderDelegateHandle значение ULevel::RegisterLevelExternalActorsPathsProvider(ULevel::FLevelExternalActorsPathsProviderDelegate::CreateUObject(this, &UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths))
370 Вызывает IContentBundleEditorSubsystemInterface::SetInstance(this)
```

<a id="sym-1149702"></a>

## UContentBundleEditorSubsystem::Deinitialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 373 · function

```
void UContentBundleEditorSubsystem::Deinitialize()
```

AST · строки 373–381

```
375 Вызывает IContentBundleEditorSubsystemInterface::SetInstance(nullptr)
377 Вызывает ULevel::UnregisterLevelExternalActorsPathsProvider(LevelExternalActorsPathsProviderDelegateHandle)
379 Вызывает ContentBundleEditingSubModule->Deinitialize()
380 Записывает в ContentBundleEditingSubModule значение nullptr
```

<a id="sym-1149703"></a>

## UContentBundleEditorSubsystem::GetWorld

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 383 · function

```
UWorld * UContentBundleEditorSubsystem::GetWorld() const
```

AST · строки 383–386

```
385 Возвращает GEditor->GetEditorWorldContext().World()
```

<a id="sym-1149704"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleInjectedContent

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 388 · function

```
void UContentBundleEditorSubsystem::NotifyContentBundleInjectedContent(const FContentBundleEditor * ContentBundle)
```

Передаёт управление NotifyContentBundleChanged с аргументами ContentBundle. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает NotifyContentBundleChanged(ContentBundle)
```

<a id="sym-1149705"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleRemovedContent

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 393 · function

```
void UContentBundleEditorSubsystem::NotifyContentBundleRemovedContent(const FContentBundleEditor * ContentBundle)
```

AST · строки 393–402

```
395 Если (ContentBundle->IsBeingEdited())
397   Вызывает GetEditingSubmodule()->DeactivateCurrentContentBundleEditing()
400 Вызывает OnContentBundleRemovedContent().Broadcast(ContentBundle)
401 Вызывает NotifyContentBundleChanged(ContentBundle)
```

<a id="sym-1149706"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundleForActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 404 · function

```
TSharedPtr<FContentBundleEditor> UContentBundleEditorSubsystem::GetEditorContentBundleForActor(const AActor * Actor)
```

AST · строки 404–415

```
406 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : GetEditorContentBundles())
408   Если (ContentBundle->ContainsActor(Actor))
410     Возвращает ContentBundle
414 Возвращает nullptr
```

<a id="sym-1149707"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundles

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 417 · function

```
TArray<TSharedPtr<FContentBundleEditor>> UContentBundleEditorSubsystem::GetEditorContentBundles()
```

AST · строки 417–426

```
419 Объявляет — TArray<TSharedPtr<FContentBundleEditor>> EditorContentBundles;
420 Если (UContentBundleManager* ContentBundleManager = GetWorld()->ContentBundleManager)
422   Вызывает ContentBundleManager->GetEditorContentBundle(EditorContentBundles)
425 Возвращает EditorContentBundles
```

<a id="sym-1149708"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 428 · function

```
TSharedPtr<FContentBundleEditor> UContentBundleEditorSubsystem::GetEditorContentBundle(const UContentBundleDescriptor * ContentBundleDescriptor) const
```

AST · строки 428–436

```
430 Если (UContentBundleManager* ContentBundleManager = GetWorld()->ContentBundleManager)
432   Возвращает ContentBundleManager->GetEditorContentBundle(ContentBundleDescriptor, GetWorld())
435 Возвращает nullptr
```

<a id="sym-1149709"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 438 · function

```
TSharedPtr<FContentBundleEditor> UContentBundleEditorSubsystem::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

AST · строки 438–449

```
440 Если (ContentBundleGuid.IsValid())
442   Если (UContentBundleManager* ContentBundleManager = GetWorld()->ContentBundleManager)
444     Возвращает ContentBundleManager->GetEditorContentBundle(ContentBundleGuid)
448 Возвращает nullptr
```

<a id="sym-1149710"></a>

## UContentBundleEditorSubsystem::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 451 · function

```
bool UContentBundleEditorSubsystem::IsEditingContentBundle() const
```

Возвращает результат ContentBundleEditingSubModule->IsEditingContentBundle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает ContentBundleEditingSubModule->IsEditingContentBundle()
```

<a id="sym-1149711"></a>

## UContentBundleEditorSubsystem::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 456 · function

```
bool UContentBundleEditorSubsystem::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

Возвращает результат ContentBundleEditingSubModule->IsEditingContentBundle с аргументами ContentBundleGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает ContentBundleEditingSubModule->IsEditingContentBundle(ContentBundleGuid)
```

<a id="sym-1149712"></a>

## UContentBundleEditorSubsystem::SelectActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 461 · function

```
void UContentBundleEditorSubsystem::SelectActors(FContentBundleEditor & EditorContentBundle)
```

Передаёт управление SelectActorsInternal с аргументами EditorContentBundle, true. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает SelectActorsInternal(EditorContentBundle, true)
```

<a id="sym-1149713"></a>

## UContentBundleEditorSubsystem::DeselectActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 466 · function

```
void UContentBundleEditorSubsystem::DeselectActors(FContentBundleEditor & EditorContentBundle)
```

Передаёт управление SelectActorsInternal с аргументами EditorContentBundle, false. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает SelectActorsInternal(EditorContentBundle, false)
```

<a id="sym-1149714"></a>

## UContentBundleEditorSubsystem::ReferenceAllActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 471 · function

```
void UContentBundleEditorSubsystem::ReferenceAllActors(FContentBundleEditor & EditorContentBundle)
```

Передаёт управление EditorContentBundle.ReferenceAllActors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает EditorContentBundle.ReferenceAllActors()
```

<a id="sym-1149715"></a>

## UContentBundleEditorSubsystem::UnreferenceAllActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 476 · function

```
void UContentBundleEditorSubsystem::UnreferenceAllActors(FContentBundleEditor & EditorContentBundle)
```

Передаёт управление EditorContentBundle.UnreferenceAllActors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает EditorContentBundle.UnreferenceAllActors()
```

<a id="sym-1149716"></a>

## UContentBundleEditorSubsystem::ActivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 481 · function

```
bool UContentBundleEditorSubsystem::ActivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

Возвращает результат ContentBundleEditingSubModule->ActivateContentBundleEditing с аргументами ContentBundleEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает ContentBundleEditingSubModule->ActivateContentBundleEditing(ContentBundleEditor)
```

<a id="sym-1149717"></a>

## UContentBundleEditorSubsystem::DeactivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 486 · function

```
bool UContentBundleEditorSubsystem::DeactivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

Возвращает результат ContentBundleEditingSubModule->DeactivateContentBundleEditing с аргументами ContentBundleEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает ContentBundleEditingSubModule->DeactivateContentBundleEditing(ContentBundleEditor)
```

<a id="sym-1149718"></a>

## UContentBundleEditorSubsystem::DeactivateCurrentContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 491 · function

```
bool UContentBundleEditorSubsystem::DeactivateCurrentContentBundleEditing() const
```

Возвращает результат ContentBundleEditingSubModule->DeactivateCurrentContentBundleEditing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает ContentBundleEditingSubModule->DeactivateCurrentContentBundleEditing()
```

<a id="sym-1149719"></a>

## UContentBundleEditorSubsystem::IsContentBundleEditingActivated

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 496 · function

```
bool UContentBundleEditorSubsystem::IsContentBundleEditingActivated(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

AST · строки 496–499

```
498 Возвращает ContentBundleEditor.IsValid() && IsEditingContentBundle(ContentBundleEditor->GetDescriptor()->GetGuid())
```

<a id="sym-1149720"></a>

## UContentBundleEditorSubsystem::PushContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 501 · function

```
void UContentBundleEditorSubsystem::PushContentBundleEditing(bool bDuplicateContext)
```

Передаёт управление ContentBundleEditingSubModule->PushContentBundleEditing с аргументами bDuplicateContext. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает ContentBundleEditingSubModule->PushContentBundleEditing(bDuplicateContext)
```

<a id="sym-1149721"></a>

## UContentBundleEditorSubsystem::PopContentBundleEditing

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 506 · function

```
void UContentBundleEditorSubsystem::PopContentBundleEditing()
```

Передаёт управление ContentBundleEditingSubModule->PopContentBundleEditing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает ContentBundleEditingSubModule->PopContentBundleEditing()
```

<a id="sym-1149722"></a>

## UContentBundleEditorSubsystem::SelectActorsInternal

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 511 · function

```
void UContentBundleEditorSubsystem::SelectActorsInternal(FContentBundleEditor & EditorContentBundle,bool bSelect)
```

AST · строки 511–528

```
513 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
515 Объявляет — TArray<AActor*> ContentBundleActors;
516 Вызывает EditorContentBundle.GetActors(ContentBundleActors)
518 Перебор — for (AActor* Actor : ContentBundleActors)
520   Объявляет — bool bNotifyForActor = false;
521   Вызывает GEditor->GetSelectedActors()->Modify()
522   Вызывает GEditor->SelectActor(Actor, bSelect, true, false)
525 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
527 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1149723"></a>

## UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 530 · function

```
void UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths(const FString & InLevelPackageName,const FString & InPackageShortName,TArray<FString> & OutExternalActorsPaths)
```

AST · строки 530–537

```
532 Вызывает ContentBundlePaths::ForEachContentBundleLevelPackagePath(InLevelPackageName, [&OutExternalActorsPaths](const FString& Path) { const FString ExternalActorPath = ULevel::GetExternalActorsPath(Path); OutExternalActorsPaths.Add(ExternalActorPath); })
```

<a id="sym-1149724"></a>

## UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths::__anon461504ee0502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.cpp, строка 533 · function

```
UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths::__anon461504ee0502(const FString& Path)
```

Лямбда AST · строки 533–536

```
532 Захват лямбды — [&OutExternalActorsPaths]
534 Объявляет — const FString ExternalActorPath = ULevel::GetExternalActorsPath(Path);
535 Вызывает OutExternalActorsPaths.Add(ExternalActorPath)
```

<a id="sym-1149725"></a>

## FContentBundleOutlinerActorCountColumn::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.cpp, строка 22 · function

```
FName FContentBundleOutlinerActorCountColumn::GetID()
```

AST · строки 22–25

```
24 Возвращает ContentBundleOutlinerPrivate::ContentBundleOutlinerBundleActorCount
```

<a id="sym-1149726"></a>

## FContentBundleOutlinerActorCountColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.cpp, строка 27 · function

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerActorCountColumn::ConstructHeaderRowColumn()
```

AST · строки 27–40

```
29 Возвращает SHeaderRow::Column(GetColumnID()) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("ContentBundleOutlinerActorCountTooltip", "Actor Count (Unsaved Actor Count)")) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .Text(LOCTEXT("ContentBundleOutlinerActorCount", "Actor Count")) ]
```

<a id="sym-1149727"></a>

## FContentBundleOutlinerActorCountColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.cpp, строка 42 · function

```
const TSharedRef<SWidget> FContentBundleOutlinerActorCountColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 42–72

```
44 Если (FContentBundleTreeItem* ContentBundleTreeItem = TreeItem->CastTo<FContentBundleTreeItem>())
46   Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleTreeItem->GetContentBundleEditorPin();
47   Если (ContentBundleEditor != nullptr)
49     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([ContentBundleTreeItem] { TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin(); if (ContentBundleEditorPin != nullptr) { FString ActorCountString = FString::Printf(TEXT("%u(%u)"), ContentBundleEditorPin->GetActorCount(), ContentBundleEditorPin->GetUnsavedActorAcount()); return FText::FromString(ActorCountString); } return FText::AsNumber(0); }) .ColorAndOpacity(MakeAttributeLambda([ContentBundleTreeItem] { return ContentBundleTreeItem->GetItemColor(); })) ]
71 Возвращает SNullWidget::NullWidget
```

<a id="sym-1149728"></a>

## FContentBundleOutlinerActorCountColumn::ConstructRowWidget::__anone0f841490102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.cpp, строка 57 · function

```
FContentBundleOutlinerActorCountColumn::ConstructRowWidget::__anone0f841490102
```

Лямбда AST · строки 57–66

```
56 Захват лямбды — [ContentBundleTreeItem]
58 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin();
59 Если (ContentBundleEditorPin != nullptr)
61   Объявляет — FString ActorCountString = FString::Printf(TEXT("%u(%u)"), ContentBundleEditorPin->GetActorCount(), ContentBundleEditorPin->GetUnsavedActorAcount());
62   Возвращает FText::FromString(ActorCountString)
65 Возвращает FText::AsNumber(0)
```

<a id="sym-1149729"></a>

## FContentBundleOutlinerActorCountColumn::ConstructRowWidget::__anone0f841490202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.cpp, строка 67 · function

```
FContentBundleOutlinerActorCountColumn::ConstructRowWidget::__anone0f841490202
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [ContentBundleTreeItem]
67 Возвращает ContentBundleTreeItem->GetItemColor()
```

<a id="sym-1149730"></a>

## FContentBundleOutlinerClientColumn::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 25 · function

```
FName FContentBundleOutlinerClientColumn::GetID()
```

AST · строки 25–28

```
27 Возвращает ContentBundleOutlinerPrivate::ContentBundleOutlinerClient
```

<a id="sym-1149731"></a>

## FContentBundleOutlinerClientColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 30 · function

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerClientColumn::ConstructHeaderRowColumn()
```

AST · строки 30–43

```
32 Возвращает SHeaderRow::Column(GetColumnID()) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(FText::FromName(GetColumnID())) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .Text(LOCTEXT("ContentBundleOutlinerClient", "Client")) ]
```

<a id="sym-1149732"></a>

## FContentBundleOutlinerClientColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 45 · function

```
const TSharedRef<SWidget> FContentBundleOutlinerClientColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 45–65

```
47 Если (FContentBundleTreeItem* ContentBundleTreeItem = TreeItem->CastTo<FContentBundleTreeItem>())
49   Объявляет — TWeakPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleTreeItem->GetContentBundleEditor();
50   Если (ContentBundleEditor != nullptr)
52     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this, ContentBundleEditor] { return GetClientDisplayName(ContentBundleEditor); }) .ColorAndOpacity(MakeAttributeLambda([ContentBundleTreeItem] { return ContentBundleTreeItem->GetItemColor(); })) ]
64 Возвращает SNullWidget::NullWidget
```

<a id="sym-1149733"></a>

## FContentBundleOutlinerClientColumn::ConstructRowWidget::__anon0641f3e60102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 59 · function

```
FContentBundleOutlinerClientColumn::ConstructRowWidget::__anon0641f3e60102
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this, ContentBundleEditor]
59 Возвращает GetClientDisplayName(ContentBundleEditor)
```

<a id="sym-1149734"></a>

## FContentBundleOutlinerClientColumn::ConstructRowWidget::__anon0641f3e60202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 60 · function

```
FContentBundleOutlinerClientColumn::ConstructRowWidget::__anon0641f3e60202
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [ContentBundleTreeItem]
60 Возвращает ContentBundleTreeItem->GetItemColor()
```

<a id="sym-1149735"></a>

## FContentBundleOutlinerClientColumn::SortItems

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 67 · function

```
void FContentBundleOutlinerClientColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 67–94

```
69 Операция — typedef FSceneOutlinerSortHelper<int32, SceneOutliner::FNumericStringWrapper> FSort;
71 Объявляет — auto SortByClientName = [this](const ISceneOutlinerTreeItem& Item) { if (const FContentBundleTreeItem* ContentBundleTreeItem = Item.CastTo<FContentBundleTreeItem>()) { TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin(); if (ContentBundleEditorPin != nullptr) { TSharedPtr<FContentBundleClient> Client = ContentBundleEditorPin->GetClient().Pin(); if (Client != nullptr) { FString Temp = Client->GetDisplayName(); return SceneOutliner::FNumericStringWrapper(MoveTemp(Temp)); } } } return SceneOutliner::FNumericStringWrapper(); };
90 Вызывает FSort() .Primary([this](const ISceneOutlinerTreeItem& Item) { return WeakSceneOutliner.Pin()->GetTypeSortPriority(Item); }, SortMode) .Secondary(SortByClientName, SortMode) .Sort(OutItems)
```

<a id="sym-1149736"></a>

## FContentBundleOutlinerClientColumn::SortItems::__anon0641f3e60302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 72 · function

```
FContentBundleOutlinerClientColumn::SortItems::__anon0641f3e60302(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 72–88

```
71 Захват лямбды — [this]
73 Если (const FContentBundleTreeItem* ContentBundleTreeItem = Item.CastTo<FContentBundleTreeItem>())
75   Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin();
76   Если (ContentBundleEditorPin != nullptr)
78     Объявляет — TSharedPtr<FContentBundleClient> Client = ContentBundleEditorPin->GetClient().Pin();
79     Если (Client != nullptr)
81       Объявляет — FString Temp = Client->GetDisplayName();
82       Возвращает SceneOutliner::FNumericStringWrapper(MoveTemp(Temp))
87 Возвращает SceneOutliner::FNumericStringWrapper()
```

<a id="sym-1149737"></a>

## FContentBundleOutlinerClientColumn::SortItems::__anon0641f3e60402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 91 · function

```
FContentBundleOutlinerClientColumn::SortItems::__anon0641f3e60402(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Возвращает WeakSceneOutliner.Pin()->GetTypeSortPriority(Item)
```

<a id="sym-1149738"></a>

## FContentBundleOutlinerClientColumn::GetClientDisplayName

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.cpp, строка 96 · function

```
FText FContentBundleOutlinerClientColumn::GetClientDisplayName(const TWeakPtr<FContentBundleEditor> & ContentBundleEditor) const
```

AST · строки 96–110

```
98 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleEditor.Pin();
99 Если (ContentBundleEditorPin != nullptr)
101   Объявляет — TSharedPtr<FContentBundleClient> ContentBundleClient = ContentBundleEditorPin->GetClient().Pin();
102   Если (ContentBundleClient != nullptr)
104     Возвращает FText::FromString(ContentBundleClient->GetDisplayName())
109 Возвращает LOCTEXT("Unknow", "Unknown")
```

<a id="sym-1149739"></a>

## FContentBundleOutlinerEditingColumn::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.cpp, строка 22 · function

```
FName FContentBundleOutlinerEditingColumn::GetID()
```

AST · строки 22–25

```
24 Возвращает ContentBundleOutlinerPrivate::ContentBundleOutlinerEditing
```

<a id="sym-1149740"></a>

## FContentBundleOutlinerEditingColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.cpp, строка 27 · function

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerEditingColumn::ConstructHeaderRowColumn()
```

AST · строки 27–41

```
29 Возвращает SHeaderRow::Column(GetColumnID()) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(FText::FromName(GetColumnID())) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .Text(LOCTEXT("ContentBundleOutlinerEditing", "Editing")) ]
```

<a id="sym-1149741"></a>

## FContentBundleOutlinerEditingColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.cpp, строка 43 · function

```
const TSharedRef<SWidget> FContentBundleOutlinerEditingColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 43–72

```
45 Если (FContentBundleTreeItem* ContentBundleTreeItem = TreeItem->CastTo<FContentBundleTreeItem>())
47   Объявляет — TWeakPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleTreeItem->GetContentBundleEditor();
48   Если (ContentBundleEditor != nullptr)
50     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([ContentBundleTreeItem] { TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin(); if (ContentBundleEditorPin != nullptr && ContentBundleEditorPin->IsBeingEdited()) { return LOCTEXT("ContentBundleOutlinerEditingActive", "Active"); } return FText(); }) .ColorAndOpacity(MakeAttributeLambda([ContentBundleTreeItem] { return ContentBundleTreeItem->GetItemColor(); })) ]
71 Возвращает SNullWidget::NullWidget
```

<a id="sym-1149742"></a>

## FContentBundleOutlinerEditingColumn::ConstructRowWidget::__anone101ff8b0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.cpp, строка 58 · function

```
FContentBundleOutlinerEditingColumn::ConstructRowWidget::__anone101ff8b0102
```

Лямбда AST · строки 58–66

```
57 Захват лямбды — [ContentBundleTreeItem]
59 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin();
60 Если (ContentBundleEditorPin != nullptr && ContentBundleEditorPin->IsBeingEdited())
62   Возвращает LOCTEXT("ContentBundleOutlinerEditingActive", "Active")
65 Возвращает FText()
```

<a id="sym-1149743"></a>

## FContentBundleOutlinerEditingColumn::ConstructRowWidget::__anone101ff8b0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.cpp, строка 67 · function

```
FContentBundleOutlinerEditingColumn::ConstructRowWidget::__anone101ff8b0202
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [ContentBundleTreeItem]
67 Возвращает ContentBundleTreeItem->GetItemColor()
```

<a id="sym-1149744"></a>

## FContentBundleHiearchy::FContentBundleHiearchy

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 11 · function

```
FContentBundleHiearchy::FContentBundleHiearchy(FContentBundleMode * Mode)
```

AST · строки 11–17

```
12 Инициализирует — :ISceneOutlinerHierarchy(Mode)
14 Вызывает UContentBundleEditorSubsystem::Get()->OnContentBundleChanged().AddRaw(this, &FContentBundleHiearchy::OnContentBundleChanged)
15 Вызывает UContentBundleEditorSubsystem::Get()->OnContentBundleAdded().AddRaw(this, &FContentBundleHiearchy::OnContentBundleAdded)
16 Вызывает UContentBundleEditorSubsystem::Get()->OnContentBundleRemoved().AddRaw(this, &FContentBundleHiearchy::OnContentBundleRemoved)
```

<a id="sym-1149745"></a>

## FContentBundleHiearchy::~FContentBundleHiearchy

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 19 · function

```
FContentBundleHiearchy::~FContentBundleHiearchy()
```

AST · строки 19–27

```
21 Если (UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get())
23   Вызывает ContentBundleEditorSubsystem->OnContentBundleChanged().RemoveAll(this)
24   Вызывает ContentBundleEditorSubsystem->OnContentBundleAdded().RemoveAll(this)
25   Вызывает ContentBundleEditorSubsystem->OnContentBundleRemoved().RemoveAll(this)
```

<a id="sym-1149746"></a>

## FContentBundleHiearchy::Create

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 29 · function

```
TUniquePtr<FContentBundleHiearchy> FContentBundleHiearchy::Create(FContentBundleMode * Mode)
```

AST · строки 29–32

```
31 Возвращает TUniquePtr<FContentBundleHiearchy>(new FContentBundleHiearchy(Mode))
```

<a id="sym-1149747"></a>

## FContentBundleHiearchy::CreateItems

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 34 · function

```
void FContentBundleHiearchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 34–47

```
36 Объявляет — UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get();
37 Если (ContentBundleEditorSubsystem != nullptr)
39   Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundleEditor : ContentBundleEditorSubsystem->GetEditorContentBundles())
41     Если (FSceneOutlinerTreeItemPtr ContentBundleTreeItem = Mode->CreateItemFor<FContentBundleTreeItem>(FContentBundleTreeItem::FInitializationValues(ContentBundleEditor, *StaticCast<FContentBundleMode*>(Mode)), true))
43       Вызывает OutItems.Add(ContentBundleTreeItem)
```

<a id="sym-1149748"></a>

## FContentBundleHiearchy::CreateChildren

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 49 · function

```
void FContentBundleHiearchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1149749"></a>

## FContentBundleHiearchy::FindOrCreateParentItem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 54 · function

```
FSceneOutlinerTreeItemPtr FContentBundleHiearchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 54–76

```
56 Если (const FContentBundleTreeItem* ContentBundleTreeItem = Item.CastTo<FContentBundleTreeItem>())
58   Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin();
59   Если (ContentBundleEditorPin != nullptr)
61     Если (UWorld* World = ContentBundleEditorPin->GetInjectedWorld())
63       Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(World))
65         Возвращает *ParentItem
67       Иначе
67         Если (bCreate)
69           Возвращает Mode->CreateItemFor<FWorldTreeItem>(World, true)
75 Возвращает nullptr
```

<a id="sym-1149750"></a>

## FContentBundleHiearchy::OnContentBundleChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 78 · function

```
void FContentBundleHiearchy::OnContentBundleChanged(const FContentBundleEditor * ContentBundle)
```

AST · строки 78–84

```
80 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
81 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
82 Вызывает EventData.ItemIDs.Emplace(ContentBundle->GetTreeItemID())
83 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1149751"></a>

## FContentBundleHiearchy::OnContentBundleAdded

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 86 · function

```
void FContentBundleHiearchy::OnContentBundleAdded(const FContentBundleEditor * ContentBundle)
```

AST · строки 86–91

```
88 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
89 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
90 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1149752"></a>

## FContentBundleHiearchy::OnContentBundleRemoved

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.cpp, строка 93 · function

```
void FContentBundleHiearchy::OnContentBundleRemoved(const FContentBundleEditor * ContentBundle)
```

AST · строки 93–98

```
95 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
96 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
97 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1149753"></a>

## FContentBundleMode::FContentBundleMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 28 · function

```
FContentBundleMode::FContentBundleMode(const FContentBundleModeCreationParams & Params)
```

AST · строки 28–36

```
29 Инициализирует — :ISceneOutlinerMode(Params.SceneOutliner)
31 Записывает в Commands значение MakeShareable(new FUICommandList())
32 Вызывает Commands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FUIAction( FExecuteAction::CreateRaw(this, &FContentBundleMode::FindInContentBrowser), FCanExecuteAction::CreateRaw(this, &FContentBundleMode::CanFindInContentBrowser) ))
```

<a id="sym-1149754"></a>

## FContentBundleMode::~FContentBundleMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 38 · function

```
FContentBundleMode::~FContentBundleMode()
```

Передаёт управление UnregisterContextMenu без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает UnregisterContextMenu()
```

<a id="sym-1149755"></a>

## FContentBundleMode::Rebuild

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 43 · function

```
void FContentBundleMode::Rebuild()
```

AST · строки 43–46

```
45 Записывает в Hierarchy значение CreateHierarchy()
```

<a id="sym-1149756"></a>

## FContentBundleMode::CreateContextMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 48 · function

```
TSharedPtr<SWidget> FContentBundleMode::CreateContextMenu()
```

AST · строки 48–75

```
50 Вызывает RegisterContextMenu()
52 Объявляет — FSceneOutlinerItemSelection ItemSelection(SceneOutliner->GetSelection());
54 Объявляет — USceneOutlinerMenuContext* ContextObject = NewObject<USceneOutlinerMenuContext>();
55 Записывает в ContextObject->SceneOutliner значение StaticCastSharedRef<SSceneOutliner>(SceneOutliner->AsShared())
56 Записывает в ContextObject->bShowParentTree значение SceneOutliner->GetSharedData().bShowParentTree
57 Записывает в ContextObject->NumSelectedItems значение ItemSelection.Num()
58 Объявляет — FToolMenuContext Context(ContextObject);
60 Объявляет — FName MenuName = ContentBundleOutlinerPrivate::DefaultContextMenuName;
61 Вызывает SceneOutliner->GetSharedData().ModifyContextMenu.ExecuteIfBound(MenuName, Context)
64 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
65 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
66 Перебор — for (const FToolMenuSection& Section : Menu->Sections)
68   Если (Section.Blocks.Num() > 0)
70     Возвращает ToolMenus->GenerateWidget(Menu)
74 Возвращает nullptr
```

<a id="sym-1149757"></a>

## FContentBundleMode::CreateHierarchy

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 77 · function

```
TUniquePtr<ISceneOutlinerHierarchy> FContentBundleMode::CreateHierarchy()
```

AST · строки 77–81

```
79 Объявляет — TUniquePtr<FContentBundleHiearchy> ContentBundleHierarchy = FContentBundleHiearchy::Create(this);
80 Возвращает ContentBundleHierarchy
```

<a id="sym-1149758"></a>

## FContentBundleMode::OnItemDoubleClick

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 83 · function

```
void FContentBundleMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 83–89

```
85 Если (FContentBundleTreeItem* ContentBundleTreeItem = Item->CastTo<FContentBundleTreeItem>())
87   Вызывает ToggleContentBundleActivation(ContentBundleTreeItem->GetContentBundleEditor())
```

<a id="sym-1149759"></a>

## FContentBundleMode::OnKeyDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 91 · function

```
FReply FContentBundleMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 91–105

```
93 Если (InKeyEvent.GetKey() == EKeys::F5)
95   Вызывает SceneOutliner->FullRefresh()
96   Возвращает FReply::Handled()
99 Если (Commands->ProcessCommandBindings(InKeyEvent))
101   Возвращает FReply::Handled()
104 Возвращает FReply::Unhandled()
```

<a id="sym-1149760"></a>

## FContentBundleMode::GetEditingWorld

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 107 · function

```
UWorld * FContentBundleMode::GetEditingWorld() const
```

AST · строки 107–122

```
109 Если (UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get())
111   Если (UWorld* SubsystemWorld = ContentBundleEditorSubsystem->GetWorld())
113     Объявляет — ULevel* CurrentLevel = SubsystemWorld->GetCurrentLevel();
114     Если (CurrentLevel != nullptr)
116       Возвращает CurrentLevel->GetTypedOuter<UWorld>()
121 Возвращает nullptr
```

<a id="sym-1149761"></a>

## FContentBundleMode::FindInContentBrowser

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 124 · function

```
void FContentBundleMode::FindInContentBrowser()
```

AST · строки 124–144

```
126 Если (SceneOutliner)
128   Объявляет — TArray<UObject*> Objects;
129   Вызывает SceneOutliner->GetSelection().ForEachItem<FContentBundleTreeItem>([&Objects](const FContentBundleTreeItem& Item) { if (TSharedPtr<FContentBundleEditor> ContentBundleEditor = Item.GetContentBundleEditorPin()) { if (UDataAsset* DataAsset = ContentBundleEditor->GetDescriptor()->GetTypedOuter<UDataAsset>()) { Objects.Add(DataAsset); } } })
139   Если (!Objects.IsEmpty())
141     Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1149762"></a>

## FContentBundleMode::FindInContentBrowser::__anonbd75377e0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 130 · function

```
FContentBundleMode::FindInContentBrowser::__anonbd75377e0102(const FContentBundleTreeItem& Item)
```

Лямбда AST · строки 130–138

```
129 Захват лямбды — [&Objects]
131 Если (TSharedPtr<FContentBundleEditor> ContentBundleEditor = Item.GetContentBundleEditorPin())
133   Если (UDataAsset* DataAsset = ContentBundleEditor->GetDescriptor()->GetTypedOuter<UDataAsset>())
135     Вызывает Objects.Add(DataAsset)
```

<a id="sym-1149763"></a>

## FContentBundleMode::CanFindInContentBrowser

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 146 · function

```
bool FContentBundleMode::CanFindInContentBrowser() const
```

AST · строки 146–149

```
148 Возвращает SceneOutliner && SceneOutliner->GetSelection().Has<FContentBundleTreeItem>()
```

<a id="sym-1149764"></a>

## FContentBundleMode::RegisterContextMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 151 · function

```
void FContentBundleMode::RegisterContextMenu()
```

AST · строки 151–317

```
153 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
155 Если (!ToolMenus->IsMenuRegistered(ContentBundleOutlinerPrivate::DefaultContextBaseMenuName))
157   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(ContentBundleOutlinerPrivate::DefaultContextBaseMenuName);
159   Вызывает Menu->AddDynamicSection("ContentBundleDynamicSection", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>(); if (!Context || !Context->SceneOutliner.IsValid()) { return; } SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get(); { FToolMenuSection& Section = InMenu->AddSection("ContentBundleActorEditorContext", LOCTEXT("ContentBundleActorEditorContext", "Actor Editor Context")); Section.AddMenuEntry("MakeCurrentContentBundle", LOCTEXT("MakeCurrentContentBundle", "Make Current Content Bundle"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner]() { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor && !SelectedContentBundleEditor->IsBeingEdited()) { ToggleContentBundleActivation(SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor && !SelectedContentBundleEditor->IsBeingEdited()) { return !UDataLayerEditorSubsystem::Get()->GetActorEditorContextCurrentExternalDataLayer(); } return false; }) )); Section.AddMenuEntry("ClearCurrentContentBundle", LOCTEXT("ClearCurrentContentBundle", "Clear Current Content Bundle"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner]() { UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get(); if (ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle()) { if (UContentBundleEditingSubmodule* ContentBundleEditingSubModule = ContentBundleEditorSubsystem->GetEditingSubmodule()) { const FScopedTransaction Transaction(LOCTEXT("ClearCurrentContentBundle", "Clear Current Content Bundle")); ContentBundleEditingSubModule->DeactivateCurrentContentBundleEditing(); } } }), FCanExecuteAction::CreateLambda([this, SceneOutliner] { UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get(); return ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle(); }) )); } { FToolMenuSection& Section = InMenu->AddSection("ContentBundleSection", LOCTEXT("ContentBundle", "Content Bundle")); Section.AddMenuEntry("InjectBaseContentMenuEntry", LOCTEXT("InjectBaseContent", "Inject Base Content"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { if (TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner)) { SelectedContentBundleEditor->InjectBaseContent(); } }), FCanExecuteAction::CreateLambda([this, SceneOutliner] { return false; }) )); } { FToolMenuSection& Section = InMenu->AddSection("AssetOptionsSection", LOCTEXT("AssetOptionsText", "Asset Options")); Section.AddMenuEntryWithCommandList(FGlobalEditorCommonCommands::Get().FindInContentBrowser, Commands); } { FToolMenuSection& Section = InMenu->AddSection("ContentBundleLoadingSection", LOCTEXT("Loading", "Loading")); Section.AddMenuEntry("LoadActorsEntry", LOCTEXT("LoadActors", "Load Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->ReferenceAllActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) )); Section.AddMenuEntry("UnloadActorsEntry", LOCTEXT("UnloadActors", "Unload Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->UnreferenceAllActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) )); } { FToolMenuSection& Section = InMenu->AddSection("ContentBundleSelectionSection", LOCTEXT("Selection", "Selection")); Section.AddMenuEntry("SelectActorsEntry", LOCTEXT("SelectActors", "Select Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->SelectActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) )); Section.AddMenuEntry("DeselectActorsEntry", LOCTEXT("DeselectActors", "Deselect Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->DeselectActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) )); } }))
313 Если (!ToolMenus->IsMenuRegistered(ContentBundleOutlinerPrivate::DefaultContextMenuName))
315   Вызывает ToolMenus->RegisterMenu(ContentBundleOutlinerPrivate::DefaultContextMenuName, ContentBundleOutlinerPrivate::DefaultContextBaseMenuName)
```

<a id="sym-1149765"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 160 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202(UToolMenu* InMenu)
```

Лямбда AST · строки 160–310

```
159 Захват лямбды — [this]
161 Объявляет — USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>();
162 Если (!Context || !Context->SceneOutliner.IsValid())
164   Завершает вызов без значения
167 Объявляет — SSceneOutliner* SceneOutliner = Context->SceneOutliner.Pin().Get();
170 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ContentBundleActorEditorContext", LOCTEXT("ContentBundleActorEditorContext", "Actor Editor Context"));
172 Вызывает Section.AddMenuEntry("MakeCurrentContentBundle", LOCTEXT("MakeCurrentContentBundle", "Make Current Content Bundle"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner]() { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor && !SelectedContentBundleEditor->IsBeingEdited()) { ToggleContentBundleActivation(SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor && !SelectedContentBundleEditor->IsBeingEdited()) { return !UDataLayerEditorSubsystem::Get()->GetActorEditorContextCurrentExternalDataLayer(); } return false; }) ))
193 Вызывает Section.AddMenuEntry("ClearCurrentContentBundle", LOCTEXT("ClearCurrentContentBundle", "Clear Current Content Bundle"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner]() { UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get(); if (ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle()) { if (UContentBundleEditingSubmodule* ContentBundleEditingSubModule = ContentBundleEditorSubsystem->GetEditingSubmodule()) { const FScopedTransaction Transaction(LOCTEXT("ClearCurrentContentBundle", "Clear Current Content Bundle")); ContentBundleEditingSubModule->DeactivateCurrentContentBundleEditing(); } } }), FCanExecuteAction::CreateLambda([this, SceneOutliner] { UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get(); return ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle(); }) ))
216 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ContentBundleSection", LOCTEXT("ContentBundle", "Content Bundle"));
218 Вызывает Section.AddMenuEntry("InjectBaseContentMenuEntry", LOCTEXT("InjectBaseContent", "Inject Base Content"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { if (TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner)) { SelectedContentBundleEditor->InjectBaseContent(); } }), FCanExecuteAction::CreateLambda([this, SceneOutliner] { return false; }) ))
235 Объявляет — FToolMenuSection& Section = InMenu->AddSection("AssetOptionsSection", LOCTEXT("AssetOptionsText", "Asset Options"));
236 Вызывает Section.AddMenuEntryWithCommandList(FGlobalEditorCommonCommands::Get().FindInContentBrowser, Commands)
240 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ContentBundleLoadingSection", LOCTEXT("Loading", "Loading"));
242 Вызывает Section.AddMenuEntry("LoadActorsEntry", LOCTEXT("LoadActors", "Load Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->ReferenceAllActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) ))
258 Вызывает Section.AddMenuEntry("UnloadActorsEntry", LOCTEXT("UnloadActors", "Unload Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->UnreferenceAllActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) ))
276 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ContentBundleSelectionSection", LOCTEXT("Selection", "Selection"));
278 Вызывает Section.AddMenuEntry("SelectActorsEntry", LOCTEXT("SelectActors", "Select Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->SelectActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) ))
294 Вызывает Section.AddMenuEntry("DeselectActorsEntry", LOCTEXT("DeselectActors", "Deselect Actors"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SceneOutliner] { TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner); if (SelectedContentBundleEditor != nullptr) { UContentBundleEditorSubsystem::Get()->DeselectActors(*SelectedContentBundleEditor); } }), FCanExecuteAction::CreateLambda([this] { return true; }) ))
```

<a id="sym-1149766"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 175 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0302()
```

Лямбда AST · строки 175–181

```
174 Захват лямбды — [this, SceneOutliner]
176 Объявляет — TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner);
177 Если (SelectedContentBundleEditor && !SelectedContentBundleEditor->IsBeingEdited())
179   Вызывает ToggleContentBundleActivation(SelectedContentBundleEditor)
```

<a id="sym-1149767"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 183 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0402
```

Лямбда AST · строки 183–190

```
182 Захват лямбды — [this, SceneOutliner]
184 Объявляет — TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner);
185 Если (SelectedContentBundleEditor && !SelectedContentBundleEditor->IsBeingEdited())
187   Возвращает !UDataLayerEditorSubsystem::Get()->GetActorEditorContextCurrentExternalDataLayer()
189 Возвращает false
```

<a id="sym-1149768"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 196 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0502()
```

Лямбда AST · строки 196–206

```
195 Захват лямбды — [this, SceneOutliner]
197 Объявляет — UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get();
198 Если (ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle())
200   Если (UContentBundleEditingSubmodule* ContentBundleEditingSubModule = ContentBundleEditorSubsystem->GetEditingSubmodule())
202     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ClearCurrentContentBundle", "Clear Current Content Bundle"));
203     Вызывает ContentBundleEditingSubModule->DeactivateCurrentContentBundleEditing()
```

<a id="sym-1149769"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 208 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0602
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — [this, SceneOutliner]
209 Объявляет — UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get();
210 Возвращает ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle()
```

<a id="sym-1149770"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 221 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0702
```

Лямбда AST · строки 221–226

```
220 Захват лямбды — [this, SceneOutliner]
222 Если (TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner))
224   Вызывает SelectedContentBundleEditor->InjectBaseContent()
```

<a id="sym-1149771"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 228 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0802
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [this, SceneOutliner]
229 Возвращает false
```

<a id="sym-1149772"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 245 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0902
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [this, SceneOutliner]
246 Объявляет — TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner);
247 Если (SelectedContentBundleEditor != nullptr)
249   Вызывает UContentBundleEditorSubsystem::Get()->ReferenceAllActors(*SelectedContentBundleEditor)
```

<a id="sym-1149773"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 253 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0a02
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [this]
254 Возвращает true
```

<a id="sym-1149774"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 261 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0b02
```

Лямбда AST · строки 261–267

```
260 Захват лямбды — [this, SceneOutliner]
262 Объявляет — TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner);
263 Если (SelectedContentBundleEditor != nullptr)
265   Вызывает UContentBundleEditorSubsystem::Get()->UnreferenceAllActors(*SelectedContentBundleEditor)
```

<a id="sym-1149775"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 269 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0c02
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Возвращает true
```

<a id="sym-1149776"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 281 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0d02
```

Лямбда AST · строки 281–287

```
280 Захват лямбды — [this, SceneOutliner]
282 Объявляет — TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner);
283 Если (SelectedContentBundleEditor != nullptr)
285   Вызывает UContentBundleEditorSubsystem::Get()->SelectActors(*SelectedContentBundleEditor)
```

<a id="sym-1149777"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0e02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 289 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0e02
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [this]
290 Возвращает true
```

<a id="sym-1149778"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0f02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 297 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e0f02
```

Лямбда AST · строки 297–303

```
296 Захват лямбды — [this, SceneOutliner]
298 Объявляет — TSharedPtr<FContentBundleEditor> SelectedContentBundleEditor = GetSelectedContentBundlePin(SceneOutliner);
299 Если (SelectedContentBundleEditor != nullptr)
301   Вызывает UContentBundleEditorSubsystem::Get()->DeselectActors(*SelectedContentBundleEditor)
```

<a id="sym-1149779"></a>

## FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e1002

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 305 · function

```
FContentBundleMode::RegisterContextMenu::__anonbd75377e0202::__anonbd75377e1002
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this]
306 Возвращает true
```

<a id="sym-1149780"></a>

## FContentBundleMode::UnregisterContextMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 319 · function

```
void FContentBundleMode::UnregisterContextMenu()
```

AST · строки 319–324

```
321 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
322 Вызывает ToolMenus->RemoveMenu(ContentBundleOutlinerPrivate::DefaultContextBaseMenuName)
323 Вызывает ToolMenus->RemoveMenu(ContentBundleOutlinerPrivate::DefaultContextMenuName)
```

<a id="sym-1149781"></a>

## FContentBundleMode::ToggleContentBundleActivation

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 326 · function

```
void FContentBundleMode::ToggleContentBundleActivation(const TWeakPtr<FContentBundleEditor> & ContentBundle)
```

AST · строки 326–350

```
328 Если (UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get())
330   Если (UContentBundleEditingSubmodule* ContentBundleEditingSubModule = ContentBundleEditorSubsystem->GetEditingSubmodule())
332     Если (TSharedPtr<FContentBundleEditor> ContentBundlePin = ContentBundle.Pin())
334       Если (ContentBundlePin->IsBeingEdited())
336         Объявляет — const FScopedTransaction Transaction(LOCTEXT("ClearCurrentContentBundle", "Clear Current Content Bundle"));
337         Вызывает ContentBundleEditingSubModule->DeactivateCurrentContentBundleEditing()
339       Иначе
341         Если (!UDataLayerEditorSubsystem::Get()->GetActorEditorContextCurrentExternalDataLayer())
343           Объявляет — const FScopedTransaction Transaction(LOCTEXT("MakeCurrentContentBundle", "Make Current Content Bundle"));
344           Вызывает ContentBundleEditingSubModule->ActivateContentBundleEditing(ContentBundlePin)
```

<a id="sym-1149782"></a>

## FContentBundleMode::GetSelectedContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 352 · function

```
TWeakPtr<FContentBundleEditor> FContentBundleMode::GetSelectedContentBundle(SSceneOutliner * InSceneOutliner) const
```

AST · строки 352–364

```
354 Объявляет — FSceneOutlinerItemSelection ItemSelection(InSceneOutliner->GetSelection());
356 Объявляет — TArray<FContentBundleTreeItem*> SelectedContentBundles;
357 Вызывает ItemSelection.Get<FContentBundleTreeItem>(SelectedContentBundles)
359 Объявляет — TArray<TWeakPtr<FContentBundleEditor>> ValidSelectedContentBundle;
360 Вызывает Algo::TransformIf(SelectedContentBundles, ValidSelectedContentBundle, [](const auto Item) { return Item && Item->IsValid(); }, [](const auto Item) { return Item->GetContentBundleEditor(); })
362 Вызывает check(ValidSelectedContentBundle.Num() == 1 || ValidSelectedContentBundle.IsEmpty())
363 Возвращает ValidSelectedContentBundle.IsEmpty() ? nullptr : ValidSelectedContentBundle[0]
```

<a id="sym-1149783"></a>

## FContentBundleMode::GetSelectedContentBundle::__anonbd75377e1102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 360 · function

```
FContentBundleMode::GetSelectedContentBundle::__anonbd75377e1102(const auto Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1149783)

<a id="sym-1149784"></a>

## FContentBundleMode::GetSelectedContentBundle::__anonbd75377e1202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 360 · function

```
FContentBundleMode::GetSelectedContentBundle::__anonbd75377e1202(const auto Item)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1149784)

<a id="sym-1149785"></a>

## FContentBundleMode::GetSelectedContentBundlePin

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleMode.cpp, строка 366 · function

```
TSharedPtr<FContentBundleEditor> FContentBundleMode::GetSelectedContentBundlePin(SSceneOutliner * InSceneOutliner) const
```

AST · строки 366–369

```
368 Возвращает GetSelectedContentBundle(InSceneOutliner).Pin()
```

<a id="sym-1149786"></a>

## FContentBundleOutlinerStatusColumn::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.cpp, строка 22 · function

```
FName FContentBundleOutlinerStatusColumn::GetID()
```

AST · строки 22–25

```
24 Возвращает ContentBundleOutlinerPrivate::ContentBundleOutlinerStatus
```

<a id="sym-1149787"></a>

## FContentBundleOutlinerStatusColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.cpp, строка 27 · function

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerStatusColumn::ConstructHeaderRowColumn()
```

AST · строки 27–40

```
29 Возвращает SHeaderRow::Column(GetColumnID()) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(FText::FromName(GetColumnID())) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .Text(LOCTEXT("ContentBundleOutlinerStatus", "Status")) ]
```

<a id="sym-1149788"></a>

## FContentBundleOutlinerStatusColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.cpp, строка 42 · function

```
const TSharedRef<SWidget> FContentBundleOutlinerStatusColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 42–76

```
44 Если (FContentBundleTreeItem* ContentBundleTreeItem = TreeItem->CastTo<FContentBundleTreeItem>())
46   Объявляет — TWeakPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleTreeItem->GetContentBundleEditor();
47   Если (ContentBundleEditor != nullptr)
49     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([ContentBundleTreeItem] { TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin(); if (ContentBundleEditorPin != nullptr) { if (ContentBundleEditorPin->GetStatus() == EContentBundleStatus::FailedToInject) { return FText::Format(LOCTEXT("ConsultLogForErrors", "{0} (Consult Log For Errors)"), UEnum::GetDisplayValueAsText(ContentBundleEditorPin->GetStatus())); } return UEnum::GetDisplayValueAsText(ContentBundleEditorPin->GetStatus()); } return UEnum::GetDisplayValueAsText(EContentBundleStatus::Unknown); }) .ColorAndOpacity(MakeAttributeLambda([ContentBundleTreeItem] { return ContentBundleTreeItem->GetItemColor(); })) ]
75 Возвращает SNullWidget::NullWidget
```

<a id="sym-1149789"></a>

## FContentBundleOutlinerStatusColumn::ConstructRowWidget::__anon81aa59eb0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.cpp, строка 57 · function

```
FContentBundleOutlinerStatusColumn::ConstructRowWidget::__anon81aa59eb0102
```

Лямбда AST · строки 57–70

```
56 Захват лямбды — [ContentBundleTreeItem]
58 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleTreeItem->GetContentBundleEditorPin();
59 Если (ContentBundleEditorPin != nullptr)
61   Если (ContentBundleEditorPin->GetStatus() == EContentBundleStatus::FailedToInject)
63     Возвращает FText::Format(LOCTEXT("ConsultLogForErrors", "{0} (Consult Log For Errors)"), UEnum::GetDisplayValueAsText(ContentBundleEditorPin->GetStatus()))
66   Возвращает UEnum::GetDisplayValueAsText(ContentBundleEditorPin->GetStatus())
69 Возвращает UEnum::GetDisplayValueAsText(EContentBundleStatus::Unknown)
```

<a id="sym-1149790"></a>

## FContentBundleOutlinerStatusColumn::ConstructRowWidget::__anon81aa59eb0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.cpp, строка 71 · function

```
FContentBundleOutlinerStatusColumn::ConstructRowWidget::__anon81aa59eb0202
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [ContentBundleTreeItem]
71 Возвращает ContentBundleTreeItem->GetItemColor()
```

<a id="sym-1149791"></a>

## FContentBundleTreeItem::FContentBundleTreeItem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 15 · function

```
FContentBundleTreeItem::FContentBundleTreeItem(const FInitializationValues & InitializationValues)
```

AST · строки 15–21

```
16 Инициализирует — : ISceneOutlinerTreeItem(Type) , ContentBundleEditor(InitializationValues.ContentBundleEditor) , Mode(InitializationValues.Mode)
19 Пустое тело функции.
```

<a id="sym-1149792"></a>

## FContentBundleTreeItem::IsValid

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 23 · function

```
bool FContentBundleTreeItem::IsValid() const
```

Возвращает результат ContentBundleEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает ContentBundleEditor.IsValid()
```

<a id="sym-1149793"></a>

## FContentBundleTreeItem::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 28 · function

```
FSceneOutlinerTreeItemID FContentBundleTreeItem::GetID() const
```

AST · строки 28–37

```
30 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleEditor.Pin();
31 Если (ContentBundleEditorPin != nullptr)
33   Возвращает FSceneOutlinerTreeItemID(ContentBundleEditorPin->GetTreeItemID())
36 Возвращает FSceneOutlinerTreeItemID()
```

<a id="sym-1149794"></a>

## FContentBundleTreeItem::GetDisplayString

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 39 · function

```
FString FContentBundleTreeItem::GetDisplayString() const
```

AST · строки 39–48

```
41 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleEditor.Pin();
42 Если (ContentBundleEditorPin != nullptr)
44   Возвращает FString::Printf(TEXT("%s%s"), *ContentBundleEditorPin->GetDisplayName(), ContentBundleEditorPin->IsBeingEdited() ? TEXT(" (Current)") : TEXT(""))
47 Возвращает LOCTEXT("ContentBundleMissingForTreeItem", "(Invalid Content Bundle)").ToString()
```

<a id="sym-1149795"></a>

## FContentBundleTreeItem::CanInteract

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 50 · function

```
bool FContentBundleTreeItem::CanInteract() const
```

AST · строки 50–59

```
52 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleEditor.Pin();
53 Если (ContentBundleEditorPin != nullptr)
55   Возвращает ContentBundleEditorPin->GetInjectedWorld() == Mode.GetEditingWorld()
58 Возвращает false
```

<a id="sym-1149796"></a>

## FContentBundleTreeItem::GenerateLabelWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 61 · function

```
TSharedRef<SWidget> FContentBundleTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 61–74

```
63 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { return FText::FromString(GetDisplayString()); })) .ColorAndOpacity(MakeAttributeLambda([this] { return GetItemColor(); })) ]
```

<a id="sym-1149797"></a>

## FContentBundleTreeItem::GenerateLabelWidget::__anon34b466980102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 68 · function

```
FContentBundleTreeItem::GenerateLabelWidget::__anon34b466980102
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Возвращает FText::FromString(GetDisplayString())
```

<a id="sym-1149798"></a>

## FContentBundleTreeItem::GenerateLabelWidget::__anon34b466980202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 70 · function

```
FContentBundleTreeItem::GenerateLabelWidget::__anon34b466980202
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Возвращает GetItemColor()
```

<a id="sym-1149799"></a>

## FContentBundleTreeItem::GetItemColor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.cpp, строка 76 · function

```
FSlateColor FContentBundleTreeItem::GetItemColor() const
```

AST · строки 76–93

```
78 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundleEditor.Pin();
79 Если (ContentBundleEditorPin != nullptr)
81   Если (!CanInteract())
83     Возвращает FSlateColor(FSceneOutlinerCommonLabelData::DarkColor)
86   Если (ContentBundleEditorPin->IsBeingEdited())
88     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
92 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1149800"></a>

## SContentBundleOutliner::SelectContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/Outliner/SContentBundleOutliner.cpp, строка 7 · function

```
void SContentBundleOutliner::SelectContentBundle(const TWeakPtr<FContentBundleEditor> & ContentBundle)
```

AST · строки 7–18

```
9 Объявляет — TSharedPtr<FContentBundleEditor> ContentBundleEditorPin = ContentBundle.Pin();
10 Если (ContentBundleEditorPin != nullptr)
12   Объявляет — FSceneOutlinerTreeItemPtr Item = GetTreeItem(FSceneOutlinerTreeItemID(ContentBundleEditorPin->GetTreeItemID()));
13   Если (Item->IsValid())
15     Вызывает SetItemSelection(Item, true, ESelectInfo::Direct)
```

<a id="sym-1149801"></a>

## SContentBundleBrowser::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 27 · function

```
void SContentBundleBrowser::Construct(const FArguments & InArgs)
```

AST · строки 27–60

```
29 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
30 Записывает в InitOptions.bShowHeaderRow значение true
31 Записывает в InitOptions.bShowParentTree значение true
32 Записывает в InitOptions.bShowCreateNewFolder значение false
33 Записывает в InitOptions.bShowTransient значение true
34 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this](SSceneOutliner* Outliner) { return new FContentBundleMode(FContentBundleModeCreationParams(Outliner)); })
35 Вызывает InitOptions.ColumnMap.Add(FContentBundleOutlinerClientColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, ContentBundleOutlinerPrivate::EColumnPriority::Client, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FContentBundleOutlinerClientColumn(InSceneOutliner)); }), true))
36 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, ContentBundleOutlinerPrivate::EColumnPriority::BuiltIn))
37 Вызывает InitOptions.ColumnMap.Add(FContentBundleOutlinerStatusColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, ContentBundleOutlinerPrivate::EColumnPriority::Status, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FContentBundleOutlinerStatusColumn(InSceneOutliner)); }), false))
38 Вызывает InitOptions.ColumnMap.Add(FContentBundleOutlinerEditingColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, ContentBundleOutlinerPrivate::EColumnPriority::Editing, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FContentBundleOutlinerEditingColumn(InSceneOutliner)); }), false))
39 Вызывает InitOptions.ColumnMap.Add(FContentBundleOutlinerActorCountColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, ContentBundleOutlinerPrivate::EColumnPriority::ActorCount, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FContentBundleOutlinerActorCountColumn(InSceneOutliner)); }), false))
41 Записывает в ContentBundleOutliner значение SNew(SContentBundleOutliner, InitOptions) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
44 Операция — ChildSlot [ SAssignNew(ContentAreaBox, SVerticalBox) .IsEnabled_Lambda([]() { UWorldPartition* WorldPartition = GWorld ? GWorld->GetWorldPartition() : nullptr; return WorldPartition && WorldPartition->IsContentBundleEnabled(); }) ]
54 Операция — ContentAreaBox->AddSlot() .AutoHeight() .FillHeight(1.0f) [ ContentBundleOutliner.ToSharedRef() ]
```

<a id="sym-1149802"></a>

## SContentBundleBrowser::Construct::__anon0ff2a42f0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 34 · function

```
SContentBundleBrowser::Construct::__anon0ff2a42f0102(SSceneOutliner* Outliner)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Возвращает new FContentBundleMode(FContentBundleModeCreationParams(Outliner))
```

<a id="sym-1149803"></a>

## SContentBundleBrowser::Construct::__anon0ff2a42f0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 35 · function

```
SContentBundleBrowser::Construct::__anon0ff2a42f0202(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает MakeShareable(new FContentBundleOutlinerClientColumn(InSceneOutliner))
```

<a id="sym-1149804"></a>

## SContentBundleBrowser::Construct::__anon0ff2a42f0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 37 · function

```
SContentBundleBrowser::Construct::__anon0ff2a42f0302(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает MakeShareable(new FContentBundleOutlinerStatusColumn(InSceneOutliner))
```

<a id="sym-1149805"></a>

## SContentBundleBrowser::Construct::__anon0ff2a42f0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 38 · function

```
SContentBundleBrowser::Construct::__anon0ff2a42f0402(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает MakeShareable(new FContentBundleOutlinerEditingColumn(InSceneOutliner))
```

<a id="sym-1149806"></a>

## SContentBundleBrowser::Construct::__anon0ff2a42f0502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 39 · function

```
SContentBundleBrowser::Construct::__anon0ff2a42f0502(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает MakeShareable(new FContentBundleOutlinerActorCountColumn(InSceneOutliner))
```

<a id="sym-1149807"></a>

## SContentBundleBrowser::Construct::__anon0ff2a42f0602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 48 · function

```
SContentBundleBrowser::Construct::__anon0ff2a42f0602()
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — []
49 Объявляет — UWorldPartition* WorldPartition = GWorld ? GWorld->GetWorldPartition() : nullptr;
50 Возвращает WorldPartition && WorldPartition->IsContentBundleEnabled()
```

<a id="sym-1149808"></a>

## SContentBundleBrowser::SelectContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartition/ContentBundle/SContentBundleBrowser.cpp, строка 62 · function

```
void SContentBundleBrowser::SelectContentBundle(const TWeakPtr<FContentBundleEditor> & ContentBundle)
```

Передаёт управление ContentBundleOutliner->SelectContentBundle с аргументами ContentBundle. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает ContentBundleOutliner->SelectContentBundle(ContentBundle)
```

<a id="sym-1149809"></a>

## FExternalDataLayerUIDStructCustomization::CustomizeHeader

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/ExternalDataLayerUIDStructCustomization.cpp, строка 11 · function

```
void FExternalDataLayerUIDStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 11–43

```
13 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ // text box SNew(STextBlock) .IsEnabled(false) .Text_Lambda([StructPropertyHandle]() { TArray<void*> RawData; StructPropertyHandle->AccessRawData(RawData); if (RawData.Num() != 1) { return LOCTEXT("MultipleValues", "Multiple Values"); } if (RawData[0] == nullptr) { return FText::GetEmpty(); } return FText::FromString(*((FExternalDataLayerUID*)RawData[0])->ToString()); }) ] ]
```

<a id="sym-1149810"></a>

## FExternalDataLayerUIDStructCustomization::CustomizeHeader::__anond68585340102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/ExternalDataLayerUIDStructCustomization.cpp, строка 28 · function

```
FExternalDataLayerUIDStructCustomization::CustomizeHeader::__anond68585340102()
```

Лямбда AST · строки 28–40

```
27 Захват лямбды — [StructPropertyHandle]
29 Объявляет — TArray<void*> RawData;
30 Вызывает StructPropertyHandle->AccessRawData(RawData)
31 Если (RawData.Num() != 1)
33   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
35 Если (RawData[0] == nullptr)
37   Возвращает FText::GetEmpty()
39 Возвращает FText::FromString(*((FExternalDataLayerUID*)RawData[0])->ToString())
```

<a id="sym-1149811"></a>

## FExternalDataLayerUIDStructCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/ExternalDataLayerUIDStructCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FExternalDataLayerUIDStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FExternalDataLayerUIDStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FExternalDataLayerUIDStructCustomization)
```

<a id="sym-1149812"></a>

## FExternalDataLayerUIDStructCustomization::CustomizeHeader

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/ExternalDataLayerUIDStructCustomization.h, строка 22 · prototype

```
void FExternalDataLayerUIDStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149809)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1149813"></a>

## FExternalDataLayerUIDStructCustomization::CustomizeChildren

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/ExternalDataLayerUIDStructCustomization.h, строка 23 · function

```
void FExternalDataLayerUIDStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1149814"></a>

## FWorldDataLayersActorDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FWorldDataLayersActorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FWorldDataLayersActorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable( new FWorldDataLayersActorDetails)
```

<a id="sym-1149815"></a>

## FWorldDataLayersActorDetails::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.cpp, строка 18 · function

```
void FWorldDataLayersActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–45

```
20 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
21 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
22 Если (AWorldDataLayers* CustomizedWorldDataLayers = (CustomizedObjects.Num() == 1) ? Cast<AWorldDataLayers>(CustomizedObjects[0]) : nullptr)
24   Если (ULevel* CustomizedLevel = CustomizedWorldDataLayers->GetLevel())
26     Объявляет — IDetailCategoryBuilder& WorldCategory = DetailBuilder.EditCategory("World");
27     Операция — WorldCategory.AddCustomRow(LOCTEXT("UseExternalPackageDataLayerInstancesRow", "UseExternalPackageDataLayerInstances"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("UseExternalPackageDataLayerInstances", "Use External Package Data Layer Instances")) .ToolTipText(LOCTEXT("UseExternalPackageDataLayerInstances_ToolTip", "Use External Package Data Layer Instances, data layer instances will be stored in their own external package.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FWorldDataLayersActorDetails::UseExternalPackageDataLayerInstancesEnabled, CustomizedWorldDataLayers) ] .ValueContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FWorldDataLayersActorDetails::OnUseExternalPackageDataLayerInstancesChanged, CustomizedWorldDataLayers) .IsChecked(this, &FWorldDataLayersActorDetails::IsUseExternalPackageDataLayerInstancesChecked, CustomizedWorldDataLayers) .IsEnabled(this, &FWorldDataLayersActorDetails::UseExternalPackageDataLayerInstancesEnabled, CustomizedWorldDataLayers) ]
```

<a id="sym-1149816"></a>

## FWorldDataLayersActorDetails::UseExternalPackageDataLayerInstancesEnabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.cpp, строка 47 · function

```
bool FWorldDataLayersActorDetails::UseExternalPackageDataLayerInstancesEnabled(AWorldDataLayers * WorldDataLayers) const
```

AST · строки 47–50

```
49 Возвращает WorldDataLayers && WorldDataLayers->SupportsExternalPackageDataLayerInstances()
```

<a id="sym-1149817"></a>

## FWorldDataLayersActorDetails::IsUseExternalPackageDataLayerInstancesChecked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.cpp, строка 52 · function

```
ECheckBoxState FWorldDataLayersActorDetails::IsUseExternalPackageDataLayerInstancesChecked(AWorldDataLayers * WorldDataLayers) const
```

AST · строки 52–55

```
54 Возвращает WorldDataLayers && WorldDataLayers->IsUsingExternalPackageDataLayerInstances() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1149818"></a>

## FWorldDataLayersActorDetails::OnUseExternalPackageDataLayerInstancesChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.cpp, строка 57 · function

```
void FWorldDataLayersActorDetails::OnUseExternalPackageDataLayerInstancesChanged(ECheckBoxState BoxState,AWorldDataLayers * WorldDataLayers)
```

AST · строки 57–63

```
59 Если (WorldDataLayers)
61   Вызывает WorldDataLayers->SetUseExternalPackageDataLayerInstances(BoxState == ECheckBoxState::Checked, /*bInteractiveMode*/ true)
```

<a id="sym-1149819"></a>

## FWorldDataLayersActorDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FWorldDataLayersActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149814)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149820"></a>

## FWorldDataLayersActorDetails::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.h, строка 19 · prototype

```
void FWorldDataLayersActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149815)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149821"></a>

## FWorldDataLayersActorDetails::UseExternalPackageDataLayerInstancesEnabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.h, строка 22 · prototype

```
bool FWorldDataLayersActorDetails::UseExternalPackageDataLayerInstancesEnabled(AWorldDataLayers * WorldDataLayers) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149816)

<a id="sym-1149822"></a>

## FWorldDataLayersActorDetails::IsUseExternalPackageDataLayerInstancesChecked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.h, строка 23 · prototype

```
ECheckBoxState FWorldDataLayersActorDetails::IsUseExternalPackageDataLayerInstancesChecked(AWorldDataLayers * WorldDataLayers) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149817)

<a id="sym-1149823"></a>

## FWorldDataLayersActorDetails::OnUseExternalPackageDataLayerInstancesChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldDataLayersActorDetails.h, строка 24 · prototype

```
void FWorldDataLayersActorDetails::OnUseExternalPackageDataLayerInstancesChanged(ECheckBoxState BoxState,AWorldDataLayers * WorldDataLayers)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149818)

<a id="sym-1149824"></a>

## FWorldPartitionDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FWorldPartitionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldPartitionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeShareable(new FWorldPartitionDetails)
```

<a id="sym-1149825"></a>

## FWorldPartitionDetails::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 32 · function

```
void FWorldPartitionDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 32–213

```
34 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
35 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
36 Вызывает check(ObjectsBeingCustomized.Num() == 1)
38 Записывает в DetailBuilder значение &InDetailBuilder
39 Записывает в WorldPartition значение CastChecked<UWorldPartition>(ObjectsBeingCustomized[0].Get())
40 Записывает в RuntimeHashClass значение (WorldPartition.IsValid() && WorldPartition->RuntimeHash) ? WorldPartition->RuntimeHash->GetClass() : nullptr
42 Объявляет — IDetailCategoryBuilder& WorldPartitionCategory = InDetailBuilder.EditCategory("WorldPartitionSetup");
45 Вызывает WorldPartitionCategory.AddCustomRow(LOCTEXT("EnableStreaming", "Enable Streaming"), false) .RowTag(TEXT("EnableStreaming")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("WorldPartitionEnableStreaming", "Enable Streaming")) .ToolTipText(LOCTEXT("WorldPartitionEnableStreaming_ToolTip", "Set the world partition enable streaming state.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(MakeAttributeLambda([this]() { return WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })) .OnCheckStateChanged(this, &FWorldPartitionDetails::HandleWorldPartitionEnableStreamingChanged) ] .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { return WorldPartition.IsValid() && WorldPartition->SupportsStreaming() ? EVisibility::Visible : EVisibility::Hidden; }))
63 Если (GetDefault<UWorldPartitionEditorSettings>()->GetAdvancedMode())
66   Операция — WorldPartitionCategory.AddCustomRow(LOCTEXT("DefaultWorldPartitionSettingsRow", "DefaultWorldPartitionSettings"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DisableWorldPartition", "Disable World Partition")) .ToolTipText(LOCTEXT("DisableWorldPartition_ToolTip", "Disable World Partition for this world, only works if streaming is disabled.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled_Lambda([this]() { return WorldPartition.IsValid() && !WorldPartition->IsStreamingEnabled(); }) .OnClicked_Lambda([this]() { if (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveWorldPartitionConfirmation", "You are about to remove world partition from the current level. Continue?")) == EAppReturnType::Yes) { FScopedTransaction Transaction(LOCTEXT("RemoveWorldPartition", "Remove World Partition")); UWorldPartition::RemoveWorldPartition(WorldPartition->GetWorld()->GetWorldSettings()); } return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("DisableButtom", "Disable")) .ToolTipText(LOCTEXT("DisableWorldPartition_ToolTip", "Disable World Partition for this world, only works if streaming is disabled.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
106 Вызывает WorldPartitionCategory.AddCustomRow(LOCTEXT("RuntimeHashClass", "Runtime Hash Class"), false) .RowTag(TEXT("RuntimeHashClass")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("WorldPartitionRuntimeHashClass", "Runtime Hash Class")) .ToolTipText(LOCTEXT("WorldPartitionRuntimeHashClass_ToolTip", "Set the world partition runtime hash class.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SClassPropertyEntryBox) .MetaClass(UWorldPartitionRuntimeHash::StaticClass()) .AllowNone(false) .HideViewOptions(true) .SelectedClass_Lambda([this]() { return RuntimeHashClass; }) .OnSetClass_Lambda([this](const UClass* Class) { HandleWorldPartitionRuntimeHashClassChanged(Class); }) ] .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { return WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled() ? EVisibility::Visible : EVisibility::Hidden; }))
127 Если (WorldPartition->RuntimeHash)
129   Объявляет — FAddPropertyParams Params;
130   Вызывает Params.HideRootObjectNode(true)
131   Вызывает Params.UniqueId(TEXT("RuntimeHash"))
133   Если (IDetailPropertyRow* RuntimeHashRow = WorldPartitionCategory.AddExternalObjects({ WorldPartition->RuntimeHash }, EPropertyLocation::Default, Params))
135     Вызывает (*RuntimeHashRow) .ShouldAutoExpand(true) .DisplayName(LOCTEXT("RuntimeHash", "Runtime Hash")) .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { return WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled() ? EVisibility::Visible : EVisibility::Hidden; }))
141   Если (!WorldPartition->RuntimeHash->SupportsHLODs())
143     Вызывает InDetailBuilder.HideProperty(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UWorldPartition, DefaultHLODLayer), UWorldPartition::StaticClass()))
149 Вызывает WorldPartitionCategory.AddCustomRow(LOCTEXT("LocallyDisableDynamicLoadingRangeScaling", "Locally Disable Dynamic Loading Range Scaling"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LocallyDisableDynamicLoadingRangeScaling", "Locally Disable Dynamic Loading Range Scaling")) .ToolTipText(LOCTEXT("LocallyDisableDynamicLoadingRangeScaling_ToolTip", "Disable Dynamic Loading Range Scaling in local user settings, without modifying the map and affecting other users.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(MakeAttributeLambda([this]() { if (WorldPartition.IsValid()) { return GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetForceDisableDynamicLoadingRangeScaling(WorldPartition->GetWorld()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; })) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { if (WorldPartition.IsValid()) { GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetForceDisableDynamicLoadingRangeScaling(WorldPartition->GetWorld(), InCheckBoxState == ECheckBoxState::Checked); } }) ] .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { return WorldPartition.IsValid() && WorldPartition->SupportsStreaming() ? EVisibility::Visible : EVisibility::Hidden; }))
179 Объявляет — UWorld* World = WorldPartition->GetWorld();
180 Объявляет — AWorldSettings* WorldSettings = (World != nullptr) ? World->GetWorldSettings() : nullptr;
181 Если (WorldSettings != nullptr)
183   Объявляет — const TSharedPtr<FStructOnScope> DataView = MakeShared<FStructOnScope>(FDynamicLoadingRangeScaling::StaticStruct(), reinterpret_cast<uint8*>(&WorldSettings->DynamicLoadingRangeScaling));
184   Объявляет — FAddPropertyParams AddParams;
185   Вызывает AddParams.CreateCategoryNodes(true)
186   Если (IDetailPropertyRow* PropertyRow = WorldPartitionCategory.AddExternalStructureProperty(DataView, NAME_None, EPropertyLocation::Advanced, AddParams))
188     Вызывает PropertyRow->IsEnabled(TAttribute<bool>::CreateLambda([this]() { if (WorldPartition.IsValid()) { return !GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetForceDisableDynamicLoadingRangeScaling(WorldPartition->GetWorld()); } return false; }))
196     Вызывает PropertyRow->Visibility(TAttribute<EVisibility>::CreateLambda([this]() { return WorldPartition.IsValid() && WorldPartition->SupportsStreaming() ? EVisibility::Visible : EVisibility::Hidden; }))
197     Вызывает PropertyRow->ShouldAutoExpand(false)
198     Вызывает PropertyRow->DisplayName(LOCTEXT("DynamicLoadingRangeScaling", "Dynamic Loading Range Scaling"))
199     Вызывает PropertyRow->ToolTip(LOCTEXT("DynamicLoadingRangeScaling_ToolTip", "Locally force disable the dynamic loading range scaling - stored in local per-user settings."))
201     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetPropertyHandle();
202     Вызывает PropertyHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateLambda([this]() { if (WorldPartition.IsValid() && WorldPartition->GetWorld()) { // Handle undo and dirty WorldPartition->GetWorld()->GetWorldSettings()->Modify(); } }))
```

<a id="sym-1149826"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 57 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0102()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this]
57 Возвращает WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1149827"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 60 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0202()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает WorldPartition.IsValid() && WorldPartition->SupportsStreaming() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1149828"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 83 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0302()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Возвращает WorldPartition.IsValid() && !WorldPartition->IsStreamingEnabled()
```

<a id="sym-1149829"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 87 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0402()
```

Лямбда AST · строки 87–94

```
86 Захват лямбды — [this]
88 Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveWorldPartitionConfirmation", "You are about to remove world partition from the current level. Continue?")) == EAppReturnType::Yes)
90   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveWorldPartition", "Remove World Partition"));
91   Вызывает UWorldPartition::RemoveWorldPartition(WorldPartition->GetWorld()->GetWorldSettings())
93 Возвращает FReply::Handled()
```

<a id="sym-1149830"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 121 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0502()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this]
121 Возвращает RuntimeHashClass
```

<a id="sym-1149831"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 122 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0602(const UClass* Class)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this]
122 Вызывает HandleWorldPartitionRuntimeHashClassChanged(Class)
```

<a id="sym-1149832"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 124 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0702()
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Возвращает WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1149833"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 138 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0802()
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Возвращает WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1149834"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 161 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0902()
```

Лямбда AST · строки 161–167

```
160 Захват лямбды — [this]
162 Если (WorldPartition.IsValid())
164   Возвращает GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetForceDisableDynamicLoadingRangeScaling(WorldPartition->GetWorld()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
166 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1149835"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 169 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0a02(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 169–174

```
168 Захват лямбды — [this]
170 Если (WorldPartition.IsValid())
172   Вызывает GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetForceDisableDynamicLoadingRangeScaling(WorldPartition->GetWorld(), InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-1149836"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 176 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0b02()
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Возвращает WorldPartition.IsValid() && WorldPartition->SupportsStreaming() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1149837"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 189 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0c02()
```

Лямбда AST · строки 189–195

```
188 Захват лямбды — [this]
190 Если (WorldPartition.IsValid())
192   Возвращает !GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetForceDisableDynamicLoadingRangeScaling(WorldPartition->GetWorld())
194 Возвращает false
```

<a id="sym-1149838"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 196 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0d02()
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [this]
196 Возвращает WorldPartition.IsValid() && WorldPartition->SupportsStreaming() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1149839"></a>

## FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0e02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 203 · function

```
FWorldPartitionDetails::CustomizeDetails::__anonb2910dbb0e02()
```

Лямбда AST · строки 203–209

```
202 Захват лямбды — [this]
204 Если (WorldPartition.IsValid() && WorldPartition->GetWorld())
207   Вызывает WorldPartition->GetWorld()->GetWorldSettings()->Modify()
```

<a id="sym-1149840"></a>

## FWorldPartitionDetails::HandleWorldPartitionEnableStreamingChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 215 · function

```
void FWorldPartitionDetails::HandleWorldPartitionEnableStreamingChanged(ECheckBoxState InCheckState)
```

AST · строки 215–243

```
217 Если (InCheckState == ECheckBoxState::Checked)
219   Если (!WorldPartition->bStreamingWasEnabled)
221     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("WorldPartitionConfirmEnableStreaming", "You are about to enable streaming for the first time, the world will be setup to stream. Continue?")) == EAppReturnType::No)
223       Завершает вызов без значения
226     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("WorldPartitionEnableStreamingDialolg", "Please refer to our documentation for how to set up streaming.\n\nWould you like to open it now? ")) == EAppReturnType::Yes)
228       Вызывает IDocumentation::Get()->Open(TEXT("world-partition-in-unreal-engine"), FDocumentationSourceInfo(TEXT("worldpartition")))
231     Записывает в WorldPartition->bStreamingWasEnabled значение true
234   Вызывает WorldPartition->SetEnableStreaming(true)
236 Иначе
238   Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("WorldPartitionConfirmDisableStreaming", "You are about to disable streaming, all actors in the world will be always loaded. Continue?")) == EAppReturnType::Yes)
240     Вызывает WorldPartition->SetEnableStreaming(false)
```

<a id="sym-1149841"></a>

## FWorldPartitionDetails::HandleWorldPartitionRuntimeHashClassChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.cpp, строка 245 · function

```
void FWorldPartitionDetails::HandleWorldPartitionRuntimeHashClassChanged(const UClass * InRuntimeHashClass)
```

AST · строки 245–261

```
247 Вызывает check(InRuntimeHashClass)
248 Вызывает check(InRuntimeHashClass->IsChildOf<UWorldPartitionRuntimeHash>())
249 Вызывает check(!(InRuntimeHashClass->GetClassFlags() & CLASS_Abstract))
251 Записывает в RuntimeHashClass значение InRuntimeHashClass
253 Если (WorldPartition.IsValid() && (!WorldPartition->RuntimeHash || WorldPartition->RuntimeHash->GetClass() != RuntimeHashClass))
255   Вызывает WorldPartition->Modify()
256   Записывает в WorldPartition->RuntimeHash значение UWorldPartitionRuntimeHash::ConvertWorldPartitionHash(WorldPartition->RuntimeHash, RuntimeHashClass)
257   Вызывает WorldPartition->WorldPartitionChangedEvent.Broadcast(WorldPartition->GetWorld())
259   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-1149842"></a>

## FWorldPartitionDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FWorldPartitionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149824)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149843"></a>

## FWorldPartitionDetails::FWorldPartitionDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.h, строка 21 · function

```
FWorldPartitionDetails::FWorldPartitionDetails()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1149844"></a>

## FWorldPartitionDetails::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.h, строка 26 · prototype

```
void FWorldPartitionDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149825)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149845"></a>

## FWorldPartitionDetails::HandleWorldPartitionEnableStreamingChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.h, строка 29 · prototype

```
void FWorldPartitionDetails::HandleWorldPartitionEnableStreamingChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149840)

Комментарий исходника

```
Callback for changes in the world partition enable streaming.
```

<a id="sym-1149846"></a>

## FWorldPartitionDetails::HandleWorldPartitionRuntimeHashClassChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionDetailsCustomization.h, строка 32 · prototype

```
void FWorldPartitionDetails::HandleWorldPartitionRuntimeHashClassChanged(const UClass * InRuntimeHashClass)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149841)

Комментарий исходника

```
Callback for changes in the world partition runtime hash class.
```

<a id="sym-1149847"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FWorldPartitionEditorPerProjectUserSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldPartitionEditorPerProjectUserSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FWorldPartitionEditorPerProjectUserSettingsCustomization)
```

<a id="sym-1149848"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::OnClearPerWorldSettings

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.cpp, строка 21 · function

```
FReply FWorldPartitionEditorPerProjectUserSettingsCustomization::OnClearPerWorldSettings()
```

AST · строки 21–30

```
23 Объявляет — const FText Message = LOCTEXT("ClearPerWorldSettingsWarningMessage", "This will Clear all local Per World Settings: Loaded Regions, Loaded Location Volumes, Loaded/Visibility Data Layers states.");
24 Объявляет — const FText Title = LOCTEXT("ClearPerWorldSettingsWarningMessageTitle", "Continue?");
25 Если (FMessageDialog::Open(EAppMsgType::YesNo, Message, Title) == EAppReturnType::Yes)
27   Вызывает GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->ClearPerWorldSettings()
29 Возвращает FReply::Handled()
```

<a id="sym-1149849"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.cpp, строка 32 · function

```
void FWorldPartitionEditorPerProjectUserSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 32–54

```
34 Объявляет — IDetailCategoryBuilder& Category = InDetailBuilder.EditCategory("Default");
35 Операция — Category.AddCustomRow(LOCTEXT("PerWorldSettingsRow", "Per World Settings"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("PerWorldSettingsText", "Per World Settings")) .Font(InDetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("ClearPerWorldSettingsText", "Clear")) .HAlign(EHorizontalAlignment::HAlign_Center) .ToolTipText(LOCTEXT("ClearPerWorldSettingsTooltipText", "Clear Per World Settings (Loaded Regions, Loaded Location Volumes, Loaded/Visibility Data Layers states)")) .OnClicked(this, &FWorldPartitionEditorPerProjectUserSettingsCustomization::OnClearPerWorldSettings) ] ]
```

<a id="sym-1149850"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FWorldPartitionEditorPerProjectUserSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149847)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149851"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::FWorldPartitionEditorPerProjectUserSettingsCustomization

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.h, строка 16 · function

```
FWorldPartitionEditorPerProjectUserSettingsCustomization::FWorldPartitionEditorPerProjectUserSettingsCustomization()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1149852"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::OnClearPerWorldSettings

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.h, строка 18 · prototype

```
FReply FWorldPartitionEditorPerProjectUserSettingsCustomization::OnClearPerWorldSettings()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149848)

<a id="sym-1149853"></a>

## FWorldPartitionEditorPerProjectUserSettingsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionEditorPerProjectUserSettingsDetails.h, строка 22 · prototype

```
void FWorldPartitionEditorPerProjectUserSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149849)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149854"></a>

## FWorldPartitionHLODDetailsCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 37 · function

```
TSharedRef<IDetailCustomization> FWorldPartitionHLODDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldPartitionHLODDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable(new FWorldPartitionHLODDetailsCustomization)
```

<a id="sym-1149855"></a>

## FWorldPartitionHLODDetailsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 42 · function

```
void FWorldPartitionHLODDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 42–93

```
44 Записывает в SelectedObjects значение DetailLayoutBuilder.GetSelectedObjects()
46 Объявляет — IDetailCategoryBuilder& PluginCategory = DetailLayoutBuilder.EditCategory("Tools");
47 Операция — PluginCategory.AddCustomRow(LOCTEXT("HLODTools", "HLOD Tools"), false) .RowTag("HLOD_Tools") [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Text(LOCTEXT("BuildHLODButtonText", "Build HLOD")) .OnClicked(this, &FWorldPartitionHLODDetailsCustomization::OnBuildHLOD) .IsEnabled(this, &FWorldPartitionHLODDetailsCustomization::CanBuildHLOD) ] + SHorizontalBox::Slot() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Text(LOCTEXT("ForceBuildHLODButtonText", "Force Build HLOD")) .OnClicked(this, &FWorldPartitionHLODDetailsCustomization::OnForceBuildHLOD) .IsEnabled(this, &FWorldPartitionHLODDetailsCustomization::CanBuildHLOD) ] ] + SVerticalBox::Slot() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Text(LOCTEXT("ExportAssetsButtonText", "Export HLOD Assets")) .OnClicked(this, &FWorldPartitionHLODDetailsCustomization::OnExportAssets) .IsEnabled(this, &FWorldPartitionHLODDetailsCustomization::CanExportAssets) ] + SVerticalBox::Slot() [ SNew(SButton) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Text(LOCTEXT("CompareHLODButtonText", "Compare Against Source")) .ToolTipText(LOCTEXT("CompareHLODButtonTooltip", "Open a wipe comparison of the HLOD against its source actors")) .OnClicked(this, &FWorldPartitionHLODDetailsCustomization::OnCompareHLOD) .IsEnabled(this, &FWorldPartitionHLODDetailsCustomization::CanCompareHLOD) ] ]
```

<a id="sym-1149856"></a>

## FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 95 · function

```
TArray<AWorldPartitionHLOD * > FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors() const
```

AST · строки 95–105

```
97 Объявляет — TArray<AWorldPartitionHLOD*> SelectedHLODActors;
98 Вызывает SelectedHLODActors.Reserve(SelectedObjects.Num())
100 Объявляет — auto IsA_WPHLOD = [](TWeakObjectPtr<UObject> InObject) { return InObject.Get() && InObject->IsA<AWorldPartitionHLOD>(); };
101 Объявляет — auto Cast_WPHLOD = [](TWeakObjectPtr<UObject> InObject) { return Cast<AWorldPartitionHLOD>(InObject); };
102 Вызывает Algo::TransformIf(SelectedObjects, SelectedHLODActors, IsA_WPHLOD, Cast_WPHLOD)
104 Возвращает SelectedHLODActors
```

<a id="sym-1149857"></a>

## FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors::__anon6521d9420102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 100 · function

```
FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors::__anon6521d9420102(TWeakObjectPtr<UObject> InObject)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает InObject.Get() && InObject->IsA<AWorldPartitionHLOD>()
```

<a id="sym-1149858"></a>

## FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors::__anon6521d9420202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 101 · function

```
FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors::__anon6521d9420202(TWeakObjectPtr<UObject> InObject)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает Cast<AWorldPartitionHLOD>(InObject)
```

<a id="sym-1149859"></a>

## FWorldPartitionHLODDetailsCustomization::CanBuildHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 107 · function

```
bool FWorldPartitionHLODDetailsCustomization::CanBuildHLOD() const
```

AST · строки 107–130

```
109 Объявляет — TArray<AWorldPartitionHLOD*> SelectedHLODActors = GetSelectedHLODActors();
111 Перебор — for (AWorldPartitionHLOD* HLODActor : SelectedHLODActors)
113   Если (HLODActor == nullptr)
115     Возвращает false
118   Если (HLODActor->IsTemplate())
120     Возвращает false
123   Если (HLODActor->GetSourceActors() == nullptr)
125     Возвращает false
129 Возвращает true
```

<a id="sym-1149860"></a>

## FWorldPartitionHLODDetailsCustomization::OnBuildHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 132 · function

```
FReply FWorldPartitionHLODDetailsCustomization::OnBuildHLOD()
```

Возвращает результат OnBuildHLODInternal с аргументами /*bForceBuild=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает OnBuildHLODInternal(/*bForceBuild=*/false)
```

<a id="sym-1149861"></a>

## FWorldPartitionHLODDetailsCustomization::OnForceBuildHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 137 · function

```
FReply FWorldPartitionHLODDetailsCustomization::OnForceBuildHLOD()
```

Возвращает результат OnBuildHLODInternal с аргументами /*bForceBuild=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает OnBuildHLODInternal(/*bForceBuild=*/true)
```

<a id="sym-1149862"></a>

## FWorldPartitionHLODDetailsCustomization::OnBuildHLODInternal

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 142 · function

```
FReply FWorldPartitionHLODDetailsCustomization::OnBuildHLODInternal(bool bForceBuild)
```

AST · строки 142–204

```
144 Объявляет — TArray<AWorldPartitionHLOD*> SelectedHLODActors = GetSelectedHLODActors();
147 Объявляет — TArray<UActorComponent*> ActorComponents;
148 Вызывает Algo::ForEach(SelectedHLODActors, [&ActorComponents](AWorldPartitionHLOD* HLODActor) { ActorComponents.Append(HLODActor->GetComponents().Array()); })
151 Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default & ~FMaterialUpdateContext::EOptions::RecreateRenderStates);
152 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
154   Если (UStaticMeshComponent* SMComponent = Cast<UStaticMeshComponent>(ActorComponent))
156     Объявляет — TArray<UMaterialInterface*> UsedMaterials;
157     Вызывает SMComponent->GetUsedMaterials(UsedMaterials)
160     Перебор — for (UMaterialInterface* UsedMaterial : UsedMaterials)
162       Если (UsedMaterial)
164         Вызывает MaterialUpdateContext.AddMaterialInterface(UsedMaterial)
170 Объявляет — FScopedSlowTask Progress(SelectedHLODActors.Num(), LOCTEXT("BuildingHLODsforActors", "Building HLODs for actors..."));
171 Вызывает Progress.MakeDialog(true)
173 Объявляет — int32 NumHLODActorsUpdated = 0;
176 Цикл — for (int32 Index = 0; Index < SelectedHLODActors.Num(); ++Index)
178   Вызывает Progress.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("BuildingHLODsforActorProgress", "Building HLODs ({0}/{1})"), Index + 1, SelectedHLODActors.Num()))
179   Если (Progress.ShouldCancel())
181     Выходит из ближайшего цикла или switch — break;
184   Объявляет — AWorldPartitionHLOD* HLODActor = SelectedHLODActors[Index];
185   Объявляет — bool bUpdated = HLODActor->BuildHLOD(bForceBuild);
186   Обновляет NumHLODActorsUpdated операцией += с bUpdated ? 1 : 0
187 Операция — ;
190 Объявляет — FNotificationInfo Notification(LOCTEXT("HLODBuildCompleted", "HLOD Build Completed"));
191 Записывает в Notification.Image значение FAppStyle::GetBrush(TEXT("Icons.Info"))
192 Записывает в Notification.bFireAndForget значение true
193 Записывает в Notification.ExpireDuration значение 3.0f
194 Записывает в Notification.bUseThrobber значение true
196 Объявляет — FText NumHLODActorsUpdatedText = NumHLODActorsUpdated > 0 ? FText::AsNumber(NumHLODActorsUpdated) : LOCTEXT("NoHLODActorUpdated", "No");
197 Записывает в Notification.SubText значение FText::Format(LOCTEXT("NumHLODActorsUpdated", "{0} HLOD {1}|plural(one=actor,other=actors) updated"), NumHLODActorsUpdatedText, NumHLODActorsUpdated)
198 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
201 Вызывает GEditor->NoteSelectionChange()
203 Возвращает FReply::Handled()
```

<a id="sym-1149863"></a>

## FWorldPartitionHLODDetailsCustomization::OnBuildHLODInternal::__anon6521d9420302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 148 · function

```
FWorldPartitionHLODDetailsCustomization::OnBuildHLODInternal::__anon6521d9420302(AWorldPartitionHLOD* HLODActor)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [&ActorComponents]
148 Вызывает ActorComponents.Append(HLODActor->GetComponents().Array())
```

<a id="sym-1149864"></a>

## FWorldPartitionHLODDetailsCustomization::CanExportHLODAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 206 · function

```
bool FWorldPartitionHLODDetailsCustomization::CanExportHLODAssets(const AWorldPartitionHLOD * HLODActor)
```

AST · строки 206–231

```
208 Если (HLODActor->IsTemplate())
210   Возвращает false
213 Если (HLODActor->GetSourceActors() == nullptr)
215   Возвращает false
218 Если (HLODActor->GetHLODResourcesPackage() == nullptr)
220   Возвращает false
223 Объявляет — bool bHasPrivateStaticMesh = false;
224 Вызывает ForEachObjectWithPackage(HLODActor->GetHLODResourcesPackage(), [&bHasPrivateStaticMesh](UObject* InObject) { bHasPrivateStaticMesh = InObject->IsA<UStaticMesh>(); return !bHasPrivateStaticMesh; // Continue until we find a static mesh })
230 Возвращает bHasPrivateStaticMesh
```

<a id="sym-1149865"></a>

## FWorldPartitionHLODDetailsCustomization::CanExportHLODAssets::__anon6521d9420402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 225 · function

```
FWorldPartitionHLODDetailsCustomization::CanExportHLODAssets::__anon6521d9420402(UObject* InObject)
```

Лямбда AST · строки 225–228

```
224 Захват лямбды — [&bHasPrivateStaticMesh]
226 Записывает в bHasPrivateStaticMesh значение InObject->IsA<UStaticMesh>()
227 Возвращает !bHasPrivateStaticMesh
```

<a id="sym-1149866"></a>

## FWorldPartitionHLODDetailsCustomization::CanExportAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 233 · function

```
bool FWorldPartitionHLODDetailsCustomization::CanExportAssets() const
```

AST · строки 233–242

```
235 Объявляет — TArray<AWorldPartitionHLOD*> SelectedHLODActors = GetSelectedHLODActors();
236 Если (SelectedHLODActors.IsEmpty())
238   Возвращает false
241 Возвращает Algo::AnyOf(SelectedHLODActors, CanExportHLODAssets)
```

<a id="sym-1149867"></a>

## EditExportHLODAssetsParams

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 244 · function

```
EAppReturnType::Type EditExportHLODAssetsParams(FExportHLODAssetsParams & InOutParams,const TArray<AWorldPartitionHLOD * > & InHLODActorsToExport)
```

AST · строки 244–418

```
247 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
249 Объявляет — FDetailsViewArgs DetailsArgs;
250 Записывает в DetailsArgs.bAllowSearch значение false
251 Записывает в DetailsArgs.bShowOptions значение false
252 Записывает в DetailsArgs.bHideSelectionTip значение true
253 Записывает в DetailsArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
254 Записывает в DetailsArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
256 Объявляет — FStructureDetailsViewArgs StructArgs;
257 Записывает в StructArgs.bShowObjects значение false
259 Объявляет — TSharedRef<IStructureDetailsView> StructDetails = PropertyEditorModule.CreateStructureDetailView(DetailsArgs, StructArgs, nullptr);
262 Объявляет — TSharedRef<FStructOnScope> StructData = MakeShared<FStructOnScope>(FExportHLODAssetsParams::StaticStruct());
263 Объявляет — FExportHLODAssetsParams& WorkingCopy = *reinterpret_cast<FExportHLODAssetsParams*>(StructData->GetStructMemory());
264 Вызывает FExportHLODAssetsParams::StaticStruct()->CopyScriptStruct(&WorkingCopy, &InOutParams)
265 Вызывает StructDetails->SetStructureData(StructData)
267 Объявляет — auto CanExport = [&WorkingCopy, &InHLODActorsToExport](FText& OutExportErrorMessage) -> bool { OutExportErrorMessage = FText::GetEmpty(); FExportHLODAssetsParams TestExportHLODAssetsParams = WorkingCopy; TestExportHLODAssetsParams.bTestExportOnly = true; for (AWorldPartitionHLOD* HLODActor : InHLODActorsToExport) { FString OutErrorMessage; HLODActor->ExportHLODAssets(TestExportHLODAssetsParams, OutErrorMessage); if (!OutErrorMessage.IsEmpty()) { OutExportErrorMessage = FText::FromString(OutErrorMessage); return false; } } return true; };
288 Объявляет — FText ExportErrorMessage;
289 Объявляет — bool bCanExportCached = CanExport(ExportErrorMessage);
291 Вызывает StructDetails->GetOnFinishedChangingPropertiesDelegate().AddLambda( [&bCanExportCached, &CanExport, &ExportErrorMessage](const FPropertyChangedEvent&) { bCanExportCached = CanExport(ExportErrorMessage); })
297 Записывает в bCanExportCached значение CanExport(ExportErrorMessage)
300 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("ExportHLODAssetsWindowTitle", "Export HLOD Assets")) .ClientSize(FVector2D(560, 400)) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(false) .SupportsMaximize(false) .IsTopmostWindow(true);
308 Объявляет — EAppReturnType::Type Result = EAppReturnType::Cancel;
310 Вызывает Window->SetContent( SNew(SBorder) .Padding(4.f) [ SNew(SVerticalBox) // Details view + SVerticalBox::Slot() .FillHeight(1.f) [ StructDetails->GetWidget().ToSharedRef() ] // Error label + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 6.f) [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("MessageLog.ListBorder")) .BorderBackgroundColor(FStyleColors::Error) [ SNew(STextBlock) .Text_Lambda([&ExportErrorMessage]() { return ExportErrorMessage; }) .Visibility_Lambda([&ExportErrorMessage]() { return ExportErrorMessage.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .ColorAndOpacity(FStyleColors::Foreground) .Font(FAppStyle::GetFontStyle("NormalBold")) .WrapTextAt(500.f) .Justification(ETextJustify::Left) ] ] // Buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(4.f, 0.f)) // "Export" + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Lambda([&bCanExportCached]() { return bCanExportCached; }) .OnClicked_Lambda([&Result, Window]() { Result = EAppReturnType::Ok; Window->RequestDestroyWindow(); return FReply::Handled(); }) [ SNew(SHorizontalBox) // Error icon (visible only when error exists) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Visibility_Lambda([&ExportErrorMessage]() { return ExportErrorMessage.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .Image(FAppStyle::Get().GetBrush("Icons.Error")) // UE editor’s error icon ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Export", "Export")) ] ] ] // "Cancel" + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([Window]() { Window->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] )
409 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>("MainFrame");
410 Вызывает FSlateApplication::Get().AddModalWindow(Window, MainFrameModule.GetParentWindow())
412 Если (Result == EAppReturnType::Ok)
414   Записывает в InOutParams значение WorkingCopy
417 Возвращает Result
```

<a id="sym-1149868"></a>

## EditExportHLODAssetsParams::__anon6521d9420502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 268 · function

```
bool EditExportHLODAssetsParams::__anon6521d9420502(FText& OutExportErrorMessage)
```

Лямбда AST · строки 268–286

```
267 Захват лямбды — [&WorkingCopy, &InHLODActorsToExport]
269 Записывает в OutExportErrorMessage значение FText::GetEmpty()
271 Объявляет — FExportHLODAssetsParams TestExportHLODAssetsParams = WorkingCopy;
272 Записывает в TestExportHLODAssetsParams.bTestExportOnly значение true
274 Перебор — for (AWorldPartitionHLOD* HLODActor : InHLODActorsToExport)
276   Объявляет — FString OutErrorMessage;
277   Вызывает HLODActor->ExportHLODAssets(TestExportHLODAssetsParams, OutErrorMessage)
278   Если (!OutErrorMessage.IsEmpty())
280     Записывает в OutExportErrorMessage значение FText::FromString(OutErrorMessage)
281     Возвращает false
285 Возвращает true
```

<a id="sym-1149869"></a>

## EditExportHLODAssetsParams::__anon6521d9420602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 293 · function

```
EditExportHLODAssetsParams::__anon6521d9420602(const FPropertyChangedEvent&)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [&bCanExportCached, &CanExport, &ExportErrorMessage]
294 Записывает в bCanExportCached значение CanExport(ExportErrorMessage)
```

<a id="sym-1149870"></a>

## EditExportHLODAssetsParams::__anon6521d9420702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 334 · function

```
EditExportHLODAssetsParams::__anon6521d9420702()
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [&ExportErrorMessage]
334 Возвращает ExportErrorMessage
```

<a id="sym-1149871"></a>

## EditExportHLODAssetsParams::__anon6521d9420802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 335 · function

```
EditExportHLODAssetsParams::__anon6521d9420802()
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [&ExportErrorMessage]
335 Возвращает ExportErrorMessage.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1149872"></a>

## EditExportHLODAssetsParams::__anon6521d9420902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 358 · function

```
EditExportHLODAssetsParams::__anon6521d9420902()
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [&bCanExportCached]
358 Возвращает bCanExportCached
```

<a id="sym-1149873"></a>

## EditExportHLODAssetsParams::__anon6521d9420a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 360 · function

```
EditExportHLODAssetsParams::__anon6521d9420a02()
```

Лямбда AST · строки 360–364

```
359 Захват лямбды — [&Result, Window]
361 Записывает в Result значение EAppReturnType::Ok
362 Вызывает Window->RequestDestroyWindow()
363 Возвращает FReply::Handled()
```

<a id="sym-1149874"></a>

## EditExportHLODAssetsParams::__anon6521d9420b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 375 · function

```
EditExportHLODAssetsParams::__anon6521d9420b02()
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [&ExportErrorMessage]
376 Возвращает ExportErrorMessage.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1149875"></a>

## EditExportHLODAssetsParams::__anon6521d9420c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 400 · function

```
EditExportHLODAssetsParams::__anon6521d9420c02()
```

Лямбда AST · строки 400–403

```
399 Захват лямбды — [Window]
401 Вызывает Window->RequestDestroyWindow()
402 Возвращает FReply::Handled()
```

<a id="sym-1149876"></a>

## FWorldPartitionHLODDetailsCustomization::OnExportAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 420 · function

```
FReply FWorldPartitionHLODDetailsCustomization::OnExportAssets()
```

AST · строки 420–475

```
422 Объявляет — TArray<AWorldPartitionHLOD*> HLODActors;
423 Вызывает Algo::CopyIf(GetSelectedHLODActors(), HLODActors, CanExportHLODAssets)
426 Объявляет — static FExportHLODAssetsParams ExportHLODAssetsParams;
427 Если (EditExportHLODAssetsParams(ExportHLODAssetsParams, HLODActors) != EAppReturnType::Ok)
429   Возвращает FReply::Handled()
432 Объявляет — TArray<UObject*> ExportedAssets;
433 Объявляет — const uint32 SlowTaskStepsCount = HLODActors.Num() + 1;
435 Объявляет — FScopedSlowTask SlowTask(SlowTaskStepsCount, FText::FromString(TEXT("Exporting HLOD Assets...")));
436 Вызывает SlowTask.MakeDialogDelayed(1.f, true)
438 Цикл — for (int32 Index = 0; Index < HLODActors.Num(); Index++)
440   Объявляет — AWorldPartitionHLOD* HLODActor = HLODActors[Index];
441   Вызывает SlowTask.EnterProgressFrame(1.f, FText::FromString(FString::Printf(TEXT("Exporting HLOD Assets (%d/%d)"), Index + 1, HLODActors.Num())))
443   Если (SlowTask.ShouldCancel())
445     Выходит из ближайшего цикла или switch — break;
448   Объявляет — FString OutErrorMessage;
449   Обновляет ExportedAssets операцией += с HLODActor->ExportHLODAssets(ExportHLODAssetsParams, OutErrorMessage)
450   Если (!OutErrorMessage.IsEmpty())
452     Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, FText::FromString(OutErrorMessage), FText::FromString(TEXT("Export failed!")))
453     Выходит из ближайшего цикла или switch — break;
457 Если (ExportedAssets.Num())
459   Вызывает SlowTask.EnterProgressFrame(1.f, FText::FromString(TEXT("Finalizing Export...")))
461   Объявляет — UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem();
463   Объявляет — TArray<FContentBrowserItem> ContentBrowserItems;
464   Вызывает ContentBrowserDataSubsystem->EnumerateItemsForObjects(ExportedAssets, [&ContentBrowserItems](FContentBrowserItemData&& ItemData) { ContentBrowserItems.Emplace(ItemData); return true; })
470   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
471   Вызывает ContentBrowserModule.Get().SyncBrowserToItems(ContentBrowserItems)
474 Возвращает FReply::Handled()
```

<a id="sym-1149877"></a>

## FWorldPartitionHLODDetailsCustomization::OnExportAssets::__anon6521d9420d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 465 · function

```
FWorldPartitionHLODDetailsCustomization::OnExportAssets::__anon6521d9420d02(FContentBrowserItemData&& ItemData)
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — [&ContentBrowserItems]
466 Вызывает ContentBrowserItems.Emplace(ItemData)
467 Возвращает true
```

<a id="sym-1149878"></a>

## FWorldPartitionHLODDetailsCustomization::CanCompareHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 477 · function

```
bool FWorldPartitionHLODDetailsCustomization::CanCompareHLOD() const
```

AST · строки 477–502

```
479 Объявляет — TArray<AWorldPartitionHLOD*> SelectedHLODActors = GetSelectedHLODActors();
480 Если (SelectedHLODActors.IsEmpty())
482   Возвращает false
485 Объявляет — AWorldPartitionHLOD* HLODActor = SelectedHLODActors[0];
486 Если (!HLODActor || HLODActor->IsTemplate())
488   Возвращает false
491 Если (HLODActor->GetSourceActors() == nullptr)
493   Возвращает false
496 Если (HLODActor->GetInstanceComponents().Num() == 0)
498   Возвращает false
501 Возвращает true
```

<a id="sym-1149879"></a>

## FWorldPartitionHLODDetailsCustomization::OnCompareHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.cpp, строка 504 · function

```
FReply FWorldPartitionHLODDetailsCustomization::OnCompareHLOD()
```

AST · строки 504–545

```
506 Объявляет — TArray<AWorldPartitionHLOD*> SelectedHLODActors = GetSelectedHLODActors();
507 Если (SelectedHLODActors.IsEmpty())
509   Возвращает FReply::Handled()
512 Объявляет — TArray<TWeakObjectPtr<AWorldPartitionHLOD>> WeakHLODActors;
513 Перебор — for (AWorldPartitionHLOD* Actor : SelectedHLODActors)
515   Если (Actor)
517     Вызывает WeakHLODActors.Add(Actor)
521 Если (WeakHLODActors.IsEmpty())
523   Возвращает FReply::Handled()
526 Объявляет — FText WindowTitle = (WeakHLODActors.Num() == 1) ? FText::Format(LOCTEXT("CompareWindowTitleSingle", "Compare HLOD: {0}"), FText::FromString(WeakHLODActors[0]->GetActorLabel())) : FText::Format(LOCTEXT("CompareWindowTitleMulti", "Compare HLOD ({0} actors)"), FText::AsNumber(WeakHLODActors.Num()));
530 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1280, 720)) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(true) .SupportsMaximize(true);
537 Вызывает Window->SetContent( SNew(SHLODCompareWindow) .HLODActors(WeakHLODActors) )
542 Вызывает FSlateApplication::Get().AddWindow(Window)
544 Возвращает FReply::Handled()
```

<a id="sym-1149880"></a>

## FWorldPartitionHLODDetailsCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FWorldPartitionHLODDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149854)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149881"></a>

## FWorldPartitionHLODDetailsCustomization::FWorldPartitionHLODDetailsCustomization

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 19 · function

```
FWorldPartitionHLODDetailsCustomization::FWorldPartitionHLODDetailsCustomization()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-1149882"></a>

## FWorldPartitionHLODDetailsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 24 · prototype

```
void FWorldPartitionHLODDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149855)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149883"></a>

## FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 26 · prototype

```
TArray<AWorldPartitionHLOD * > FWorldPartitionHLODDetailsCustomization::GetSelectedHLODActors() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149856)

<a id="sym-1149884"></a>

## FWorldPartitionHLODDetailsCustomization::CanBuildHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 28 · prototype

```
bool FWorldPartitionHLODDetailsCustomization::CanBuildHLOD() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149859)

<a id="sym-1149885"></a>

## FWorldPartitionHLODDetailsCustomization::OnBuildHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 29 · prototype

```
FReply FWorldPartitionHLODDetailsCustomization::OnBuildHLOD()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149860)

<a id="sym-1149886"></a>

## FWorldPartitionHLODDetailsCustomization::OnForceBuildHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 30 · prototype

```
FReply FWorldPartitionHLODDetailsCustomization::OnForceBuildHLOD()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149861)

<a id="sym-1149887"></a>

## FWorldPartitionHLODDetailsCustomization::OnBuildHLODInternal

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 31 · prototype

```
FReply FWorldPartitionHLODDetailsCustomization::OnBuildHLODInternal(bool bForceBuild)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149862)

<a id="sym-1149888"></a>

## FWorldPartitionHLODDetailsCustomization::CanExportHLODAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 33 · prototype

```
bool FWorldPartitionHLODDetailsCustomization::CanExportHLODAssets(const AWorldPartitionHLOD * HLODActor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149864)

<a id="sym-1149889"></a>

## FWorldPartitionHLODDetailsCustomization::CanExportAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 34 · prototype

```
bool FWorldPartitionHLODDetailsCustomization::CanExportAssets() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149866)

<a id="sym-1149890"></a>

## FWorldPartitionHLODDetailsCustomization::OnExportAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 35 · prototype

```
FReply FWorldPartitionHLODDetailsCustomization::OnExportAssets()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149876)

<a id="sym-1149891"></a>

## FWorldPartitionHLODDetailsCustomization::CanCompareHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 37 · prototype

```
bool FWorldPartitionHLODDetailsCustomization::CanCompareHLOD() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149878)

<a id="sym-1149892"></a>

## FWorldPartitionHLODDetailsCustomization::OnCompareHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODDetailsCustomization.h, строка 38 · prototype

```
FReply FWorldPartitionHLODDetailsCustomization::OnCompareHLOD()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149879)

<a id="sym-1149893"></a>

## FWorldPartitionHLODLayerDetailsCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FWorldPartitionHLODLayerDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldPartitionHLODLayerDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FWorldPartitionHLODLayerDetailsCustomization)
```

<a id="sym-1149894"></a>

## FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.cpp, строка 17 · function

```
void FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayoutBuilder)
```

AST с фрагментами · строки 17–63

```
19 Вызывает UWorldPartition::WorldPartitionChangedEvent.RemoveAll(this)
20 Вызывает UWorldPartition::WorldPartitionChangedEvent.AddSP(this, &FWorldPartitionHLODLayerDetailsCustomization::OnWorldPartitionChanged)
22 Объявляет — UHLODLayer* HLODLayer = !InDetailLayoutBuilder.GetSelectedObjects().IsEmpty() ? Cast<UHLODLayer>(InDetailLayoutBuilder.GetSelectedObjects()[0].Get()) : nullptr;
23 Если (!HLODLayer)
25   Завершает вызов без значения
28 Объявляет — TSharedPtr<IPropertyHandle> IsSpatiallyLoadedPropertyHandle = InDetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UHLODLayer, bIsSpatiallyLoaded), UHLODLayer::StaticClass());
29 Объявляет — TSharedPtr<IPropertyHandle> CellSizePropertyHandle = InDetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UHLODLayer, CellSize), UHLODLayer::StaticClass());
30 Объявляет — TSharedPtr<IPropertyHandle> LoadingRangePropertyHandle = InDetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UHLODLayer, LoadingRange), UHLODLayer::StaticClass());
31 Объявляет — TSharedPtr<IPropertyHandle> ParentLayerPropertyHandle = InDetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UHLODLayer, ParentLayer), UHLODLayer::StaticClass());
33 Объявляет — bool bShowLegacyHLODLayerProperties = false;
34 Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
36   Если (UWorldPartition* WorldPartition = EditorWorld->GetWorldPartition())
38     Записывает в bShowLegacyHLODLayerProperties значение Cast<UWorldPartitionRuntimeSpatialHash>(WorldPartition->RuntimeHash) != nullptr
42 Если (!bShowLegacyHLODLayerProperties)
44   Вызывает InDetailLayoutBuilder.HideProperty(IsSpatiallyLoadedPropertyHandle)
45   Вызывает InDetailLayoutBuilder.HideProperty(CellSizePropertyHandle)
46   Вызывает InDetailLayoutBuilder.HideProperty(LoadingRangePropertyHandle)
48 Иначе
50   Вызывает IsSpatiallyLoadedPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FWorldPartitionHLODLayerDetailsCustomization::ForceRefreshLayout))
52   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bIsSpatiallyLoaded = HLODLayer->IsSpatiallyLoaded();
54   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!bIsSpatiallyLoaded)
58   Вызывает InDetailLayoutBuilder.HideProperty(CellSizePropertyHandle)
59   Вызывает InDetailLayoutBuilder.HideProperty(LoadingRangePropertyHandle)
60   Вызывает InDetailLayoutBuilder.HideProperty(ParentLayerPropertyHandle)
```

<a id="sym-1149895"></a>

## FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.cpp, строка 65 · function

```
void FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailLayoutBuilder)
```

AST · строки 65–69

```
67 Записывает в DetailLayoutBuilderWeakPtr значение InDetailLayoutBuilder
68 Вызывает CustomizeDetails(*InDetailLayoutBuilder)
```

<a id="sym-1149896"></a>

## FWorldPartitionHLODLayerDetailsCustomization::~FWorldPartitionHLODLayerDetailsCustomization

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.cpp, строка 72 · function

```
FWorldPartitionHLODLayerDetailsCustomization::~FWorldPartitionHLODLayerDetailsCustomization()
```

Передаёт управление UWorldPartition::WorldPartitionChangedEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает UWorldPartition::WorldPartitionChangedEvent.RemoveAll(this)
```

<a id="sym-1149897"></a>

## FWorldPartitionHLODLayerDetailsCustomization::OnWorldPartitionChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.cpp, строка 77 · function

```
void FWorldPartitionHLODLayerDetailsCustomization::OnWorldPartitionChanged(UWorld * InWorld)
```

Передаёт управление ForceRefreshLayout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ForceRefreshLayout()
```

<a id="sym-1149898"></a>

## FWorldPartitionHLODLayerDetailsCustomization::ForceRefreshLayout

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.cpp, строка 82 · function

```
void FWorldPartitionHLODLayerDetailsCustomization::ForceRefreshLayout()
```

AST · строки 82–89

```
84 Объявляет — IDetailLayoutBuilder* DetailLayoutBuilder = DetailLayoutBuilderWeakPtr.Pin().Get();
85 Если (DetailLayoutBuilder)
87   Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1149899"></a>

## FWorldPartitionHLODLayerDetailsCustomization::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FWorldPartitionHLODLayerDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149893)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149900"></a>

## FWorldPartitionHLODLayerDetailsCustomization::~FWorldPartitionHLODLayerDetailsCustomization

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.h, строка 18 · prototype

```
FWorldPartitionHLODLayerDetailsCustomization::~FWorldPartitionHLODLayerDetailsCustomization()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149896)

<a id="sym-1149901"></a>

## FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.h, строка 22 · prototype

```
void FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149894)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149902"></a>

## FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.h, строка 23 · prototype

```
void FWorldPartitionHLODLayerDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149895)

<a id="sym-1149903"></a>

## FWorldPartitionHLODLayerDetailsCustomization::OnWorldPartitionChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.h, строка 24 · prototype

```
void FWorldPartitionHLODLayerDetailsCustomization::OnWorldPartitionChanged(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149897)

<a id="sym-1149904"></a>

## FWorldPartitionHLODLayerDetailsCustomization::ForceRefreshLayout

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionHLODLayerDetailsCustomization.h, строка 25 · prototype

```
void FWorldPartitionHLODLayerDetailsCustomization::ForceRefreshLayout()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149898)

<a id="sym-1149905"></a>

## FRuntimePartitionHLODSetupDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FRuntimePartitionHLODSetupDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRuntimePartitionHLODSetupDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FRuntimePartitionHLODSetupDetails)
```

<a id="sym-1149906"></a>

## FRuntimePartitionHLODSetupDetails::CustomizeHeader

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.cpp, строка 19 · function

```
void FRuntimePartitionHLODSetupDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–25

```
23 Операция — HeaderRow.NameContent()[StructPropertyHandle->CreatePropertyNameWidget()] .ValueContent()[StructPropertyHandle->CreatePropertyValueWidget()]
```

<a id="sym-1149907"></a>

## FRuntimePartitionHLODSetupDetails::CustomizeChildren

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.cpp, строка 27 · function

```
void FRuntimePartitionHLODSetupDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–79

```
31 Объявляет — uint32 NumChildren;
32 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
34 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
36   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex);
37   Если (!ChildHandle.IsValid())
38     Переходит к следующей итерации — continue;
40   Объявляет — bool bShouldAddProperty = true;
42   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FRuntimePartitionHLODSetup, PartitionLayer))
45     Объявляет — UObject* ObjectValue = nullptr;
46     Если (ChildHandle->GetValue(ObjectValue) == FPropertyAccess::Success && ObjectValue)
49       Если (!ObjectValue->IsA<URuntimePartitionPersistent>())
51         Вызывает ChildBuilder.AddExternalObjects({ ObjectValue }, FAddPropertyParams().HideRootObjectNode(true).AllowChildren(true))
55     Записывает в bShouldAddProperty значение false
57   Иначе
57     Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FRuntimePartitionHLODSetup, Name))
59       Объявляет — void* StructAddress = nullptr;
60       Если (StructPropertyHandle->GetValueData(/*out*/ StructAddress) == FPropertyAccess::Success)
62         Если (FRuntimePartitionHLODSetup* HLODSetupObject = reinterpret_cast<FRuntimePartitionHLODSetup*>(StructAddress))
64           Записывает в bShouldAddProperty значение HLODSetupObject->bIsSpatiallyLoaded
68     Иначе
68       Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FRuntimePartitionHLODSetup, RowDisplayName))
71         Записывает в bShouldAddProperty значение false
74   Если (bShouldAddProperty)
76     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-1149908"></a>

## FRuntimePartitionHLODSetupDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FRuntimePartitionHLODSetupDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149905)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149909"></a>

## FRuntimePartitionHLODSetupDetails::FRuntimePartitionHLODSetupDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.h, строка 19 · function

```
FRuntimePartitionHLODSetupDetails::FRuntimePartitionHLODSetupDetails()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1149910"></a>

## FRuntimePartitionHLODSetupDetails::CustomizeHeader

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.h, строка 25 · prototype

```
void FRuntimePartitionHLODSetupDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149906)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149911"></a>

## FRuntimePartitionHLODSetupDetails::CustomizeChildren

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeHashSetDetailsCustomization.h, строка 29 · prototype

```
void FRuntimePartitionHLODSetupDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149907)

<a id="sym-1149912"></a>

## FWorldPartitionRuntimeSpatialHashDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FWorldPartitionRuntimeSpatialHashDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldPartitionRuntimeSpatialHashDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FWorldPartitionRuntimeSpatialHashDetails)
```

<a id="sym-1149913"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 20 · function

```
void FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–71

```
22 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
24 Вызывает check(ObjectsBeingCustomized.Num() == 1)
26 Записывает в WorldPartitionRuntimeSpatialHash значение CastChecked<UWorldPartitionRuntimeSpatialHash>(ObjectsBeingCustomized[0].Get())
28 Объявляет — IDetailCategoryBuilder& RuntimeSettingsCategory = DetailBuilder.EditCategory("RuntimeSettings");
30 Операция — RuntimeSettingsCategory.AddCustomRow(LOCTEXT("PreviewGrids", "Preview Grids"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("WorldPartitionRuntimeSpatialHashPreviewGrids", "Preview Grids")) .ToolTipText(LOCTEXT("WorldPartitionRuntimeSpatialHashPreviewGrids_ToolTip", "Toggle preview grids")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(MakeAttributeLambda([this]() { return WorldPartitionRuntimeSpatialHash->GetPreviewGrids() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })) .OnCheckStateChanged_Lambda([this](ECheckBoxState InState) { FScopedTransaction Transaction(LOCTEXT("SetRuntimeSpatialHashPreviewGrids", "Change the Runtime Spatial Hash Preview Grids")); WorldPartitionRuntimeSpatialHash->SetPreviewGrids(InState == ECheckBoxState::Checked); }) ]
49 Операция — RuntimeSettingsCategory.AddCustomRow(LOCTEXT("PreviewGridLevel", "Preview Grid Level"), false) .NameContent() [ SNew(STextBlock) .IsEnabled_Lambda([this]() { return WorldPartitionRuntimeSpatialHash->GetPreviewGrids(); }) .Text(LOCTEXT("WorldPartitionRuntimeSpatialHashPreviewGridLevel", "Preview Grid Level")) .ToolTipText(LOCTEXT("WorldPartitionRuntimeSpatialHashPreviewGridLevel_ToolTip", "The grid level to preview")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .IsEnabled_Lambda([this]() { return WorldPartitionRuntimeSpatialHash->GetPreviewGrids(); }) .AllowSpin(false) .MinValue(0) .Value_Lambda([this]() { return WorldPartitionRuntimeSpatialHash->GetPreviewGridLevel(); }) .OnValueCommitted_Lambda([this](int32 NewValue, ETextCommit::Type CommitType) { FScopedTransaction Transaction(LOCTEXT("SetRuntimeSpatialHashPreviewGridLevel", "Change the Runtime Spatial Hash Preview Grid Level")); WorldPartitionRuntimeSpatialHash->SetPreviewGridLevel(NewValue); }) ]
```

<a id="sym-1149914"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 41 · function

```
FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710102()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Возвращает WorldPartitionRuntimeSpatialHash->GetPreviewGrids() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1149915"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 43 · function

```
FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710202(ECheckBoxState InState)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [this]
44 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetRuntimeSpatialHashPreviewGrids", "Change the Runtime Spatial Hash Preview Grids"));
45 Вызывает WorldPartitionRuntimeSpatialHash->SetPreviewGrids(InState == ECheckBoxState::Checked)
```

<a id="sym-1149916"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 53 · function

```
FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710302()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Возвращает WorldPartitionRuntimeSpatialHash->GetPreviewGrids()
```

<a id="sym-1149917"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 61 · function

```
FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710402()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает WorldPartitionRuntimeSpatialHash->GetPreviewGrids()
```

<a id="sym-1149918"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 64 · function

```
FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710502()
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Возвращает WorldPartitionRuntimeSpatialHash->GetPreviewGridLevel()
```

<a id="sym-1149919"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.cpp, строка 66 · function

```
FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails::__anon35f2e5710602(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this]
67 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetRuntimeSpatialHashPreviewGridLevel", "Change the Runtime Spatial Hash Preview Grid Level"));
68 Вызывает WorldPartitionRuntimeSpatialHash->SetPreviewGridLevel(NewValue)
```

<a id="sym-1149920"></a>

## FWorldPartitionRuntimeSpatialHashDetails::MakeInstance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FWorldPartitionRuntimeSpatialHashDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149912)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1149921"></a>

## FWorldPartitionRuntimeSpatialHashDetails::FWorldPartitionRuntimeSpatialHashDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.h, строка 21 · function

```
FWorldPartitionRuntimeSpatialHashDetails::FWorldPartitionRuntimeSpatialHashDetails()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1149922"></a>

## FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Customizations/WorldPartitionRuntimeSpatialHashDetailsCustomization.h, строка 26 · prototype

```
void FWorldPartitionRuntimeSpatialHashDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149913)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1149923"></a>

## FWorldPartitionActorFilterColumn::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 21 · function

```
FName FWorldPartitionActorFilterColumn::GetID()
```

AST · строки 21–24

```
23 Возвращает ID
```

<a id="sym-1149924"></a>

## FWorldPartitionActorFilterColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments FWorldPartitionActorFilterColumn::ConstructHeaderRowColumn()
```

AST · строки 26–40

```
28 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(48.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("WorldPartitionActorFilterColumnToolTip", "Filter State")) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .Text(LOCTEXT("WorldPartitionActorFilterColumnName", "Filter")) ]
```

<a id="sym-1149925"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 42 · function

```
const TSharedRef<SWidget> FWorldPartitionActorFilterColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 42–142

```
44 Объявляет — TSharedPtr<ISceneOutliner> SceneOutliner = TreeItem->WeakSceneOutliner.Pin();
45 Объявляет — const FWorldPartitionActorFilterMode* Mode = static_cast<const FWorldPartitionActorFilterMode*>(SceneOutliner->GetMode());
47 Если (FWorldPartitionActorFilterDataLayerItem* DataLayerItem = TreeItem->CastTo<FWorldPartitionActorFilterDataLayerItem>())
49   Объявляет — auto GetOverrideCheckedState = [DataLayerItem, Mode]() -> ECheckBoxState { if (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter()) { const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter); const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath()); return DataLayerFilter.bOverride.IsSet() ? (DataLayerFilter.bOverride.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined; } return ECheckBoxState::Undetermined; };
62   Объявляет — auto OnOverrideCheckedStateChanged = [DataLayerItem, Mode](ECheckBoxState NewState) { if (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter()) { FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter); FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath()); DataLayerFilter.bOverride = NewState == ECheckBoxState::Checked ? true : false; // If we are removing override set value to default if (!DataLayerFilter.bOverride.GetValue()) { DataLayerFilter.bIncluded = DataLayerItem->GetDefaultValue(); } } };
77   Объявляет — auto GetCheckedState = [DataLayerItem, Mode]() -> ECheckBoxState { if (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter()) { const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter); const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath()); if (!DataLayerFilter.bOverride.IsSet()) { return ECheckBoxState::Undetermined; } return DataLayerFilter.bIncluded.IsSet() ? (DataLayerFilter.bIncluded.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined; } return ECheckBoxState::Undetermined; };
95   Объявляет — auto OnCheckedStateChanged = [DataLayerItem, Mode](ECheckBoxState NewState) { if (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter()) { FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter); FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath()); DataLayerFilter.bIncluded = NewState == ECheckBoxState::Checked ? true : false; } };
105   Объявляет — auto IsCheckedStateEnabled = [DataLayerItem, Mode]() -> bool { if (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter()) { FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter); const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath()); return DataLayerFilter.bOverride.IsSet() && DataLayerFilter.bOverride.GetValue(); } return false; };
117   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda(GetOverrideCheckedState) .OnCheckStateChanged_Lambda(OnOverrideCheckedStateChanged) .ToolTipText(LOCTEXT("WorldPartitionActorFilterOverrideToolTip", "Override default")) ] +SHorizontalBox::Slot() .Padding(0, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda(GetCheckedState) .OnCheckStateChanged_Lambda(OnCheckedStateChanged) .IsEnabled_Lambda(IsCheckedStateEnabled) .ToolTipText(LOCTEXT("WorldPartitionActorFilterToolTip", "Included/Excluded")) ]
141 Возвращает SNullWidget::NullWidget
```

<a id="sym-1149926"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 50 · function

```
ECheckBoxState FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430102()
```

Лямбда AST · строки 50–60

```
49 Захват лямбды — [DataLayerItem, Mode]
51 Если (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter())
53   Объявляет — const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter);
54   Объявляет — const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath());
56   Возвращает DataLayerFilter.bOverride.IsSet() ? (DataLayerFilter.bOverride.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
59 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1149927"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 63 · function

```
FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430202(ECheckBoxState NewState)
```

Лямбда AST · строки 63–75

```
62 Захват лямбды — [DataLayerItem, Mode]
64 Если (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter())
66   Объявляет — FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter);
67   Объявляет — FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath());
68   Записывает в DataLayerFilter.bOverride значение NewState == ECheckBoxState::Checked ? true : false
70   Если (!DataLayerFilter.bOverride.GetValue())
72     Записывает в DataLayerFilter.bIncluded значение DataLayerItem->GetDefaultValue()
```

<a id="sym-1149928"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 78 · function

```
ECheckBoxState FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430302()
```

Лямбда AST · строки 78–93

```
77 Захват лямбды — [DataLayerItem, Mode]
79 Если (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter())
81   Объявляет — const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter);
82   Объявляет — const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath());
84   Если (!DataLayerFilter.bOverride.IsSet())
86     Возвращает ECheckBoxState::Undetermined
89   Возвращает DataLayerFilter.bIncluded.IsSet() ? (DataLayerFilter.bIncluded.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
92 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1149929"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 96 · function

```
FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430402(ECheckBoxState NewState)
```

Лямбда AST · строки 96–103

```
95 Захват лямбды — [DataLayerItem, Mode]
97 Если (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter())
99   Объявляет — FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter);
100   Объявляет — FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath());
101   Записывает в DataLayerFilter.bIncluded значение NewState == ECheckBoxState::Checked ? true : false
```

<a id="sym-1149930"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterColumn.cpp, строка 106 · function

```
bool FWorldPartitionActorFilterColumn::ConstructRowWidget::__anon2aad2b430502()
```

Лямбда AST · строки 106–115

```
105 Захват лямбды — [DataLayerItem, Mode]
107 Если (const FWorldPartitionActorFilter* Filter = DataLayerItem->GetFilter())
109   Объявляет — FWorldPartitionActorFilterMode::FFilter::FDataLayerFilters& DataLayerFilters = Mode->FindChecked(Filter);
110   Объявляет — const FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter& DataLayerFilter = DataLayerFilters.FindChecked(DataLayerItem->GetAssetPath());
112   Возвращает DataLayerFilter.bOverride.IsSet() && DataLayerFilter.bOverride.GetValue()
114 Возвращает false
```

<a id="sym-1149931"></a>

## FWorldPartitionActorFilterHierarchy::FWorldPartitionActorFilterHierarchy

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 7 · function

```
FWorldPartitionActorFilterHierarchy::FWorldPartitionActorFilterHierarchy(FWorldPartitionActorFilterMode * Mode)
```

AST · строки 7–11

```
8 Инициализирует — :ISceneOutlinerHierarchy(Mode)
9 Пустое тело функции.
```

<a id="sym-1149932"></a>

## FWorldPartitionActorFilterHierarchy::~FWorldPartitionActorFilterHierarchy

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 13 · function

```
FWorldPartitionActorFilterHierarchy::~FWorldPartitionActorFilterHierarchy()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-1149933"></a>

## FWorldPartitionActorFilterHierarchy::Create

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 18 · function

```
TUniquePtr<FWorldPartitionActorFilterHierarchy> FWorldPartitionActorFilterHierarchy::Create(FWorldPartitionActorFilterMode * Mode)
```

AST · строки 18–21

```
20 Возвращает TUniquePtr<FWorldPartitionActorFilterHierarchy>(new FWorldPartitionActorFilterHierarchy(Mode))
```

<a id="sym-1149934"></a>

## FWorldPartitionActorFilterHierarchy::CreateItems

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 23 · function

```
void FWorldPartitionActorFilterHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 23–34

```
25 Объявляет — FWorldPartitionActorFilterMode* FilterMode = static_cast<FWorldPartitionActorFilterMode*>(Mode);
26 Вызывает check(FilterMode)
27 Объявляет — const FWorldPartitionActorFilter* Filter = FilterMode->GetFilter();
28 Вызывает check(Filter)
29 Если (FSceneOutlinerTreeItemPtr FilterTreeItem = Mode->CreateItemFor<FWorldPartitionActorFilterItem>(FWorldPartitionActorFilterItem::FTreeItemData(Filter), true))
31   Вызывает OutItems.Add(FilterTreeItem)
32   Вызывает CreateChildren(FilterTreeItem, OutItems, true)
```

<a id="sym-1149935"></a>

## FWorldPartitionActorFilterHierarchy::CreateChildren

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 36 · function

```
void FWorldPartitionActorFilterHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

Передаёт управление CreateChildren с аргументами Item, OutItems, false. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает CreateChildren(Item, OutItems, false)
```

<a id="sym-1149936"></a>

## FWorldPartitionActorFilterHierarchy::CreateChildren

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 41 · function

```
void FWorldPartitionActorFilterHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutItems,bool bRecursive) const
```

AST · строки 41–65

```
43 Если (FWorldPartitionActorFilterItem* FilterItem = Item->CastTo<FWorldPartitionActorFilterItem>())
45   Перебор — for (auto& [AssetPath, DataLayerFilter] : FilterItem->GetFilter()->DataLayerFilters)
47     Если (FSceneOutlinerTreeItemPtr FilterTreeDataLayerItem = Mode->CreateItemFor<FWorldPartitionActorFilterDataLayerItem>(FWorldPartitionActorFilterDataLayerItem::FTreeItemData(FilterItem->GetFilter(), AssetPath), true))
49       Вызывает OutItems.Add(FilterTreeDataLayerItem)
53   Перебор — for (auto& [ActorGuid, ChildFilter] : FilterItem->GetFilter()->GetChildFilters())
55     Если (FSceneOutlinerTreeItemPtr FilterTreeItem = Mode->CreateItemFor<FWorldPartitionActorFilterItem>(FWorldPartitionActorFilterItem::FTreeItemData(ChildFilter), true))
57       Вызывает OutItems.Add(FilterTreeItem)
58       Если (bRecursive)
60         Вызывает CreateChildren(FilterTreeItem, OutItems, true)
```

<a id="sym-1149937"></a>

## FWorldPartitionActorFilterHierarchy::FindOrCreateParentItem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.cpp, строка 67 · function

```
FSceneOutlinerTreeItemPtr FWorldPartitionActorFilterHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 67–96

```
69 Объявляет — const FWorldPartitionActorFilter* ParentFilter = nullptr;
71 Если (const FWorldPartitionActorFilterItem* FilterItem = Item.CastTo<FWorldPartitionActorFilterItem>())
73   Записывает в ParentFilter значение FilterItem->GetFilter()->GetParentFilter()
76 Иначе
76   Если (const FWorldPartitionActorFilterDataLayerItem* DataLayerItem = Item.CastTo<FWorldPartitionActorFilterDataLayerItem>())
78     Записывает в ParentFilter значение DataLayerItem->GetFilter()
81 Если (!ParentFilter)
83   Возвращает nullptr
86 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(FWorldPartitionActorFilterItem::ComputeTreeItemID(FWorldPartitionActorFilterItem::FTreeItemData(ParentFilter))))
88   Возвращает *ParentItem
90 Иначе
90   Если (bCreate)
92     Возвращает Mode->CreateItemFor<FWorldPartitionActorFilterItem>(FWorldPartitionActorFilterItem::FTreeItemData(ParentFilter))
95 Возвращает nullptr
```

<a id="sym-1149938"></a>

## FWorldPartitionActorFilterMode::FWorldPartitionActorFilterMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 10 · function

```
FWorldPartitionActorFilterMode::FWorldPartitionActorFilterMode(SSceneOutliner * InSceneOutliner,TSharedPtr<FWorldPartitionActorFilterMode::FFilter> InFilter)
```

AST · строки 10–14

```
11 Инициализирует — : ISceneOutlinerMode(InSceneOutliner) , Filter(InFilter)
13 Пустое тело функции.
```

<a id="sym-1149939"></a>

## FWorldPartitionActorFilterMode::Rebuild

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 16 · function

```
void FWorldPartitionActorFilterMode::Rebuild()
```

AST · строки 16–19

```
18 Записывает в Hierarchy значение CreateHierarchy()
```

<a id="sym-1149940"></a>

## FWorldPartitionActorFilterMode::GetTypeSortPriority

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 21 · function

```
int32 FWorldPartitionActorFilterMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 21–29

```
23 Если (Item.IsA<FWorldPartitionActorFilterDataLayerItem>())
25   Возвращает 0
28 Возвращает 1
```

<a id="sym-1149941"></a>

## FWorldPartitionActorFilterMode::CreateHierarchy

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 31 · function

```
TUniquePtr<ISceneOutlinerHierarchy> FWorldPartitionActorFilterMode::CreateHierarchy()
```

AST · строки 31–35

```
33 Объявляет — TUniquePtr<FWorldPartitionActorFilterHierarchy> NewHierarchy = FWorldPartitionActorFilterHierarchy::Create(this);
34 Возвращает NewHierarchy
```

<a id="sym-1149942"></a>

## FWorldPartitionActorFilterMode::FFilter::FFilter

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 37 · function

```
FWorldPartitionActorFilterMode::FFilter::FFilter(TSharedPtr<FWorldPartitionActorFilter> InLevelFilter,const TArray<const FWorldPartitionActorFilter * > & InSelectedFilters)
```

Границы Ctags · строки 37–52

```
40 Вызывает Initialize(LevelFilter.Get())
41 Цикл — for (int i = 0; i < InSelectedFilters.Num(); ++i)
43   Если (i == 0)
45     Вызывает Override(InSelectedFilters[i])
47   Иначе
49     Вызывает Merge(InSelectedFilters[i])
```

<a id="sym-1149943"></a>

## FWorldPartitionActorFilterMode::FFilter::Initialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 54 · function

```
void FWorldPartitionActorFilterMode::FFilter::Initialize(const FWorldPartitionActorFilter * InFilter)
```

Границы Ctags · строки 54–71

```
56 Объявляет — TFunction<void(const FWorldPartitionActorFilter*)> InitializeInternal = [this, &InitializeInternal](const FWorldPartitionActorFilter* InFilterInternal) { FFilter::FDataLayerFilters& DataLayerFilters = FilterValues.Add(InFilterInternal); for (auto& [AssetPath, DataLayerFilter] : InFilterInternal->DataLayerFilters) { // Initialize new merged filter to not overriden and overriden value false DataLayerFilters.Add(AssetPath, FFilter::FDataLayerFilter(false, DataLayerFilter.bIncluded)); } for (auto& [ActorGuid, WorldPartitionActorFilter] : InFilterInternal->GetChildFilters()) { InitializeInternal(WorldPartitionActorFilter); } };
70 Вызывает InitializeInternal(InFilter)
```

<a id="sym-1149944"></a>

## FWorldPartitionActorFilterMode::FFilter::Initialize::__anon0589793a0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 57 · function

```
FWorldPartitionActorFilterMode::FFilter::Initialize::__anon0589793a0102(const FWorldPartitionActorFilter* InFilterInternal)
```

Лямбда AST · строки 57–69

```
56 Захват лямбды — [this, &InitializeInternal]
58 Объявляет — FFilter::FDataLayerFilters& DataLayerFilters = FilterValues.Add(InFilterInternal);
59 Перебор — for (auto& [AssetPath, DataLayerFilter] : InFilterInternal->DataLayerFilters)
62   Вызывает DataLayerFilters.Add(AssetPath, FFilter::FDataLayerFilter(false, DataLayerFilter.bIncluded))
65 Перебор — for (auto& [ActorGuid, WorldPartitionActorFilter] : InFilterInternal->GetChildFilters())
67   Вызывает InitializeInternal(WorldPartitionActorFilter)
```

<a id="sym-1149945"></a>

## FWorldPartitionActorFilterMode::FFilter::Override

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 73 · function

```
void FWorldPartitionActorFilterMode::FFilter::Override(const FWorldPartitionActorFilter * Other)
```

Границы Ctags · строки 73–98

```
75 Объявляет — TFunction<void(const FWorldPartitionActorFilter*, const FWorldPartitionActorFilter*)> OverrideInternal = [this, &OverrideInternal](const FWorldPartitionActorFilter* InValue, const FWorldPartitionActorFilter* InOverride) { if (FFilter::FDataLayerFilters* DataLayerFilters = FilterValues.Find(InValue)) { for (auto& [AssetPath, DataLayerFilter] : InOverride->DataLayerFilters) { if (FFilter::FDataLayerFilter* Found = DataLayerFilters->Find(AssetPath)) { Found->bOverride = true; Found->bIncluded = DataLayerFilter.bIncluded; } } } for (auto& [ActorGuid, WorldPartitionActorFilter] : InOverride->GetChildFilters()) { if (FWorldPartitionActorFilter*const* ChildFilter = InValue->GetChildFilters().Find(ActorGuid)) { OverrideInternal(*ChildFilter, WorldPartitionActorFilter); } } };
97 Вызывает OverrideInternal(LevelFilter.Get(), Other)
```

<a id="sym-1149946"></a>

## FWorldPartitionActorFilterMode::FFilter::Override::__anon0589793a0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 76 · function

```
FWorldPartitionActorFilterMode::FFilter::Override::__anon0589793a0202(const FWorldPartitionActorFilter* InValue, const FWorldPartitionActorFilter* InOverride)
```

Лямбда AST · строки 76–96

```
75 Захват лямбды — [this, &OverrideInternal]
77 Если (FFilter::FDataLayerFilters* DataLayerFilters = FilterValues.Find(InValue))
79   Перебор — for (auto& [AssetPath, DataLayerFilter] : InOverride->DataLayerFilters)
81     Если (FFilter::FDataLayerFilter* Found = DataLayerFilters->Find(AssetPath))
83       Записывает в Found->bOverride значение true
84       Записывает в Found->bIncluded значение DataLayerFilter.bIncluded
89 Перебор — for (auto& [ActorGuid, WorldPartitionActorFilter] : InOverride->GetChildFilters())
91   Если (FWorldPartitionActorFilter*const* ChildFilter = InValue->GetChildFilters().Find(ActorGuid))
93     Вызывает OverrideInternal(*ChildFilter, WorldPartitionActorFilter)
```

<a id="sym-1149947"></a>

## FWorldPartitionActorFilterMode::FFilter::Merge

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 100 · function

```
void FWorldPartitionActorFilterMode::FFilter::Merge(const FWorldPartitionActorFilter * Other)
```

Границы Ctags · строки 100–132

```
102 Объявляет — TFunction<void(const FWorldPartitionActorFilter*, const FWorldPartitionActorFilter*)> MergeInternal = [this, &MergeInternal](const FWorldPartitionActorFilter* InValue, const FWorldPartitionActorFilter* InMerge) { if (FFilter::FDataLayerFilters* DataLayerFilters = FilterValues.Find(InValue)) { for (auto& [AssetPath, DataLayerFilter] : *DataLayerFilters) { const FWorldPartitionActorFilter::FDataLayerFilter* Found = InMerge ? InMerge->DataLayerFilters.Find(AssetPath) : nullptr; if (DataLayerFilter.bOverride.IsSet()) { if (DataLayerFilter.bOverride.GetValue() != !!Found) { DataLayerFilter.bOverride.Reset(); DataLayerFilter.bIncluded.Reset(); } else if (DataLayerFilter.bOverride.GetValue() && DataLayerFilter.bIncluded.IsSet() && Found && DataLayerFilter.bIncluded.GetValue() != Found->bIncluded) { DataLayerFilter.bIncluded.Reset(); } } } } for (auto& [ActorGuid, WorldPartitionActorFilter] : InValue->GetChildFilters()) { FWorldPartitionActorFilter*const* MergeChild = InMerge ? InMerge->GetChildFilters().Find(ActorGuid) : nullptr; MergeInternal(WorldPartitionActorFilter, MergeChild ? *MergeChild : nullptr ); } };
131 Вызывает MergeInternal(LevelFilter.Get(), Other)
```

<a id="sym-1149948"></a>

## FWorldPartitionActorFilterMode::FFilter::Merge::__anon0589793a0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 103 · function

```
FWorldPartitionActorFilterMode::FFilter::Merge::__anon0589793a0302(const FWorldPartitionActorFilter* InValue, const FWorldPartitionActorFilter* InMerge)
```

Лямбда AST · строки 103–130

```
102 Захват лямбды — [this, &MergeInternal]
104 Если (FFilter::FDataLayerFilters* DataLayerFilters = FilterValues.Find(InValue))
106   Перебор — for (auto& [AssetPath, DataLayerFilter] : *DataLayerFilters)
108     Объявляет — const FWorldPartitionActorFilter::FDataLayerFilter* Found = InMerge ? InMerge->DataLayerFilters.Find(AssetPath) : nullptr;
110     Если (DataLayerFilter.bOverride.IsSet())
112       Если (DataLayerFilter.bOverride.GetValue() != !!Found)
114         Вызывает DataLayerFilter.bOverride.Reset()
115         Вызывает DataLayerFilter.bIncluded.Reset()
117       Иначе
117         Если (DataLayerFilter.bOverride.GetValue() && DataLayerFilter.bIncluded.IsSet() && Found && DataLayerFilter.bIncluded.GetValue() != Found->bIncluded)
119           Вызывает DataLayerFilter.bIncluded.Reset()
125 Перебор — for (auto& [ActorGuid, WorldPartitionActorFilter] : InValue->GetChildFilters())
127   Объявляет — FWorldPartitionActorFilter*const* MergeChild = InMerge ? InMerge->GetChildFilters().Find(ActorGuid) : nullptr;
128   Вызывает MergeInternal(WorldPartitionActorFilter, MergeChild ? *MergeChild : nullptr )
```

<a id="sym-1149949"></a>

## FWorldPartitionActorFilterMode::Apply

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 134 · function

```
void FWorldPartitionActorFilterMode::Apply(FWorldPartitionActorFilter & InOutResult) const
```

Передаёт управление Filter->Apply с аргументами &InOutResult. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Filter->Apply(&InOutResult)
```

<a id="sym-1149950"></a>

## FWorldPartitionActorFilterMode::FFilter::Apply

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 139 · function

```
void FWorldPartitionActorFilterMode::FFilter::Apply(FWorldPartitionActorFilter * InOutResult) const
```

Границы Ctags · строки 139–186

```
141 Объявляет — TFunction<bool(const FWorldPartitionActorFilter*, FWorldPartitionActorFilter*)> ApplyInternal = [this, &ApplyInternal](const FWorldPartitionActorFilter* InValue, FWorldPartitionActorFilter* InResult) { const FFilter::FDataLayerFilters& MergedDataLayerFilter = FilterValues.FindChecked(InValue); for (auto& [AssetPath, DataLayerFilter] : InValue->DataLayerFilters) { const auto& Found = MergedDataLayerFilter.FindChecked(AssetPath); if (Found.bOverride.IsSet()) { if (Found.bOverride.GetValue()) { if (Found.bIncluded.IsSet()) { InResult->DataLayerFilters.FindOrAdd(AssetPath).bIncluded = Found.bIncluded.GetValue(); } } else { InResult->DataLayerFilters.Remove(AssetPath); } } } for (auto& [ActorGuid, WorldPartitionActorFilter] : InValue->GetChildFilters()) { if (FWorldPartitionActorFilter* const* ChildResultFilter = InResult->GetChildFilters().Find(ActorGuid)) { if (!ApplyInternal(WorldPartitionActorFilter, *ChildResultFilter)) { InResult->RemoveChildFilter(ActorGuid); } } else { FWorldPartitionActorFilter ChildResult; if (ApplyInternal(WorldPartitionActorFilter, &ChildResult)) { InResult->AddChildFilter(ActorGuid, new FWorldPartitionActorFilter(MoveTemp(ChildResult))); } } } return InResult->DataLayerFilters.Num() > 0 || InResult->GetChildFilters().Num(); };
185 Вызывает ApplyInternal(LevelFilter.Get(), InOutResult)
```

<a id="sym-1149951"></a>

## FWorldPartitionActorFilterMode::FFilter::Apply::__anon0589793a0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterMode.cpp, строка 142 · function

```
FWorldPartitionActorFilterMode::FFilter::Apply::__anon0589793a0402(const FWorldPartitionActorFilter* InValue, FWorldPartitionActorFilter* InResult)
```

Лямбда AST · строки 142–183

```
141 Захват лямбды — [this, &ApplyInternal]
143 Объявляет — const FFilter::FDataLayerFilters& MergedDataLayerFilter = FilterValues.FindChecked(InValue);
144 Перебор — for (auto& [AssetPath, DataLayerFilter] : InValue->DataLayerFilters)
146   Объявляет — const auto& Found = MergedDataLayerFilter.FindChecked(AssetPath);
147   Если (Found.bOverride.IsSet())
149     Если (Found.bOverride.GetValue())
151       Если (Found.bIncluded.IsSet())
153         Записывает в InResult->DataLayerFilters.FindOrAdd(AssetPath).bIncluded значение Found.bIncluded.GetValue()
156     Иначе
158       Вызывает InResult->DataLayerFilters.Remove(AssetPath)
163 Перебор — for (auto& [ActorGuid, WorldPartitionActorFilter] : InValue->GetChildFilters())
165   Если (FWorldPartitionActorFilter* const* ChildResultFilter = InResult->GetChildFilters().Find(ActorGuid))
167     Если (!ApplyInternal(WorldPartitionActorFilter, *ChildResultFilter))
169       Вызывает InResult->RemoveChildFilter(ActorGuid)
172   Иначе
174     Объявляет — FWorldPartitionActorFilter ChildResult;
175     Если (ApplyInternal(WorldPartitionActorFilter, &ChildResult))
177       Вызывает InResult->AddChildFilter(ActorGuid, new FWorldPartitionActorFilter(MoveTemp(ChildResult)))
182 Возвращает InResult->DataLayerFilters.Num() > 0 || InResult->GetChildFilters().Num()
```

<a id="sym-1149952"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::~FWorldPartitionActorFilterPropertyTypeCustomization

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 27 · function

```
FWorldPartitionActorFilterPropertyTypeCustomization::~FWorldPartitionActorFilterPropertyTypeCustomization()
```

AST · строки 27–30

```
29 Вызывает FWorldPartitionActorFilter::GetOnWorldPartitionActorFilterChanged().Remove(WorldPartitionActorFilterChangedHandle)
```

<a id="sym-1149953"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 32 · function

```
void FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 32–127

```
34 Если (!GetDefault<UEditorExperimentalSettings>()->bEnableWorldPartitionActorFilters)
36   Вызывает StructPropertyHandle->MarkHiddenByCustomization()
37   Завершает вызов без значения
40 Объявляет — TArray<UObject*> OuterObjects;
41 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
44 Объявляет — TSharedPtr<FWorldPartitionActorFilterMode::FFilter> ModeFilter = CreateModeFilter(OuterObjects);
45 Если (!ModeFilter)
47   Завершает вызов без значения
50 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([=](SSceneOutliner* Outliner) { return new FWorldPartitionActorFilterMode(Outliner, ModeFilter); });
55 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
57 Записывает в InitOptions.bShowHeaderRow значение false
58 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение false
59 Записывает в InitOptions.bShowCreateNewFolder значение false
60 Записывает в InitOptions.ModeFactory значение ModeFactory
63 Вызывает InitOptions.ColumnMap.Add(FWorldPartitionActorFilterColumn::ID, FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FWorldPartitionActorFilterColumn(InSceneOutliner)); }), false, TOptional<float>(), LOCTEXT("WorldPartitionActorFilterColumn","Filter")))
64 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 1, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
67 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
70 Объявляет — const FSimpleDelegate OnValueChanged = FSimpleDelegate::CreateLambda([PropertyUtils = StructCustomizationUtils.GetPropertyUtilities()]() { PropertyUtils->ForceRefresh(); FWorldPartitionActorFilter::RequestFilterRefresh(true); });
77 Записывает в WorldPartitionActorFilterChangedHandle значение FWorldPartitionActorFilter::GetOnWorldPartitionActorFilterChanged().AddLambda([PropertyUtils = StructCustomizationUtils.GetPropertyUtilities()]() { PropertyUtils->ForceRefresh(); })
82 Записывает в SceneOutliner значение SceneOutlinerModule.CreateSceneOutliner(InitOptions)
84 Объявляет — auto OnApplyFilter = [StructPropertyHandle, OnValueChanged, this]() { const FWorldPartitionActorFilterMode* Mode = static_cast<const FWorldPartitionActorFilterMode*>(SceneOutliner->GetMode()); ApplyFilter(StructPropertyHandle, *Mode); OnValueChanged.Execute(); return FReply::Handled(); };
92 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .MinDesiredWidth(2000.f) // Set very large as it is the only way for the Outliner to expand to take all the space .MinDesiredHeight(150.f) .MaxDesiredHeight(300.f) .IsEnabled(StructPropertyHandle->IsEditable()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SceneOutliner.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 4.0f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda(OnApplyFilter) .Text(LOCTEXT("ApplyFilter", "Apply")) .ToolTipText(LOCTEXT("ApplyFilterToolTip", "Apply Filter")) ] ] ]
126 Вызывает StructPropertyHandle->SetOnPropertyValueChanged(OnValueChanged)
```

<a id="sym-1149954"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 51 · function

```
FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950102(SSceneOutliner* Outliner)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [=]
52 Возвращает new FWorldPartitionActorFilterMode(Outliner, ModeFilter)
```

<a id="sym-1149955"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 63 · function

```
FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950202(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает MakeShareable(new FWorldPartitionActorFilterColumn(InSceneOutliner))
```

<a id="sym-1149956"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 71 · function

```
FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950302()
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [PropertyUtils = StructCustomizationUtils.GetPropertyUtilities()]
72 Вызывает PropertyUtils->ForceRefresh()
73 Вызывает FWorldPartitionActorFilter::RequestFilterRefresh(true)
```

<a id="sym-1149957"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 78 · function

```
FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950402()
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [PropertyUtils = StructCustomizationUtils.GetPropertyUtilities()]
79 Вызывает PropertyUtils->ForceRefresh()
```

<a id="sym-1149958"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.cpp, строка 85 · function

```
FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader::__anonf2fe35950502()
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [StructPropertyHandle, OnValueChanged, this]
86 Объявляет — const FWorldPartitionActorFilterMode* Mode = static_cast<const FWorldPartitionActorFilterMode*>(SceneOutliner->GetMode());
87 Вызывает ApplyFilter(StructPropertyHandle, *Mode)
88 Вызывает OnValueChanged.Execute()
89 Возвращает FReply::Handled()
```

<a id="sym-1149959"></a>

## SWorldPartitionActorFilterLabel::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 27 · function

```
SWorldPartitionActorFilterLabel::SLATE_BEGIN_ARGS(SWorldPartitionActorFilterLabel)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1149960"></a>

## SWorldPartitionActorFilterLabel::SLATE_END_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 28 · function

```
SWorldPartitionActorFilterLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 28–68

```
32 Записывает в TreeItemPtr значение StaticCastSharedRef<ISceneOutlinerTreeItem>(TreeItem.AsShared())
33 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
35 Записывает в HighlightText значение SceneOutliner.GetFilterHighlightText()
37 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(FSceneOutlinerDefaultTreeItemMetrics::IconSize()) .HeightOverride(FSceneOutlinerDefaultTreeItemMetrics::IconSize()) [ SNew(SImage) .Image(this, &SWorldPartitionActorFilterLabel::GetIcon) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SWorldPartitionActorFilterLabel::GetDisplayText) .ToolTipText(this, &SWorldPartitionActorFilterLabel::GetDisplayText) .ColorAndOpacity(this, &SWorldPartitionActorFilterLabel::GetForegroundColor) ] ] ]
```

<a id="sym-1149961"></a>

## SWorldPartitionActorFilterLabel::GetDisplayText

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 75 · function

```
FText SWorldPartitionActorFilterLabel::GetDisplayText() const
```

AST · строки 75–79

```
77 Объявляет — auto Item = TreeItemPtr.Pin();
78 Возвращает Item.IsValid() ? FText::FromString(Item->GetDisplayString()) : FText()
```

<a id="sym-1149962"></a>

## SWorldPartitionActorFilterLabel::GetIcon

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 81 · function

```
const FSlateBrush * SWorldPartitionActorFilterLabel::GetIcon() const
```

AST · строки 81–108

```
83 Если (FSceneOutlinerTreeItemPtr PinnedPtr = TreeItemPtr.Pin(); PinnedPtr.IsValid())
85   Если (WeakSceneOutliner.IsValid())
87     Если (FWorldPartitionActorFilterItemBase* WorldPartitionActorFilterItem = PinnedPtr->CastTo<FWorldPartitionActorFilterItemBase>())
89       Если (UClass* BrushClass = WorldPartitionActorFilterItem->GetIconClass())
91         Объявляет — const FSlateBrush* CachedBrush = WeakSceneOutliner.Pin()->GetCachedIconForClass(BrushClass->GetFName());
92         Если (CachedBrush != nullptr)
94           Возвращает CachedBrush
96         Иначе
98           Объявляет — const FSlateBrush* FoundSlateBrush = FSlateIconFinder::FindIconBrushForClass(BrushClass);
99           Вызывает WeakSceneOutliner.Pin()->CacheIconForClass(BrushClass->GetFName(), const_cast<FSlateBrush*>(FoundSlateBrush))
100           Возвращает FoundSlateBrush
107 Возвращает nullptr
```

<a id="sym-1149963"></a>

## SWorldPartitionActorFilterLabel::GetForegroundColor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 110 · function

```
FSlateColor SWorldPartitionActorFilterLabel::GetForegroundColor() const
```

AST · строки 110–118

```
112 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
114   Возвращает BaseColor.GetValue()
117 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1149964"></a>

## FWorldPartitionActorFilterItemBase::GenerateLabelWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 121 · function

```
TSharedRef<SWidget> FWorldPartitionActorFilterItemBase::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SWorldPartitionActorFilterLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает SNew(SWorldPartitionActorFilterLabel, *this, Outliner, InRow)
```

<a id="sym-1149965"></a>

## FWorldPartitionActorFilterItem::FWorldPartitionActorFilterItem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 126 · function

```
FWorldPartitionActorFilterItem::FWorldPartitionActorFilterItem(const FWorldPartitionActorFilterItem::FTreeItemData & InData)
```

AST · строки 126–130

```
127 Инициализирует — : FWorldPartitionActorFilterItemBase(FWorldPartitionActorFilterItem::Type) , Data(InData)
129 Пустое тело функции.
```

<a id="sym-1149966"></a>

## FWorldPartitionActorFilterItem::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 132 · function

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterItem::GetID() const
```

Возвращает результат ComputeTreeItemID с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ComputeTreeItemID(Data)
```

<a id="sym-1149967"></a>

## FWorldPartitionActorFilterItem::GetDisplayString

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 137 · function

```
FString FWorldPartitionActorFilterItem::GetDisplayString() const
```

AST · строки 137–140

```
139 Возвращает Data.Filter->DisplayName
```

<a id="sym-1149968"></a>

## FWorldPartitionActorFilterItem::GetIconClass

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 142 · function

```
UClass * FWorldPartitionActorFilterItem::GetIconClass() const
```

Возвращает результат ALevelInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает ALevelInstance::StaticClass()
```

<a id="sym-1149969"></a>

## FWorldPartitionActorFilterItem::ComputeTreeItemID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 147 · function

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterItem::ComputeTreeItemID(const FWorldPartitionActorFilterItem::FTreeItemData & InData)
```

AST · строки 147–150

```
149 Возвращает FSceneOutlinerTreeItemID(GetTypeHash(InData.Filter))
```

<a id="sym-1149970"></a>

## FWorldPartitionActorFilterDataLayerItem::FWorldPartitionActorFilterDataLayerItem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 152 · function

```
FWorldPartitionActorFilterDataLayerItem::FWorldPartitionActorFilterDataLayerItem(const FWorldPartitionActorFilterDataLayerItem::FTreeItemData & InData)
```

AST · строки 152–156

```
153 Инициализирует — : FWorldPartitionActorFilterItemBase(FWorldPartitionActorFilterDataLayerItem::Type) , Data(InData)
155 Пустое тело функции.
```

<a id="sym-1149971"></a>

## FWorldPartitionActorFilterDataLayerItem::GetID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 158 · function

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterDataLayerItem::GetID() const
```

Возвращает результат ComputeTreeItemID с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает ComputeTreeItemID(Data)
```

<a id="sym-1149972"></a>

## FWorldPartitionActorFilterDataLayerItem::GetDisplayString

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 163 · function

```
FString FWorldPartitionActorFilterDataLayerItem::GetDisplayString() const
```

AST · строки 163–166

```
165 Возвращает Data.Filter->DataLayerFilters[Data.AssetPath].DisplayName
```

<a id="sym-1149973"></a>

## FWorldPartitionActorFilterDataLayerItem::GetIconClass

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 168 · function

```
UClass * FWorldPartitionActorFilterDataLayerItem::GetIconClass() const
```

Возвращает результат UDataLayerAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает UDataLayerAsset::StaticClass()
```

<a id="sym-1149974"></a>

## FWorldPartitionActorFilterDataLayerItem::ComputeTreeItemID

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 173 · function

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterDataLayerItem::ComputeTreeItemID(const FWorldPartitionActorFilterDataLayerItem::FTreeItemData & InData)
```

AST · строки 173–176

```
175 Возвращает FSceneOutlinerTreeItemID(GetTypeHash(InData.Filter) ^ GetTypeHash(InData.AssetPath))
```

<a id="sym-1149975"></a>

## FWorldPartitionActorFilterDataLayerItem::GetDefaultValue

Source/Editor/WorldPartitionEditor/Private/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.cpp, строка 178 · function

```
bool FWorldPartitionActorFilterDataLayerItem::GetDefaultValue() const
```

AST · строки 178–182

```
180 Вызывает check(IsValid())
181 Возвращает Data.Filter->DataLayerFilters.FindChecked(Data.AssetPath).bIncluded
```

<a id="sym-1149976"></a>

## FHLODCompareCommands::RegisterCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareCommands.cpp, строка 7 · function

```
void FHLODCompareCommands::RegisterCommands()
```

AST · строки 7–17

```
9 Вызывает UI_COMMAND(ViewModeLit, "Lit", "Switch to Lit view mode", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::One))
10 Вызывает UI_COMMAND(ViewModeWireframe, "Wireframe", "Switch to Wireframe view mode", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::Two))
11 Вызывает UI_COMMAND(ViewModeBaseColor, "Base Color", "Switch to Base Color buffer visualization", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::Three))
12 Вызывает UI_COMMAND(ViewModeMetallic, "Metallic", "Switch to Metallic buffer visualization", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::Four))
13 Вызывает UI_COMMAND(ViewModeRoughness, "Roughness", "Switch to Roughness buffer visualization", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::Five))
14 Вызывает UI_COMMAND(ViewModeSpecular, "Specular", "Switch to Specular buffer visualization", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::Six))
15 Вызывает UI_COMMAND(ViewModeWorldNormal, "World Normal", "Switch to World Normal buffer visualization", EUserInterfaceActionType::RadioButton, FInputChord(EModifierKey::Alt, EKeys::Seven))
16 Вызывает UI_COMMAND(GoToHLODDistance, "Go to HLOD Distance", "Move camera to the HLOD minimum visible distance", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
```

<a id="sym-1149977"></a>

## FHLODCompareCommands::FHLODCompareCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareCommands.h, строка 12 · function

```
FHLODCompareCommands::FHLODCompareCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FHLODCompareCommands>(TEXT("HLODCompare"), NSLOCTEXT("Contexts", "HLODCompare", "HLOD Compare"), NAME_None, FAppStyle::GetAppStyleSetName())
14 Пустое тело функции.
```

<a id="sym-1149978"></a>

## FHLODCompareCommands::RegisterCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareCommands.h, строка 17 · prototype

```
void FHLODCompareCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149976)

<a id="sym-1149979"></a>

## FHLODCompareViewportClient::FHLODCompareViewportClient

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.cpp, строка 7 · function

```
FHLODCompareViewportClient::FHLODCompareViewportClient(FPreviewScene * InPreviewScene,const TSharedRef<SEditorViewport> & InEditorViewportWidget,TWeakPtr<SHLODCompareWindow> InCompareWindow)
```

AST · строки 7–13

```
8 Инициализирует — : FEditorViewportClient(nullptr, InPreviewScene, InEditorViewportWidget) , CompareWindow(InCompareWindow)
11 Вызывает SetRealtime(true)
12 Вызывает SetViewportType(LVT_Perspective)
```

<a id="sym-1149980"></a>

## FHLODCompareViewportClient::PerspectiveCameraMoved

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.cpp, строка 15 · function

```
void FHLODCompareViewportClient::PerspectiveCameraMoved()
```

AST · строки 15–26

```
17 Вызывает FEditorViewportClient::PerspectiveCameraMoved()
19 Если (!bIsSyncing)
21   Если (TSharedPtr<SHLODCompareWindow> Window = CompareWindow.Pin())
23     Вызывает Window->OnCameraMoved(this)
```

<a id="sym-1149981"></a>

## FHLODCompareViewportClient::SetViewMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.cpp, строка 28 · function

```
void FHLODCompareViewportClient::SetViewMode(EViewModeIndex InViewModeIndex)
```

AST · строки 28–39

```
30 Вызывает FEditorViewportClient::SetViewMode(InViewModeIndex)
32 Если (!bIsSyncing)
34   Если (TSharedPtr<SHLODCompareWindow> Window = CompareWindow.Pin())
36     Вызывает Window->OnViewModeChanged(this)
```

<a id="sym-1149982"></a>

## FHLODCompareViewportClient::SyncCameraFrom

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.cpp, строка 41 · function

```
void FHLODCompareViewportClient::SyncCameraFrom(const FHLODCompareViewportClient & Other)
```

AST · строки 41–57

```
43 Записывает в bIsSyncing значение true
50 Вызывает ToggleOrbitCamera(Other.bUsingOrbitCamera)
52 Вызывает SetViewLocation(Other.GetViewLocation())
53 Вызывает SetViewRotation(Other.GetViewRotation())
54 Вызывает SetLookAtLocation(Other.GetLookAtLocation())
55 Вызывает SetOrthoZoom(Other.GetOrthoZoom())
56 Записывает в bIsSyncing значение false
```

<a id="sym-1149983"></a>

## FHLODCompareViewportClient::Draw

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.cpp, строка 59 · function

```
void FHLODCompareViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 59–77

```
62 Если (TSharedPtr<FHLODCompareViewportClient> Sibling = SiblingClient.Pin())
64   Записывает в CurrentBufferVisualizationMode значение Sibling->CurrentBufferVisualizationMode
68 Вызывает EngineShowFlags.SetTemporalAA(GetViewMode() != VMI_VisualizeBuffer)
71 Если (FPreviewScene* Scene = GetPreviewScene())
73   Вызывает Scene->UpdateCaptureContents()
76 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-1149984"></a>

## FHLODCompareViewportClient::SyncViewModeFrom

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.cpp, строка 79 · function

```
void FHLODCompareViewportClient::SyncViewModeFrom(const FHLODCompareViewportClient & Other)
```

AST · строки 79–84

```
81 Записывает в bIsSyncing значение true
82 Вызывает SetViewMode(Other.GetViewMode())
83 Записывает в bIsSyncing значение false
```

<a id="sym-1149985"></a>

## FHLODCompareViewportClient::FHLODCompareViewportClient

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 14 · prototype

```
FHLODCompareViewportClient::FHLODCompareViewportClient(FPreviewScene * InPreviewScene,const TSharedRef<SEditorViewport> & InEditorViewportWidget,TWeakPtr<SHLODCompareWindow> InCompareWindow)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149979)

<a id="sym-1149986"></a>

## FHLODCompareViewportClient::PerspectiveCameraMoved

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 17 · prototype

```
void FHLODCompareViewportClient::PerspectiveCameraMoved()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149980)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1149987"></a>

## FHLODCompareViewportClient::SetViewMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 18 · prototype

```
void FHLODCompareViewportClient::SetViewMode(EViewModeIndex InViewModeIndex)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149981)

<a id="sym-1149988"></a>

## FHLODCompareViewportClient::Draw

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 19 · prototype

```
void FHLODCompareViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149983)

<a id="sym-1149989"></a>

## FHLODCompareViewportClient::SyncCameraFrom

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 21 · prototype

```
void FHLODCompareViewportClient::SyncCameraFrom(const FHLODCompareViewportClient & Other)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149982)

<a id="sym-1149990"></a>

## FHLODCompareViewportClient::SyncViewModeFrom

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 22 · prototype

```
void FHLODCompareViewportClient::SyncViewModeFrom(const FHLODCompareViewportClient & Other)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149984)

<a id="sym-1149991"></a>

## FHLODCompareViewportClient::SetSiblingClient

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODCompareViewportClient.h, строка 25 · function

```
void FHLODCompareViewportClient::SetSiblingClient(TWeakPtr<FHLODCompareViewportClient> InSibling)
```

Выполняет присваивание SiblingClient из InSibling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в SiblingClient значение InSibling
```

<a id="sym-1149992"></a>

## FWorldPartitionHLODEditorData::FWorldPartitionHLODEditorData

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 17 · function

```
FWorldPartitionHLODEditorData::FWorldPartitionHLODEditorData(UWorldPartition * InWorldPartition)
```

AST · строки 17–31

```
18 Инициализирует — : WorldPartition(InWorldPartition) , LastStateUpdate(INDEX_NONE)
21 Вызывает WorldPartition->OnActorDescContainerInstanceRegistered.AddRaw(this, &FWorldPartitionHLODEditorData::OnActorDescContainerInstanceRegistered)
22 Вызывает WorldPartition->OnActorDescContainerInstanceUnregistered.AddRaw(this, &FWorldPartitionHLODEditorData::OnActorDescContainerInstanceUnregistered)
25 Вызывает WorldPartition->ForEachActorDescContainerInstance([this](UActorDescContainerInstance* InContainerInstance) { OnActorDescContainerInstanceRegistered(InContainerInstance); })
30 Записывает в ExternalDirtyActorsTracker значение MakeUnique<FExternalDirtyActorsTracker>(WorldPartition->GetWorld()->PersistentLevel, this)
```

<a id="sym-1149993"></a>

## FWorldPartitionHLODEditorData::FWorldPartitionHLODEditorData::__anonb7ae77bd0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 26 · function

```
FWorldPartitionHLODEditorData::FWorldPartitionHLODEditorData::__anonb7ae77bd0102(UActorDescContainerInstance* InContainerInstance)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [this]
27 Вызывает OnActorDescContainerInstanceRegistered(InContainerInstance)
```

<a id="sym-1149994"></a>

## FWorldPartitionHLODEditorData::~FWorldPartitionHLODEditorData

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 33 · function

```
FWorldPartitionHLODEditorData::~FWorldPartitionHLODEditorData()
```

AST · строки 33–37

```
35 Вызывает WorldPartition->OnActorDescContainerInstanceRegistered.RemoveAll(this)
36 Вызывает WorldPartition->OnActorDescContainerInstanceUnregistered.RemoveAll(this)
```

<a id="sym-1149995"></a>

## FWorldPartitionHLODEditorData::OnActorDescContainerInstanceRegistered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 39 · function

```
void FWorldPartitionHLODEditorData::OnActorDescContainerInstanceRegistered(UActorDescContainerInstance * InContainerInstance)
```

AST · строки 39–94

```
41 Вызывает check(!PerContainerInstanceHLODActorDataMap.Contains(InContainerInstance))
43 Объявляет — FContainerInstanceHLODActorData* ContainerInstanceHLODActorData = nullptr;
46 Цикл — for (UActorDescContainerInstance::TConstIterator<AWorldPartitionHLOD> HLODIterator(InContainerInstance); HLODIterator; ++HLODIterator)
49   Если (!ContainerInstanceHLODActorData)
51     Записывает в ContainerInstanceHLODActorData значение &PerContainerInstanceHLODActorDataMap.Emplace(InContainerInstance)
54   Объявляет — const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODIterator->GetActorDesc();
55   Объявляет — const FGuid& HLODActorGuid = HLODActorDesc.GetGuid();
57   Объявляет — TUniquePtr<FHLODSceneNode>& HLODSceneNode = ContainerInstanceHLODActorData->HLODActorNodes.Emplace(HLODActorGuid, new FHLODSceneNode());
58   Записывает в HLODSceneNode->Bounds значение HLODActorDesc.GetEditorBounds().TransformBy(WorldPartition->GetInstanceTransform())
62 Если (!ContainerInstanceHLODActorData)
64   Завершает вызов без значения
68 Цикл — for (UActorDescContainerInstance::TConstIterator<AWorldPartitionHLOD> HLODIterator(InContainerInstance); HLODIterator; ++HLODIterator)
70   Объявляет — const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODIterator->GetActorDesc();
71   Объявляет — const FGuid& HLODActorGuid = HLODActorDesc.GetGuid();
72   Объявляет — TUniquePtr<FHLODSceneNode>& HLODSceneNode = ContainerInstanceHLODActorData->HLODActorNodes.FindChecked(HLODActorGuid);
74   Перебор — for (const FGuid& ChildHLODActorGuid : HLODActorDesc.GetChildHLODActors())
76     Если (TUniquePtr<FHLODSceneNode>* ChildHLODSceneNodePtr = ContainerInstanceHLODActorData->HLODActorNodes.Find(ChildHLODActorGuid))
78       Объявляет — FHLODSceneNode* ChildHLODSceneNode = ChildHLODSceneNodePtr->Get();
79       Записывает в ChildHLODSceneNode->ParentHLOD значение HLODSceneNode.Get()
81       Вызывает HLODSceneNode->ChildrenHLODs.Add(ChildHLODSceneNode)
87 Перебор — for (const auto& [HLODActorGuid, HLODActorNode] : ContainerInstanceHLODActorData->HLODActorNodes)
89   Если (HLODActorNode->ParentHLOD == nullptr)
91     Вызывает ContainerInstanceHLODActorData->TopLevelHLODActorNodes.Add(HLODActorNode.Get())
```

<a id="sym-1149996"></a>

## FWorldPartitionHLODEditorData::OnActorDescContainerInstanceUnregistered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 96 · function

```
void FWorldPartitionHLODEditorData::OnActorDescContainerInstanceUnregistered(UActorDescContainerInstance * InContainerInstance)
```

Передаёт управление PerContainerInstanceHLODActorDataMap.Remove с аргументами InContainerInstance. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает PerContainerInstanceHLODActorDataMap.Remove(InContainerInstance)
```

<a id="sym-1149997"></a>

## FBoundsWithVolume::FBoundsWithVolume

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 103 · function

```
FBoundsWithVolume::FBoundsWithVolume(const FBox & InBox)
```

AST · строки 103–107

```
104 Инициализирует — : Box(InBox) , Volume(Box.GetVolume())
106 Пустое тело функции.
```

<a id="sym-1149998"></a>

## GatherLoadedActorsBounds

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 114 · function

```
void GatherLoadedActorsBounds(TArray<FBoundsWithVolume> & OutLoadedBounds,TSet<const FWorldPartitionActorDescInstance * > & InProcessedActors,const FWorldPartitionActorDescInstance * InActorDescInstance,const UActorDescContainerInstance * InContainerInstance,const TOptional<FTransform> & InContainerTransform=TOptional<FTransform> ())
```

AST · строки 114–156

```
116 Если (InActorDescInstance)
118   Объявляет — bool bIsAlreadyInSet;
119   Вызывает InProcessedActors.FindOrAdd(InActorDescInstance, &bIsAlreadyInSet)
121   Если (bIsAlreadyInSet)
123     Завершает вызов без значения
127   Если (InActorDescInstance->GetIsSpatiallyLoaded() && InActorDescInstance->GetActorIsHLODRelevant() && InActorDescInstance->IsEditorRelevant())
129     Объявляет — const FBox Box = InContainerTransform.IsSet() ? InActorDescInstance->GetEditorBounds().TransformBy(InContainerTransform.GetValue()) : InActorDescInstance->GetEditorBounds();
130     Вызывает OutLoadedBounds.Emplace(Box)
134   Перебор — for (const FGuid& ReferenceGuid : InActorDescInstance->GetReferences())
136     Если (const FWorldPartitionActorDescInstance* ReferenceActorDescInstance = InContainerInstance->GetActorDescInstance(ReferenceGuid))
138       Вызывает GatherLoadedActorsBounds(OutLoadedBounds, InProcessedActors, ReferenceActorDescInstance, InContainerInstance, InContainerTransform)
143   Если (InActorDescInstance->IsChildContainerInstance())
145     Объявляет — FWorldPartitionActorDesc::FContainerInstance ContainerInstance;
146     Если (InActorDescInstance->GetChildContainerInstance(ContainerInstance))
148       Объявляет — FTransform ContainerWorldSpaceTransform = InContainerTransform.IsSet() ? ContainerInstance.Transform * InContainerTransform.GetValue() : ContainerInstance.Transform;
149       Цикл — for (UActorDescContainerInstance::TConstIterator<> Iterator(ContainerInstance.ContainerInstance); Iterator; ++Iterator)
151         Вызывает GatherLoadedActorsBounds(OutLoadedBounds, InProcessedActors, *Iterator, ContainerInstance.ContainerInstance, ContainerWorldSpaceTransform)
```

<a id="sym-1149999"></a>

## FWorldPartitionHLODEditorData::IsLoadedActorsStateInitialized

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 158 · function

```
bool FWorldPartitionHLODEditorData::IsLoadedActorsStateInitialized() const
```

Результат определяет оператор != для левого операнда LastStateUpdate и правого операнда INDEX_NONE.

AST · строки 158–161

```
160 Возвращает LastStateUpdate != INDEX_NONE
```

<a id="sym-1150000"></a>

## FWorldPartitionHLODEditorData::ClearLoadedActorsState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 163 · function

```
void FWorldPartitionHLODEditorData::ClearLoadedActorsState()
```

AST · строки 163–167

```
166 Операция — LastStateUpdate++
```

