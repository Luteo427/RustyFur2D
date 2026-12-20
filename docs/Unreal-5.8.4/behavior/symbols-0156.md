# Записи 155001–156000

[По модулям](README.md) · [Предыдущий том](symbols-0155.md) · [Следующий том](symbols-0157.md)

<a id="sym-155001"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1197 · function

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginName,const FString & NameToReplace,const FString & PluginLocation,const FNewPluginParamsWithDescriptor & CreationParams,FLoadPluginParams & LoadParams)
```

AST · строки 1197–1226

```
1200 Если (PluginName.IsEmpty())
1202   Если (LoadParams.OutFailReason)
1204     Записывает в *LoadParams.OutFailReason значение LOCTEXT("CreateNewPluginParam_NoPluginName", "Missing plugin name")
1206   Возвращает nullptr
1209 Если (PluginLocation.IsEmpty())
1211   Если (LoadParams.OutFailReason)
1213     Записывает в *LoadParams.OutFailReason значение LOCTEXT("CreateNewPluginParam_NoPluginLocation", "Missing plugin location")
1215   Возвращает nullptr
1218 Если (!FPluginUtils::ValidateNewPluginNameAndLocation(PluginName, PluginLocation, LoadParams.OutFailReason))
1220   Возвращает nullptr
1223 Объявляет — const FString PluginFilePath = FPluginUtils::GetPluginFilePath(PluginLocation, PluginName, /*bFullPath*/ true);
1225 Возвращает PluginUtils::CreateAndLoadNewPluginInternal(PluginName, NameToReplace, PluginLocation, PluginFilePath, CreationParams, LoadParams)
```

<a id="sym-155002"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1228 · function

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginFilePath,const FNewPluginParams & CreationParams,FLoadPluginParams & LoadParams)
```

AST · строки 1228–1234

```
1230 Объявляет — FPluginUtils::FNewPluginParamsWithDescriptor ExCreationParams;
1231 Вызывает PluginUtils::InitializeNewPluginParamsWithDescriptor(GetPluginName(PluginFilePath), CreationParams, ExCreationParams)
1233 Возвращает CreateAndLoadNewPlugin(PluginFilePath, ExCreationParams, LoadParams)
```

<a id="sym-155003"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1236 · function

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginFilePath,const FNewPluginParamsWithDescriptor & CreationParams,FLoadPluginParams & LoadParams)
```

AST · строки 1236–1259

```
1239 Если (PluginFilePath.IsEmpty())
1241   Если (LoadParams.OutFailReason)
1243     Записывает в *LoadParams.OutFailReason значение LOCTEXT("CreateNewPluginParam_NoPluginFilePath", "Missing plugin file name")
1245   Возвращает nullptr
1248 Если (!FPluginUtils::ValidateNewPluginFilePath(PluginFilePath, LoadParams.OutFailReason))
1250   Возвращает nullptr
1253 Объявляет — const FString PluginName = GetPluginName(PluginFilePath);
1255 Объявляет — FString FullPluginFilePath = FPaths::ConvertRelativePathToFull(PluginFilePath);
1256 Вызывает FPaths::MakePlatformFilename(FullPluginFilePath)
1258 Возвращает PluginUtils::CreateAndLoadNewPluginInternal(PluginName, !CreationParams.NameToReplace.IsEmpty() ? CreationParams.NameToReplace : PluginName, FString(), FullPluginFilePath, CreationParams, LoadParams)
```

<a id="sym-155004"></a>

## FPluginUtils::LoadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1261 · function

```
TSharedPtr<IPlugin> FPluginUtils::LoadPlugin(const FString & PluginName,const FString & PluginLocation,FLoadPluginParams & LoadParams)
```

AST · строки 1261–1264

```
1263 Возвращает LoadPlugin(FPluginUtils::GetPluginFilePath(PluginLocation, PluginName), LoadParams)
```

<a id="sym-155005"></a>

## FPluginUtils::LoadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1266 · function

```
TSharedPtr<IPlugin> FPluginUtils::LoadPlugin(const FString & PluginFilePath,FLoadPluginParams & LoadParams)
```

AST · строки 1266–1286

```
1269 Если (!FPaths::FileExists(PluginFilePath))
1271   Если (LoadParams.OutFailReason)
1273     Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("PluginFileDoesNotExist", "Plugin file does not exist\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(PluginFilePath)))
1275   Возвращает nullptr
1278 Объявляет — const FString PluginName = GetPluginName(PluginFilePath);
1279 Если (!IsValidPluginName(PluginName, LoadParams.OutFailReason))
1281   Возвращает nullptr
1284 Объявляет — const FString PluginLocation = FPaths::GetPath(FPaths::GetPath(PluginFilePath));
1285 Возвращает PluginUtils::LoadPluginInternal(PluginName, PluginLocation, PluginFilePath, LoadParams, /*bIsNewPlugin*/ false)
```

<a id="sym-155006"></a>

## FPluginUtils::FindLoadedPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1288 · function

```
TSharedPtr<IPlugin> FPluginUtils::FindLoadedPlugin(const FString & PluginDescriptorFileName)
```

AST · строки 1288–1299

```
1290 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(FPaths::GetBaseFilename(PluginDescriptorFileName));
1291 Если (Plugin && Plugin->IsEnabled() && FPaths::IsSamePath(Plugin->GetDescriptorFileName(), PluginDescriptorFileName) && (!Plugin->CanContainContent() || FPackageName::MountPointExists(Plugin->GetMountedAssetPath())))
1296   Возвращает Plugin
1298 Возвращает TSharedPtr<IPlugin>()
```

<a id="sym-155007"></a>

## FPluginUtils::FindPluginFromPackagePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1301 · function

```
TSharedPtr<IPlugin> FPluginUtils::FindPluginFromPackagePath(FName PackagePath)
```

AST · строки 1301–1305

```
1303 Объявляет — FNameBuilder PackagePathNameBuilder(PackagePath);
1304 Возвращает FindPluginFromPackagePath(PackagePathNameBuilder)
```

<a id="sym-155008"></a>

## FPluginUtils::FindPluginFromPackagePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1307 · function

```
TSharedPtr<IPlugin> FPluginUtils::FindPluginFromPackagePath(FStringView PackagePath)
```

AST · строки 1307–1322

```
1309 Объявляет — TSharedPtr<IPlugin> Plugin;
1310 Объявляет — static const FStringView ScriptPath = TEXTVIEW("/Script/");
1311 Если (PackagePath.StartsWith(ScriptPath))
1313   Объявляет — const FName ModuleName(PackagePath.RightChop(ScriptPath.Len()));
1314   Записывает в Plugin значение IPluginManager::Get().GetModuleOwnerPlugin(ModuleName)
1316 Иначе
1318   Объявляет — const FStringView MountPoint = FPathViews::GetMountPointNameFromPath(PackagePath);
1319   Записывает в Plugin значение IPluginManager::Get().FindPlugin(MountPoint)
1321 Возвращает Plugin
```

<a id="sym-155009"></a>

## FPluginUtils::UnloadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1324 · function

```
bool FPluginUtils::UnloadPlugin(const TSharedRef<IPlugin> & Plugin,FText * OutFailReason)
```

Возвращает результат UnloadPlugins с аргументами { Plugin }, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1327

```
1326 Возвращает UnloadPlugins({ Plugin }, OutFailReason)
```

<a id="sym-155010"></a>

## FPluginUtils::UnloadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1329 · function

```
bool FPluginUtils::UnloadPlugin(const FString & PluginName,FText * OutFailReason)
```

AST · строки 1329–1336

```
1331 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
1333   Возвращает UnloadPlugin(Plugin.ToSharedRef(), OutFailReason)
1335 Возвращает true
```

<a id="sym-155011"></a>

## FPluginUtils::UnloadPlugins

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1338 · function

```
bool FPluginUtils::UnloadPlugins(const TConstArrayView<TSharedRef<IPlugin>> Plugins,FText * OutFailReason)
```

AST · строки 1338–1388

```
1340 Если (Plugins.Num() == 0)
1342   Возвращает true
1346 Объявляет — FText ErrorMsg;
1347 Если (!UnloadPluginsAssets(Plugins, &ErrorMsg))
1350   Вызывает UE_LOGF(LogPluginUtils, Error, "Failed to unload some assets prior to unmounting plugins\n%ls", *ErrorMsg.ToString())
1356 Объявляет — bool bSuccess = true;
1358 Объявляет — FTextBuilder ErrorBuilder;
1359 Объявляет — bool bPluginUnmounted = false;
1361 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
1363   Если (Plugin->IsMounted())
1365     Записывает в bPluginUnmounted значение true
1367     Объявляет — FText FailReason;
1368     Если (!IPluginManager::Get().UnmountExplicitlyLoadedPlugin(Plugin->GetName(), &FailReason))
1370       Вызывает UE_LOGF(LogPluginUtils, Error, "Plugin %ls cannot be unloaded: %ls", *Plugin->GetName(), *FailReason.ToString())
1371       Вызывает ErrorBuilder.AppendLine(FailReason)
1372       Записывает в bSuccess значение false
1377 Если (bPluginUnmounted)
1379   Вызывает IPluginManager::Get().RefreshPluginsList()
1382 Если (!bSuccess && OutFailReason)
1384   Записывает в *OutFailReason значение ErrorBuilder.ToText()
1387 Возвращает bSuccess
```

<a id="sym-155012"></a>

## FPluginUtils::UnloadPlugins

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1390 · function

```
bool FPluginUtils::UnloadPlugins(const TConstArrayView<FString> PluginNames,FText * OutFailReason)
```

AST · строки 1390–1402

```
1392 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
1393 Вызывает Plugins.Reserve(PluginNames.Num())
1394 Перебор — for (const FString& PluginName : PluginNames)
1396   Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
1398     Вызывает Plugins.Add(Plugin.ToSharedRef())
1401 Возвращает UnloadPlugins(Plugins, OutFailReason)
```

<a id="sym-155013"></a>

## FPluginUtils::UnloadPluginAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1404 · function

```
bool FPluginUtils::UnloadPluginAssets(const TSharedRef<IPlugin> & Plugin,FText * OutFailReason)
```

AST · строки 1404–1407

```
1406 Возвращает UnloadPluginAssets(Plugin->GetName(), OutFailReason)
```

<a id="sym-155014"></a>

## FPluginUtils::UnloadPluginAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1409 · function

```
bool FPluginUtils::UnloadPluginAssets(const FString & PluginName,FText * OutFailReason)
```

AST · строки 1409–1415

```
1411 Объявляет — TSet<FString> PluginNames;
1412 Вызывает PluginNames.Reserve(1)
1413 Вызывает PluginNames.Add(PluginName)
1414 Возвращает UnloadPluginsAssets(PluginNames, OutFailReason)
```

<a id="sym-155015"></a>

## FPluginUtils::UnloadPluginsAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1417 · function

```
bool FPluginUtils::UnloadPluginsAssets(const TConstArrayView<TSharedRef<IPlugin>> Plugins,FText * OutFailReason)
```

AST · строки 1417–1430

```
1419 Объявляет — TSet<FString> PluginNames;
1420 Вызывает PluginNames.Reserve(Plugins.Num())
1421 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
1423   Если (Plugin->IsMounted())
1425     Вызывает PluginNames.Add(Plugin->GetName())
1429 Возвращает UnloadPluginsAssets(PluginNames, OutFailReason)
```

<a id="sym-155016"></a>

## FPluginUtils::UnloadPluginsAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1432 · function

```
bool FPluginUtils::UnloadPluginsAssets(const TSet<FString> & PluginNames,FText * OutFailReason)
```

AST · строки 1432–1470

```
1434 Объявляет — bool bSuccess = true;
1435 Если (!PluginNames.IsEmpty())
1437   Объявляет — const double StartTime = FPlatformTime::Seconds();
1439   Объявляет — TArray<UPackage*> PackagesToUnload;
1440   Цикл — for (TObjectIterator<UPackage> It; It; ++It)
1442     Объявляет — const FNameBuilder PackageName(It->GetFName());
1443     Объявляет — const FStringView PackageMountPointName = FPathViews::GetMountPointNameFromPath(PackageName);
1444     Если (PluginNames.ContainsByHash(GetTypeHash(PackageMountPointName), PackageMountPointName))
1446       Вызывает PackagesToUnload.Add(*It)
1450   Если (PackagesToUnload.Num() > 0)
1452     Объявляет — FText ErrorMsg;
1453     Вызывает UPackageTools::UnloadPackages(PackagesToUnload, ErrorMsg, /*bUnloadDirtyPackages=*/true)
1457     Если (!ErrorMsg.IsEmpty())
1459       Если (OutFailReason)
1461         Записывает в *OutFailReason значение MoveTemp(ErrorMsg)
1463       Записывает в bSuccess значение false
1467   Вызывает UE_LOGF(LogPluginUtils, Log, "Unloading assets from %d plugins took %0.2f sec", PluginNames.Num(), FPlatformTime::Seconds() - StartTime)
1469 Возвращает bSuccess
```

<a id="sym-155017"></a>

## FPluginUtils::UnloadPluginsAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1472 · function

```
bool FPluginUtils::UnloadPluginsAssets(const TConstArrayView<FString> PluginNames,FText * OutFailReason)
```

AST · строки 1472–1481

```
1474 Объявляет — TSet<FString> PluginNamesSet;
1475 Вызывает PluginNamesSet.Reserve(PluginNames.Num())
1476 Перебор — for (const FString& PluginName : PluginNames)
1478   Вызывает PluginNamesSet.Add(PluginName)
1480 Возвращает UnloadPluginsAssets(PluginNamesSet, OutFailReason)
```

<a id="sym-155018"></a>

## FPluginUtils::AddToPluginSearchPathIfNeeded

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1483 · function

```
bool FPluginUtils::AddToPluginSearchPathIfNeeded(const FString & Dir,bool bRefreshPlugins,bool bUpdateProjectFile)
```

AST · строки 1483–1538

```
1485 Объявляет — bool bSearchPathChanged = false;
1487 Объявляет — const bool bIsEnginePlugin = FPaths::IsUnderDirectory(Dir, FPaths::EnginePluginsDir());
1488 Объявляет — const bool bIsProjectPlugin = FPaths::IsUnderDirectory(Dir, FPaths::ProjectPluginsDir());
1489 Объявляет — const bool bIsModPlugin = FPaths::IsUnderDirectory(Dir, FPaths::ProjectModsDir());
1490 Объявляет — const bool bIsEnterprisePlugin = FPaths::IsUnderDirectory(Dir, FPaths::EnterprisePluginsDir());
1492 Если (bIsEnginePlugin || bIsProjectPlugin || bIsModPlugin || bIsEnterprisePlugin)
1494   Возвращает false
1497 Если (bUpdateProjectFile)
1499   Объявляет — bool bNeedToUpdate = true;
1500   Перебор — for (const FString& AdditionalDir : IProjectManager::Get().GetAdditionalPluginDirectories())
1502     Если (FPaths::IsUnderDirectory(Dir, AdditionalDir))
1504       Записывает в bNeedToUpdate значение false
1505       Выходит из ближайшего цикла или switch — break;
1509   Если (bNeedToUpdate)
1511     Записывает в bSearchPathChanged значение GameProjectUtils::UpdateAdditionalPluginDirectory(Dir, /*bAdd*/ true)
1514 Иначе
1516   Объявляет — bool bNeedToUpdate = true;
1517   Перебор — for (const FString& AdditionalDir : IPluginManager::Get().GetAdditionalPluginSearchPaths())
1519     Если (FPaths::IsUnderDirectory(Dir, AdditionalDir))
1521       Записывает в bNeedToUpdate значение false
1522       Выходит из ближайшего цикла или switch — break;
1526   Если (bNeedToUpdate)
1528     Записывает в bSearchPathChanged значение IPluginManager::Get().AddPluginSearchPath(Dir, /*bShouldRefresh*/ false)
1532 Если (bSearchPathChanged && bRefreshPlugins)
1534   Вызывает IPluginManager::Get().RefreshPluginsList()
1537 Возвращает bSearchPathChanged
```

<a id="sym-155019"></a>

## FPluginUtils::ValidateNewPluginNameAndLocation

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1540 · function

```
bool FPluginUtils::ValidateNewPluginNameAndLocation(const FString & PluginName,const FString & PluginLocation,FText * FailReason)
```

AST · строки 1540–1577

```
1543 Если (!IsValidPluginName(PluginName, FailReason))
1545   Возвращает false
1548 Если (!PluginLocation.IsEmpty())
1550   Если (!PluginUtils::ValidateNewPluginFilePath(FPluginUtils::GetPluginFilePath(PluginLocation, PluginName), FailReason))
1552     Возвращает false
1556   Если (!FPaths::ValidatePath(PluginLocation, FailReason))
1558     Если (FailReason)
1560       Записывает в *FailReason значение FText::Format(LOCTEXT("PluginLocationIsNotValidPath", "Plugin location is not a valid path\n{0}"), *FailReason)
1562     Возвращает false
1565   Если (!PluginUtils::ValidateNewPluginFolder(FPluginUtils::GetPluginFolder(PluginLocation, PluginName, true /*bFullPath*/), FailReason))
1567     Возвращает false
1571 Если (!PluginUtils::ValidateNewPluginName(PluginName, FailReason))
1573   Возвращает false
1576 Возвращает true
```

<a id="sym-155020"></a>

## FPluginUtils::ValidateNewPluginFilePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1579 · function

```
bool FPluginUtils::ValidateNewPluginFilePath(const FString & PluginFilePath,FText * FailReason)
```

AST · строки 1579–1605

```
1581 Объявляет — const FString PluginName = GetPluginName(PluginFilePath);
1584 Если (!IsValidPluginName(PluginName, FailReason))
1586   Возвращает false
1589 Если (!PluginUtils::ValidateNewPluginFilePath(PluginFilePath, FailReason))
1591   Возвращает false
1594 Если (!PluginUtils::ValidateNewPluginFolder(FPluginUtils::GetPluginFolder(PluginFilePath, true /*bFullPath*/), FailReason))
1596   Возвращает false
1599 Если (!PluginUtils::ValidateNewPluginName(PluginName, FailReason))
1601   Возвращает false
1604 Возвращает true
```

<a id="sym-155021"></a>

## FPluginUtils::IsValidPluginName

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1607 · function

```
bool FPluginUtils::IsValidPluginName(const FString & PluginName,FText * FailReason,const FText * PluginTermReplacement)
```

AST · строки 1607–1646

```
1609 Объявляет — static const FText PluginTerm = LOCTEXT("PluginTerm", "Plugin");
1610 Объявляет — const FText& PluginTermToUse = PluginTermReplacement ? *PluginTermReplacement : PluginTerm;
1613 Если (PluginName.IsEmpty())
1615   Если (FailReason)
1617     Записывает в *FailReason значение FText::Format(LOCTEXT("PluginNameIsEmpty", "{0} name cannot be empty"), PluginTermToUse)
1619   Возвращает false
1623 Объявляет — FString IllegalCharacters;
1624 Цикл — for (int32 CharIdx = 0; CharIdx < PluginName.Len(); ++CharIdx)
1626   Объявляет — const FString& Char = PluginName.Mid(CharIdx, 1);
1627   Если (!FChar::IsAlnum(Char[0]) && Char != TEXT("_") && Char != TEXT("-"))
1629     Если (!IllegalCharacters.Contains(Char))
1631       Обновляет IllegalCharacters операцией += с Char
1636 Если (IllegalCharacters.Len() > 0)
1638   Если (FailReason)
1640     Записывает в *FailReason значение FText::Format(LOCTEXT("PluginNameContainsIllegalCharacters", "{0} name cannot contain characters such as \"{1}\""), PluginTermToUse, FText::FromString(IllegalCharacters))
1642   Возвращает false
1645 Возвращает true
```

<a id="sym-155022"></a>

## FPluginUtilsModule::StartupModule

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtilsModule.cpp, строка 13 · function

```
void FPluginUtilsModule::StartupModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-155023"></a>

## FPluginUtilsModule::ShutdownModule

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtilsModule.cpp, строка 15 · function

```
void FPluginUtilsModule::ShutdownModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-155024"></a>

## FPluginUtilsModule::SupportsDynamicReloading

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtilsModule.cpp, строка 17 · function

```
bool FPluginUtilsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-155025"></a>

## IMPLEMENT_MODULE

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtilsModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FPluginUtilsModule,PluginUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-155026"></a>

## FPluginUtils::GetPluginFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 21 · prototype

```
FString FPluginUtils::GetPluginFolder(const FString & PluginLocation,const FString & PluginName,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154991)

Комментарий исходника

```
Returns the plugin folder.
@param PluginLocation directory that contains the plugin folder
@param PluginName name of the plugin
@param bFullPath ensures a full path is returned
```

<a id="sym-155027"></a>

## FPluginUtils::GetPluginFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 27 · prototype

```
FString FPluginUtils::GetPluginFolder(const FString & PluginFilePath,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154992)

Комментарий исходника

```
Returns the plugin folder from its uplugin file path.
@param PluginFilePath Plugin descriptor file path
```

<a id="sym-155028"></a>

## FPluginUtils::GetPluginFilePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 35 · prototype

```
FString FPluginUtils::GetPluginFilePath(const FString & PluginLocation,const FString & PluginName,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154993)

Комментарий исходника

```
Returns the uplugin file path.
@param PluginLocation directory that contains the plugin folder
@param PluginName name of the plugin
@param bFullPath ensures a full path is returned
```

<a id="sym-155029"></a>

## FPluginUtils::GetPluginName

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 41 · prototype

```
FString FPluginUtils::GetPluginName(const FString & PluginFilePath)
```

[Разбор связанной реализации](symbols-0155.md#sym-154994)

Комментарий исходника

```
Returns the plugin name from its uplugin file path.
@param PluginFilePath Plugin descriptor file path
```

<a id="sym-155030"></a>

## FPluginUtils::GetPluginContentFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 49 · prototype

```
FString FPluginUtils::GetPluginContentFolder(const FString & PluginLocation,const FString & PluginName,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154995)

Комментарий исходника

```
Returns the plugin Content folder.
@param PluginLocation directory that contains the plugin folder
@param PluginName name of the plugin
@param bFullPath ensures a full path is returned
```

<a id="sym-155031"></a>

## FPluginUtils::GetPluginContentFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 55 · prototype

```
FString FPluginUtils::GetPluginContentFolder(const FString & PluginFilePath,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154996)

Комментарий исходника

```
Returns the plugin Content folder from its uplugin file path.
@param PluginFilePath Plugin descriptor file path
```

<a id="sym-155032"></a>

## FPluginUtils::GetPluginResourcesFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 63 · prototype

```
FString FPluginUtils::GetPluginResourcesFolder(const FString & PluginLocation,const FString & PluginName,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154997)

Комментарий исходника

```
Returns the plugin Resources folder.
@param PluginLocation directory that contains the plugin folder
@param PluginName name of the plugin
@param bFullPath ensures a full path is returned
```

<a id="sym-155033"></a>

## FPluginUtils::GetPluginResourcesFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 69 · prototype

```
FString FPluginUtils::GetPluginResourcesFolder(const FString & PluginFilePath,bool bFullPath=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154998)

Комментарий исходника

```
Returns the plugin Resources folder from its uplugin file path.
@param PluginFilePath Plugin descriptor file path
```

<a id="sym-155034"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 221 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginName,const FString & PluginLocation,const FNewPluginParams & CreationParams,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0155.md#sym-154999)

Комментарий исходника

```
Helper to create and load a new plugin
@param PluginName Plugin name
@param PluginLocation Directory that contains the plugin folder
@param CreationParams Plugin creation parameters
@param LoadParams Plugin loading parameters
@return The newly created plugin. If something goes wrong during the creation process, the plugin folder gets deleted and null is returned.
@note LoadParams.OutFailReason outputs the reason the plugin creation or loading failed (if applicable)
@note Will fail if the plugin already exists
```

<a id="sym-155035"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 233 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginName,const FString & PluginLocation,const FNewPluginParamsWithDescriptor & CreationParams,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0155.md#sym-155000)

Комментарий исходника

```
Helper to create and load a new plugin
@param PluginName Plugin name
@param PluginLocation Directory that contains the plugin folder
@param CreationParams Plugin creation parameters
@param LoadParams Plugin loading parameters
@return The newly created plugin. If something goes wrong during the creation process, the plugin folder gets deleted and null is returned.
@note LoadParams.OutFailReason outputs the reason the plugin creation or loading failed (if applicable)
@note Will fail if the plugin already exists
```

<a id="sym-155036"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 247 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginName,const FString & NameToReplace,const FString & PluginLocation,const FNewPluginParamsWithDescriptor & CreationParams,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0156.md#sym-155001)

Комментарий исходника

```
Helper to create and load a new plugin
@param PluginName Plugin name
@param NameToReplace what will be used to replace PLUGIN_NAME in the given templates. Pass in PluginName here for default behavior
@param PluginLocation Directory that contains the plugin folder
@param CreationParams Plugin creation parameters
@param LoadParams Plugin loading parameters
@return The newly created plugin. If something goes wrong during the creation process, the plugin folder gets deleted and null is returned.
@note LoadParams.OutFailReason outputs the reason the plugin creation or loading failed (if applicable)
@note Will fail if the plugin already exists
```

<a id="sym-155037"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 259 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginFilePath,const FNewPluginParams & CreationParams,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0156.md#sym-155002)

Комментарий исходника

```
Helper to create and load a new plugin
@param PluginFilePath Plugin descriptor file path
@param CreationParams Plugin creation parameters
@param LoadParams Plugin loading parameters
@return The newly created plugin. If something goes wrong during the creation process, the plugin folder gets deleted and null is returned.
@note LoadParams.OutFailReason outputs the reason the plugin creation or loading failed (if applicable)
@note Will fail if the plugin already exists
@note This function can circumvent the standard plugin directory structure, in which case the newly created plugin may also need to be loaded by full path
```

<a id="sym-155038"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 271 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginFilePath,const FNewPluginParamsWithDescriptor & CreationParams,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0156.md#sym-155003)

Комментарий исходника

```
Helper to create and load a new plugin
@param PluginFilePath Plugin descriptor file path
@param CreationParams Plugin creation parameters
@param LoadParams Plugin loading parameters
@return The newly created plugin. If something goes wrong during the creation process, the plugin folder gets deleted and null is returned.
@note LoadParams.OutFailReason outputs the reason the plugin creation or loading failed (if applicable)
@note Will fail if the plugin already exists
@note This function can circumvent the standard plugin directory structure, in which case the newly created plugin may also need to be loaded by full path
```

<a id="sym-155039"></a>

## FPluginUtils::LoadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 280 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::LoadPlugin(const FString & PluginName,const FString & PluginLocation,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0156.md#sym-155004)

Комментарий исходника

```
Load/mount the specified plugin
@param PluginName Plugin name
@param PluginLocation Directory that contains the plugin folder
@param LoadParams Plugin loading parameters
@return The loaded plugin or null on failure
```

<a id="sym-155040"></a>

## FPluginUtils::LoadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 288 · function

```
TSharedPtr<IPlugin> FPluginUtils::LoadPlugin(const FString & PluginName,const FString & PluginLocation)
```

AST · строки 288–292

```
290 Объявляет — FLoadPluginParams Params;
291 Возвращает LoadPlugin(PluginName, PluginLocation, Params)
```

<a id="sym-155041"></a>

## FPluginUtils::LoadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 300 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::LoadPlugin(const FString & PluginFilePath,FLoadPluginParams & LoadParams)
```

[Разбор связанной реализации](symbols-0156.md#sym-155005)

Комментарий исходника

```
Load/mount the specified plugin
@param PluginFilePath Plugin descriptor file path
@param LoadParams Plugin loading parameters
@return The loaded plugin or null on failure
```

<a id="sym-155042"></a>

## FPluginUtils::LoadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 307 · function

```
TSharedPtr<IPlugin> FPluginUtils::LoadPlugin(const FString & PluginFilePath)
```

AST · строки 307–311

```
309 Объявляет — FLoadPluginParams Params;
310 Возвращает LoadPlugin(PluginFilePath, Params)
```

<a id="sym-155043"></a>

## FPluginUtils::FindLoadedPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 316 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::FindLoadedPlugin(const FString & PluginDescriptorFileName)
```

[Разбор связанной реализации](symbols-0156.md#sym-155006)

Комментарий исходника

```
Finds a loaded plugin from a plugin descriptor file path
```

<a id="sym-155044"></a>

## FPluginUtils::FindPluginFromPackagePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 324 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::FindPluginFromPackagePath(FName PackagePath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155007)

Комментарий исходника

```
Finds the plugin that contains the specified package, if any
@note This method supports C++ module packages (with the "/Script/" root)
@param PackagePath Unreal path of the package
@return Plugin or null if the package is not in a plugin
```

<a id="sym-155045"></a>

## FPluginUtils::FindPluginFromPackagePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 325 · prototype

```
TSharedPtr<IPlugin> FPluginUtils::FindPluginFromPackagePath(FStringView PackagePath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155008)

<a id="sym-155046"></a>

## FPluginUtils::UnloadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 335 · prototype

```
bool FPluginUtils::UnloadPlugin(const TSharedRef<IPlugin> & Plugin,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155009)

Комментарий исходника

```
Unload assets from the specified plugin and unmount it
@note Only works on content-only plugins; plugins with code modules cannot be safely unloaded
@warning Dirty assets that need to be saved will be unloaded anyway
@param Plugin Plugin to unload
@param OutFailReason Outputs the reason of the failure if any
@return Whether the plugin was successfully unloaded
```

<a id="sym-155047"></a>

## FPluginUtils::UnloadPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 345 · prototype

```
bool FPluginUtils::UnloadPlugin(const FString & PluginName,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155010)

Комментарий исходника

```
Unload assets from the specified plugin and unmount it
@note Only works on content-only plugins; plugins with code modules cannot be safely unloaded
@warning Dirty assets that need to be saved will be unloaded anyway
@param PluginName Name of the plugin to unload
@param OutFailReason Outputs the reason of the failure if any
@return Whether the plugin was successfully unloaded
```

<a id="sym-155048"></a>

## FPluginUtils::UnloadPlugins

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 355 · prototype

```
bool FPluginUtils::UnloadPlugins(const TConstArrayView<TSharedRef<IPlugin>> Plugins,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155011)

Комментарий исходника

```
Unload assets from the specified plugins and unmount them
@note Only works on content-only plugins; plugins with code modules cannot be safely unloaded
@warning Dirty assets that need to be saved will be unloaded anyway
@param Plugins Plugins to unload
@param OutFailReason Outputs the reason of the failure if any
@return Whether all plugins were successfully unloaded
```

<a id="sym-155049"></a>

## FPluginUtils::UnloadPlugins

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 365 · prototype

```
bool FPluginUtils::UnloadPlugins(const TConstArrayView<FString> PluginNames,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155012)

Комментарий исходника

```
Unload assets from the specified plugins and unmount them
@note Only works on content-only plugins; plugins with code modules cannot be safely unloaded
@warning Dirty assets that need to be saved will be unloaded anyway
@param PluginNames Names of the plugins to unload
@param OutFailReason Outputs the reason of the failure if any
@return Whether all plugins were successfully unloaded
```

<a id="sym-155050"></a>

## FPluginUtils::UnloadPluginAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 374 · prototype

```
bool FPluginUtils::UnloadPluginAssets(const TSharedRef<IPlugin> & Plugin,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155013)

Комментарий исходника

```
Unload assets from the specified plugin but does not unmount it
@warning Dirty assets that need to be saved will be unloaded anyway
@param Plugin Plugin to unload assets from
@param OutFailReason Outputs the reason of the failure if any
@return Whether plugin assets were successfully unloaded
```

<a id="sym-155051"></a>

## FPluginUtils::UnloadPluginAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 383 · prototype

```
bool FPluginUtils::UnloadPluginAssets(const FString & PluginName,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155014)

Комментарий исходника

```
Unload assets from the specified plugin but does not unmount it
@warning Dirty assets that need to be saved will be unloaded anyway
@param PluginName Name of the plugin to unload assets from
@param OutFailReason Outputs the reason of the failure if any
@return Whether plugin assets were successfully unloaded
```

<a id="sym-155052"></a>

## FPluginUtils::UnloadPluginsAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 392 · prototype

```
bool FPluginUtils::UnloadPluginsAssets(const TConstArrayView<TSharedRef<IPlugin>> Plugins,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155015)

Комментарий исходника

```
Unload assets from the specified plugins but does not unmount them
@warning Dirty assets that need to be saved will be unloaded anyway
@param Plugin Plugins to unload assets from
@param OutFailReason Outputs the reason of the failure if any
@return Whether plugin assets were successfully unloaded
```

<a id="sym-155053"></a>

## FPluginUtils::UnloadPluginsAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 401 · prototype

```
bool FPluginUtils::UnloadPluginsAssets(const TSet<FString> & PluginNames,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155016)

Комментарий исходника

```
Unload assets from the specified plugin but does not unmount them
@warning Dirty assets that need to be saved will be unloaded anyway
@param PluginNames Names of the plugins to unload assets from
@param OutFailReason Outputs the reason of the failure if any
@return Whether plugin assets were successfully unloaded
```

<a id="sym-155054"></a>

## FPluginUtils::UnloadPluginsAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 410 · prototype

```
bool FPluginUtils::UnloadPluginsAssets(const TConstArrayView<FString> PluginNames,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155017)

Комментарий исходника

```
Unload assets from the specified plugin but does not unmount them
@warning Dirty assets that need to be saved will be unloaded anyway
@param PluginNames Names of the plugins to unload assets from
@param OutFailReason Outputs the reason of the failure if any
@return Whether plugin assets were successfully unloaded
```

<a id="sym-155055"></a>

## FPluginUtils::AddToPluginSearchPathIfNeeded

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 420 · prototype

```
bool FPluginUtils::AddToPluginSearchPathIfNeeded(const FString & Dir,bool bRefreshPlugins=false,bool bUpdateProjectFile=false)
```

[Разбор связанной реализации](symbols-0156.md#sym-155018)

Комментарий исходника

```
Adds a directory to the list of paths that are recursively searched for plugins, 
if that directory isn't already under the search paths.
@param Dir Directory to add (doesn't have to be an absolute or normalized path)
@param bRefreshPlugins Whether to refresh plugins if the search path list gets modified
@param bUpdateProjectFile Whether to update the project additional plugin directories (persistently saved in uproject file) if needed
@return Whether the plugin search path was modified
```

<a id="sym-155056"></a>

## FPluginUtils::ValidateNewPluginNameAndLocation

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 430 · prototype

```
bool FPluginUtils::ValidateNewPluginNameAndLocation(const FString & PluginName,const FString & PluginLocation=FString (),FText * FailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155019)

Комментарий исходника

```
Validate that the plugin name is valid, that the name isn't already used by a registered plugin
and optionally that there isn't an unregistered plugin with that name that exists at the specified location.
@param PluginName Plugin name
@param PluginLocation Optional directory in which to look for a plugin that might not be registered
@param FailReason Optional output text describing why the validation failed
@return
```

<a id="sym-155057"></a>

## FPluginUtils::ValidateNewPluginFilePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 439 · prototype

```
bool FPluginUtils::ValidateNewPluginFilePath(const FString & PluginFilePath,FText * FailReason=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155020)

Комментарий исходника

```
Validate that the plugin name is valid, that the name isn't already used by a registered plugin
and optionally that there isn't an unregistered plugin with that name that exists at the plugin folder
@param PluginFilePath Plugin descriptor file path
@param FailReason Optional output text describing why the validation failed
@return
```

<a id="sym-155058"></a>

## FPluginUtils::IsValidPluginName

Plugins/Developer/PluginUtils/Source/PluginUtils/Public/PluginUtils.h, строка 447 · prototype

```
bool FPluginUtils::IsValidPluginName(const FString & PluginName,FText * FailReason=nullptr,const FText * PluginTermReplacement=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155021)

Комментарий исходника

```
Returns whether the specified plugin name is valid, regardless of whether it's already used
@param PluginName Plugin name
@param FailReason Optional output text specifying what is wrong with the plugin name
@param PluginTermReplacement If set, replaces the term "plugin" in the fail reason message
```

<a id="sym-155059"></a>

## FAdvancedCookLaunchExtensionInstance::FAdvancedCookLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 17 · function

```
FAdvancedCookLaunchExtensionInstance::FAdvancedCookLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 17–21

```
18 Инициализирует — : ProjectLauncher::FBuildCookRunCommandExtensionInstance(InArgs) , Owner(StaticCastSharedRef<FAdvancedCookLaunchExtension>(InArgs.Extension))
20 Пустое тело функции.
```

<a id="sym-155060"></a>

## FAdvancedCookLaunchExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 23 · function

```
TSharedRef<ProjectLauncher::FBuildCookRunExtension> FAdvancedCookLaunchExtensionInstance::CreateBuildCookRunExtension(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

AST · строки 23–26

```
25 Возвращает MakeShared<FBuildCookRunInstance>(InArgs)
```

<a id="sym-155061"></a>

## FAdvancedCookLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 29 · function

```
bool FAdvancedCookLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

Возвращает результат Owner->HasAdvancedCookOptions с аргументами InBuildCookRun. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Owner->HasAdvancedCookOptions(InBuildCookRun)
```

<a id="sym-155062"></a>

## FAdvancedCookLaunchExtensionInstance::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 34 · function

```
bool FAdvancedCookLaunchExtensionInstance::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

AST · строки 34–42

```
36 Если (!bWantToEnable && Owner->HasAdvancedCookOptions(InBuildCookRun))
38   Возвращает false
41 Возвращает true
```

<a id="sym-155063"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 47 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance(const FArgs & InArgs)
```

Границы Ctags · строки 47–56

```
50 Записывает в MapOption значение GetBuildCookRun()->GetCookedMaps().Num() > 0 ? EMapOption::Selected : EMapOption::Startup
52 Записывает в CachedCulturesToCook значение GetBuildCookRun()->GetCookedCultures()
53 Записывает в CultureOption значение (CachedCulturesToCook.Num() == 1 && CachedCulturesToCook.Contains(TEXT("en"))) ? ECultureOption::Default : ECultureOption::Custom
55 Вызывает LoadMapFilterState()
```

<a id="sym-155064"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 59 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeNode & ProfileTreeNode)
```

Границы Ctags · строки 59–97

```
61 Объявляет — auto IsVisible = [this]() { return (GetBuildCookRun()->GetCookMode() == ELauncherProfileCookModes::ByTheBook); };
66 Вызывает AddDefaultHeading(ProfileTreeNode) .AddBoolean( LOCTEXT("UnversionedCookLabel", "Unversioned Cook"), { .GetValue = [this]() { return GetBuildCookRun()->IsCookingUnversioned(); }, .SetValue = [this](bool bValue) { GetBuildCookRun()->SetUnversionedCooking(bValue); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->IsCookingUnversioned(); }, .IsVisible = IsVisible, .Validation = ProjectLauncher::FValidation({ELauncherProfileValidationErrors::UnversionedAndIncremental}), } ) .AddWidget( LOCTEXT("MapsToCookLabel", "Maps To Cook"), { .IsVisible = IsVisible, }, CreateMapListWidget() ) .AddWidget( LOCTEXT("CulturesToCookLabel", "Cultures To Cook"), { .IsVisible = IsVisible, }, CreateCultureListWidget() ) .AddString( LOCTEXT("AdditionalCookerOptionsLabel", "Additional Cooker Options"), { .GetValue = [this]() { return GetBuildCookRun()->GetCookOptions(); }, .SetValue = [this](FString Value) { GetBuildCookRun()->SetCookOptions( Value ); }, .GetDefaultValue = []() { return FString(); }, .IsVisible = IsVisible, } )
```

<a id="sym-155065"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 62 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0102()
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this]
63 Возвращает (GetBuildCookRun()->GetCookMode() == ELauncherProfileCookModes::ByTheBook)
```

<a id="sym-155066"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 69 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0202()
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [this]
69 Возвращает GetBuildCookRun()->IsCookingUnversioned()
```

<a id="sym-155067"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 70 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0302(bool bValue)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this]
70 Вызывает GetBuildCookRun()->SetUnversionedCooking(bValue)
```

<a id="sym-155068"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 71 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0402()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает GetDefaultBuildCookRun()->IsCookingUnversioned()
```

<a id="sym-155069"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 90 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0502()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this]
90 Возвращает GetBuildCookRun()->GetCookOptions()
```

<a id="sym-155070"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 91 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0602(FString Value)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Вызывает GetBuildCookRun()->SetCookOptions( Value )
```

<a id="sym-155071"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 92 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anoncf43fb0c0702()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FString()
```

<a id="sym-155072"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 103 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget()
```

Границы Ctags · строки 103–181

```
105 Записывает в MapListView значение SNew(SCustomLaunchMapListView, GetModel()) .OnSelectionChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapsToCook) .SelectedMaps(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapsToCook) .ProjectPath_Lambda( [this]() { return GetModel()->GetProjectPath(GetProfile()); }) .OnMapFilterChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnMapFilterChanged) .MapSourceFlags(MapSourceFlags)
114 Возвращает SNew(SVerticalBox) // map option controls +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // map option +SHorizontalBox::Slot() .Padding(0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EMapOption>) .Value( this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapOption) .OnValueChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapOption) +SSegmentedControl<EMapOption>::Slot(EMapOption::Startup) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StartupMapsLabel", "Startup Maps")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] +SSegmentedControl<EMapOption>::Slot(EMapOption::Selected) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectedMapsLabel", "Selected Maps")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ] // map selector controls (search etc) +SHorizontalBox::Slot() .Padding(8, 0) .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility_Lambda([this](){ return GetMapOption() == EMapOption::Selected ? EVisibility::Visible : EVisibility::Collapsed; } ) [ MapListView->MakeControlsWidget() ] ] ] // map list +SVerticalBox::Slot() .FillHeight(1) [ SNew(SVerticalResizeBox) .Visibility_Lambda([this](){ return (GetMapOption() == EMapOption::Selected) ? EVisibility::Visible : EVisibility::Collapsed; } ) .HandleHeight(4) .ContentHeight(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapListHeight) .ContentHeightChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapListHeight) .HandleColor( FAppStyle::Get().GetSlateColor("Colors.Secondary").GetSpecifiedColor() ) [ MapListView.ToSharedRef() ] ]
```

<a id="sym-155073"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget::__anoncf43fb0c0802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 109 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget::__anoncf43fb0c0802()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [this]
109 Возвращает GetModel()->GetProjectPath(GetProfile())
```

<a id="sym-155074"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget::__anoncf43fb0c0902

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 159 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget::__anoncf43fb0c0902()
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Возвращает GetMapOption() == EMapOption::Selected ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-155075"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget::__anoncf43fb0c0a02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 171 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget::__anoncf43fb0c0a02()
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Возвращает (GetMapOption() == EMapOption::Selected) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-155076"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 187 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget()
```

Границы Ctags · строки 187–263

```
189 Записывает в CultureListView значение SNew(SCustomLaunchCultureListView, GetModel()) .OnSelectionChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCulturesToCook) .SelectedCultures(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCulturesToCook) .ProjectPath_Lambda( [this]() { return GetModel()->GetProjectPath(GetProfile()); })
196 Возвращает SNew(SVerticalBox) // culture option controls +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // culture option +SHorizontalBox::Slot() .Padding(0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSegmentedControl<ECultureOption>) .Value( this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureOption) .OnValueChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureOption) +SSegmentedControl<ECultureOption>::Slot(ECultureOption::Default) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DefaultCultureLabel", "Default")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] +SSegmentedControl<ECultureOption>::Slot(ECultureOption::Custom) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CustomCultureLabel", "Custom")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ] // culture selector controls (search etc) +SHorizontalBox::Slot() .Padding(8, 0) .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility_Lambda([this](){ return GetCultureOption() == ECultureOption::Custom ? EVisibility::Visible : EVisibility::Collapsed; } ) [ CultureListView->MakeControlsWidget() ] ] ] // culture list +SVerticalBox::Slot() .FillHeight(1) [ SNew(SVerticalResizeBox) .Visibility_Lambda([this](){ return GetCultureOption() == ECultureOption::Custom ? EVisibility::Visible : EVisibility::Collapsed; } ) .HandleHeight(4) .ContentHeight(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureListHeight) .ContentHeightChanged(this, &FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureListHeight) .HandleColor( FAppStyle::Get().GetSlateColor("Colors.Secondary").GetSpecifiedColor() ) [ CultureListView.ToSharedRef() ] ]
```

<a id="sym-155077"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget::__anoncf43fb0c0b02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 193 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget::__anoncf43fb0c0b02()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this]
193 Возвращает GetModel()->GetProjectPath(GetProfile())
```

<a id="sym-155078"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget::__anoncf43fb0c0c02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 241 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget::__anoncf43fb0c0c02()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Возвращает GetCultureOption() == ECultureOption::Custom ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-155079"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget::__anoncf43fb0c0d02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 253 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget::__anoncf43fb0c0d02()
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [this]
253 Возвращает GetCultureOption() == ECultureOption::Custom ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-155080"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapsToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 267 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapsToCook(TArray<FString> MapsToCook)
```

Границы Ctags · строки 267–276

```
269 Вызывает GetBuildCookRun()->ClearCookedMaps()
270 Перебор — for (const FString& Map : MapsToCook)
272   Вызывает GetBuildCookRun()->AddCookedMap(Map)
275 Вызывает GetExtensionInstance()->BroadcastPropertyChanged()
```

<a id="sym-155081"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapsToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 278 · function

```
TArray<FString> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapsToCook() const
```

Границы Ctags · строки 278–281

```
280 Возвращает GetBuildCookRun()->GetCookedMaps()
```

<a id="sym-155082"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 283 · function

```
float FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapListHeight() const
```

Границы Ctags · строки 283–286

```
285 Возвращает MapListHeight
```

<a id="sym-155083"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 288 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapListHeight(float NewHeight)
```

Границы Ctags · строки 288–295

```
290 Объявляет — static const float MinMapListHeight = 100.0f;
292 Записывает в MapListHeight значение FMath::Max(NewHeight, MinMapListHeight)
294 Вызывает GetExtensionInstance()->RequestTreeRefresh()
```

<a id="sym-155084"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 297 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::EMapOption FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapOption() const
```

Границы Ctags · строки 297–300

```
299 Возвращает MapOption
```

<a id="sym-155085"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 302 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapOption(EMapOption NewMapOption)
```

Границы Ctags · строки 302–327

```
304 Объявляет — bool bShow = (NewMapOption == EMapOption::Selected);
306 Записывает в MapOption значение NewMapOption
308 Если (bShow)
311   Если (CachedMapsToCook.Num() > 0 && GetBuildCookRun()->GetCookedMaps().Num() == 0)
313     Вызывает SetMapsToCook(CachedMapsToCook)
314     Вызывает CachedMapsToCook.Reset()
317 Иначе
320   Записывает в CachedMapsToCook значение GetBuildCookRun()->GetCookedMaps()
321   Вызывает SetMapsToCook(TArray<FString>())
324 Вызывает GetExtensionInstance()->BroadcastPropertyChanged()
326 Вызывает MapListView->RefreshMapList()
```

<a id="sym-155086"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCulturesToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 332 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCulturesToCook(TArray<FString> CulturesToCook)
```

Границы Ctags · строки 332–341

```
334 Вызывает GetBuildCookRun()->ClearCookedCultures()
335 Перебор — for (const FString& Culture : CulturesToCook)
337   Вызывает GetBuildCookRun()->AddCookedCulture(Culture)
340 Вызывает GetExtensionInstance()->BroadcastPropertyChanged()
```

<a id="sym-155087"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCulturesToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 343 · function

```
TArray<FString> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCulturesToCook() const
```

Границы Ctags · строки 343–346

```
345 Возвращает GetBuildCookRun()->GetCookedCultures()
```

<a id="sym-155088"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 348 · function

```
float FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureListHeight() const
```

Границы Ctags · строки 348–351

```
350 Возвращает CultureListHeight
```

<a id="sym-155089"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 353 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureListHeight(float NewHeight)
```

Границы Ctags · строки 353–360

```
355 Объявляет — static const float MinCultureListHeight = 100.0f;
357 Записывает в CultureListHeight значение FMath::Max(NewHeight, MinCultureListHeight)
359 Вызывает GetExtensionInstance()->RequestTreeRefresh()
```

<a id="sym-155090"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 362 · function

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::ECultureOption FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureOption() const
```

Границы Ctags · строки 362–365

```
364 Возвращает CultureOption
```

<a id="sym-155091"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 367 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureOption(ECultureOption NewCultureOption)
```

Границы Ctags · строки 367–389

```
369 Объявляет — bool bShow = (NewCultureOption == ECultureOption::Custom);
371 Записывает в CultureOption значение NewCultureOption
373 Если (bShow)
376   Вызывает SetCulturesToCook(CachedCulturesToCook)
377   Вызывает CachedCulturesToCook.Reset()
379 Иначе
382   Записывает в CachedCulturesToCook значение GetBuildCookRun()->GetCookedCultures()
383   Вызывает SetCulturesToCook(TArray<FString>{TEXT("en")})
386 Вызывает GetExtensionInstance()->BroadcastPropertyChanged()
388 Вызывает CultureListView->RefreshCultureList()
```

<a id="sym-155092"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 392 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnProjectChanged()
```

Границы Ctags · строки 392–398

```
394 Если (MapListView.IsValid())
396   Вызывает MapListView->RefreshMapList()
```

<a id="sym-155093"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnMapFilterChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 414 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnMapFilterChanged(EMapSourceFlags NewFlags)
```

Границы Ctags · строки 414–419

```
416 Записывает в MapSourceFlags значение NewFlags
417 Вызывает SaveMapFilterState()
418 Вызывает GetExtensionInstance()->BroadcastPropertyChanged()
```

<a id="sym-155094"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::LoadMapFilterState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 421 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::LoadMapFilterState()
```

Границы Ctags · строки 421–438

```
423 Объявляет — const TMap<FString, bool>& CustomBools = GetProfile()->GetCustomBoolProperties();
424 Перебор — for (const FMapFilterEntry& Entry : MapFilterEntries)
426   Если (const bool* ValuePtr = CustomBools.Find(Entry.Key))
428     Если (*ValuePtr)
430       Обновляет MapSourceFlags операцией |= с Entry.Flag
432     Иначе
434       Обновляет MapSourceFlags операцией &= с ~Entry.Flag
```

<a id="sym-155095"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SaveMapFilterState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 440 · function

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SaveMapFilterState()
```

Границы Ctags · строки 440–447

```
442 Объявляет — TMap<FString, bool>& CustomBools = GetProfile()->GetCustomBoolProperties();
443 Перебор — for (const FMapFilterEntry& Entry : MapFilterEntries)
445   Вызывает CustomBools.Add(Entry.Key, EnumHasAnyFlags(MapSourceFlags, Entry.Flag))
```

<a id="sym-155096"></a>

## FAdvancedCookLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 449 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FAdvancedCookLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 449–452

```
451 Возвращает MakeShared<FAdvancedCookLaunchExtensionInstance>(InArgs)
```

<a id="sym-155097"></a>

## FAdvancedCookLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 454 · function

```
const TCHAR * FAdvancedCookLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "AdvancedCook". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает TEXT("AdvancedCook")
```

<a id="sym-155098"></a>

## FAdvancedCookLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 459 · function

```
FText FAdvancedCookLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Advanced Cook Options". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает LOCTEXT("ExtensionName", "Advanced Cook Options")
```

<a id="sym-155099"></a>

## FAdvancedCookLaunchExtension::IsCreatedByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 464 · function

```
bool FAdvancedCookLaunchExtension::IsCreatedByDefault(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

Возвращает результат HasAdvancedCookOptions с аргументами InProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает HasAdvancedCookOptions(InProfile)
```

<a id="sym-155100"></a>

## FAdvancedCookLaunchExtension::HasAdvancedCookOptions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 469 · function

```
bool FAdvancedCookLaunchExtension::HasAdvancedCookOptions(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

AST · строки 469–484

```
471 Если (!InBuildCookRun->IsCookingUnversioned() || !InBuildCookRun->GetCookOptions().IsEmpty() || InBuildCookRun->GetCookedMaps().Num() > 0)
473   Возвращает true
476 Объявляет — bool bHasDefaultCultures = (InBuildCookRun->GetCookedCultures().Num() == 1 && InBuildCookRun->GetCookedCultures()[0] == TEXT("en"));
477 Если (!bHasDefaultCultures)
479   Возвращает true
483 Возвращает false
```

<a id="sym-155101"></a>

## FAdvancedCookLaunchExtension::HasAdvancedCookOptions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.cpp, строка 486 · function

```
bool FAdvancedCookLaunchExtension::HasAdvancedCookOptions(ILauncherProfileRef InProfile) const
```

AST · строки 486–497

```
488 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : InProfile->GetBuildCookRunCommands())
490   Если (HasAdvancedCookOptions(BuildCookRun))
492     Возвращает true
496 Возвращает false
```

<a id="sym-155102"></a>

## FAdvancedCookLaunchExtensionInstance::FAdvancedCookLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 16 · prototype

```
FAdvancedCookLaunchExtensionInstance::FAdvancedCookLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155059)

<a id="sym-155103"></a>

## FAdvancedCookLaunchExtensionInstance::~FAdvancedCookLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 17 · prototype

```
FAdvancedCookLaunchExtensionInstance::~FAdvancedCookLaunchExtensionInstance()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-155104"></a>

## FAdvancedCookLaunchExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 19 · prototype

```
TSharedRef<ProjectLauncher::FBuildCookRunExtension> FAdvancedCookLaunchExtensionInstance::CreateBuildCookRunExtension(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155060)

<a id="sym-155105"></a>

## FAdvancedCookLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 21 · prototype

```
bool FAdvancedCookLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155061)

<a id="sym-155106"></a>

## FAdvancedCookLaunchExtensionInstance::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 22 · prototype

```
bool FAdvancedCookLaunchExtensionInstance::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155062)

<a id="sym-155107"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 31 · prototype

```
FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-155108"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 32 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeNode & ProfileTreeNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155064)

<a id="sym-155109"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapsToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 43 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapsToCook(TArray<FString> MapsToCook)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 313](symbols-0156.md#sym-155085)

<a id="sym-155110"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapsToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 44 · prototype

```
TArray<FString> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapsToCook() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155081)

<a id="sym-155111"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 45 · prototype

```
EMapOption FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapOption() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155084)

<a id="sym-155112"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 46 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapOption(EMapOption MapOption)
```

[Разбор связанной реализации](symbols-0156.md#sym-155085)

<a id="sym-155113"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 47 · prototype

```
float FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetMapListHeight() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155082)

<a id="sym-155114"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 48 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetMapListHeight(float NewHeight)
```

[Разбор связанной реализации](symbols-0156.md#sym-155083)

<a id="sym-155115"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 49 · prototype

```
TSharedRef<SWidget> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateMapListWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-155116"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnMapFilterChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 56 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnMapFilterChanged(EMapSourceFlags NewFlags)
```

[Разбор связанной реализации](symbols-0156.md#sym-155093)

<a id="sym-155117"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::LoadMapFilterState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 57 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::LoadMapFilterState()
```

[Разбор связанной реализации](symbols-0156.md#sym-155094)

<a id="sym-155118"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SaveMapFilterState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 58 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SaveMapFilterState()
```

[Разбор связанной реализации](symbols-0156.md#sym-155095)

<a id="sym-155119"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCulturesToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 69 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCulturesToCook(TArray<FString> CulturesToCook)
```

[Разбор связанной реализации](symbols-0156.md#sym-155086)

<a id="sym-155120"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCulturesToCook

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 70 · prototype

```
TArray<FString> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCulturesToCook() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155087)

<a id="sym-155121"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 71 · prototype

```
ECultureOption FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureOption() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155090)

<a id="sym-155122"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureOption

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 72 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureOption(ECultureOption CultureOption)
```

[Разбор связанной реализации](symbols-0156.md#sym-155091)

<a id="sym-155123"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 73 · prototype

```
float FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::GetCultureListHeight() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155088)

<a id="sym-155124"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureListHeight

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 74 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::SetCultureListHeight(float NewHeight)
```

[Разбор связанной реализации](symbols-0156.md#sym-155089)

<a id="sym-155125"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 75 · prototype

```
TSharedRef<SWidget> FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::CreateCultureListWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-155126"></a>

## FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 81 · prototype

```
void FAdvancedCookLaunchExtensionInstance::FBuildCookRunInstance::OnProjectChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155092)

<a id="sym-155127"></a>

## FAdvancedCookLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 89 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FAdvancedCookLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155096)

<a id="sym-155128"></a>

## FAdvancedCookLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 90 · prototype

```
const TCHAR * FAdvancedCookLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155097)

<a id="sym-155129"></a>

## FAdvancedCookLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 91 · prototype

```
FText FAdvancedCookLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155098)

<a id="sym-155130"></a>

## FAdvancedCookLaunchExtension::IsCreatedByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 92 · prototype

```
bool FAdvancedCookLaunchExtension::IsCreatedByDefault(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155099)

<a id="sym-155131"></a>

## FAdvancedCookLaunchExtension::HasAdvancedCookOptions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 94 · prototype

```
bool FAdvancedCookLaunchExtension::HasAdvancedCookOptions(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155100)

<a id="sym-155132"></a>

## FAdvancedCookLaunchExtension::HasAdvancedCookOptions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/AdvancedCook/AdvancedCookLaunchExtension.h, строка 95 · prototype

```
bool FAdvancedCookLaunchExtension::HasAdvancedCookOptions(ILauncherProfileRef InProfile) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155101)

<a id="sym-155133"></a>

## FBootTestLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 8 · function

```
void FBootTestLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 8–19

```
12 Вызывает AddDefaultHeading(ProfileTreeData) .AddBoolean(LOCTEXT("WindowedLabel","Windowed"), { .GetValue = [this]() { return GetConfigBool(EConfig::PerProfile, TEXT("Windowed")); }, .SetValue = [this](bool bVal) { SetConfigBool(EConfig::PerProfile, TEXT("Windowed"), bVal ); }, } )
```

<a id="sym-155134"></a>

## FBootTestLaunchExtensionInstance::CustomizeTree::__anoneac7bb700102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 15 · function

```
FBootTestLaunchExtensionInstance::CustomizeTree::__anoneac7bb700102()
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this]
15 Возвращает GetConfigBool(EConfig::PerProfile, TEXT("Windowed"))
```

<a id="sym-155135"></a>

## FBootTestLaunchExtensionInstance::CustomizeTree::__anoneac7bb700202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 16 · function

```
FBootTestLaunchExtensionInstance::CustomizeTree::__anoneac7bb700202(bool bVal)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — [this]
16 Вызывает SetConfigBool(EConfig::PerProfile, TEXT("Windowed"), bVal )
```

<a id="sym-155136"></a>

## FBootTestLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 21 · function

```
void FBootTestLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

AST · строки 21–28

```
23 Объявляет — bool bWindowed = GetConfigBool(EConfig::PerProfile, TEXT("Windowed"));
24 Если (!bWindowed)
26   Обновляет InOutCommandLine операцией += с TEXT(" -windowmode=Fullscreen")
```

<a id="sym-155137"></a>

## FBootTestLaunchExtensionInstance::OnTestAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 30 · function

```
void FBootTestLaunchExtensionInstance::OnTestAdded(ILauncherProfileAutomatedTestRef AutomatedTest)
```

AST · строки 30–33

```
32 Вызывает AutomatedTest->SetTests(TEXT("UE.BootTest"))
```

<a id="sym-155138"></a>

## FBootTestLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 35 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FBootTestLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 35–38

```
37 Возвращает MakeShared<FBootTestLaunchExtensionInstance>(InArgs)
```

<a id="sym-155139"></a>

## FBootTestLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 40 · function

```
const TCHAR * FBootTestLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "BootTest". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("BootTest")
```

<a id="sym-155140"></a>

## FBootTestLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.cpp, строка 45 · function

```
FText FBootTestLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Automated Boot Test". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("ExtensionName", "Automated Boot Test")
```

<a id="sym-155141"></a>

## FBootTestLaunchExtensionInstance::FBootTestLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 12 · function

```
FBootTestLaunchExtensionInstance::FBootTestLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 12–12

```
12 Инициализирует — : ProjectLauncher::FAutomatedTestLaunchExtensionInstance(InArgs)
12 Пустое тело функции.
```

<a id="sym-155142"></a>

## FBootTestLaunchExtensionInstance::~FBootTestLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 13 · prototype

```
FBootTestLaunchExtensionInstance::~FBootTestLaunchExtensionInstance()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-155143"></a>

## FBootTestLaunchExtensionInstance::OnTestAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 15 · prototype

```
void FBootTestLaunchExtensionInstance::OnTestAdded(ILauncherProfileAutomatedTestRef AutomatedTest)
```

[Разбор связанной реализации](symbols-0156.md#sym-155137)

<a id="sym-155144"></a>

## FBootTestLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 17 · prototype

```
void FBootTestLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155133)

<a id="sym-155145"></a>

## FBootTestLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 18 · prototype

```
void FBootTestLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155136)

<a id="sym-155146"></a>

## FBootTestLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 29 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FBootTestLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155138)

<a id="sym-155147"></a>

## FBootTestLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 30 · prototype

```
const TCHAR * FBootTestLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155139)

<a id="sym-155148"></a>

## FBootTestLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BootTest/BootTestLaunchExtension.h, строка 31 · prototype

```
FText FBootTestLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155140)

<a id="sym-155149"></a>

## FBuildInfoHelper::FBuildInfoHelper

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 15 · function

```
FBuildInfoHelper::FBuildInfoHelper()
```

AST · строки 15–34

```
16 Инициализирует — : bBuildListRetrieverInitComplete(false)
18 Записывает в BuildListRetriever значение MakeShared<UE::Zen::Build::FBuildListRetriever>()
19 Записывает в BackendRetriever значение MakeShared<FBackendRetriever>()
20 Записывает в UGSBuildInfoRetriever значение MakeShared<FUGSBuildInfoRetriever>()
22 Записывает в BuildType значение DefaultBuildType
25 Перебор — for ( const auto& Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
27   Объявляет — const FDataDrivenPlatformInfo& DDPI = Pair.Value;
28   Если (!DDPI.bIsFakePlatform)
30     Вызывает KnownPlatformNames.Add(DDPI.IniPlatformName.ToString().ToLower())
31     Вызывает KnownPlatformNames.Add(DDPI.UBTPlatformName.ToString().ToLower())
```

<a id="sym-155150"></a>

## FBuildInfoHelper::~FBuildInfoHelper

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 36 · function

```
FBuildInfoHelper::~FBuildInfoHelper()
```

AST · строки 36–40

```
38 Вызывает BuildListRetriever->SetOnReadyForQuery(nullptr)
39 Вызывает BuildListRetriever.Reset()
```

<a id="sym-155151"></a>

## FBuildInfoHelper::Connect

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 42 · function

```
void FBuildInfoHelper::Connect()
```

AST · строки 42–55

```
44 Если (!bBuildListRetrieverInitComplete)
46   Объявляет — auto OnReadyForQuery = [ThisRef = AsShared()]() { ThisRef->Refresh(false); };
50   Вызывает BuildListRetriever->SetOnReadyForQuery(OnReadyForQuery)
51   Записывает в bBuildListRetrieverInitComplete значение true
54 Вызывает BuildListRetriever->ConnectToBuildService()
```

<a id="sym-155152"></a>

## FBuildInfoHelper::Connect::__anoneea9ce790102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 47 · function

```
FBuildInfoHelper::Connect::__anoneea9ce790102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [ThisRef = AsShared()]
48 Вызывает ThisRef->Refresh(false)
```

<a id="sym-155153"></a>

## FBuildInfoHelper::IsConnected

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 59 · function

```
bool FBuildInfoHelper::IsConnected() const
```

Возвращает результат BuildListRetriever->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает BuildListRetriever->IsConnected()
```

<a id="sym-155154"></a>

## FBuildInfoHelper::IsConfigured

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 66 · function

```
bool FBuildInfoHelper::IsConfigured() const
```

AST · строки 66–69

```
68 Возвращает BackendRetriever->IsConfigured() && UGSBuildInfoRetriever->IsConfigured()
```

<a id="sym-155155"></a>

## FBuildInfoHelper::GetErrorText

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 71 · function

```
FText FBuildInfoHelper::GetErrorText() const
```

AST · строки 71–89

```
73 Если (!BackendRetriever->IsConfigured() && !UGSBuildInfoRetriever->IsConfigured())
75   Возвращает LOCTEXT("RetrieversUnconfigured", "Horde and Backend URLs are not set in the Engine.ini")
77 Иначе
77   Если (!BackendRetriever->IsConfigured())
79     Возвращает LOCTEXT("BackendUnconfigured", "Backend URL is not configured in the Engine.ini")
81   Иначе
81     Если (!UGSBuildInfoRetriever->IsConfigured())
83       Возвращает LOCTEXT("UGSUnconfigured", "UGS URL is not configured in the Engine.ini")
85     Иначе
87       Возвращает LOCTEXT("NoError", "Configured")
```

<a id="sym-155156"></a>

## FBuildInfoHelper::IsRefreshing

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 91 · function

```
bool FBuildInfoHelper::IsRefreshing() const
```

AST · строки 91–94

```
93 Возвращает bIsRefreshing || !BuildListRetriever->IsReadyForQuery()
```

<a id="sym-155157"></a>

## FBuildInfoHelper::Refresh

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 98 · function

```
void FBuildInfoHelper::Refresh(bool bFullRefresh)
```

AST · строки 98–112

```
100 Если (bFullRefresh)
102   Вызывает BuildInfos.Reset()
103   Вызывает BuildListRetriever->Refresh()
105 Иначе
105   Если (!bIsRefreshing)
107     Записывает в bIsRefreshing значение true
109     Вызывает RefreshBackend()
110     Вызывает RefreshBuildGroups()
```

<a id="sym-155158"></a>

## FBuildInfoHelper::CheckRefreshComplete

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 116 · function

```
void FBuildInfoHelper::CheckRefreshComplete()
```

AST · строки 116–133

```
118 Если ( !(bBuildGroupsRequestComplete && !BackendRetriever->IsGettingBackends() && !UGSBuildInfoRetriever->IsGettingUGSBuildInfo()))
120   Завершает вызов без значения
123 Вызывает RebuildBuildInfos()
125 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ThisRef = AsShared()] { if (ThisRef->OnBuildsRefreshed.IsSet()) { ThisRef->OnBuildsRefreshed(); } ThisRef->bIsRefreshing = false; })
```

<a id="sym-155159"></a>

## FBuildInfoHelper::CheckRefreshComplete::__anoneea9ce790202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 126 · function

```
FBuildInfoHelper::CheckRefreshComplete::__anoneea9ce790202
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — [ThisRef = AsShared()]
127 Если (ThisRef->OnBuildsRefreshed.IsSet())
129   Вызывает ThisRef->OnBuildsRefreshed()
131 Записывает в ThisRef->bIsRefreshing значение false
```

<a id="sym-155160"></a>

## FBuildInfoHelper::SetFilter

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 137 · function

```
void FBuildInfoHelper::SetFilter(const FFilter & InFilter)
```

AST · строки 137–141

```
139 Записывает в Filter значение InFilter
140 Вызывает Refresh(false)
```

<a id="sym-155161"></a>

## FBuildInfoHelper::SetProjectName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 145 · function

```
void FBuildInfoHelper::SetProjectName(const FString & InProjectName)
```

AST · строки 145–156

```
147 Если (ProjectName != InProjectName)
149   Записывает в ProjectName значение InProjectName
151   Если (IsConnected())
153     Вызывает Refresh(false)
```

<a id="sym-155162"></a>

## FBuildInfoHelper::SetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 158 · function

```
void FBuildInfoHelper::SetBuildType(const FString & InBuildType)
```

AST · строки 158–169

```
160 Если (BuildType != InBuildType)
162   Записывает в BuildType значение InBuildType
164   Если (IsConnected())
166     Вызывает Refresh(false)
```

<a id="sym-155163"></a>

## FBuildInfoHelper::GetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 171 · function

```
FString FBuildInfoHelper::GetBuildType() const
```

AST · строки 171–174

```
173 Возвращает BuildType
```

<a id="sym-155164"></a>

## FBuildInfoHelper::SetBuildsRefreshedHandler

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 176 · function

```
void FBuildInfoHelper::SetBuildsRefreshedHandler(TFunction<void ()> InOnBuildsRefreshed)
```

Выполняет присваивание OnBuildsRefreshed из InOnBuildsRefreshed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в OnBuildsRefreshed значение InOnBuildsRefreshed
```

<a id="sym-155165"></a>

## FBuildInfoHelper::RefreshBuildGroups

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 182 · function

```
void FBuildInfoHelper::RefreshBuildGroups()
```

AST · строки 182–211

```
184 Вызывает FilteredBuildGroups.Reset()
185 Записывает в bBuildGroupsRequestComplete значение false
187 Объявляет — auto OnComplete = [ThisRef = AsShared()]() { ThisRef->bBuildGroupsRequestComplete = true; ThisRef->RefreshUGSBuildInfo(); // UGS build info requires the list of CLs from the build detail ThisRef->CheckRefreshComplete(); };
196 Объявляет — FString Branch = FEngineVersion::Current().GetBranch();
197 Записывает в Branch значение Branch.Replace(TEXT("//"), TEXT("")).Replace(TEXT("/"), TEXT("-")).ToLower()
200 Объявляет — bool bQuerying = BuildListRetriever->QueryBuildGroups(ProjectName, BuildType, Branch, [ThisRef = AsShared(), OnComplete](const TArrayView<TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildGroup>>& InBuildGroups) mutable { ThisRef->CreateFilteredBuildGroups(InBuildGroups); OnComplete(); } );
207 Если (!bQuerying)
209   Вызывает OnComplete()
```

<a id="sym-155166"></a>

## FBuildInfoHelper::RefreshBuildGroups::__anoneea9ce790302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 188 · function

```
FBuildInfoHelper::RefreshBuildGroups::__anoneea9ce790302()
```

Лямбда AST · строки 188–193

```
187 Захват лямбды — [ThisRef = AsShared()]
189 Записывает в ThisRef->bBuildGroupsRequestComplete значение true
191 Вызывает ThisRef->RefreshUGSBuildInfo()
192 Вызывает ThisRef->CheckRefreshComplete()
```

<a id="sym-155167"></a>

## FBuildInfoHelper::RefreshBuildGroups::__anoneea9ce790402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 202 · function

```
FBuildInfoHelper::RefreshBuildGroups::__anoneea9ce790402(const TArrayView<TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildGroup>>& InBuildGroups)
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — [ThisRef = AsShared(), OnComplete]
203 Вызывает ThisRef->CreateFilteredBuildGroups(InBuildGroups)
204 Вызывает OnComplete()
```

<a id="sym-155168"></a>

## FBuildInfoHelper::CreateFilteredBuildGroups

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 215 · function

```
void FBuildInfoHelper::CreateFilteredBuildGroups(const TArrayView<TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildGroup>> & BuildGroups)
```

AST · строки 215–233

```
217 Вызывает FilteredBuildGroups.Reset()
219 Перебор — for (TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildGroup> BuildGroup : BuildGroups)
221   Если (FilteredBuildGroups.Num() >= Filter.MaxItems)
223     Выходит из ближайшего цикла или switch — break;
226   Если (!Filter.MaxAge.IsZero() && (FDateTime::Now() - BuildGroup->CreatedAt) > Filter.MaxAge)
228     Переходит к следующей итерации — continue;
231   Вызывает FilteredBuildGroups.Add(BuildGroup)
```

<a id="sym-155169"></a>

## FBuildInfoHelper::RebuildBuildInfos

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 237 · function

```
void FBuildInfoHelper::RebuildBuildInfos()
```

AST · строки 237–286

```
239 Вызывает BuildInfos.Reset(FilteredBuildGroups.Num())
240 Вызывает AllKnownNamedArtifacts.Reset()
242 Перебор — for ( TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildGroup> BuildGroup : FilteredBuildGroups)
244   Объявляет — TSharedPtr<FBuildInfo> BuildInfo = MakeShared<FBuildInfo>();
245   Записывает в BuildInfo->Group значение BuildGroup
247   Объявляет — const TArray<FString>* BackendsPtr = BackendRetriever->GetBuildToBackendsMap().Find(BuildGroup->Changelist);
248   Если (BackendsPtr != nullptr)
250     Записывает в BuildInfo->Backends значение (*BackendsPtr)
253   Объявляет — const TSharedRef<FUGSBuildInfoRetriever::FUGSBuildInfo>* UGSBuildInfoPtr = UGSBuildInfoRetriever->GetBuildToUGSBuildInfoMap().Find(BuildGroup->Changelist);
254   Если (UGSBuildInfoPtr != nullptr)
256     Записывает в BuildInfo->UGSBuildInfo значение (*UGSBuildInfoPtr)
259   Перебор — for ( const auto& Pair : BuildGroup->NamedArtifacts)
261     Объявляет — const FString& ArtifactName = Pair.Key;
262     Объявляет — const UE::Zen::Build::FBuildServiceInstance::FBuildRecord& BuildRecord = Pair.Value;
264     Объявляет — FString Platform = GetPlatformNameFromNamedArtifact(ArtifactName, &BuildRecord);
266     Объявляет — FName PlatformName(Platform);
267     Вызывает BuildInfo->Platforms.Add(PlatformName)
269     Если (!BuildInfo->PlatformToArtifacts.Contains(PlatformName))
271       Вызывает BuildInfo->PlatformToArtifacts.Add(PlatformName)
273     Вызывает BuildInfo->PlatformToArtifacts[PlatformName].Add(ArtifactName)
275     Вызывает AllKnownNamedArtifacts.Add(ArtifactName)
277   Вызывает BuildInfo->Platforms.Sort( []( const FName& A, const FName& B ) { return A.ToString() < B.ToString(); })
282   Вызывает BuildInfos.Add(BuildInfo)
285 Записывает в BuildTypesMap значение BuildListRetriever->GenerateBuildTypesMap()
```

<a id="sym-155170"></a>

## FBuildInfoHelper::RebuildBuildInfos::__anoneea9ce790502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 278 · function

```
FBuildInfoHelper::RebuildBuildInfos::__anoneea9ce790502( const FName& A, const FName& B )
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — []
279 Возвращает A.ToString() < B.ToString()
```

<a id="sym-155171"></a>

## FBuildInfoHelper::RefreshUGSBuildInfo

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 290 · function

```
void FBuildInfoHelper::RefreshUGSBuildInfo()
```

AST · строки 290–303

```
292 Объявляет — TArray<int32> Changelists;
293 Перебор — for (TSharedPtr<UE::Zen::Build::FBuildListRetriever::FBuildGroup> BuildGroup : FilteredBuildGroups)
295   Вызывает Changelists.AddUnique(BuildGroup->Changelist)
298 Объявляет — auto OnComplete = [ThisRef = AsShared()]() { ThisRef->CheckRefreshComplete(); };
302 Вызывает UGSBuildInfoRetriever->GetUGSBuildInfoAsync(ProjectName, Changelists, OnComplete)
```

<a id="sym-155172"></a>

## FBuildInfoHelper::RefreshUGSBuildInfo::__anoneea9ce790602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 299 · function

```
FBuildInfoHelper::RefreshUGSBuildInfo::__anoneea9ce790602()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [ThisRef = AsShared()]
300 Вызывает ThisRef->CheckRefreshComplete()
```

<a id="sym-155173"></a>

## FBuildInfoHelper::RefreshBackend

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 307 · function

```
void FBuildInfoHelper::RefreshBackend()
```

AST · строки 307–315

```
309 Объявляет — auto OnComplete = [ThisRef = AsShared()]() { ThisRef->CheckRefreshComplete(); };
314 Вызывает BackendRetriever->GetBackendsAsync(OnComplete)
```

<a id="sym-155174"></a>

## FBuildInfoHelper::RefreshBackend::__anoneea9ce790702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 310 · function

```
FBuildInfoHelper::RefreshBackend::__anoneea9ce790702()
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [ThisRef = AsShared()]
311 Вызывает ThisRef->CheckRefreshComplete()
```

<a id="sym-155175"></a>

## FBuildInfoHelper::GetServiceInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 319 · function

```
TSharedRef<UE::Zen::Build::FBuildServiceInstance> FBuildInfoHelper::GetServiceInstance() const
```

Возвращает результат BuildListRetriever->GetServiceInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает BuildListRetriever->GetServiceInstance()
```

<a id="sym-155176"></a>

## FBuildInfoHelper::GetBuildInfos

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 326 · function

```
const TArray<TSharedPtr<FBuildInfoHelper::FBuildInfo,ESPMode::ThreadSafe>> & FBuildInfoHelper::GetBuildInfos() const
```

Границы Ctags · строки 326–329

```
328 Возвращает BuildInfos
```

<a id="sym-155177"></a>

## FBuildInfoHelper::GetBuildTypesMap

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 331 · function

```
const TMap<FString,TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildType,ESPMode::ThreadSafe>> & FBuildInfoHelper::GetBuildTypesMap() const
```

Границы Ctags · строки 331–334

```
333 Возвращает BuildTypesMap
```

<a id="sym-155178"></a>

## FBuildInfoHelper::GetAllKnownNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 336 · function

```
const TSet<FString> & FBuildInfoHelper::GetAllKnownNamedArtifacts() const
```

Границы Ctags · строки 336–339

```
338 Возвращает AllKnownNamedArtifacts
```

<a id="sym-155179"></a>

## FBuildInfoHelper::GetPlatformNameFromNamedArtifact

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 342 · function

```
FString FBuildInfoHelper::GetPlatformNameFromNamedArtifact(const FString & ArtifactName,const UE::Zen::Build::FBuildServiceInstance::FBuildRecord * BuildRecord) const
```

AST · строки 342–437

```
347 Объявляет — FString PlatformSearchString = ArtifactName;
348 Если (BuildRecord != nullptr)
350   Если (FCbFieldView CookPlatformField = BuildRecord->Metadata.FindIgnoreCase("platform"); CookPlatformField.HasValue() && !CookPlatformField.HasError())
352     Объявляет — FString CookPlatform(CookPlatformField.AsString());
353     Если (!CookPlatform.IsEmpty())
355       Записывает в PlatformSearchString значение CookPlatform
361 Объявляет — auto IsPlatform = [this](const FString& Value) { return KnownPlatformNames.Contains(Value.ToLower()); };
366 Объявляет — auto TrySetPlatform = [IsPlatform](FString Value) { Value.RemoveFromEnd(TEXT("Client")); Value.RemoveFromEnd(TEXT("Game")); Value.RemoveFromEnd(TEXT("Server")); Value.RemoveFromEnd(TEXT("Editor")); if (IsPlatform(Value)) { Value.ReplaceInline(TEXT("Win64"), TEXT("Windows")); return Value; } return FString(); };
383 Объявляет — auto TrySetPlatformFromItems = [TrySetPlatform](const TArray<FString>& Items) { for (const FString& Item : Items) { FString Platform = TrySetPlatform(Item); if (!Platform.IsEmpty()) { return Platform; } } return FString(); };
399 Объявляет — FString Platform;
401 Записывает в Platform значение TrySetPlatform(PlatformSearchString)
402 Если (!Platform.IsEmpty())
404   Возвращает Platform
407 Объявляет — TArray<FString> DashedItems;
408 Вызывает PlatformSearchString.ParseIntoArray(DashedItems, TEXT("-"))
409 Записывает в Platform значение TrySetPlatformFromItems(DashedItems)
410 Если (!Platform.IsEmpty())
412   Возвращает Platform
415 Объявляет — TArray<FString> UnderscoredItems;
416 Вызывает PlatformSearchString.ParseIntoArray(UnderscoredItems, TEXT("_"))
417 Записывает в Platform значение TrySetPlatformFromItems(UnderscoredItems)
418 Если (!Platform.IsEmpty())
420   Возвращает Platform
426 Если (DashedItems.Num() > 1)
428   Возвращает DashedItems[0]
431 Если (UnderscoredItems.Num() > 1)
433   Возвращает UnderscoredItems[0]
436 Возвращает PlatformSearchString
```

<a id="sym-155180"></a>

## FBuildInfoHelper::GetPlatformNameFromNamedArtifact::__anoneea9ce790802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 362 · function

```
FBuildInfoHelper::GetPlatformNameFromNamedArtifact::__anoneea9ce790802(const FString& Value)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [this]
363 Возвращает KnownPlatformNames.Contains(Value.ToLower())
```

<a id="sym-155181"></a>

## FBuildInfoHelper::GetPlatformNameFromNamedArtifact::__anoneea9ce790902

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 367 · function

```
FBuildInfoHelper::GetPlatformNameFromNamedArtifact::__anoneea9ce790902(FString Value)
```

Лямбда AST · строки 367–380

```
366 Захват лямбды — [IsPlatform]
368 Вызывает Value.RemoveFromEnd(TEXT("Client"))
369 Вызывает Value.RemoveFromEnd(TEXT("Game"))
370 Вызывает Value.RemoveFromEnd(TEXT("Server"))
371 Вызывает Value.RemoveFromEnd(TEXT("Editor"))
373 Если (IsPlatform(Value))
375   Вызывает Value.ReplaceInline(TEXT("Win64"), TEXT("Windows"))
376   Возвращает Value
379 Возвращает FString()
```

<a id="sym-155182"></a>

## FBuildInfoHelper::GetPlatformNameFromNamedArtifact::__anoneea9ce790a02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildInfoHelper.cpp, строка 384 · function

```
FBuildInfoHelper::GetPlatformNameFromNamedArtifact::__anoneea9ce790a02(const TArray<FString>& Items)
```

Лямбда AST · строки 384–395

```
383 Захват лямбды — [TrySetPlatform]
385 Перебор — for (const FString& Item : Items)
387   Объявляет — FString Platform = TrySetPlatform(Item);
388   Если (!Platform.IsEmpty())
390     Возвращает Platform
394 Возвращает FString()
```

<a id="sym-155183"></a>

## FBuildSyncLaunchExtensionInstance::FBuildSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 31 · function

```
FBuildSyncLaunchExtensionInstance::FBuildSyncLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 31–58

```
32 Инициализирует — : ProjectLauncher::FCustomUATCommandLaunchExtensionInstance(InArgs) , Owner(StaticCastSharedRef<FBuildSyncLaunchExtension>(InArgs.Extension))
36 Вызывает GetConfigString(EConfig::PerProfile, TEXT("NamedArtifacts")).ParseIntoArray(CachedNamedArtifacts, TEXT(";"))
37 Записывает в CachedCookPlatforms значение GetCookPlatforms()
39 Записывает в DestinationDirectory значение GetConfigString(EConfig::PerProfile, TEXT("DestinationDirectory"))
40 Если (DestinationDirectory.IsEmpty())
42   Объявляет — FString CookedDir = FPaths::Combine(*FPaths::RootDir(), *InArgs.Profile->GetProjectBasePath(), TEXT("Saved"), TEXT("StagedBuilds"));
43   Вызывает SetDestinationDirectory(CookedDir)
47 Записывает в BuildInfo значение MakeShared<FBuildInfoHelper>()
48 Вызывает BuildInfo->SetProjectName(GetProfile()->GetProjectName())
49 Вызывает BuildInfo->SetBuildType(GetConfigString(EConfig::PerProfile, TEXT("BuildType"), FBuildInfoHelper::DefaultBuildType))
51 Объявляет — auto OnRefreshed = [this]() { OnBuildsRefreshed(); };
55 Вызывает BuildInfo->SetBuildsRefreshedHandler(OnRefreshed)
57 Вызывает GetProfile()->OnUATCommandAdded().AddRaw(this, &FBuildSyncLaunchExtensionInstance::OnOtherUATCommandAdded)
```

<a id="sym-155184"></a>

## FBuildSyncLaunchExtensionInstance::FBuildSyncLaunchExtensionInstance::__anonfcdb1b020102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 52 · function

```
FBuildSyncLaunchExtensionInstance::FBuildSyncLaunchExtensionInstance::__anonfcdb1b020102()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this]
53 Вызывает OnBuildsRefreshed()
```

<a id="sym-155185"></a>

## FBuildSyncLaunchExtensionInstance::~FBuildSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 60 · function

```
FBuildSyncLaunchExtensionInstance::~FBuildSyncLaunchExtensionInstance()
```

AST · строки 60–67

```
62 Вызывает BuildInfo->SetBuildsRefreshedHandler(nullptr)
63 Вызывает BuildInfo.Reset()
64 Вызывает BuildCombo.Reset()
66 Вызывает GetProfile()->OnUATCommandAdded().RemoveAll(this)
```

<a id="sym-155186"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 70 · function

```
void FBuildSyncLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 70–177

```
72 Вызывает FLaunchExtensionInstance::CustomizeTree(ProfileTreeData)
74 Объявляет — using namespace UE::Zen::Build;
76 Объявляет — auto IsEnabled = []() { return !GIsEditor; };
81 Объявляет — auto IsEnabledAndReady = [this]() { return BuildInfo->IsConnected() && !BuildInfo->IsRefreshing() && !GIsEditor; };
86 Объявляет — auto IsSkipContentInStageEnabled = [this]() { return GetBuildType() == TEXT("staged-build"); };
91 Вызывает AddDefaultHeading(ProfileTreeData) .AddWidget( LOCTEXT("ConnectionLabel", "Connection"), { .IsVisible = [this]() { return GetBuildServiceConnectionState() != FBuildServiceInstance::EConnectionState::ConnectionSucceeded; }, .IsEnabled = IsEnabled, }, CreateBuildStorageConnectionWidget() ) .AddWidget( LOCTEXT("BuildTypeLabel", "Build Type"), { .IsEnabled = IsEnabledAndReady, }, CreateBuildTypeSelectionWidget() ) .AddBoolean(LOCTEXT("SkipContentLabel", "Skip Content"), { .GetValue = [this]() { return GetConfigBool(EConfig::PerProfile, TEXT("SkipContentInStaged")); }, .SetValue = [this](bool bEnable){ SetConfigBool(EConfig::PerProfile, TEXT("SkipContentInStaged"), bEnable); }, .IsVisible = IsSkipContentInStageEnabled, .IsEnabled = IsEnabledAndReady, }, LOCTEXT("SkipContentDescription", "Download staged build without cooked content") ) .AddWidget( LOCTEXT("BuildLabel", "Build"), { .IsEnabled = IsEnabledAndReady, .Validation = ProjectLauncher::FValidation({TEXT("Validation_BuildSync_NoBuild")}), }, SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(1,1) .VAlign(VAlign_Center) [ SAssignNew(BuildCombo, SBuildSyncBuildCombo) .OptionsSource(&FilteredBuildInfos) .OnSelectionChanged(this, &FBuildSyncLaunchExtensionInstance::SetSelectedBuild) .SelectedItem(this, &FBuildSyncLaunchExtensionInstance::GetSelectedBuild) .GetItemSuitability(this, &FBuildSyncLaunchExtensionInstance::GetBuildSuitability) .FilterWidget(CreateBuildFilterWidget()) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4,1) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("RefreshTip", "Refresh the list of available builds")) .OnClicked_Lambda([this]() { SelectedBuild.Reset(); // clear the build before doing a deep refresh - this means we auto-select the most suitable build BuildInfo->Refresh(true); return FReply::Handled(); }) .Content() [ SNew(SBox) .WidthOverride(12) .HeightOverride(12) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Refresh")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] ) .AddWidget(LOCTEXT("NamedArtifactLabel", "Build Platform"), { .IsEnabled = IsEnabledAndReady, .Validation = ProjectLauncher::FValidation({TEXT("Validation_BuildSync_NoArtifacts"), TEXT("Validation_BuildSync_ArtifactNotFound")}), }, CreateNamedArtifactSelectionWidget() ) .AddDirectoryString(LOCTEXT("DestinationDirectoryString", "Destination Directory"), { .GetValue = [this]() { return GetDestinationDirectory(); }, .SetValue = [this](FString InDestination) { SetDestinationDirectory(InDestination); }, .IsVisible = [this]() { return GetBuildType() != TEXT("oplog"); } }, false, LOCTEXT("DestinationDirectoryTooltip", "Will override the staging directory in BuildCookRun instances") )
```

<a id="sym-155187"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 77 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020202()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Возвращает !GIsEditor
```

<a id="sym-155188"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 82 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020302()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Возвращает BuildInfo->IsConnected() && !BuildInfo->IsRefreshing() && !GIsEditor
```

<a id="sym-155189"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 87 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020402()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this]
88 Возвращает GetBuildType() == TEXT("staged-build")
```

<a id="sym-155190"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 94 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020502()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Возвращает GetBuildServiceConnectionState() != FBuildServiceInstance::EConnectionState::ConnectionSucceeded
```

<a id="sym-155191"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 107 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020602()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Возвращает GetConfigBool(EConfig::PerProfile, TEXT("SkipContentInStaged"))
```

<a id="sym-155192"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 108 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020702(bool bEnable)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [this]
108 Вызывает SetConfigBool(EConfig::PerProfile, TEXT("SkipContentInStaged"), bEnable)
```

<a id="sym-155193"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 142 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020802()
```

Лямбда AST · строки 142–146

```
141 Захват лямбды — [this]
143 Вызывает SelectedBuild.Reset()
144 Вызывает BuildInfo->Refresh(true)
145 Возвращает FReply::Handled()
```

<a id="sym-155194"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020902

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 169 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020902()
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает GetDestinationDirectory()
```

<a id="sym-155195"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020a02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 170 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020a02(FString InDestination)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [this]
170 Вызывает SetDestinationDirectory(InDestination)
```

<a id="sym-155196"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020b02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 171 · function

```
FBuildSyncLaunchExtensionInstance::CustomizeTree::__anonfcdb1b020b02()
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Возвращает GetBuildType() != TEXT("oplog")
```

<a id="sym-155197"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 182 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget()
```

AST · строки 182–225

```
184 Объявляет — using namespace UE::Zen::Build;
186 Объявляет — auto GetConnectionStatusText = [this]() { switch (GetBuildServiceConnectionState()) { case FBuildServiceInstance::EConnectionState::NotStarted: return LOCTEXT("BuildConnect_StatusValueNotConnected", "Not Connected"); case FBuildServiceInstance::EConnectionState::ConnectionInProgress: return LOCTEXT("BuildConnect_StatusValueConnecting", "Connecting..."); case FBuildServiceInstance::EConnectionState::ConnectionSucceeded: return FText::Format(LOCTEXT("BuildConnect_StatusValueConnected", "Connected to {0}"), FText::FromStringView(BuildInfo->GetServiceInstance()->GetEffectiveDomain())); case FBuildServiceInstance::EConnectionState::ConnectionFailed: return LOCTEXT("BuildConnect_StatusValueConnectionFailed", "Connection failed"); default: return LOCTEXT("BuildConnect_StatusValueError", "Error"); } };
198 Объявляет — auto GetConnectLabel = [this]() { return (GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted) ? LOCTEXT("BuildLogin_ConnectLink", "Click to Connect") : LOCTEXT("BuildLogin_ReconnectLink", "Reconnect"); };
203 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2,4) [ SNew(STextBlock) .Text_Lambda(GetConnectionStatusText) .Visibility_Lambda( [this]() { return (GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted) ? EVisibility::Collapsed : EVisibility::Visible; } ) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2,4) [ SNew(SHyperlink) .Text_Lambda(GetConnectLabel) .OnNavigate_Lambda( [this]() { BuildInfo->Connect(); } ) .Visibility_Lambda([this]() { return (GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted || GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::ConnectionFailed) ? EVisibility::Visible : EVisibility::Collapsed; } ) ]
```

<a id="sym-155198"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020c02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 187 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020c02()
```

Лямбда AST · строки 187–196

```
186 Захват лямбды — [this]
188 Выбор ветви — switch (GetBuildServiceConnectionState())
190   Ветка FBuildServiceInstance::EConnectionState::NotStarted
190     Возвращает LOCTEXT("BuildConnect_StatusValueNotConnected", "Not Connected")
191   Ветка FBuildServiceInstance::EConnectionState::ConnectionInProgress
191     Возвращает LOCTEXT("BuildConnect_StatusValueConnecting", "Connecting...")
192   Ветка FBuildServiceInstance::EConnectionState::ConnectionSucceeded
192     Возвращает FText::Format(LOCTEXT("BuildConnect_StatusValueConnected", "Connected to {0}"), FText::FromStringView(BuildInfo->GetServiceInstance()->GetEffectiveDomain()))
193   Ветка FBuildServiceInstance::EConnectionState::ConnectionFailed
193     Возвращает LOCTEXT("BuildConnect_StatusValueConnectionFailed", "Connection failed")
194   Ветка default
194     Возвращает LOCTEXT("BuildConnect_StatusValueError", "Error")
```

<a id="sym-155199"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020d02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 199 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020d02()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Возвращает (GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted) ? LOCTEXT("BuildLogin_ConnectLink", "Click to Connect") : LOCTEXT("BuildLogin_ReconnectLink", "Reconnect")
```

<a id="sym-155200"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020e02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 211 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020e02()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [this]
211 Возвращает (GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-155201"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020f02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 221 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b020f02()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Вызывает BuildInfo->Connect()
```

<a id="sym-155202"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b021002

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 222 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget::__anonfcdb1b021002()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Возвращает (GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::NotStarted || GetBuildServiceConnectionState() == FBuildServiceInstance::EConnectionState::ConnectionFailed) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-155203"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 229 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget()
```

AST · строки 229–286

```
231 Возвращает SNew(SHorizontalBox) // search filter box +SHorizontalBox::Slot() .FillWidth(1) .Padding(2,1) [ SNew(SSearchBox) .HintText(LOCTEXT("BuildSearchHint", "Find build...")) .InitialText_Lambda( [this]() { return FText::FromString(*FilterText); }) .OnTextChanged_Lambda( [this](const FText& SearchText) { FilterText = SearchText.ToString(); RefreshFilteredBuilds(); }) ] // show preflights +SHorizontalBox::Slot() .AutoWidth() .Padding(2,1) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("PreflightsToolTip", "Also show preflight builds")) .IsChecked_Lambda( [this]() { return bShowPreflights ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged_Lambda( [this](ECheckBoxState State) { bShowPreflights = (State == ECheckBoxState::Checked); RefreshFilteredBuilds(); } ) .IsFocusable(true) [ SNew(STextBlock) .Text(LOCTEXT("PreflightsLabel", "Preflights")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ] // show unsuitable builds +SHorizontalBox::Slot() .AutoWidth() .Padding(2,1) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("UnsuitableToolTip", "Also show builds that may not be suitable")) .IsChecked_Lambda( [this]() { return bShowUnsuitable ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged_Lambda( [this](ECheckBoxState State) { bShowUnsuitable = (State == ECheckBoxState::Checked); RefreshFilteredBuilds(); } ) [ SNew(STextBlock) .Text(LOCTEXT("UnsuitableLabel", "Unsuitable")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ]
```

<a id="sym-155204"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 241 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021102()
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Возвращает FText::FromString(*FilterText)
```

<a id="sym-155205"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 245 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021202(const FText& SearchText)
```

Лямбда AST · строки 245–248

```
244 Захват лямбды — [this]
246 Записывает в FilterText значение SearchText.ToString()
247 Вызывает RefreshFilteredBuilds()
```

<a id="sym-155206"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 258 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021302()
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Возвращает bShowPreflights ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-155207"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 259 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021402(ECheckBoxState State)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [this]
259 Записывает в bShowPreflights значение (State == ECheckBoxState::Checked)
259 Вызывает RefreshFilteredBuilds()
```

<a id="sym-155208"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 275 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021502()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [this]
275 Возвращает bShowUnsuitable ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-155209"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 276 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget::__anonfcdb1b021602(ECheckBoxState State)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [this]
276 Записывает в bShowUnsuitable значение (State == ECheckBoxState::Checked)
276 Вызывает RefreshFilteredBuilds()
```

<a id="sym-155210"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 290 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget()
```

AST · строки 290–319

```
292 Объявляет — using namespace UE::Zen::Build;
294 Объявляет — auto GetAvailableBuildTypes = [this]() { TArray<FString> BuildTypes; BuildInfo->GetBuildTypesMap().GetKeys(BuildTypes); return BuildTypes; };
301 Объявляет — auto GetDisplayName = [this](const FString& BuildTypeName) { const TSharedRef<FBuildListRetriever::FBuildType, ESPMode::ThreadSafe>* BuildTypePtr = BuildInfo->GetBuildTypesMap().Find(BuildTypeName); if (BuildTypePtr != nullptr) { return (*BuildTypePtr)->DisplayName; } return LOCTEXT("UnknownBuildTypeLabel", "Unknown"); };
313 Возвращает SNew(SCustomLaunchCombo<FString>) .OnSelectionChanged(this, &FBuildSyncLaunchExtensionInstance::SetBuildType) .SelectedItem(this, &FBuildSyncLaunchExtensionInstance::GetBuildType) .Items_Lambda( [GetAvailableBuildTypes]() { return GetAvailableBuildTypes(); } ) .GetDisplayName_Lambda(GetDisplayName)
```

<a id="sym-155211"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget::__anonfcdb1b021702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 295 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget::__anonfcdb1b021702()
```

Лямбда AST · строки 295–299

```
294 Захват лямбды — [this]
296 Объявляет — TArray<FString> BuildTypes;
297 Вызывает BuildInfo->GetBuildTypesMap().GetKeys(BuildTypes)
298 Возвращает BuildTypes
```

<a id="sym-155212"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget::__anonfcdb1b021802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 302 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget::__anonfcdb1b021802(const FString& BuildTypeName)
```

Лямбда AST · строки 302–310

```
301 Захват лямбды — [this]
303 Объявляет — const TSharedRef<FBuildListRetriever::FBuildType, ESPMode::ThreadSafe>* BuildTypePtr = BuildInfo->GetBuildTypesMap().Find(BuildTypeName);
304 Если (BuildTypePtr != nullptr)
306   Возвращает (*BuildTypePtr)->DisplayName
309 Возвращает LOCTEXT("UnknownBuildTypeLabel", "Unknown")
```

<a id="sym-155213"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget::__anonfcdb1b021902

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 316 · function

```
FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget::__anonfcdb1b021902()
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [GetAvailableBuildTypes]
316 Возвращает GetAvailableBuildTypes()
```

<a id="sym-155214"></a>

## FBuildSyncLaunchExtensionInstance::GetAvailableArtifactsForSelectedBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 322 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TArray<FString> FBuildSyncLaunchExtensionInstance::GetAvailableArtifactsForSelectedBuild() const
```

AST · строки 322–331

```
324 Объявляет — TArray<FString> AvailableBuilds;
325 Если (SelectedBuild.IsValid())
327   Вызывает SelectedBuild->Group->NamedArtifacts.GenerateKeyArray(AvailableBuilds)
328   Вызывает AvailableBuilds.Sort()
330 Возвращает AvailableBuilds
```

<a id="sym-155215"></a>

## FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 333 · function

```
TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget()
```

AST · строки 333–375

```
335 Объявляет — auto GetDisplayName = [this](const FString& Value) { FText Result = FText::FromString(Value); if (SelectedBuild.IsValid() && SelectedBuild->Group->NamedArtifacts.Contains(Value)) { return Result; } else { return FText::Format(LOCTEXT("NamedArtifactMissingLabel","{0} (not in this build)"), Result); } };
348 Объявляет — auto GetItemIcon = [this]( const FString& Item ) { const UE::Zen::Build::FBuildServiceInstance::FBuildRecord* BuildRecord = SelectedBuild.IsValid() ? SelectedBuild->Group->NamedArtifacts.Find(Item) : nullptr; FString Platform = BuildInfo->GetPlatformNameFromNamedArtifact(Item, BuildRecord); FName IconName = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(Platform).GetIconStyleName(EPlatformIconSize::Normal); if (IconName.IsNone()) { return FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FilledCircle"); } else { return FSlateIcon(FAppStyle::GetAppStyleSetName(), IconName); } };
366 Возвращает SNew(SCustomLaunchStringCombo) .OnSelectedItemsChanged(this, &FBuildSyncLaunchExtensionInstance::SetNamedArtifacts) .SelectedItems(this, &FBuildSyncLaunchExtensionInstance::GetNamedArtifacts) .Items(this, &FBuildSyncLaunchExtensionInstance::GetAvailableArtifactsForSelectedBuild) .GetItemIcon_Lambda(GetItemIcon) .GetItemIcon_Lambda(GetItemIcon) .GetDisplayName_Lambda(GetDisplayName) .ActionType(EUserInterfaceActionType::ToggleButton)
```

<a id="sym-155216"></a>

## FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget::__anonfcdb1b021a02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 336 · function

```
FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget::__anonfcdb1b021a02(const FString& Value)
```

Лямбда AST · строки 336–346

```
335 Захват лямбды — [this]
337 Объявляет — FText Result = FText::FromString(Value);
338 Если (SelectedBuild.IsValid() && SelectedBuild->Group->NamedArtifacts.Contains(Value))
340   Возвращает Result
342 Иначе
344   Возвращает FText::Format(LOCTEXT("NamedArtifactMissingLabel","{0} (not in this build)"), Result)
```

<a id="sym-155217"></a>

## FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget::__anonfcdb1b021b02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 349 · function

```
FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget::__anonfcdb1b021b02( const FString& Item )
```

Лямбда AST · строки 349–364

```
348 Захват лямбды — [this]
350 Объявляет — const UE::Zen::Build::FBuildServiceInstance::FBuildRecord* BuildRecord = SelectedBuild.IsValid() ? SelectedBuild->Group->NamedArtifacts.Find(Item) : nullptr;
352 Объявляет — FString Platform = BuildInfo->GetPlatformNameFromNamedArtifact(Item, BuildRecord);
354 Объявляет — FName IconName = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(Platform).GetIconStyleName(EPlatformIconSize::Normal);
355 Если (IconName.IsNone())
357   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FilledCircle")
359 Иначе
362   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), IconName)
```

<a id="sym-155218"></a>

## FBuildSyncLaunchExtensionInstance::GetBuildServiceConnectionState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 379 · function

```
UE::Zen::Build::FBuildServiceInstance::EConnectionState FBuildSyncLaunchExtensionInstance::GetBuildServiceConnectionState() const
```

AST · строки 379–382

```
381 Возвращает BuildInfo->GetServiceInstance()->GetConnectionState()
```

<a id="sym-155219"></a>

## FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 386 · function

```
void FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed()
```

AST · строки 386–435

```
388 Вызывает CacheUnsuitableBuilds()
390 Объявляет — const TSharedPtr<FBuildInfoHelper::FBuildInfo> OldSelectedBuild = SelectedBuild;
392 Если (BuildInfo->GetBuildInfos().Num() > 0)
395   Если (SelectedBuild != nullptr)
397     Объявляет — int32 Index = BuildInfo->GetBuildInfos().IndexOfByPredicate( [this]( const TSharedPtr<FBuildInfoHelper::FBuildInfo>& Build ) { return (Build->Group->DisplayName == SelectedBuild->Group->DisplayName); });
401     Записывает в SelectedBuild значение (Index == -1) ? nullptr : BuildInfo->GetBuildInfos()[Index]
404   Если (SelectedBuild == nullptr)
406     Вызывает AutoSelectBestBuild()
409 Иначе
411   Записывает в SelectedBuild значение nullptr
414 Вызывает BroadcastEvent(TEXT("SelectedBuildChanged"))
416 Вызывает RefreshFilteredBuilds()
418 Если (CachedNamedArtifacts.IsEmpty())
420   Вызывает AutoSelectNamedArtifacts()
422 Иначе
425   Объявляет — TArray<FString> AvailableArtifacts = GetAvailableArtifactsForSelectedBuild();
426   Вызывает CachedNamedArtifacts.RemoveAll([&AvailableArtifacts](const FString& Item) { return !AvailableArtifacts.Contains(Item); })
431   Вызывает SetNamedArtifacts(CachedNamedArtifacts)
434 Вызывает GetProfile()->RefreshCustomWarningsAndErrors()
```

<a id="sym-155220"></a>

## FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed::__anonfcdb1b021c02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 398 · function

```
FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed::__anonfcdb1b021c02( const TSharedPtr<FBuildInfoHelper::FBuildInfo>& Build )
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [this]
399 Возвращает (Build->Group->DisplayName == SelectedBuild->Group->DisplayName)
```

<a id="sym-155221"></a>

## FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed::__anonfcdb1b021d02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 427 · function

```
FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed::__anonfcdb1b021d02(const FString& Item)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [&AvailableArtifacts]
428 Возвращает !AvailableArtifacts.Contains(Item)
```

<a id="sym-155222"></a>

## FBuildSyncLaunchExtensionInstance::RefreshFilteredBuilds

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 437 · function

```
void FBuildSyncLaunchExtensionInstance::RefreshFilteredBuilds()
```

AST · строки 437–468

```
439 Вызывает FilteredBuildInfos.Reset()
441 Перебор — for (TSharedPtr<FBuildInfoHelper::FBuildInfo> Build : BuildInfo->GetBuildInfos())
444   Если (!bShowPreflights && Build->Group->bIsPreflight)
446     Переходит к следующей итерации — continue;
450   Если (!bShowUnsuitable && CachedUnsuitableBuilds.Contains(Build))
452     Переходит к следующей итерации — continue;
456   Если (!FilterText.IsEmpty() && !Build->Group->DisplayName.Contains(FilterText))
458     Переходит к следующей итерации — continue;
461   Вызывает FilteredBuildInfos.Add(Build)
464 Если (BuildCombo.IsValid())
466   Вызывает BuildCombo->RefreshOptions()
```

<a id="sym-155223"></a>

## FBuildSyncLaunchExtensionInstance::SetSelectedBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 472 · function

```
void FBuildSyncLaunchExtensionInstance::SetSelectedBuild(TSharedPtr<FBuildInfoHelper::FBuildInfo> Build)
```

AST · строки 472–481

```
474 Если (SelectedBuild != Build)
476   Записывает в SelectedBuild значение Build
477   Вызывает GetProfile()->RefreshCustomWarningsAndErrors()
478   Вызывает CacheUnsuitableBuilds()
479   Вызывает BroadcastEvent(TEXT("SelectedBuildChanged"))
```

<a id="sym-155224"></a>

## FBuildSyncLaunchExtensionInstance::GetSelectedBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 483 · function

```
TSharedPtr<FBuildInfoHelper::FBuildInfo> FBuildSyncLaunchExtensionInstance::GetSelectedBuild() const
```

AST · строки 483–486

```
485 Возвращает SelectedBuild
```

<a id="sym-155225"></a>

## FBuildSyncLaunchExtensionInstance::GetBuildSuitability

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 488 · function

```
bool FBuildSyncLaunchExtensionInstance::GetBuildSuitability(TSharedPtr<FBuildInfoHelper::FBuildInfo> Build,FText * OutReason) const
```

AST · строки 488–507

```
490 Если (OutReason == nullptr)
492   Возвращает !CachedUnsuitableBuilds.Contains(Build)
494 Иначе
496   Объявляет — const FText* ReasonPtr = CachedUnsuitableBuilds.Find(Build);
497   Если (ReasonPtr)
500     Записывает в (*OutReason) значение (*ReasonPtr)
501     Возвращает false
505   Возвращает true
```

<a id="sym-155226"></a>

## FBuildSyncLaunchExtensionInstance::CacheUnsuitableBuilds

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 509 · function

```
void FBuildSyncLaunchExtensionInstance::CacheUnsuitableBuilds()
```

AST · строки 509–537

```
511 Вызывает CachedUnsuitableBuilds.Reset()
513 Перебор — for (TSharedPtr<FBuildInfoHelper::FBuildInfo> Build : BuildInfo->GetBuildInfos())
515   Если (!CachedNamedArtifacts.IsEmpty())
517     Объявляет — TArray<FText> MissingNamedArtifacts;
518     Перебор — for (const FString& NamedArtifact : CachedNamedArtifacts)
520       Если (!Build->Group->NamedArtifacts.Contains(NamedArtifact))
522         Вызывает MissingNamedArtifacts.Add(FText::FromString(*NamedArtifact) )
526     Если (!MissingNamedArtifacts.IsEmpty())
528       Объявляет — FText Separator = LOCTEXT("Separator",", ");
529       Объявляет — FText Reason = FText::Format(LOCTEXT("BuildUnsuitable_MissingPlatform", "this build does not contain the selected Build Platform {0}"), FText::Join(Separator, MissingNamedArtifacts) );
530       Вызывает CachedUnsuitableBuilds.Add(Build, Reason)
531       Переходит к следующей итерации — continue;
```

<a id="sym-155227"></a>

## FBuildSyncLaunchExtensionInstance::SetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 540 · function

```
void FBuildSyncLaunchExtensionInstance::SetBuildType(FString InBuildType)
```

AST · строки 540–546

```
542 Вызывает SetNamedArtifacts(TArray<FString>())
544 Вызывает SetConfigString(EConfig::PerProfile, TEXT("BuildType"), InBuildType )
545 Вызывает BuildInfo->SetBuildType(InBuildType)
```

<a id="sym-155228"></a>

## FBuildSyncLaunchExtensionInstance::GetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 548 · function

```
FString FBuildSyncLaunchExtensionInstance::GetBuildType() const
```

AST · строки 548–562

```
550 Объявляет — FString Result = GetConfigString(EConfig::PerProfile, TEXT("BuildType"));
551 Если (!Result.IsEmpty())
553   Возвращает Result
556 Если (auto* Pair = BuildInfo->GetBuildTypesMap().FindArbitraryElement())
558   Возвращает Pair->Key
561 Возвращает FBuildInfoHelper::DefaultBuildType
```

<a id="sym-155229"></a>

## FBuildSyncLaunchExtensionInstance::SetNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 563 · function

```
void FBuildSyncLaunchExtensionInstance::SetNamedArtifacts(TArray<FString> InNamedArtifacts)
```

AST · строки 563–570

```
565 Записывает в CachedNamedArtifacts значение InNamedArtifacts
566 Вызывает GetProfile()->RefreshCustomWarningsAndErrors()
567 Вызывает CacheUnsuitableBuilds()
569 Вызывает SetConfigString(EConfig::PerProfile, TEXT("NamedArtifacts"), FString::Join(CachedNamedArtifacts,TEXT(";")))
```

<a id="sym-155230"></a>

## FBuildSyncLaunchExtensionInstance::GetNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 572 · function

```
TArray<FString> FBuildSyncLaunchExtensionInstance::GetNamedArtifacts() const
```

AST · строки 572–575

```
574 Возвращает CachedNamedArtifacts
```

<a id="sym-155231"></a>

## FBuildSyncLaunchExtensionInstance::SetDestinationDirectory

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 581 · function

```
void FBuildSyncLaunchExtensionInstance::SetDestinationDirectory(FString InPath)
```

AST · строки 581–598

```
583 Если (FPaths::IsRelative(InPath))
585   Записывает в DestinationDirectory значение FPaths::ConvertRelativePathToFull(InPath)
587 Иначе
589   Записывает в DestinationDirectory значение InPath
591 Вызывает SetConfigString(EConfig::PerProfile, TEXT("DestinationDirectory"), DestinationDirectory)
593 Объявляет — TArray<ILauncherProfileBuildCookRunRef> BCRs = GetProfile()->GetBuildCookRunCommands();
594 Перебор — for (auto BuildCookRun : BCRs)
596   Вызывает BuildCookRun->SetPackageDirectory(DestinationDirectory)
```

<a id="sym-155232"></a>

## FBuildSyncLaunchExtensionInstance::GetDestinationDirectory

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 600 · function

```
FString FBuildSyncLaunchExtensionInstance::GetDestinationDirectory() const
```

AST · строки 600–603

```
602 Возвращает DestinationDirectory
```

<a id="sym-155233"></a>

## FBuildSyncLaunchExtensionInstance::AutoSelectBestBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 605 · function

```
void FBuildSyncLaunchExtensionInstance::AutoSelectBestBuild()
```

AST · строки 605–671

```
607 Объявляет — const TArray<const PlatformInfo::FTargetPlatformInfo*> PlatformInfos = GetModel()->GetPlatformInfosForAllCommands(GetProfile());
609 Объявляет — auto HasPlatforms = [PlatformInfos]( const TSharedPtr<FBuildInfoHelper::FBuildInfo>& Build, bool bNeedAllPlatforms ) { for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfos) { const TArray<FString>* ArtifactsPtr = Build->PlatformToArtifacts.Find(PlatformInfo->IniPlatformName); if (ArtifactsPtr == nullptr) { return false; } if (!bNeedAllPlatforms) { return true; } } return true; };
627 Цикл — for ( int Pass = 0; Pass < 4; Pass++ ) // 0 = !PF + All Platforms 1 = !PF + Any Platform 2 = !PF 3 = anything
629   Объявляет — const bool bNeedAllPlatforms = (Pass == 0);
631   Перебор — for (const TSharedPtr<FBuildInfoHelper::FBuildInfo>& Build : BuildInfo->GetBuildInfos())
633     Если (Pass <= 2 && Build->Group->bIsPreflight)
635       Переходит к следующей итерации — continue;
638     Если (Pass <= 1 && !HasPlatforms(Build, bNeedAllPlatforms))
640       Переходит к следующей итерации — continue;
643     Записывает в SelectedBuild значение Build
644     Выходит из ближайшего цикла или switch — break;
648   Если (SelectedBuild.IsValid())
651     Объявляет — bool bFiltersUpdated = false;
652     Если (!bShowUnsuitable && Pass > 0)
654       Записывает в bShowUnsuitable значение true
655       Записывает в bFiltersUpdated значение true
657     Если (!bShowPreflights && Pass > 2)
659       Записывает в bShowPreflights значение true
660       Записывает в bFiltersUpdated значение true
663     Если (bFiltersUpdated)
665       Вызывает RefreshFilteredBuilds()
668     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-155234"></a>

## FBuildSyncLaunchExtensionInstance::AutoSelectBestBuild::__anonfcdb1b021e02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 610 · function

```
FBuildSyncLaunchExtensionInstance::AutoSelectBestBuild::__anonfcdb1b021e02( const TSharedPtr<FBuildInfoHelper::FBuildInfo>& Build, bool bNeedAllPlatforms )
```

Лямбда AST · строки 610–625

```
609 Захват лямбды — [PlatformInfos]
611 Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfos)
613   Объявляет — const TArray<FString>* ArtifactsPtr = Build->PlatformToArtifacts.Find(PlatformInfo->IniPlatformName);
614   Если (ArtifactsPtr == nullptr)
616     Возвращает false
618   Если (!bNeedAllPlatforms)
620     Возвращает true
624 Возвращает true
```

<a id="sym-155235"></a>

## FBuildSyncLaunchExtensionInstance::AutoSelectNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 673 · function

```
void FBuildSyncLaunchExtensionInstance::AutoSelectNamedArtifacts()
```

AST · строки 673–716

```
675 Если (SelectedBuild.IsValid())
677   Объявляет — TArray<FString> NewNamedArtifacts;
679   Объявляет — const TArray<const PlatformInfo::FTargetPlatformInfo*> PlatformInfos = GetModel()->GetPlatformInfosForAllCommands(GetProfile());
680   Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfos)
682     Объявляет — const TArray<FString>* ArtifactsPtr = SelectedBuild->PlatformToArtifacts.Find(PlatformInfo->IniPlatformName);
683     Если (ArtifactsPtr != nullptr)
686       Объявляет — TArray<FString> Artifacts = (*ArtifactsPtr);
687       Вызывает Artifacts.Sort( [](const FString& A, const FString& B) { return A.Len() < B.Len(); })
692       Перебор — for (const FString& Artifact : Artifacts)
694         Объявляет — const UE::Zen::Build::FBuildServiceInstance::FBuildRecord* BuildRecord = SelectedBuild->Group->NamedArtifacts.Find(Artifact);
695         Если (BuildRecord)
697           Объявляет — UE::Zen::Build::FBuildListRetriever::FBucketInfo BucketInfo;
698           Если (UE::Zen::Build::FBuildListRetriever::GetBucketInfo(BuildRecord->BucketId, BucketInfo))
700             Если (BucketInfo.BuildType == GetBuildType())
702               Вызывает NewNamedArtifacts.AddUnique(Artifact)
703               Выходит из ближайшего цикла или switch — break;
711   Если (!NewNamedArtifacts.IsEmpty())
713     Вызывает SetNamedArtifacts(NewNamedArtifacts)
```

<a id="sym-155236"></a>

## FBuildSyncLaunchExtensionInstance::AutoSelectNamedArtifacts::__anonfcdb1b021f02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 688 · function

```
FBuildSyncLaunchExtensionInstance::AutoSelectNamedArtifacts::__anonfcdb1b021f02(const FString& A, const FString& B)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — []
689 Возвращает A.Len() < B.Len()
```

<a id="sym-155237"></a>

## FBuildSyncLaunchExtensionInstance::GetCookPlatforms

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 718 · function

```
TSet<const PlatformInfo::FTargetPlatformInfo * > FBuildSyncLaunchExtensionInstance::GetCookPlatforms() const
```

AST · строки 718–724

```
720 Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> PlatformInfos = GetModel()->GetPlatformInfosForAllCommands(GetProfile());
722 Объявляет — TSet<const PlatformInfo::FTargetPlatformInfo*> Result(PlatformInfos);
723 Возвращает MoveTemp(Result)
```

<a id="sym-155238"></a>

## FBuildSyncLaunchExtensionInstance::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 726 · function

```
void FBuildSyncLaunchExtensionInstance::OnProjectChanged()
```

AST · строки 726–730

```
728 Вызывает CachedUnsuitableBuilds.Reset()
729 Вызывает BuildInfo->SetProjectName(GetProfile()->GetProjectName())
```

<a id="sym-155239"></a>

## FBuildSyncLaunchExtensionInstance::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 732 · function

```
void FBuildSyncLaunchExtensionInstance::OnPropertyChanged()
```

AST · строки 732–754

```
736 Объявляет — TSet<const PlatformInfo::FTargetPlatformInfo*> CookPlatforms = GetCookPlatforms();
737 Объявляет — bool bPlatformsChanged = CookPlatforms.Num() != CachedCookPlatforms.Num();
738 Если (!bPlatformsChanged)
740   Перебор — for (const PlatformInfo::FTargetPlatformInfo* Platform : CookPlatforms) // why is there no Compare function for TSet?!
742     Если (!CachedCookPlatforms.Contains(Platform))
744       Записывает в bPlatformsChanged значение true
745       Выходит из ближайшего цикла или switch — break;
749 Если (bPlatformsChanged)
751   Записывает в CachedCookPlatforms значение CookPlatforms
752   Вызывает AutoSelectNamedArtifacts()
```

<a id="sym-155240"></a>

## FBuildSyncLaunchExtensionInstance::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 758 · function

```
void FBuildSyncLaunchExtensionInstance::OnValidateProfile()
```

AST · строки 758–814

```
760 Если (GIsEditor)
762   Вызывает GetProfile()->AddCustomError( TEXT("Validation_BuildSync_NotInEditor"), LOCTEXT("Validation_BuildSync_NotInEditor", "The Build Sync extension is not available in the editor because it may update the editor binaries. Use UnrealFrontend instead."))
765 Если (!BuildInfo->IsConfigured())
767   Вызывает GetProfile()->AddCustomWarning(TEXT("Validation_BuildSync_UnconfiguredBuildInfo"), BuildInfo->GetErrorText())
770 Если (BuildInfo->IsRefreshing())
774 Иначе
776   Если (!SelectedBuild.IsValid())
778     Вызывает GetProfile()->AddCustomError( TEXT("Validation_BuildSync_NoBuild"), LOCTEXT("Validation_BuildSync_NoBuild", "No build selected"))
780   Если (CachedNamedArtifacts.IsEmpty())
782     Вызывает GetProfile()->AddCustomError( TEXT("Validation_BuildSync_NoArtifacts"), LOCTEXT("Validation_BuildSync_NoArtifacts", "No build platforms selected"))
784   Если (!CachedNamedArtifacts.IsEmpty() && SelectedBuild.IsValid())
786     Объявляет — bool bHasMissingNamedArtifacts = CachedNamedArtifacts.ContainsByPredicate( [this]( const FString& NamedArtifact ) { return !SelectedBuild->Group->NamedArtifacts.Contains(NamedArtifact); });
791     Если (bHasMissingNamedArtifacts)
793       Вызывает GetProfile()->AddCustomError( TEXT("Validation_BuildSync_ArtifactNotFound"), LOCTEXT("Validation_BuildSync_ArtifactNotFound", "This build does not contain the selected build platforms"))
798 Если (BuildInfo->GetBuildType() == TEXT("oplog") && SelectedBuild.IsValid())
800   Объявляет — ILauncherProfileBuildCookRunPtr BCR = GetProfile()->GetFirstBuildCookRun();
802   Если (BCR.IsValid() && BCR->IsEnabled() && BCR->IsUsingZenStreaming() && BCR->GetCookMode() == ELauncherProfileCookModes::DoNotCook)
804     Если (FString* SyncedClStr = GetProfile()->GetCustomStringProperties().Find(TEXT("SyncedChangelist")))
806       Объявляет — int32 SyncedCl = FCString::Atoi(**SyncedClStr);
807       Если (SelectedBuild->Group->Changelist != SyncedCl)
809         Вызывает GetProfile()->AddCustomError( TEXT("Validation_BuildSync_NeedCook"), LOCTEXT("Validation_BuildSync_NeedCook", "The downloaded cook snapshot version is different than the synced project version. Enable cooking or incremental cooking"))
```

<a id="sym-155241"></a>

## FBuildSyncLaunchExtensionInstance::OnValidateProfile::__anonfcdb1b022002

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 787 · function

```
FBuildSyncLaunchExtensionInstance::OnValidateProfile::__anonfcdb1b022002( const FString& NamedArtifact )
```

Лямбда AST · строки 787–789

```
786 Захват лямбды — [this]
788 Возвращает !SelectedBuild->Group->NamedArtifacts.Contains(NamedArtifact)
```

<a id="sym-155242"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 819 · function

```
void FBuildSyncLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

AST · строки 819–849

```
821 Если (!SelectedBuild.IsValid())
823   Завершает вызов без значения
826 Объявляет — FString CommandLine;
828 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -project=\"%s\" "), *FPaths::ConvertRelativePathToFull(GetProfile()->GetProjectPath()))
829 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -CL=%s"), *SelectedBuild->Group->CommitIdentifier)
831 Объявляет — FString Branch = FEngineVersion::Current().GetBranch();
832 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -Stream=%s"), *Branch)
834 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -buildtype=%s"), *GetBuildType())
835 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -buildplatform=%s"), *FString::Join(CachedNamedArtifacts, TEXT("+")))
837 Если (!DestinationDirectory.IsEmpty())
839   Обновляет CommandLine операцией += с FString::Printf(TEXT(" -stagingdirectory=\"%s\""), *DestinationDirectory)
842 Объявляет — const bool bSkipContent = GetConfigBool(EConfig::PerProfile, TEXT("SkipContentInStaged"));
843 Если (bSkipContent)
845   Обновляет CommandLine операцией += с TEXT(" -SkipContentInStaged")
848 Обновляет InOutCommandLine операцией += с CommandLine
```

<a id="sym-155243"></a>

## FBuildSyncLaunchExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 851 · function

```
void FBuildSyncLaunchExtensionInstance::InternalInitialize()
```

AST · строки 851–860

```
853 Вызывает FLaunchExtensionInstance::InternalInitialize()
856 Если (!GIsEditor && !GetProfile()->GetProjectName().IsEmpty())
858   Вызывает BuildInfo->Connect()
```

<a id="sym-155244"></a>

## FBuildSyncLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 862 · function

```
void FBuildSyncLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef InUATCommand)
```

AST · строки 862–865

```
864 Вызывает InUATCommand->SetUATCommand(TEXT("BuildAcquire"))
```

<a id="sym-155245"></a>

## FBuildSyncLaunchExtensionInstance::OnOtherUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 867 · function

```
void FBuildSyncLaunchExtensionInstance::OnOtherUATCommandAdded(const ILauncherProfileUATCommandRef & InUATCommand)
```

AST · строки 867–874

```
869 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = InUATCommand->AsBuildCookRun();
870 Если (BuildCookRun.IsValid() && !DestinationDirectory.IsEmpty())
872   Вызывает BuildCookRun->SetPackageDirectory(DestinationDirectory)
```

<a id="sym-155246"></a>

## FBuildSyncLaunchExtensionInstance::GetSelectedBuildBackends

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 876 · function

```
TArray<FString> FBuildSyncLaunchExtensionInstance::GetSelectedBuildBackends() const
```

AST · строки 876–879

```
878 Возвращает SelectedBuild ? SelectedBuild->Backends : TArray<FString>()
```

<a id="sym-155247"></a>

## FBuildSyncLaunchExtension::FBuildSyncLaunchExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 890 · function

```
FBuildSyncLaunchExtension::FBuildSyncLaunchExtension()
```

AST · строки 890–892

```
891 Пустое тело функции.
```

<a id="sym-155248"></a>

## FBuildSyncLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 894 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FBuildSyncLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 894–897

```
896 Возвращает MakeShared<FBuildSyncLaunchExtensionInstance>(InArgs)
```

<a id="sym-155249"></a>

## FBuildSyncLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 899 · function

```
const TCHAR * FBuildSyncLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "BuildSync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает TEXT("BuildSync")
```

<a id="sym-155250"></a>

## FBuildSyncLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/BuildSyncLaunchExtension.cpp, строка 904 · function

```
FText FBuildSyncLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Build Sync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает LOCTEXT("ExtensionName", "Build Sync")
```

<a id="sym-155251"></a>

## SBuildSyncBuildCombo::Construct

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBuildSyncBuildCombo::Construct(const FArguments & InArgs)
```

AST · строки 20–97

```
22 Записывает в OptionsSource значение InArgs._OptionsSource
23 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
24 Записывает в GetItemSuitability значение InArgs._GetItemSuitability
26 Записывает в SelectedItem значение InArgs._SelectedItem
27 Записывает в RequiredPlatforms значение InArgs._RequiredPlatforms
29 Вызывает check (InArgs._FilterWidget.IsValid())
31 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .IsFocusable(true) .CollapseMenuOnParentFocus(true) .ButtonContent() [ SNew(STextBlock) .Text(this, &SBuildSyncBuildCombo::GetSelectedBuildInfoName) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] .MenuContent() [ SNew(SBox) .MaxDesiredHeight(512) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8) [ InArgs._FilterWidget.ToSharedRef() ] +SVerticalBox::Slot() .FillHeight(1) .Padding(8) [ SAssignNew(BuildInfosListView, SListView<TSharedPtr<FBuildInfoHelper::FBuildInfo>>) .ListItemsSource(OptionsSource) .OnGenerateRow( this, &SBuildSyncBuildCombo::OnGenerateBuildInfoRow ) .OnSelectionChanged( this, &SBuildSyncBuildCombo::OnBuildInfoSelectionChanged ) .SelectionMode(ESelectionMode::SingleToggle) .IsFocusable(true) .OnKeyDownHandler_Lambda( [this](const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent) { if (InKeyEvent.GetKey() == EKeys::Enter && BuildInfosListView->GetNumItemsSelected() > 0) { OnBuildInfoSelectionChanged( BuildInfosListView->GetSelectedItems()[0], ESelectInfo::OnKeyPress); return FReply::Handled(); } return FReply::Unhandled(); }) ] ] ] .OnMenuOpenChanged_Lambda( [this](bool bOpen) { if (bOpen) { if (SelectedItem.Get().IsValid()) { BuildInfosListView->RequestScrollIntoView(SelectedItem.Get()); FSlateApplication::Get().SetKeyboardFocus(BuildInfosListView, EFocusCause::SetDirectly); } } else { FSlateApplication::Get().SetKeyboardFocus(ComboButton, EFocusCause::SetDirectly); } }) ]
95 Вызывает ComboButton->SetMenuContentWidgetToFocus(BuildInfosListView)
```

<a id="sym-155252"></a>

## SBuildSyncBuildCombo::Construct::__anoncfea365d0102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 66 · function

```
SBuildSyncBuildCombo::Construct::__anoncfea365d0102(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 66–74

```
65 Захват лямбды — [this]
67 Если (InKeyEvent.GetKey() == EKeys::Enter && BuildInfosListView->GetNumItemsSelected() > 0)
69   Вызывает OnBuildInfoSelectionChanged( BuildInfosListView->GetSelectedItems()[0], ESelectInfo::OnKeyPress)
70   Возвращает FReply::Handled()
73 Возвращает FReply::Unhandled()
```

<a id="sym-155253"></a>

## SBuildSyncBuildCombo::Construct::__anoncfea365d0202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 79 · function

```
SBuildSyncBuildCombo::Construct::__anoncfea365d0202(bool bOpen)
```

Лямбда AST · строки 79–92

```
78 Захват лямбды — [this]
80 Если (bOpen)
82   Если (SelectedItem.Get().IsValid())
84     Вызывает BuildInfosListView->RequestScrollIntoView(SelectedItem.Get())
85     Вызывает FSlateApplication::Get().SetKeyboardFocus(BuildInfosListView, EFocusCause::SetDirectly)
88 Иначе
90   Вызывает FSlateApplication::Get().SetKeyboardFocus(ComboButton, EFocusCause::SetDirectly)
```

<a id="sym-155254"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 102 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SBuildSyncBuildCombo::OnGenerateBuildInfoRow(TSharedPtr<FBuildInfoHelper::FBuildInfo> BuildInfo,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 102–427

```
104 Если (!BuildInfo.IsValid())
106   Возвращает SNew(STableRow<TSharedPtr<FBuildInfoHelper::FBuildInfo>>, OwnerTable) [ SNullWidget::NullWidget ]
112 Объявляет — static const FColor BadgeColors[] = { FColorList::LightBlue, // Starting FColorList::OrangeRed, // Failure FColorList::Orange, // Warning FColorList::MediumSpringGreen, // Success FColorList::LightGrey, // Skipped FColorList::LightGrey, // Unknown };
122 Операция — static_assert(UE_ARRAY_COUNT(BadgeColors) == (int)FUGSBuildInfoRetriever::FUGSBadge::EState::MAX);
125 Объявляет — auto GetSuitablilityColor = [this, BuildInfo]() { bool bIsSuitable = !GetItemSuitability.IsBound() || GetItemSuitability.Execute(BuildInfo, nullptr); return bIsSuitable ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground(); };
131 Объявляет — auto GetSuitabilityToolTip = [this, BuildInfo]() { FText Text = FText::GetEmpty(); if (GetItemSuitability.IsBound()) { GetItemSuitability.Execute(BuildInfo, &Text); } return Text; };
144 Объявляет — FString BuildVersionSuffix;
145 Объявляет — FString Suffix = BuildInfo->Group->Suffix;
146 Если (Suffix.IsEmpty())
148   Объявляет — int32 Idx = BuildInfo->Group->DisplayName.Find(BuildInfo->Group->CommitIdentifier);
149   Если (Idx != -1)
151     Записывает в Suffix значение BuildInfo->Group->DisplayName.RightChop(Idx + BuildInfo->Group->CommitIdentifier.Len() + 1)
154 Если (!Suffix.IsEmpty())
156   Записывает в BuildVersionSuffix значение TEXT("[") + Suffix + TEXT("]")
160 Объявляет — TSharedPtr<SHorizontalBox> BuildInfoBox;
161 Объявляет — TSharedPtr<SVerticalBox> BuildInfoInfoBox;
163 Объявляет — TSharedRef<SBox> Result = SNew(SBox) .WidthOverride(512) // maintain everything at the same width .Padding(4,8) [ SNew(SHorizontalBox) // check mark for selected item +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Check")) .Visibility_Lambda( [this, BuildInfo]() { return (SelectedItem.Get() == BuildInfo) ? EVisibility::Visible : EVisibility::Hidden; } ) ] // item +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(BuildInfoInfoBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(BuildInfoBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() // changelist number +SHorizontalBox::Slot() .AutoWidth() .Padding(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*BuildInfo->Group->CommitIdentifier)) .Font(FCoreStyle::Get().GetFontStyle("NormalFontBold")) .ColorAndOpacity_Lambda(GetSuitablilityColor) ] // additional detail (preflight code etc) +SHorizontalBox::Slot() .AutoWidth() .Padding(8,1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(BuildVersionSuffix.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) .Text(FText::FromString(*BuildVersionSuffix)) .Font(FCoreStyle::Get().GetFontStyle("NormalFont")) .ColorAndOpacity_Lambda(GetSuitablilityColor) ] // age +SHorizontalBox::Slot() .AutoWidth() .Padding(8,1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GetAge(BuildInfo->Group->CreatedAt)) .Font(FCoreStyle::Get().GetFontStyle("NormalFontItalic")) .ColorAndOpacity_Lambda(GetSuitablilityColor) ] ] ] ] ;
237 Перебор — for (const FName& Platform : BuildInfo->Platforms)
239   Объявляет — FName IconName = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(Platform).GetIconStyleName(EPlatformIconSize::Normal);
241   Объявляет — const FSlateBrush* Brush = IconName.IsNone() ? FAppStyle::Get().GetBrush("Icons.FilledCircle") : FAppStyle::Get().GetBrush(IconName);
242   Объявляет — const FSlateColor& Color = IconName.IsNone() ? FSlateColor::UseSubduedForeground() : GetSuitablilityColor();
244   Операция — BuildInfoBox->AddSlot() .AutoWidth() .Padding(1) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Brush) .ToolTipText(FText::FromString(FString::Join(BuildInfo->PlatformToArtifacts[Platform], TEXT("\n")))) .ColorAndOpacity(Color) .DesiredSizeOverride(FVector2D(12,12)) ]
262 Если (BuildInfo->UGSBuildInfo.IsValid())
284   Если (BuildInfo->UGSBuildInfo->NumUsers > 0)
286     Объявляет — FSlateColor Color = FSlateColor::UseForeground();
287     Если (BuildInfo->UGSBuildInfo->NumSuccess > 0 || BuildInfo->UGSBuildInfo->NumFailed > 0)
289       Объявляет — bool bSuccess = (BuildInfo->UGSBuildInfo->NumSuccess > BuildInfo->UGSBuildInfo->NumFailed);
290       Записывает в Color значение bSuccess ? FColorList::MediumSpringGreen : FColorList::OrangeRed
293     Операция — BuildInfoBox->AddSlot() .FillWidth(1) .Padding(8,1) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("NumUsersLabel", "{0} users"), BuildInfo->UGSBuildInfo->NumUsers )) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .ColorAndOpacity(Color) ]
309   Если (BuildInfo->UGSBuildInfo->Badges.Num() > 0)
311     Объявляет — TSharedRef<SHorizontalBox> BadgesBox = SNew(SHorizontalBox);
312     Операция — BuildInfoInfoBox->AddSlot() .Padding(8,1) [ SNew(SBox) .HeightOverride(14) [ BadgesBox ] ]
323     Перебор — for ( const FUGSBuildInfoRetriever::FUGSBadge& Badge : BuildInfo->UGSBuildInfo->Badges)
325       Объявляет — static bool bShowBadgesWithNoUrl = false;
326       Если (!bShowBadgesWithNoUrl && Badge.URL.IsEmpty())
328         Переходит к следующей итерации — continue;
331       Объявляет — auto OnClick = [URL = Badge.URL](const FGeometry& InGeometry, const FPointerEvent& InEvent) { if (FSlateApplication::Get().GetModifierKeys().IsControlDown()) { FPlatformProcess::LaunchURL(*URL, nullptr, nullptr); return FReply::Handled(); } return FReply::Unhandled(); };
342       Объявляет — auto GetCursor = []() { return FSlateApplication::Get().GetModifierKeys().IsControlDown() ? EMouseCursor::Hand : EMouseCursor::Default; };
347       Объявляет — auto GetColor = [this, State = Badge.State, BuildInfo]() { FLinearColor Color = BadgeColors[(int8)State]; if (GetItemSuitability.IsBound() && !GetItemSuitability.Execute(BuildInfo, nullptr)) { Color = Color.Desaturate(0.25f); } return Color; };
359       Объявляет — FText ToolTipText = FText::Format(LOCTEXT("UgsBadgeTip", "{0}\nCtrl+Click : {1}"), FText::FromString(*Badge.Name), FText::FromString(*Badge.URL) );
360       Операция — BadgesBox->AddSlot() .FillWidth(1) .Padding(1,0,0,0) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0,4)) .Cursor_Lambda(GetCursor) .OnMouseButtonDown_Lambda(OnClick) .ToolTipText(ToolTipText) [ SNew(SColorBlock) .Color_Lambda(GetColor) ] ]
384 Объявляет — TSharedPtr<SHorizontalBox> BackendsBox;
385 Если (BuildInfo->Backends.Num() > 0)
387   Записывает в BackendsBox значение SNew(SHorizontalBox)
388   Операция — BuildInfoInfoBox->AddSlot() .AutoHeight() .Padding(8,1) [ BackendsBox.ToSharedRef() ]
396   Перебор — for (const FString& Backend : BuildInfo->Backends)
398     Операция — BackendsBox->AddSlot() .AutoWidth() .Padding(4) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SBorder) .Padding(2,4) .BorderImage(FCoreStyle::Get().GetBrush("FloatingBorder")) .BorderBackgroundColor(FLinearColor::Black) [ SNew(STextBlock) .Text(FText::FromString(*Backend)) .ColorAndOpacity(FLinearColor::White) .Justification(ETextJustify::Center) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ]
420 Возвращает SNew(STableRow<TSharedPtr<FBuildInfoHelper::FBuildInfo>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) .ShowSelection(true) .ToolTipText_Lambda(GetSuitabilityToolTip) [ Result ]
```

<a id="sym-155255"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 126 · function

```
SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0302()
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [this, BuildInfo]
127 Объявляет — bool bIsSuitable = !GetItemSuitability.IsBound() || GetItemSuitability.Execute(BuildInfo, nullptr);
128 Возвращает bIsSuitable ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-155256"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 132 · function

```
SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0402()
```

Лямбда AST · строки 132–140

```
131 Захват лямбды — [this, BuildInfo]
133 Объявляет — FText Text = FText::GetEmpty();
134 Если (GetItemSuitability.IsBound())
136   Вызывает GetItemSuitability.Execute(BuildInfo, &Text)
139 Возвращает Text
```

<a id="sym-155257"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 178 · function

```
SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0502()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this, BuildInfo]
178 Возвращает (SelectedItem.Get() == BuildInfo) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-155258"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 332 · function

```
SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0602(const FGeometry& InGeometry, const FPointerEvent& InEvent)
```

Лямбда AST · строки 332–340

```
331 Захват лямбды — [URL = Badge.URL]
333 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
335   Вызывает FPlatformProcess::LaunchURL(*URL, nullptr, nullptr)
336   Возвращает FReply::Handled()
339 Возвращает FReply::Unhandled()
```

<a id="sym-155259"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 343 · function

```
SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0702()
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — []
344 Возвращает FSlateApplication::Get().GetModifierKeys().IsControlDown() ? EMouseCursor::Hand : EMouseCursor::Default
```

<a id="sym-155260"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 348 · function

```
SBuildSyncBuildCombo::OnGenerateBuildInfoRow::__anoncfea365d0802()
```

Лямбда AST · строки 348–356

```
347 Захват лямбды — [this, State = Badge.State, BuildInfo]
349 Объявляет — FLinearColor Color = BadgeColors[(int8)State];
350 Если (GetItemSuitability.IsBound() && !GetItemSuitability.Execute(BuildInfo, nullptr))
352   Записывает в Color значение Color.Desaturate(0.25f)
355 Возвращает Color
```

<a id="sym-155261"></a>

## SBuildSyncBuildCombo::GetAge

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 435 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SBuildSyncBuildCombo::GetAge(const FDateTime & DateTime) const
```

AST · строки 435–450

```
437 Объявляет — FTimespan Age = FDateTime::Now() - DateTime;
438 Если (Age.GetDays() > 0)
440   Возвращает FText::Format(LOCTEXT("Timespan_DaysHoursMin", "({0}days {1}hrs {2}mins old)"), Age.GetDays(), Age.GetHours(), Age.GetMinutes() )
442 Иначе
442   Если (Age.GetHours() > 0)
444     Возвращает FText::Format(LOCTEXT("Timespan_HoursMin", "({0}hrs {1}mins old)"), Age.GetHours(), Age.GetMinutes() )
446   Иначе
448     Возвращает FText::Format(LOCTEXT("Timespan_Min", "({0}mins old)"), Age.GetMinutes() )
```

<a id="sym-155262"></a>

## SBuildSyncBuildCombo::OnBuildInfoSelectionChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 455 · function

```
void SBuildSyncBuildCombo::OnBuildInfoSelectionChanged(TSharedPtr<FBuildInfoHelper::FBuildInfo> BuildInfo,ESelectInfo::Type InSelectInfo)
```

AST · строки 455–470

```
457 Если (InSelectInfo != ESelectInfo::Direct)
460   Если (BuildInfo.IsValid())
462     Вызывает OnSelectionChanged.ExecuteIfBound(BuildInfo)
465   Если (InSelectInfo == ESelectInfo::OnKeyPress || InSelectInfo == ESelectInfo::OnMouseClick)
467     Вызывает ComboButton->SetIsOpen( false )
```

<a id="sym-155263"></a>

## SBuildSyncBuildCombo::GetSelectedBuildInfoName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 473 · function

```
FText SBuildSyncBuildCombo::GetSelectedBuildInfoName() const
```

AST · строки 473–477

```
475 Объявляет — TSharedPtr<FBuildInfoHelper::FBuildInfo> SelectedBuildInfo = SelectedItem.Get();
476 Возвращает SelectedBuildInfo.IsValid() ? FText::FromString(*SelectedBuildInfo->Group->DisplayName) : LOCTEXT("NoBuild", "(no build)")
```

<a id="sym-155264"></a>

## SBuildSyncBuildCombo::RefreshOptions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/BuildSync/SBuildSyncBuildCombo.cpp, строка 483 · function

```
void SBuildSyncBuildCombo::RefreshOptions()
```

AST · строки 483–493

```
485 Вызывает BuildInfosListView->RequestListRefresh()
487 Вызывает BuildInfosListView->ClearSelection()
488 Если (SelectedItem.Get().IsValid())
490   Вызывает BuildInfosListView->SetSelection(SelectedItem.Get())
491   Вызывает BuildInfosListView->RequestScrollIntoView(SelectedItem.Get())
```

<a id="sym-155265"></a>

## FCommonLaunchExtensionsModule::StartupModule

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/CommonLaunchExtensionsModule.cpp, строка 21 · function

```
void FCommonLaunchExtensionsModule::StartupModule()
```

AST · строки 21–38

```
23 Вызывает Extensions.Add( MakeShared<FGlobalsLaunchExtension>() )
24 Вызывает Extensions.Add( MakeShared<FInsightsLaunchExtension>() )
25 Вызывает Extensions.Add( MakeShared<FBootTestLaunchExtension>() )
26 Вызывает Extensions.Add( MakeShared<FAdvancedCookLaunchExtension>() )
27 Вызывает Extensions.Add( MakeShared<FProfileWizardLaunchExtension>() )
28 Вызывает Extensions.Add( MakeShared<FDeprecatedPropertiesLaunchExtension>() )
29 Вызывает Extensions.Add( MakeShared<FBuildSyncLaunchExtension>() )
30 Вызывает Extensions.Add( MakeShared<FUGSSyncLaunchExtension>() )
31 Вызывает Extensions.Add( MakeShared<FUserUATArgsLaunchExtension>() )
32 Вызывает Extensions.Add( MakeShared<FUserUATCommandLaunchExtension>() )
34 Перебор — for (TSharedRef<ProjectLauncher::FLaunchExtension> Extension : Extensions)
36   Вызывает IProjectLauncherModule::Get().RegisterExtension(Extension)
```

<a id="sym-155266"></a>

## FCommonLaunchExtensionsModule::ShutdownModule

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/CommonLaunchExtensionsModule.cpp, строка 40 · function

```
void FCommonLaunchExtensionsModule::ShutdownModule()
```

AST · строки 40–51

```
42 Если (IProjectLauncherModule* ProjectLauncher = IProjectLauncherModule::TryGet())
44   Перебор — for (TSharedRef<ProjectLauncher::FLaunchExtension> Extension : Extensions)
46     Вызывает ProjectLauncher->UnregisterExtension(Extension)
50 Вызывает Extensions.Reset()
```

<a id="sym-155267"></a>

## IMPLEMENT_MODULE

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/CommonLaunchExtensionsModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FCommonLaunchExtensionsModule,CommonLaunchExtensions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-155268"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FDeprecatedPropertiesLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 16 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FDeprecatedPropertiesLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 16–20

```
17 Инициализирует — : ProjectLauncher::FBuildCookRunCommandExtensionInstance(InArgs) , Owner(StaticCastSharedRef<FDeprecatedPropertiesLaunchExtension>(InArgs.Extension))
19 Пустое тело функции.
```

<a id="sym-155269"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 23 · function

```
TSharedRef<ProjectLauncher::FBuildCookRunExtension> FDeprecatedPropertiesLaunchExtensionInstance::CreateBuildCookRunExtension(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

AST · строки 23–26

```
25 Возвращает MakeShared<FBuildCookRunInstance>(InArgs)
```

<a id="sym-155270"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 28 · function

```
bool FDeprecatedPropertiesLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

AST · строки 28–31

```
30 Возвращает Owner->HasDeprecatedProperties(InBuildCookRun, GetModel())
```

<a id="sym-155271"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 33 · function

```
bool FDeprecatedPropertiesLaunchExtensionInstance::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

AST · строки 33–40

```
35 Если (!bWantToEnable && Owner->HasDeprecatedProperties(InBuildCookRun, GetModel()))
37   Возвращает false
39 Возвращает true
```

<a id="sym-155272"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 43 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance(const FArgs & InArgs)
```

Границы Ctags · строки 43–47

```
46 Пустое тело функции.
```

<a id="sym-155273"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 49 · function

```
void FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeNode & ProfileTreeNode)
```

Границы Ctags · строки 49–142

```
51 Вызывает AddDefaultHeading(ProfileTreeNode) .AddWidget( FText::GetEmpty(), SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.LightGroupBorder")) .BorderBackgroundColor_Lambda( [this]() { return Owner->HasDeprecatedProperties(GetBuildCookRun(), GetModel()) ? FAppStyle::Get().GetSlateColor("Colors.Warning") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen"); }) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .Text_Lambda( [this]() { return Owner->HasDeprecatedProperties(GetBuildCookRun(), GetModel()) ? LOCTEXT("DeprecatedItemsBanner", "These properties may be removed in future engine releases.") : LOCTEXT("NoDeprecatedItemsBanner", "These properties may be removed in future engine releases. You are not using any at the moment."); }) ] ) // ... http chunks ... .AddBoolean( LOCTEXT("CreateHttpChunksLabel", "Create Http Chunk Install Data"), { .GetValue = [this]() { return GetBuildCookRun()->IsGenerateHttpChunkData(); }, .SetValue = [this](bool bValue) { GetBuildCookRun()->SetGenerateHttpChunkData(bValue); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->IsGenerateHttpChunkData(); }, } ) .AddDirectoryString( LOCTEXT("HttpChunkDirLabel", "Http Chunk Install Data Path"), { .GetValue = [this]() { return GetBuildCookRun()->GetHttpChunkDataDirectory(); }, .SetValue = [this](FString Value) { GetBuildCookRun()->SetHttpChunkDataDirectory(Value); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->GetHttpChunkDataDirectory(); }, .IsEnabled = [this]() { return GetBuildCookRun()->IsGenerateHttpChunkData(); }, } ) .AddString( LOCTEXT("HttpChunkReleaseName", "Http Chunk Install Release Name"), { .GetValue = [this]() { return GetBuildCookRun()->GetHttpChunkDataReleaseName(); }, .SetValue = [this](FString Value) { GetBuildCookRun()->SetHttpChunkDataReleaseName(Value); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->GetHttpChunkDataReleaseName(); }, .IsEnabled = [this]() { return GetBuildCookRun()->IsGenerateHttpChunkData(); }, } ) // ... misc items ... .AddBoolean( LOCTEXT("SkipEditorContentLabel", "Don't include editor content in the build"), { .GetValue = [this]() { return GetBuildCookRun()->GetSkipCookingEditorContent(); }, .SetValue = [this](bool bValue) { GetBuildCookRun()->SetSkipCookingEditorContent(bValue); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->GetSkipCookingEditorContent(); }, } ) .AddWidget( LOCTEXT("CookerConfigLabel", "Cooker build configuration"), { .IsDefault = [this]() { return GetBuildCookRun()->GetCookConfiguration() == GetDefaultBuildCookRun()->GetCookConfiguration(); }, .SetToDefault = [this]() { return GetBuildCookRun()->SetCookConfiguration( GetDefaultBuildCookRun()->GetCookConfiguration() ); }, }, SNew(SCustomLaunchLexToStringCombo<EBuildConfiguration>) .OnSelectionChanged_Lambda( [this](EBuildConfiguration Value) { GetBuildCookRun()->SetCookConfiguration(Value); } ) .SelectedItem_Lambda( [this]() { return GetBuildCookRun()->GetCookConfiguration(); } ) .Items(TArray<EBuildConfiguration>{ EBuildConfiguration::Debug, EBuildConfiguration::DebugGame, EBuildConfiguration::Development, EBuildConfiguration::Test, EBuildConfiguration::Shipping }) ) .AddBoolean( LOCTEXT("IoStoreLabel", "Use container files for optimized loading (I/O Store)"), { .GetValue = [this]() { return GetBuildCookRun()->IsUsingIoStore(); }, .SetValue = [this](bool bValue) { GetBuildCookRun()->SetUseIoStore(bValue); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->IsUsingIoStore(); }, } ) .AddFileString( LOCTEXT("IoStoreRefContainerLabel", "Optional I/O Store Reference Chunk Database"), { .GetValue = [this]() { return GetBuildCookRun()->GetReferenceContainerGlobalFileName(); }, .SetValue = [this](FString Value) { GetBuildCookRun()->SetReferenceContainerGlobalFileName(Value); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->GetReferenceContainerGlobalFileName(); }, .IsEnabled = [this]() { return GetBuildCookRun()->IsUsingIoStore(); }, }, TEXT("global.utoc files|global.utoc") ) .AddFileString( LOCTEXT("IoStoreRefCryptoKeys", "Optional I/O Store Reference Chunk Crypto Key"), { .GetValue = [this]() { return GetBuildCookRun()->GetReferenceContainerCryptoKeysFileName(); }, .SetValue = [this](FString Value) { GetBuildCookRun()->SetReferenceContainerCryptoKeysFileName(Value); }, .GetDefaultValue = [this]() { return GetDefaultBuildCookRun()->GetReferenceContainerCryptoKeysFileName(); }, .IsEnabled = [this]() { return GetBuildCookRun()->IsUsingIoStore(); }, }, TEXT("crypto.json files|crypto.json") )
```

<a id="sym-155274"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 56 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840102()
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [this]
57 Возвращает Owner->HasDeprecatedProperties(GetBuildCookRun(), GetModel()) ? FAppStyle::Get().GetSlateColor("Colors.Warning") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-155275"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 65 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840202()
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [this]
66 Возвращает Owner->HasDeprecatedProperties(GetBuildCookRun(), GetModel()) ? LOCTEXT("DeprecatedItemsBanner", "These properties may be removed in future engine releases.") : LOCTEXT("NoDeprecatedItemsBanner", "These properties may be removed in future engine releases. You are not using any at the moment.")
```

<a id="sym-155276"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 76 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840302()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Возвращает GetBuildCookRun()->IsGenerateHttpChunkData()
```

<a id="sym-155277"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 77 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840402(bool bValue)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Вызывает GetBuildCookRun()->SetGenerateHttpChunkData(bValue)
```

<a id="sym-155278"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 78 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840502()
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Возвращает GetDefaultBuildCookRun()->IsGenerateHttpChunkData()
```

<a id="sym-155279"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 83 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840602()
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this]
83 Возвращает GetBuildCookRun()->GetHttpChunkDataDirectory()
```

<a id="sym-155280"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 84 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840702(FString Value)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Вызывает GetBuildCookRun()->SetHttpChunkDataDirectory(Value)
```

<a id="sym-155281"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 85 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840802()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Возвращает GetDefaultBuildCookRun()->GetHttpChunkDataDirectory()
```

<a id="sym-155282"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840902

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 86 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840902()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [this]
86 Возвращает GetBuildCookRun()->IsGenerateHttpChunkData()
```

<a id="sym-155283"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840a02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 91 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840a02()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Возвращает GetBuildCookRun()->GetHttpChunkDataReleaseName()
```

<a id="sym-155284"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840b02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 92 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840b02(FString Value)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Вызывает GetBuildCookRun()->SetHttpChunkDataReleaseName(Value)
```

<a id="sym-155285"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840c02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 93 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840c02()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Возвращает GetDefaultBuildCookRun()->GetHttpChunkDataReleaseName()
```

<a id="sym-155286"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840d02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 94 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840d02()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Возвращает GetBuildCookRun()->IsGenerateHttpChunkData()
```

<a id="sym-155287"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840e02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 101 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840e02()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Возвращает GetBuildCookRun()->GetSkipCookingEditorContent()
```

<a id="sym-155288"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840f02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 102 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81840f02(bool bValue)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Вызывает GetBuildCookRun()->SetSkipCookingEditorContent(bValue)
```

<a id="sym-155289"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841002

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 103 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841002()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this]
103 Возвращает GetDefaultBuildCookRun()->GetSkipCookingEditorContent()
```

<a id="sym-155290"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 108 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841102()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [this]
108 Возвращает GetBuildCookRun()->GetCookConfiguration() == GetDefaultBuildCookRun()->GetCookConfiguration()
```

<a id="sym-155291"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 109 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841202()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [this]
109 Возвращает GetBuildCookRun()->SetCookConfiguration( GetDefaultBuildCookRun()->GetCookConfiguration() )
```

<a id="sym-155292"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 112 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841302(EBuildConfiguration Value)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Вызывает GetBuildCookRun()->SetCookConfiguration(Value)
```

<a id="sym-155293"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 113 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841402()
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [this]
113 Возвращает GetBuildCookRun()->GetCookConfiguration()
```

<a id="sym-155294"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 118 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841502()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Возвращает GetBuildCookRun()->IsUsingIoStore()
```

<a id="sym-155295"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 119 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841602(bool bValue)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Вызывает GetBuildCookRun()->SetUseIoStore(bValue)
```

<a id="sym-155296"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841702

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 120 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841702()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Возвращает GetDefaultBuildCookRun()->IsUsingIoStore()
```

<a id="sym-155297"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841802

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 125 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841802()
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this]
125 Возвращает GetBuildCookRun()->GetReferenceContainerGlobalFileName()
```

<a id="sym-155298"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841902

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 126 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841902(FString Value)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Вызывает GetBuildCookRun()->SetReferenceContainerGlobalFileName(Value)
```

<a id="sym-155299"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841a02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 127 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841a02()
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Возвращает GetDefaultBuildCookRun()->GetReferenceContainerGlobalFileName()
```

<a id="sym-155300"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841b02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 128 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841b02()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Возвращает GetBuildCookRun()->IsUsingIoStore()
```

<a id="sym-155301"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841c02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 134 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841c02()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Возвращает GetBuildCookRun()->GetReferenceContainerCryptoKeysFileName()
```

<a id="sym-155302"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841d02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 135 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841d02(FString Value)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Вызывает GetBuildCookRun()->SetReferenceContainerCryptoKeysFileName(Value)
```

<a id="sym-155303"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841e02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 136 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841e02()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает GetDefaultBuildCookRun()->GetReferenceContainerCryptoKeysFileName()
```

<a id="sym-155304"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841f02

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 137 · function

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon5e1b81841f02()
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [this]
137 Возвращает GetBuildCookRun()->IsUsingIoStore()
```

<a id="sym-155305"></a>

## FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 144 · function

```
void FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu(FMenuBuilder & MenuBuilder,ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel)
```

AST · строки 144–159

```
147 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BuildUATLabel", "Build UAT"), LOCTEXT("BuildUATToolTip", "Build UAT before launching"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this,InProfile]() { InProfile->SetBuildUAT(!InProfile->IsBuildingUAT()); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this,InProfile]() { return InProfile->IsBuildingUAT(); } ) ), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-155306"></a>

## FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu::__anon5e1b81842002

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 152 · function

```
FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu::__anon5e1b81842002()
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this,InProfile]
152 Вызывает InProfile->SetBuildUAT(!InProfile->IsBuildingUAT())
```

<a id="sym-155307"></a>

## FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu::__anon5e1b81842102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 154 · function

```
FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu::__anon5e1b81842102()
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [this,InProfile]
154 Возвращает InProfile->IsBuildingUAT()
```

<a id="sym-155308"></a>

## FDeprecatedPropertiesLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 161 · function

```
void FDeprecatedPropertiesLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

Выполняет присваивание MenuEntry из FExtensionsMenuEntry::Deprecated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в MenuEntry значение FExtensionsMenuEntry::Deprecated
```

<a id="sym-155309"></a>

## FDeprecatedPropertiesLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 168 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FDeprecatedPropertiesLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 168–171

```
170 Возвращает MakeShared<FDeprecatedPropertiesLaunchExtensionInstance>(InArgs)
```

<a id="sym-155310"></a>

## FDeprecatedPropertiesLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 173 · function

```
const TCHAR * FDeprecatedPropertiesLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "DeprecatedProperties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает TEXT("DeprecatedProperties")
```

<a id="sym-155311"></a>

## FDeprecatedPropertiesLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 178 · function

```
FText FDeprecatedPropertiesLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Deprecated Properties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LOCTEXT("ExtensionName", "Deprecated Properties")
```

<a id="sym-155312"></a>

## FDeprecatedPropertiesLaunchExtension::IsCreatedByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 184 · function

```
bool FDeprecatedPropertiesLaunchExtension::IsCreatedByDefault(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

Возвращает результат HasDeprecatedProperties с аргументами InProfile, InModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает HasDeprecatedProperties(InProfile, InModel)
```

<a id="sym-155313"></a>

## FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 189 · function

```
bool FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties(const ILauncherProfileBuildCookRunRef & InBuildCookRun,TSharedRef<ProjectLauncher::FModel> InModel) const
```

AST · строки 189–199

```
191 Объявляет — const ILauncherProfileBuildCookRunRef& DefaultBuildCookRun = InModel->GetCustomDefaultBuildCookRun();
193 Возвращает InBuildCookRun->GetSkipCookingEditorContent() != DefaultBuildCookRun->GetSkipCookingEditorContent() || InBuildCookRun->GetCookConfiguration() != DefaultBuildCookRun->GetCookConfiguration() || InBuildCookRun->IsUsingIoStore() != DefaultBuildCookRun->IsUsingIoStore() || InBuildCookRun->GetReferenceContainerGlobalFileName() != DefaultBuildCookRun->GetReferenceContainerGlobalFileName() || InBuildCookRun->GetReferenceContainerCryptoKeysFileName() != DefaultBuildCookRun->GetReferenceContainerCryptoKeysFileName()
```

<a id="sym-155314"></a>

## FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.cpp, строка 201 · function

```
bool FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

AST · строки 201–212

```
203 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : InProfile->GetBuildCookRunCommands())
205   Если (HasDeprecatedProperties(BuildCookRun, InModel))
207     Возвращает true
211 Возвращает false
```

<a id="sym-155315"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FDeprecatedPropertiesLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 11 · prototype

```
FDeprecatedPropertiesLaunchExtensionInstance::FDeprecatedPropertiesLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155268)

<a id="sym-155316"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::~FDeprecatedPropertiesLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 12 · prototype

```
FDeprecatedPropertiesLaunchExtensionInstance::~FDeprecatedPropertiesLaunchExtensionInstance()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-155317"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 14 · prototype

```
TSharedRef<ProjectLauncher::FBuildCookRunExtension> FDeprecatedPropertiesLaunchExtensionInstance::CreateBuildCookRunExtension(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155269)

<a id="sym-155318"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 15 · prototype

```
bool FDeprecatedPropertiesLaunchExtensionInstance::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155270)

<a id="sym-155319"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 16 · prototype

```
bool FDeprecatedPropertiesLaunchExtensionInstance::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155271)

<a id="sym-155320"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 23 · prototype

```
FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-155321"></a>

## FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 24 · prototype

```
void FDeprecatedPropertiesLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeNode & ProfileTreeNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155273)

<a id="sym-155322"></a>

## FDeprecatedPropertiesLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 34 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FDeprecatedPropertiesLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155309)

<a id="sym-155323"></a>

## FDeprecatedPropertiesLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 35 · prototype

```
const TCHAR * FDeprecatedPropertiesLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155310)

<a id="sym-155324"></a>

## FDeprecatedPropertiesLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 36 · prototype

```
FText FDeprecatedPropertiesLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155311)

<a id="sym-155325"></a>

## FDeprecatedPropertiesLaunchExtension::IsCreatedByDefault

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 37 · prototype

```
bool FDeprecatedPropertiesLaunchExtension::IsCreatedByDefault(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155312)

<a id="sym-155326"></a>

## FDeprecatedPropertiesLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 38 · prototype

```
void FDeprecatedPropertiesLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155308)

<a id="sym-155327"></a>

## FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 39 · prototype

```
void FDeprecatedPropertiesLaunchExtension::MakeCustomExtensionSubmenu(FMenuBuilder & MenuBuilder,ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155305)

<a id="sym-155328"></a>

## FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 41 · prototype

```
bool FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties(const ILauncherProfileBuildCookRunRef & InBuildCookRun,TSharedRef<ProjectLauncher::FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155313)

<a id="sym-155329"></a>

## FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/DeprecatedProperties/DeprecatedPropertiesLaunchExtension.h, строка 42 · prototype

```
bool FDeprecatedPropertiesLaunchExtension::HasDeprecatedProperties(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155314)

<a id="sym-155330"></a>

## FGlobalsLaunchExtensionInstance::GetExtensionVariables

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.cpp, строка 16 · function

```
bool FGlobalsLaunchExtensionInstance::GetExtensionVariables(TArray<FString> & OutVariables) const
```

AST · строки 16–23

```
18 Вызывает OutVariables.Add(LocalHostVariable)
19 Вызывает OutVariables.Add(LocalHostsVariable)
20 Вызывает OutVariables.Add(ProjectNameVariable)
21 Вызывает OutVariables.Add(ProjectPathVariable)
22 Возвращает true
```

<a id="sym-155331"></a>

## FGlobalsLaunchExtensionInstance::GetExtensionVariableValue

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.cpp, строка 25 · function

```
bool FGlobalsLaunchExtensionInstance::GetExtensionVariableValue(const FString & InVariable,FString & OutValue) const
```

AST · строки 25–77

```
27 Если (InVariable == LocalHostVariable || InVariable == LocalHostsVariable)
29   Объявляет — bool bSingle = (InVariable == LocalHostVariable);
31   Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
32   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(AdapterAddresses)
33   Если (AdapterAddresses.Num() > 0)
35     Объявляет — TArray<FString> LocalHosts;
36     Перебор — for (TSharedPtr<FInternetAddr>& LocalHostAddr : AdapterAddresses)
38       Если (LocalHostAddr.IsValid())
40         Объявляет — constexpr bool bAppendPort = false;
41         Объявляет — FString AddressString = LocalHostAddr->ToString(bAppendPort);
42         Если (bSingle)
44           Записывает в OutValue значение AddressString
45           Возвращает true
47         Иначе
49           Вызывает LocalHosts.Add(AddressString)
54     Если (LocalHosts.Num() > 0)
56       Записывает в OutValue значение FString::Join(LocalHosts, TEXT("+"))
57       Возвращает true
61   Записывает в OutValue значение TEXT("localhost")
62   Возвращает true
65 Иначе
65   Если (InVariable == ProjectNameVariable)
67     Записывает в OutValue значение GetProfile()->GetProjectName()
68     Возвращает true
70   Иначе
70     Если (InVariable == ProjectPathVariable)
72       Записывает в OutValue значение GetProfile()->GetProjectPath()
73       Возвращает true
76 Возвращает false
```

<a id="sym-155332"></a>

## FGlobalsLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.cpp, строка 81 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FGlobalsLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 81–84

```
83 Возвращает MakeShared<FGlobalsLaunchExtensionInstance>(InArgs)
```

<a id="sym-155333"></a>

## FGlobalsLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.cpp, строка 86 · function

```
const TCHAR * FGlobalsLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "Globals". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TEXT("Globals")
```

<a id="sym-155334"></a>

## FGlobalsLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.cpp, строка 91 · function

```
FText FGlobalsLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Globals". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("ExtensionName", "Globals")
```

<a id="sym-155335"></a>

## FGlobalsLaunchExtensionInstance::FGlobalsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 10 · function

```
FGlobalsLaunchExtensionInstance::FGlobalsLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 10–10

```
10 Инициализирует — : ProjectLauncher::FLaunchExtensionInstance(InArgs)
10 Пустое тело функции.
```

<a id="sym-155336"></a>

## FGlobalsLaunchExtensionInstance::~FGlobalsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 11 · prototype

```
FGlobalsLaunchExtensionInstance::~FGlobalsLaunchExtensionInstance()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-155337"></a>

## FGlobalsLaunchExtensionInstance::GetExtensionVariables

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 13 · prototype

```
bool FGlobalsLaunchExtensionInstance::GetExtensionVariables(TArray<FString> & OutVariables) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155330)

<a id="sym-155338"></a>

## FGlobalsLaunchExtensionInstance::GetExtensionVariableValue

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 14 · prototype

```
bool FGlobalsLaunchExtensionInstance::GetExtensionVariableValue(const FString & InVariable,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155331)

<a id="sym-155339"></a>

## FGlobalsLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 30 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FGlobalsLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155332)

<a id="sym-155340"></a>

## FGlobalsLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 31 · prototype

```
const TCHAR * FGlobalsLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155333)

<a id="sym-155341"></a>

## FGlobalsLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 32 · prototype

```
FText FGlobalsLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155334)

<a id="sym-155342"></a>

## FGlobalsLaunchExtension::IsAlwaysCreated

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Globals/GlobalsLaunchExtension.h, строка 33 · function

```
bool FGlobalsLaunchExtension::IsAlwaysCreated(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-155343"></a>

## FInsightsLaunchExtensionInstance::Create

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 16 · function

```
TSharedRef<ProjectLauncher::FCmdLineParametersExtension> FInsightsLaunchExtensionInstance::Create(const ProjectLauncher::FCmdLineParametersExtension::FArgs & InArgs)
```

AST · строки 16–19

```
18 Возвращает MakeShared<FInsightsCommandLineExtension>(InArgs)
```

<a id="sym-155344"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::FInsightsCommandLineExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 24 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::FInsightsCommandLineExtension(const ProjectLauncher::FCmdLineParametersExtension::FArgs & InArgs)
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-155345"></a>

## FInsightsLaunchExtensionInstance::GetCmdLineParameters

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 29 · function

```
void FInsightsLaunchExtensionInstance::GetCmdLineParameters(TArray<FString> & OutParameters) const
```

AST · строки 29–34

```
31 Вызывает OutParameters.Add(HostParam)
32 Вызывает OutParameters.Add(FileParam)
33 Вызывает OutParameters.Add(StatNamedEventsParam)
```

<a id="sym-155346"></a>

## FInsightsLaunchExtensionInstance::GetCmdLineParameterDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 36 · function

```
FText FInsightsLaunchExtensionInstance::GetCmdLineParameterDisplayName(const FString & InParameter) const
```

AST · строки 36–53

```
38 Если (InParameter == HostParam)
40   Возвращает LOCTEXT("TraceHostLabel", "Trace to a computer")
42 Иначе
42   Если (InParameter == FileParam)
44     Возвращает LOCTEXT("TraceFileLabel", "Trace to a file")
46   Иначе
46     Если (InParameter == StatNamedEventsParam)
48       Возвращает LOCTEXT("TraceNamedEventsParam", "Capture named events")
51 Возвращает ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameterDisplayName(InParameter)
```

<a id="sym-155347"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CacheTraceChannels

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 56 · function

```
void FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CacheTraceChannels()
```

Границы Ctags · строки 56–64

```
58 Вызывает TraceChannels.Reset()
60 Объявляет — FString TraceParamValue = ProjectLauncher::CmdLineUtils::GetParameterValue(GetCommandLine(), TraceParam);
61 Вызывает TraceParamValue.ParseIntoArray(TraceChannels, TEXT(",") )
63 Вызывает TraceChannels.Sort()
```

<a id="sym-155348"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::ToggleTraceChannel

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 66 · function

```
void FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::ToggleTraceChannel(const FString & InChannel)
```

Границы Ctags · строки 66–88

```
68 Если (TraceChannels.Contains(InChannel))
70   Вызывает TraceChannels.Remove(InChannel)
72 Иначе
74   Вызывает TraceChannels.Add(InChannel)
77 Объявляет — FString CommandLine = GetCommandLine();
78 Если (TraceChannels.IsEmpty())
80   Вызывает ProjectLauncher::CmdLineUtils::RemoveParameter(CommandLine, TraceParam)
82 Иначе
84   Объявляет — FString TraceParamValue = FString::Join( TraceChannels, TEXT(",") );
85   Вызывает ProjectLauncher::CmdLineUtils::UpdateParameterValue( CommandLine, TraceParam, TraceParamValue )
87 Вызывает SetCommandLine(CommandLine)
```

<a id="sym-155349"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::IsTraceChannelEnabled

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 90 · function

```
bool FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::IsTraceChannelEnabled(const FString InChannel) const
```

Возвращает результат TraceChannels.Contains с аргументами InChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–93

```
92 Возвращает TraceChannels.Contains(InChannel)
```

<a id="sym-155350"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 96 · function

```
void FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu(FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 96–170

```
98 Ветка препроцессора — #if UE_TRACE_ENABLED || UE_TRACE_MINIMAL_ENABLED
99   Объявляет — auto ChannelsMenuDelegate = [this]( FMenuBuilder& MenuBuilder ) { CacheTraceChannels(); // collect all trace channels // note that this will enumerate the channels that are available for the editor / UnrealFrontend, not the ones available to the game // UnrealFrontend does not have all channels available TArray<FString> AllTraceChannels; UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& ChannelInfo, void* User) { TArray<FString>& AllTraceChannels = *static_cast<TArray<FString>*>(User); if (!ChannelInfo.bIsReadOnly) { FString Channel = FString(ChannelInfo.Name).LeftChop(7); // Remove "Channel" suffix AllTraceChannels.Add(Channel); } return true; }, &AllTraceChannels ); AllTraceChannels.Sort(); auto SetNone = [this]() { FString CommandLine = GetCommandLine(); ProjectLauncher::CmdLineUtils::RemoveParameter(CommandLine, TraceParam); SetCommandLine(CommandLine); TraceChannels.Reset(); }; // add menu item to clear the selected channels MenuBuilder.AddMenuEntry( LOCTEXT("ClearTraceChannelsLabel", "None"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetNone), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() { return (TraceChannels.IsEmpty()); } ) ), NAME_None, EUserInterfaceActionType::ToggleButton); MenuBuilder.AddMenuSeparator(); // add submenu items for each channel for ( const FString& Channel : AllTraceChannels ) { MenuBuilder.AddMenuEntry( FText::FromString(Channel), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Channel]() { ToggleTraceChannel(Channel); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this, Channel]() { return IsTraceChannelEnabled(Channel); } ) ), NAME_None, EUserInterfaceActionType::ToggleButton); } };
161   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TraceChannelLabels", "Select Channels"), FText::GetEmpty(), FNewMenuDelegate::CreateLambda(ChannelsMenuDelegate), true, // bInOpenSubMenuOnClick FSlateIcon(), false // bInShouldCloseWindowAfterMenuSelection )
```

<a id="sym-155351"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 100 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102( FMenuBuilder& MenuBuilder )
```

Лямбда AST · строки 100–157

```
99 Захват лямбды — [this]
101 Вызывает CacheTraceChannels()
106 Объявляет — TArray<FString> AllTraceChannels;
107 Вызывает UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& ChannelInfo, void* User) { TArray<FString>& AllTraceChannels = *static_cast<TArray<FString>*>(User); if (!ChannelInfo.bIsReadOnly) { FString Channel = FString(ChannelInfo.Name).LeftChop(7); // Remove "Channel" suffix AllTraceChannels.Add(Channel); } return true; }, &AllTraceChannels )
117 Вызывает AllTraceChannels.Sort()
119 Объявляет — auto SetNone = [this]() { FString CommandLine = GetCommandLine(); ProjectLauncher::CmdLineUtils::RemoveParameter(CommandLine, TraceParam); SetCommandLine(CommandLine); TraceChannels.Reset(); };
129 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearTraceChannelsLabel", "None"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(SetNone), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() { return (TraceChannels.IsEmpty()); } ) ), NAME_None, EUserInterfaceActionType::ToggleButton)
140 Вызывает MenuBuilder.AddMenuSeparator()
143 Перебор — for ( const FString& Channel : AllTraceChannels )
145   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Channel), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Channel]() { ToggleTraceChannel(Channel); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this, Channel]() { return IsTraceChannelEnabled(Channel); } ) ), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-155352"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 108 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0202(const UE::Trace::FChannelInfo& ChannelInfo, void* User)
```

Лямбда AST · строки 108–116

```
107 Захват лямбды — []
109 Объявляет — TArray<FString>& AllTraceChannels = *static_cast<TArray<FString>*>(User);
110 Если (!ChannelInfo.bIsReadOnly)
112   Объявляет — FString Channel = FString(ChannelInfo.Name).LeftChop(7);
113   Вызывает AllTraceChannels.Add(Channel)
115 Возвращает true
```

<a id="sym-155353"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 120 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0302()
```

Лямбда AST · строки 120–126

```
119 Захват лямбды — [this]
121 Объявляет — FString CommandLine = GetCommandLine();
122 Вызывает ProjectLauncher::CmdLineUtils::RemoveParameter(CommandLine, TraceParam)
123 Вызывает SetCommandLine(CommandLine)
125 Вызывает TraceChannels.Reset()
```

<a id="sym-155354"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 136 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0402()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает (TraceChannels.IsEmpty())
```

<a id="sym-155355"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 150 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0502()
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this, Channel]
150 Вызывает ToggleTraceChannel(Channel)
```

<a id="sym-155356"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 152 · function

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu::__anon836793ba0102::__anon836793ba0602()
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this, Channel]
152 Возвращает IsTraceChannelEnabled(Channel)
```

<a id="sym-155357"></a>

## FInsightsLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 177 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FInsightsLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 177–180

```
179 Возвращает MakeShared<FInsightsLaunchExtensionInstance>(InArgs)
```

<a id="sym-155358"></a>

## FInsightsLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 182 · function

```
const TCHAR * FInsightsLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "Insights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает TEXT("Insights")
```

<a id="sym-155359"></a>

## FInsightsLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.cpp, строка 187 · function

```
FText FInsightsLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Unreal Insights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает LOCTEXT("ExtensionName", "Unreal Insights")
```

<a id="sym-155360"></a>

## FInsightsLaunchExtensionInstance::FInsightsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 12 · function

```
FInsightsLaunchExtensionInstance::FInsightsLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 12–12

```
12 Инициализирует — : FLaunchExtensionInstance(InArgs)
12 Пустое тело функции.
```

<a id="sym-155361"></a>

## FInsightsLaunchExtensionInstance::~FInsightsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 13 · prototype

```
FInsightsLaunchExtensionInstance::~FInsightsLaunchExtensionInstance()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-155362"></a>

## FInsightsLaunchExtensionInstance::AsCmdLineParametersFactory

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 15 · function

```
class:ProjectLauncher::ICmdLineParametersExtensionFactory * FInsightsLaunchExtensionInstance::AsCmdLineParametersFactory()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 15–15

```
15 Возвращает this
```

<a id="sym-155363"></a>

## FInsightsLaunchExtensionInstance::Create

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 18 · prototype

```
TSharedRef<ProjectLauncher::FCmdLineParametersExtension> FInsightsLaunchExtensionInstance::Create(const ProjectLauncher::FCmdLineParametersExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155343)

Комментарий исходника

```
... ICmdLineParametersExtensionFactory
```

<a id="sym-155364"></a>

## FInsightsLaunchExtensionInstance::GetCmdLineParameters

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 19 · prototype

```
void FInsightsLaunchExtensionInstance::GetCmdLineParameters(TArray<FString> & OutParameters) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155345)

<a id="sym-155365"></a>

## FInsightsLaunchExtensionInstance::GetCmdLineParameterDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 20 · prototype

```
FText FInsightsLaunchExtensionInstance::GetCmdLineParameterDisplayName(const FString & InParameter) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155346)

<a id="sym-155366"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::FInsightsCommandLineExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 26 · prototype

```
FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::FInsightsCommandLineExtension(const ProjectLauncher::FCmdLineParametersExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155344)

<a id="sym-155367"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 29 · prototype

```
void FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CustomizeParametersSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0156.md#sym-155350)

<a id="sym-155368"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CacheTraceChannels

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 31 · prototype

```
void FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::CacheTraceChannels()
```

[Разбор связанной реализации](symbols-0156.md#sym-155347)

<a id="sym-155369"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::ToggleTraceChannel

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 32 · prototype

```
void FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::ToggleTraceChannel(const FString & InChannel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155348)

<a id="sym-155370"></a>

## FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::IsTraceChannelEnabled

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 33 · prototype

```
bool FInsightsLaunchExtensionInstance::FInsightsCommandLineExtension::IsTraceChannelEnabled(const FString InChannel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155349)

<a id="sym-155371"></a>

## FInsightsLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 48 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FInsightsLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155357)

<a id="sym-155372"></a>

## FInsightsLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 49 · prototype

```
const TCHAR * FInsightsLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155358)

<a id="sym-155373"></a>

## FInsightsLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 50 · prototype

```
FText FInsightsLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155359)

<a id="sym-155374"></a>

## FInsightsLaunchExtension::IsAlwaysCreated

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Insights/InsightsLaunchExtension.h, строка 51 · function

```
bool FInsightsLaunchExtension::IsAlwaysCreated(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-155375"></a>

## FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 9 · function

```
void FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu(FMenuBuilder & MenuBuilder,ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel)
```

AST · строки 9–33

```
11 Объявляет — auto CreateSubMenu = [this, InModel]( FMenuBuilder& MenuBuilder ) { for (const ILauncherProfileWizardPtr& ProfileWizard : InModel->GetProfileManager()->GetProfileWizards()) { auto RunWizard = [this, InModel, ProfileWizard]() { ProfileWizard->HandleCreateLauncherProfile( InModel->GetProfileManager() ); }; MenuBuilder.AddMenuEntry( ProfileWizard->GetName(), ProfileWizard->GetDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(RunWizard) ), NAME_None); } };
29 Если (InModel->GetProfileManager()->GetProfileWizards().Num() > 0)
31   Вызывает MenuBuilder.AddSubMenu( GetDisplayName(), FText::GetEmpty(), FNewMenuDelegate::CreateLambda(CreateSubMenu))
```

<a id="sym-155376"></a>

## FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu::__anone52a62ac0102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 12 · function

```
FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu::__anone52a62ac0102( FMenuBuilder& MenuBuilder )
```

Лямбда AST · строки 12–27

```
11 Захват лямбды — [this, InModel]
13 Перебор — for (const ILauncherProfileWizardPtr& ProfileWizard : InModel->GetProfileManager()->GetProfileWizards())
15   Объявляет — auto RunWizard = [this, InModel, ProfileWizard]() { ProfileWizard->HandleCreateLauncherProfile( InModel->GetProfileManager() ); };
20   Вызывает MenuBuilder.AddMenuEntry( ProfileWizard->GetName(), ProfileWizard->GetDescription(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(RunWizard) ), NAME_None)
```

<a id="sym-155377"></a>

## FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu::__anone52a62ac0102::__anone52a62ac0202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 16 · function

```
FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu::__anone52a62ac0102::__anone52a62ac0202()
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — [this, InModel, ProfileWizard]
17 Вызывает ProfileWizard->HandleCreateLauncherProfile( InModel->GetProfileManager() )
```

<a id="sym-155378"></a>

## FProfileWizardLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 37 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FProfileWizardLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–41

```
40 Возвращает nullptr
```

<a id="sym-155379"></a>

## FProfileWizardLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 44 · function

```
const TCHAR * FProfileWizardLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "ProfileWizard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает TEXT("ProfileWizard")
```

<a id="sym-155380"></a>

## FProfileWizardLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 50 · function

```
FText FProfileWizardLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "New Profile Wizard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("ExtensionName", "New Profile Wizard")
```

<a id="sym-155381"></a>

## FProfileWizardLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.cpp, строка 56 · function

```
void FProfileWizardLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

Выполняет присваивание MenuEntry из FExtensionsMenuEntry::Deprecated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в MenuEntry значение FExtensionsMenuEntry::Deprecated
```

<a id="sym-155382"></a>

## FProfileWizardLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.h, строка 10 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FProfileWizardLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155378)

<a id="sym-155383"></a>

## FProfileWizardLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.h, строка 11 · prototype

```
const TCHAR * FProfileWizardLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155379)

<a id="sym-155384"></a>

## FProfileWizardLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.h, строка 12 · prototype

```
FText FProfileWizardLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155380)

<a id="sym-155385"></a>

## FProfileWizardLaunchExtension::IsAlwaysCreated

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.h, строка 13 · function

```
bool FProfileWizardLaunchExtension::IsAlwaysCreated(ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-155386"></a>

## FProfileWizardLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.h, строка 14 · prototype

```
void FProfileWizardLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155381)

<a id="sym-155387"></a>

## FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/ProfileWizard/ProfileWizardLaunchExtension.h, строка 15 · prototype

```
void FProfileWizardLaunchExtension::MakeCustomExtensionSubmenu(FMenuBuilder & MenuBuilder,ILauncherProfileRef InProfile,TSharedRef<ProjectLauncher::FModel> InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155375)

<a id="sym-155388"></a>

## FBackendRetriever::FBackendRetriever

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 16 · function

```
FBackendRetriever::FBackendRetriever()
```

AST · строки 16–19

```
18 Вызывает GConfig->GetString(TEXT("ProjectLauncher"), TEXT("BackendQueryUrl"), BackendQueryUrl, GEngineIni)
```

<a id="sym-155389"></a>

## FBackendRetriever::GetBackendsAsync

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 21 · function

```
void FBackendRetriever::GetBackendsAsync(FOnBackendRetrievalComplete && InOnComplete)
```

AST · строки 21–75

```
23 Если (BackendQueryUrl.IsEmpty())
25   Завершает вызов без значения
28 Если (bIsGettingBackends)
30   Если (InOnComplete)
32     Вызывает InOnComplete()
34   Завершает вызов без значения
37 Записывает в bIsGettingBackends значение true
38 Записывает в OnComplete значение MoveTemp(InOnComplete)
39 Записывает в ErrorMessage значение FString()
40 Вызывает BuildToBackendsMap.Reset()
44 Объявляет — FString Stream = FEngineVersion::Current().GetBranch();
45 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
46 Вызывает HttpRequest->SetVerb(TEXT("POST"))
47 Вызывает HttpRequest->SetURL(BackendQueryUrl)
48 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
49 Вызывает HttpRequest->SetContentAsString(FString::Printf(TEXT("{\"stream\":\"%s\"}"), *Stream))
50 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [this](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful) { if (bWasSuccessful && Response->GetResponseCode() == 200) { ParseBackendFromOutput(Response->GetContentAsString()); } else if (Response) { ErrorMessage = FString::Printf(TEXT("Failed to query backend. error code %d: %s"), Response->GetResponseCode(), *Response->GetContentAsString()); } else { ErrorMessage = TEXT("Failed to query backend. no response from server"); } Completed(); } )
70 Если (!HttpRequest->ProcessRequest())
72   Записывает в ErrorMessage значение FString::Printf(TEXT("Failed to start backend query for stream %s"), *Stream)
73   Вызывает Completed()
```

<a id="sym-155390"></a>

## FBackendRetriever::GetBackendsAsync::__anonac2ff6270102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 52 · function

```
FBackendRetriever::GetBackendsAsync::__anonac2ff6270102(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 52–66

```
51 Захват лямбды — [this]
53 Если (bWasSuccessful && Response->GetResponseCode() == 200)
55   Вызывает ParseBackendFromOutput(Response->GetContentAsString())
57 Иначе
57   Если (Response)
59     Записывает в ErrorMessage значение FString::Printf(TEXT("Failed to query backend. error code %d: %s"), Response->GetResponseCode(), *Response->GetContentAsString())
61   Иначе
63     Записывает в ErrorMessage значение TEXT("Failed to query backend. no response from server")
65 Вызывает Completed()
```

<a id="sym-155391"></a>

## FBackendRetriever::ParseBackendFromOutput

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 79 · function

```
void FBackendRetriever::ParseBackendFromOutput(const FString & QueryResult)
```

AST · строки 79–126

```
81 Объявляет — TSharedPtr<FJsonObject> ResponseJson;
82 Если (FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(QueryResult), ResponseJson) && ResponseJson.IsValid())
84   Объявляет — const TArray<TSharedPtr<FJsonValue>>* AttributesJsonArray;
85   Если (ResponseJson->TryGetArrayField(TEXT("list"), AttributesJsonArray))
87     Цикл — for (int32 NameIdx = 0; NameIdx < AttributesJsonArray->Num(); ++NameIdx)
89       Объявляет — TSharedPtr<FJsonValue> BuildInfoJson = (*AttributesJsonArray)[NameIdx];
91       Объявляет — const TSharedPtr<FJsonObject>* BuildInfoObj;
92       Если (BuildInfoJson->TryGetObject(BuildInfoObj))
94         Объявляет — FString EpicApp, BuildInfo;
95         Если ((*BuildInfoObj)->TryGetStringField(TEXT("epic_app"), EpicApp) && (*BuildInfoObj)->TryGetStringField(TEXT("build_info"), BuildInfo))
99           Объявляет — FString ClKey = TEXT("CL-");
100           Объявляет — int32 ClIndex = BuildInfo.Find(ClKey);
101           Если (ClIndex != INDEX_NONE)
104             Объявляет — FString ChangelistStr = BuildInfo.Mid(ClIndex + ClKey.Len());
105             Объявляет — int32 DashIndex = ChangelistStr.Find(TEXT("-"));
106             Если (DashIndex != INDEX_NONE)
108               Записывает в ChangelistStr значение ChangelistStr.Left(DashIndex)
111             Объявляет — int32 Changelist = FCString::Atoi(*ChangelistStr);
112             Вызывает BuildToBackendsMap.FindOrAdd(Changelist).Add(EpicApp.ToLower())
121 Перебор — for (auto& Pair : BuildToBackendsMap)
123   Объявляет — TArray<FString>& Backends = Pair.Value;
124   Вызывает Backends.Sort()
```

<a id="sym-155392"></a>

## FBackendRetriever::Completed

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 130 · function

```
void FBackendRetriever::Completed()
```

AST · строки 130–138

```
132 Записывает в bIsGettingBackends значение false
133 Если (OnComplete)
135   Вызывает OnComplete()
136   Записывает в OnComplete значение nullptr
```

<a id="sym-155393"></a>

## FBackendRetriever::IsGettingBackends

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 142 · function

```
bool FBackendRetriever::IsGettingBackends() const
```

AST · строки 142–145

```
144 Возвращает bIsGettingBackends
```

<a id="sym-155394"></a>

## FBackendRetriever::IsConfigured

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 149 · function

```
bool FBackendRetriever::IsConfigured() const
```

AST · строки 149–152

```
151 Возвращает !BackendQueryUrl.IsEmpty()
```

<a id="sym-155395"></a>

## FBackendRetriever::GetBuildToBackendsMap

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 154 · function

```
const TMap<int32,TArray<FString>> & FBackendRetriever::GetBuildToBackendsMap() const
```

Границы Ctags · строки 154–157

```
156 Возвращает BuildToBackendsMap
```

<a id="sym-155396"></a>

## FBackendRetriever::GetErrorMessage

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/BackendRetriever.cpp, строка 161 · function

```
const FString & FBackendRetriever::GetErrorMessage() const
```

Границы Ctags · строки 161–164

```
163 Возвращает ErrorMessage
```

<a id="sym-155397"></a>

## FUGSBuildInfoRetriever::FUGSBuildInfoRetriever

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 15 · function

```
FUGSBuildInfoRetriever::FUGSBuildInfoRetriever()
```

AST · строки 15–18

```
17 Вызывает GConfig->GetString(TEXT("ProjectLauncher"), TEXT("HordeMetadataUrl"), HordeMetadataUrl, GEngineIni)
```

<a id="sym-155398"></a>

## FUGSBuildInfoRetriever::GetUGSBuildInfoAsync

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 20 · function

```
void FUGSBuildInfoRetriever::GetUGSBuildInfoAsync(const FString & InProjectName,const TArrayView<int32> & InChangelists,FOnUGSBuildInfoRetrievalComplete && InOnComplete)
```

AST · строки 20–96

```
22 Если (HordeMetadataUrl.IsEmpty())
24   Завершает вызов без значения
27 Если (bIsGettingUGSBuildInfo)
29   Если (InOnComplete)
31     Вызывает InOnComplete()
33   Завершает вызов без значения
36 Записывает в bIsGettingUGSBuildInfo значение true
37 Записывает в OnComplete значение MoveTemp(InOnComplete)
38 Записывает в ErrorMessage значение FString()
39 Вызывает BuildToUGSBuildInfoMap.Reset()
42 Если (InProjectName.IsEmpty())
44   Записывает в ErrorMessage значение FString::Printf(TEXT("Failed to query badges. No project specified"))
45   Вызывает Completed()
46   Завершает вызов без значения
51 Объявляет — const int MaxUrlLength = 2000;
52 Объявляет — FString Stream = FEngineVersion::Current().GetBranch();
53 Объявляет — FString URL = HordeMetadataUrl;
55 Обновляет URL операцией += с TEXT("?stream=") + FPlatformHttp::UrlEncode(Stream.ToLower())
56 Обновляет URL операцией += с TEXT("&project=") + FPlatformHttp::UrlEncode(InProjectName.ToLower())
57 Перебор — for (int32 Changelist : InChangelists)
59   Обновляет URL операцией += с FString::Printf( TEXT("&change=%d"), Changelist)
61   Если (URL.Len() > MaxUrlLength)
63     Выходит из ближайшего цикла или switch — break;
68 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
69 Вызывает HttpRequest->SetVerb(TEXT("GET"))
70 Вызывает HttpRequest->SetURL(URL)
71 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [this, ProjectName = InProjectName](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful) { if (bWasSuccessful && Response->GetResponseCode() == 200) { ParseUGSBuildInfoFromQuery(Response->GetContentAsString(), ProjectName); } else if (Response) { ErrorMessage = FString::Printf(TEXT("Failed to query badges. error code %d: %s"), Response->GetResponseCode(), *Response->GetContentAsString()); } else { ErrorMessage = TEXT("Failed to query badges. no response from server"); } Completed(); } )
91 Если (!HttpRequest->ProcessRequest())
93   Записывает в ErrorMessage значение FString::Printf(TEXT("Failed to start backend query for stream %s"), *Stream)
94   Вызывает Completed()
```

<a id="sym-155399"></a>

## FUGSBuildInfoRetriever::GetUGSBuildInfoAsync::__anon8802ff0a0102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 73 · function

```
FUGSBuildInfoRetriever::GetUGSBuildInfoAsync::__anon8802ff0a0102(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 73–87

```
72 Захват лямбды — [this, ProjectName = InProjectName]
74 Если (bWasSuccessful && Response->GetResponseCode() == 200)
76   Вызывает ParseUGSBuildInfoFromQuery(Response->GetContentAsString(), ProjectName)
78 Иначе
78   Если (Response)
80     Записывает в ErrorMessage значение FString::Printf(TEXT("Failed to query badges. error code %d: %s"), Response->GetResponseCode(), *Response->GetContentAsString())
82   Иначе
84     Записывает в ErrorMessage значение TEXT("Failed to query badges. no response from server")
86 Вызывает Completed()
```

<a id="sym-155400"></a>

## FUGSBuildInfoRetriever::ParseUGSBuildInfoFromQuery

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 100 · function

```
void FUGSBuildInfoRetriever::ParseUGSBuildInfoFromQuery(const FString & Text,const FString & ProjectName)
```

AST · строки 100–185

```
103 Объявляет — TSharedPtr<FJsonObject> ResponseJson;
104 Если (FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Text), ResponseJson) && ResponseJson.IsValid())
106   Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonItems;
107   Если (ResponseJson->TryGetArrayField(TEXT("items"), JsonItems))
109     Перебор — for (const TSharedPtr<FJsonValue>& JsonItem : (*JsonItems))
111       Объявляет — int32 Changelist;
112       Объявляет — FString Project;
113       Объявляет — const TSharedPtr<FJsonObject>* JsonItemObj;
114       Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonBadges;
116       Если ( (JsonItem->TryGetObject(JsonItemObj) && (*JsonItemObj)->TryGetNumberField(TEXT("change"), Changelist) && (*JsonItemObj)->TryGetStringField(TEXT("project"), Project) && (*JsonItemObj)->TryGetArrayField(TEXT("badges"), JsonBadges)))
121         Если (!Project.Equals(ProjectName, ESearchCase::IgnoreCase))
123           Переходит к следующей итерации — continue;
126         Объявляет — TSharedPtr<FUGSBuildInfo> BuildInfo;
127         Если (BuildToUGSBuildInfoMap.Contains(Changelist))
129           Записывает в BuildInfo значение BuildToUGSBuildInfoMap[Changelist]
131         Иначе
133           Записывает в BuildInfo значение BuildToUGSBuildInfoMap.Add(Changelist, MakeShared<FUGSBuildInfo>())
137         Перебор — for (const TSharedPtr<FJsonValue>& JsonBadge : (*JsonBadges))
139           Объявляет — const TSharedPtr<FJsonObject>* JsonBadgeObj;
140           Объявляет — FString BadgeName;
141           Объявляет — FString BadgeURL;
142           Объявляет — FString BadgeState;
143           Если (JsonBadge->TryGetObject(JsonBadgeObj) && (*JsonBadgeObj)->TryGetStringField(TEXT("name"), BadgeName) && (*JsonBadgeObj)->TryGetStringField(TEXT("url"), BadgeURL) && (*JsonBadgeObj)->TryGetStringField(TEXT("state"), BadgeState))
148             Объявляет — FUGSBadge& Badge = BuildInfo->Badges.AddDefaulted_GetRef();
149             Записывает в Badge.Name значение BadgeName
150             Записывает в Badge.URL значение BadgeURL
151             Записывает в Badge.State значение ParseUGSBadgeState(BadgeState)
155         Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonUsers;
156         Если ((*JsonItemObj)->TryGetArrayField(TEXT("users"), JsonUsers))
158           Обновляет BuildInfo->NumUsers операцией += с JsonUsers->Num()
159           Перебор — for (const TSharedPtr<FJsonValue>& JsonUser : (*JsonUsers))
161             Объявляет — FString UserVote;
162             Объявляет — const TSharedPtr<FJsonObject>* JsonUserObj;
163             Если (JsonUser->TryGetObject(JsonUserObj) && (*JsonUserObj)->TryGetStringField(TEXT("vote"), UserVote))
166               Если (UserVote.Equals(TEXT("CompileSuccess"), ESearchCase::IgnoreCase))
168                 Операция — BuildInfo->NumSuccess++
170               Иначе
170                 Если (UserVote.Equals(TEXT("CompileFailure"), ESearchCase::IgnoreCase))
172                   Операция — BuildInfo->NumFailed++
174                 Иначе
176                   Обновляет ErrorMessage операцией += с FString::Printf(TEXT("Unknown UGS badge vote type: %s\n"), *UserVote)
```

<a id="sym-155401"></a>

## FUGSBuildInfoRetriever::ParseUGSBadgeState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 189 · function

```
FUGSBuildInfoRetriever::FUGSBadge::EState FUGSBuildInfoRetriever::ParseUGSBadgeState(const FString & State)
```

AST · строки 189–214

```
191 Объявляет — static const struct { FUGSBadge::EState State; const TCHAR* Text; } States[] = { { FUGSBadge::EState::Starting, TEXT("Starting") }, { FUGSBadge::EState::Failure, TEXT("Failure") }, { FUGSBadge::EState::Warning, TEXT("Warning") }, { FUGSBadge::EState::Success, TEXT("Success") }, { FUGSBadge::EState::Skipped, TEXT("Skipped") }, };
205 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(States); Index++)
207   Если (State.Equals(States[Index].Text, ESearchCase::IgnoreCase))
209     Возвращает States[Index].State
213 Возвращает FUGSBadge::EState::Unknown
```

<a id="sym-155402"></a>

## FUGSBuildInfoRetriever::Completed

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 218 · function

```
void FUGSBuildInfoRetriever::Completed()
```

AST · строки 218–226

```
220 Записывает в bIsGettingUGSBuildInfo значение false
221 Если (OnComplete)
223   Вызывает OnComplete()
224   Записывает в OnComplete значение nullptr
```

<a id="sym-155403"></a>

## FUGSBuildInfoRetriever::IsGettingUGSBuildInfo

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 230 · function

```
bool FUGSBuildInfoRetriever::IsGettingUGSBuildInfo() const
```

AST · строки 230–233

```
232 Возвращает bIsGettingUGSBuildInfo
```

<a id="sym-155404"></a>

## FUGSBuildInfoRetriever::IsConfigured

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 237 · function

```
bool FUGSBuildInfoRetriever::IsConfigured() const
```

AST · строки 237–240

```
239 Возвращает !HordeMetadataUrl.IsEmpty()
```

<a id="sym-155405"></a>

## FUGSBuildInfoRetriever::GetBuildToUGSBuildInfoMap

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 242 · function

```
const TMap<int32,TSharedRef<FUGSBuildInfoRetriever::FUGSBuildInfo>> & FUGSBuildInfoRetriever::GetBuildToUGSBuildInfoMap()
```

Границы Ctags · строки 242–245

```
244 Возвращает BuildToUGSBuildInfoMap
```

<a id="sym-155406"></a>

## FUGSBuildInfoRetriever::GetErrorMessage

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/Shared/UGSBuildInfoRetriever.cpp, строка 249 · function

```
const FString & FUGSBuildInfoRetriever::GetErrorMessage() const
```

Границы Ctags · строки 249–252

```
251 Возвращает ErrorMessage
```

<a id="sym-155407"></a>

## FUGSSyncLaunchExtensionInstance::FUGSSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 21 · function

```
FUGSSyncLaunchExtensionInstance::FUGSSyncLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 21–24

```
22 Инициализирует — : ProjectLauncher::FCustomUATCommandLaunchExtensionInstance(InArgs)
23 Пустое тело функции.
```

<a id="sym-155408"></a>

## FUGSSyncLaunchExtensionInstance::~FUGSSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 26 · function

```
FUGSSyncLaunchExtensionInstance::~FUGSSyncLaunchExtensionInstance()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-155409"></a>

## FUGSSyncLaunchExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 30 · function

```
void FUGSSyncLaunchExtensionInstance::InternalInitialize()
```

AST · строки 30–35

```
32 Вызывает FLaunchExtensionInstance::InternalInitialize()
34 Вызывает RefreshLatestSyncedState()
```

<a id="sym-155410"></a>

## FUGSSyncLaunchExtensionInstance::GetUATCommandInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 37 · function

```
const FString FUGSSyncLaunchExtensionInstance::GetUATCommandInternalName() const
```

Возвращает результат TEXT с аргументами "UgsSyncExtension.UGSSync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("UgsSyncExtension.UGSSync")
```

<a id="sym-155411"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 42 · function

```
void FUGSSyncLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 42–102

```
44 Вызывает FLaunchExtensionInstance::CustomizeTree(ProfileTreeData)
46 Объявляет — auto CurrentlySynced = [this]() { FText Value; FNumberFormattingOptions Options; Options.SetUseGrouping(false); Value = FText::AsNumber(SyncedChangelist, &Options); return Value; };
55 Объявляет — auto IsEnabled = []() { return !GIsEditor; };
60 Вызывает AddDefaultHeading(ProfileTreeData) .AddWidget(LOCTEXT("SyncedChangelist", "Synced changelist"), { .IsVisible = [this] { return true; }, .IsEnabled = IsEnabled, }, SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(9, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda(CurrentlySynced) ] ) .AddWidget(LOCTEXT("SyncTo", "Sync to"), SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(1, 1) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .OnTextCommitted(this, &FUGSSyncLaunchExtensionInstance::OnSelectedChangelistCommitted) .HintText_Lambda(CurrentlySynced) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::Format(LOCTEXT("ChangelistDelta", "\u2206 = {0}"), {SelectedChangelist != 0 ? SyncedChangelist - SelectedChangelist : 0 }); }) ] ) .AddBoolean(LOCTEXT("DryRun", "Dry run"), { .GetValue = [this]() { return IsDryRunEnabled(); }, .SetValue = [this](bool Val) { SetDryRunEnabled(Val); } } )
```

<a id="sym-155412"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 47 · function

```
FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00102()
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [this]
48 Объявляет — FText Value;
49 Объявляет — FNumberFormattingOptions Options;
50 Вызывает Options.SetUseGrouping(false)
51 Записывает в Value значение FText::AsNumber(SyncedChangelist, &Options)
52 Возвращает Value
```

<a id="sym-155413"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 56 · function

```
FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00202()
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает !GIsEditor
```

<a id="sym-155414"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 63 · function

```
FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00302
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Возвращает true
```

<a id="sym-155415"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 93 · function

```
FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00402()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Возвращает FText::Format(LOCTEXT("ChangelistDelta", "\u2206 = {0}"), {SelectedChangelist != 0 ? SyncedChangelist - SelectedChangelist : 0 })
```

<a id="sym-155416"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 98 · function

```
FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00502()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает IsDryRunEnabled()
```

<a id="sym-155417"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00602

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 99 · function

```
FUGSSyncLaunchExtensionInstance::CustomizeTree::__anone0807ec00602(bool Val)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Вызывает SetDryRunEnabled(Val)
```

<a id="sym-155418"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 104 · function

```
void FUGSSyncLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

AST · строки 104–122

```
106 Объявляет — FString CommandLine;
107 Обновляет CommandLine операцией += с TEXT(" -SyncUGS")
109 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -project=\"%s\" "), *GetProfile()->GetProjectPath())
110 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -CL=\"%d\" "), SelectedChangelist != 0 ? SelectedChangelist : SyncedChangelist)
112 Объявляет — FString Branch = FEngineVersion::Current().GetBranch();
113 Записывает в Branch значение Branch.Replace(TEXT("//"), TEXT("")).Replace(TEXT("/"), TEXT("-")).ToLower()
114 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -Stream=%s"), *Branch)
116 Если (bDryRun)
118   Обновляет CommandLine операцией += с TEXT(" -DryRun")
121 Обновляет InOutCommandLine операцией += с CommandLine
```

<a id="sym-155419"></a>

## FUGSSyncLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 124 · function

```
void FUGSSyncLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef InUATCommand)
```

AST · строки 124–127

```
126 Вызывает InUATCommand->SetUATCommand(TEXT("BuildAcquire"))
```

<a id="sym-155420"></a>

## FUGSSyncLaunchExtensionInstance::OnSelectedChangelistCommitted

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 129 · function

```
void FUGSSyncLaunchExtensionInstance::OnSelectedChangelistCommitted(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 129–139

```
131 Если (!InText.IsNumeric())
133   Записывает в SelectedChangelist значение 0
135 Иначе
137   Записывает в SelectedChangelist значение FCString::Atoi(*InText.ToString())
```

<a id="sym-155421"></a>

## FUGSSyncLaunchExtensionInstance::RefreshLatestSyncedState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 141 · function

```
void FUGSSyncLaunchExtensionInstance::RefreshLatestSyncedState()
```

AST · строки 141–167

```
143 Объявляет — FString StateJsonPath = FPaths::Combine(FPaths::RootDir(), ".ugs/state.json");
145 Объявляет — FString StateJsonContents;
146 Если (!FFileHelper::LoadFileToString(StateJsonContents, *StateJsonPath))
148   Завершает вызов без значения
151 Объявляет — const TSharedRef< TJsonReader<> >& Reader = TJsonReaderFactory<>::Create(StateJsonContents);
152 Объявляет — TSharedPtr<FJsonObject> StateObject;
153 Если (!FJsonSerializer::Deserialize(Reader, StateObject) && !StateObject.IsValid())
155   Завершает вызов без значения
158 Объявляет — int32 NewlySyncedChangelist = SyncedChangelist;
159 Если (StateObject->TryGetNumberField(TEXTVIEW("LastSyncChangeNumber"), NewlySyncedChangelist))
161   Если (NewlySyncedChangelist >= 0 && NewlySyncedChangelist != SyncedChangelist)
163     Записывает в SyncedChangelist значение NewlySyncedChangelist
164     Вызывает GetProfile()->GetCustomStringProperties().Add(TEXT("SyncedChangelist"), ::LexToString(SyncedChangelist))
```

<a id="sym-155422"></a>

## FUGSSyncLaunchExtension::FUGSSyncLaunchExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 169 · function

```
FUGSSyncLaunchExtension::FUGSSyncLaunchExtension()
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-155423"></a>

## FUGSSyncLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 173 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FUGSSyncLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 173–176

```
175 Возвращает MakeShared<FUGSSyncLaunchExtensionInstance>(InArgs)
```

<a id="sym-155424"></a>

## FUGSSyncLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 178 · function

```
const TCHAR * FUGSSyncLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "UGSSync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает TEXT("UGSSync")
```

<a id="sym-155425"></a>

## FUGSSyncLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UgsSync/UgsSyncLaunchExtension.cpp, строка 183 · function

```
FText FUGSSyncLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "UGS Sync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает LOCTEXT("ExtensionName", "UGS Sync")
```

<a id="sym-155426"></a>

## FUserUATArgsLaunchExtensionInstance::FUserUATArgsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 10 · function

```
FUserUATArgsLaunchExtensionInstance::FUserUATArgsLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 10–14

```
11 Инициализирует — : ProjectLauncher::FBuildCookRunCommandExtensionInstance(InArgs) , Owner(StaticCastSharedRef<FUserUATArgsLaunchExtension>(InArgs.Extension))
13 Пустое тело функции.
```

<a id="sym-155427"></a>

## FUserUATArgsLaunchExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 16 · function

```
TSharedRef<ProjectLauncher::FBuildCookRunExtension> FUserUATArgsLaunchExtensionInstance::CreateBuildCookRunExtension(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

AST · строки 16–19

```
18 Возвращает MakeShared<FBuildCookRunInstance>(InArgs)
```

<a id="sym-155428"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 24 · function

```
FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance(const FArgs & InArgs)
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-155429"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 30 · function

```
void FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeNode & ProfileTreeNode)
```

Границы Ctags · строки 30–42

```
32 Вызывает AddDefaultHeading(ProfileTreeNode) .AddCommandLineString( LOCTEXT("ExtraParamsLabel", "Additional UAT Parameters"), { .GetValue = [this]() { return GetConfigString(EConfig::PerProfile, TEXT("ExtraUATParams")); }, .SetValue = [this](FString Value) { SetConfigString(EConfig::PerProfile, TEXT("ExtraUATParams"), Value); }, .GetDefaultValue = [this]() { return FString(); }, }, ProjectLauncher::CmdLineType::UAT )
41 Операция — ;
```

<a id="sym-155430"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon634f9cd40102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 35 · function

```
FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon634f9cd40102()
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [this]
35 Возвращает GetConfigString(EConfig::PerProfile, TEXT("ExtraUATParams"))
```

<a id="sym-155431"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon634f9cd40202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 36 · function

```
FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon634f9cd40202(FString Value)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Вызывает SetConfigString(EConfig::PerProfile, TEXT("ExtraUATParams"), Value)
```

<a id="sym-155432"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon634f9cd40302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 37 · function

```
FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree::__anon634f9cd40302()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Возвращает FString()
```

<a id="sym-155433"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 44 · function

```
void FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

Границы Ctags · строки 44–52

```
46 Объявляет — FString ExtraUATParams = GetConfigString(EConfig::PerProfile, TEXT("ExtraUATParams")).TrimStartAndEnd();
47 Если (!ExtraUATParams.IsEmpty())
49   Обновляет InOutCommandLine операцией += с TEXT(" ")
50   Обновляет InOutCommandLine операцией += с ExtraUATParams
```

<a id="sym-155434"></a>

## FUserUATArgsLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 61 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FUserUATArgsLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 61–64

```
63 Возвращает MakeShared<FUserUATArgsLaunchExtensionInstance>(InArgs)
```

<a id="sym-155435"></a>

## FUserUATArgsLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 66 · function

```
const TCHAR * FUserUATArgsLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "UserUATArgs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает TEXT("UserUATArgs")
```

<a id="sym-155436"></a>

## FUserUATArgsLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.cpp, строка 71 · function

```
FText FUserUATArgsLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Custom UAT Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("ExtensionName", "Custom UAT Parameters")
```

<a id="sym-155437"></a>

## FUserUATArgsLaunchExtensionInstance::FUserUATArgsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 11 · prototype

```
FUserUATArgsLaunchExtensionInstance::FUserUATArgsLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155426)

<a id="sym-155438"></a>

## FUserUATArgsLaunchExtensionInstance::~FUserUATArgsLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 12 · prototype

```
FUserUATArgsLaunchExtensionInstance::~FUserUATArgsLaunchExtensionInstance()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-155439"></a>

## FUserUATArgsLaunchExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 14 · prototype

```
TSharedRef<ProjectLauncher::FBuildCookRunExtension> FUserUATArgsLaunchExtensionInstance::CreateBuildCookRunExtension(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155427)

<a id="sym-155440"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 22 · prototype

```
FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::FBuildCookRunInstance(const ProjectLauncher::FBuildCookRunExtension::FArgs & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-155441"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 23 · prototype

```
void FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeNode & ProfileTreeNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155429)

<a id="sym-155442"></a>

## FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 24 · prototype

```
void FUserUATArgsLaunchExtensionInstance::FBuildCookRunInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155433)

<a id="sym-155443"></a>

## FUserUATArgsLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 33 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FUserUATArgsLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155434)

<a id="sym-155444"></a>

## FUserUATArgsLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 34 · prototype

```
const TCHAR * FUserUATArgsLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155435)

<a id="sym-155445"></a>

## FUserUATArgsLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATArgs/UserUATArgsLaunchExtension.h, строка 35 · prototype

```
FText FUserUATArgsLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155436)

<a id="sym-155446"></a>

## FUserUATCommandLaunchExtensionInstance::FUserUATCommandLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 9 · function

```
FUserUATCommandLaunchExtensionInstance::FUserUATCommandLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 9–12

```
10 Инициализирует — : ProjectLauncher::FCustomUATCommandLaunchExtensionInstance(InArgs)
11 Пустое тело функции.
```

<a id="sym-155447"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 15 · function

```
void FUserUATCommandLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 15–36

```
17 Вызывает FLaunchExtensionInstance::CustomizeTree(ProfileTreeData)
19 Вызывает AddDefaultHeading(ProfileTreeData) .AddString(LOCTEXT("UATCommandLabel", "UAT Command"), { .GetValue = [this]() { return GetUATCommand()->GetUATCommand(); }, .SetValue = [this](FString Value) { GetUATCommand()->SetUATCommand(*Value); GetProfile()->RefreshCustomWarningsAndErrors(GetUATCommand()); }, .Validation = ProjectLauncher::FValidation({TEXT("Validation_UserUATCmd_NoCommand")}), } ) .AddCommandLineString(LOCTEXT("ExtraParamsLabel", "UAT Parameters"), { .GetValue = [this]() { return GetConfigString(EConfig::PerProfile, TEXT("UATParams")); }, .SetValue = [this](FString Value) { SetConfigString(EConfig::PerProfile, TEXT("UATParams"), Value); }, .GetDefaultValue = [this]() { return FString(); }, }, ProjectLauncher::CmdLineType::UAT )
35 Операция — ;
```

<a id="sym-155448"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980102

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 22 · function

```
FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980102()
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [this]
22 Возвращает GetUATCommand()->GetUATCommand()
```

<a id="sym-155449"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980202

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 23 · function

```
FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980202(FString Value)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [this]
23 Вызывает GetUATCommand()->SetUATCommand(*Value)
23 Вызывает GetProfile()->RefreshCustomWarningsAndErrors(GetUATCommand())
```

<a id="sym-155450"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980302

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 29 · function

```
FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980302()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [this]
29 Возвращает GetConfigString(EConfig::PerProfile, TEXT("UATParams"))
```

<a id="sym-155451"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980402

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 30 · function

```
FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980402(FString Value)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [this]
30 Вызывает SetConfigString(EConfig::PerProfile, TEXT("UATParams"), Value)
```

<a id="sym-155452"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980502

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 31 · function

```
FUserUATCommandLaunchExtensionInstance::CustomizeTree::__anon9a834d980502()
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Возвращает FString()
```

<a id="sym-155453"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 38 · function

```
void FUserUATCommandLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

AST · строки 38–46

```
40 Объявляет — FString ExtraUATParams = GetConfigString(EConfig::PerProfile, TEXT("UATParams")).TrimStartAndEnd();
41 Если (!ExtraUATParams.IsEmpty())
43   Обновляет InOutCommandLine операцией += с TEXT(" ")
44   Обновляет InOutCommandLine операцией += с ExtraUATParams
```

<a id="sym-155454"></a>

## FUserUATCommandLaunchExtensionInstance::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 48 · function

```
void FUserUATCommandLaunchExtensionInstance::OnValidateProfile()
```

AST · строки 48–55

```
50 Объявляет — FString UATCommandName = GetUATCommand()->GetUATCommand().TrimStartAndEnd();
51 Если (UATCommandName.IsEmpty() || UATCommandName.Contains(TEXT(" ")) || UATCommandName.Contains("-") )
53   Вызывает GetProfile()->AddCustomError(TEXT("Validation_UserUATCmd_NoCommand"), LOCTEXT("Validation_UserUATCmd_NoCommand", "You must specify a valid UAT command"), GetUATCommand())
```

<a id="sym-155455"></a>

## FUserUATCommandLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 57 · function

```
void FUserUATCommandLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef InUATCommand)
```

AST · строки 57–60

```
59 Вызывает InUATCommand->SetUATCommand(TEXT(""))
```

<a id="sym-155456"></a>

## FUserUATCommandLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 65 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FUserUATCommandLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 65–68

```
67 Возвращает MakeShared<FUserUATCommandLaunchExtensionInstance>(InArgs)
```

<a id="sym-155457"></a>

## FUserUATCommandLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 70 · function

```
const TCHAR * FUserUATCommandLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "UserUATCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TEXT("UserUATCommand")
```

<a id="sym-155458"></a>

## FUserUATCommandLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.cpp, строка 75 · function

```
FText FUserUATCommandLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "Custom UAT Command". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("ExtensionName", "Custom UAT Command")
```

<a id="sym-155459"></a>

## FUserUATCommandLaunchExtensionInstance::FUserUATCommandLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 10 · prototype

```
FUserUATCommandLaunchExtensionInstance::FUserUATCommandLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155446)

<a id="sym-155460"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 12 · prototype

```
void FUserUATCommandLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155447)

<a id="sym-155461"></a>

## FUserUATCommandLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 13 · prototype

```
void FUserUATCommandLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155453)

<a id="sym-155462"></a>

## FUserUATCommandLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 16 · prototype

```
void FUserUATCommandLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef InUATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155455)

<a id="sym-155463"></a>

## FUserUATCommandLaunchExtensionInstance::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 17 · prototype

```
void FUserUATCommandLaunchExtensionInstance::OnValidateProfile()
```

[Разбор связанной реализации](symbols-0156.md#sym-155454)

<a id="sym-155464"></a>

## FUserUATCommandLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 23 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FUserUATCommandLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155456)

<a id="sym-155465"></a>

## FUserUATCommandLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 24 · prototype

```
const TCHAR * FUserUATCommandLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155457)

<a id="sym-155466"></a>

## FUserUATCommandLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Private/UserUATCommand/UserUATCommandLaunchExtension.h, строка 25 · prototype

```
FText FUserUATCommandLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155458)

<a id="sym-155467"></a>

## FBuildInfoHelper::FBuildInfoHelper

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 18 · prototype

```
UE_API FBuildInfoHelper::FBuildInfoHelper()
```

[Разбор связанной реализации](symbols-0156.md#sym-155149)

<a id="sym-155468"></a>

## FBuildInfoHelper::~FBuildInfoHelper

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 19 · prototype

```
UE_API FBuildInfoHelper::~FBuildInfoHelper()
```

[Разбор связанной реализации](symbols-0156.md#sym-155150)

<a id="sym-155469"></a>

## FBuildInfoHelper::SetProjectName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 33 · prototype

```
UE_API void FBuildInfoHelper::SetProjectName(const FString & InProjectName)
```

[Разбор связанной реализации](symbols-0156.md#sym-155161)

<a id="sym-155470"></a>

## FBuildInfoHelper::SetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 34 · prototype

```
UE_API void FBuildInfoHelper::SetBuildType(const FString & InBuildType)
```

[Разбор связанной реализации](symbols-0156.md#sym-155162)

<a id="sym-155471"></a>

## FBuildInfoHelper::GetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 35 · prototype

```
UE_API FString FBuildInfoHelper::GetBuildType() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155163)

<a id="sym-155472"></a>

## FBuildInfoHelper::SetBuildsRefreshedHandler

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 36 · prototype

```
UE_API void FBuildInfoHelper::SetBuildsRefreshedHandler(TFunction<void ()> OnBuildsRefreshed)
```

[Разбор связанной реализации](symbols-0156.md#sym-155164)

<a id="sym-155473"></a>

## FBuildInfoHelper::Connect

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 40 · prototype

```
UE_API void FBuildInfoHelper::Connect()
```

[Разбор связанной реализации](symbols-0156.md#sym-155151)

Комментарий исходника

```
build service connection
```

<a id="sym-155474"></a>

## FBuildInfoHelper::IsConnected

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 41 · prototype

```
UE_API bool FBuildInfoHelper::IsConnected() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155153)

<a id="sym-155475"></a>

## FBuildInfoHelper::IsConfigured

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 42 · prototype

```
UE_API bool FBuildInfoHelper::IsConfigured() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155154)

<a id="sym-155476"></a>

## FBuildInfoHelper::GetErrorText

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 43 · prototype

```
UE_API FText FBuildInfoHelper::GetErrorText() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155155)

<a id="sym-155477"></a>

## FBuildInfoHelper::Refresh

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 46 · prototype

```
UE_API void FBuildInfoHelper::Refresh(bool bFullRefresh)
```

[Разбор связанной реализации](symbols-0156.md#sym-155157)

Комментарий исходника

```
build list refresh
```

<a id="sym-155478"></a>

## FBuildInfoHelper::IsRefreshing

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 47 · prototype

```
UE_API bool FBuildInfoHelper::IsRefreshing() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155156)

<a id="sym-155479"></a>

## FBuildInfoHelper::SetFilter

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 55 · prototype

```
void FBuildInfoHelper::SetFilter(const FFilter & Filter)
```

[Разбор связанной реализации](symbols-0156.md#sym-155160)

<a id="sym-155480"></a>

## FBuildInfoHelper::GetServiceInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 59 · prototype

```
UE_API TSharedRef<UE::Zen::Build::FBuildServiceInstance> FBuildInfoHelper::GetServiceInstance() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155175)

<a id="sym-155481"></a>

## FBuildInfoHelper::GetBuildInfos

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 61 · prototype

```
UE_API const TArray<TSharedPtr<FBuildInfo,ESPMode::ThreadSafe>> & FBuildInfoHelper::GetBuildInfos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-155482"></a>

## FBuildInfoHelper::GetBuildTypesMap

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 63 · prototype

```
UE_API const TMap<FString,TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildType,ESPMode::ThreadSafe>> & FBuildInfoHelper::GetBuildTypesMap() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155177)

<a id="sym-155483"></a>

## FBuildInfoHelper::GetAllKnownNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 65 · prototype

```
UE_API const TSet<FString> & FBuildInfoHelper::GetAllKnownNamedArtifacts() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155178)

<a id="sym-155484"></a>

## FBuildInfoHelper::GetPlatformNameFromNamedArtifact

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 67 · prototype

```
UE_API FString FBuildInfoHelper::GetPlatformNameFromNamedArtifact(const FString & NamedArtifact,const UE::Zen::Build::FBuildServiceInstance::FBuildRecord * BuildRecord=nullptr) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155179)

<a id="sym-155485"></a>

## FBuildInfoHelper::RefreshBackend

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 92 · prototype

```
void FBuildInfoHelper::RefreshBackend()
```

[Разбор связанной реализации](symbols-0156.md#sym-155173)

Комментарий исходника

```
build list details
```

<a id="sym-155486"></a>

## FBuildInfoHelper::RefreshUGSBuildInfo

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 93 · prototype

```
void FBuildInfoHelper::RefreshUGSBuildInfo()
```

[Разбор связанной реализации](symbols-0156.md#sym-155171)

<a id="sym-155487"></a>

## FBuildInfoHelper::RefreshBuildGroups

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 94 · prototype

```
void FBuildInfoHelper::RefreshBuildGroups()
```

[Разбор связанной реализации](symbols-0156.md#sym-155165)

<a id="sym-155488"></a>

## FBuildInfoHelper::CreateFilteredBuildGroups

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 95 · prototype

```
void FBuildInfoHelper::CreateFilteredBuildGroups(const TArrayView<TSharedRef<UE::Zen::Build::FBuildListRetriever::FBuildGroup>> & BuildGroups)
```

[Разбор связанной реализации](symbols-0156.md#sym-155168)

<a id="sym-155489"></a>

## FBuildInfoHelper::CheckRefreshComplete

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 102 · prototype

```
void FBuildInfoHelper::CheckRefreshComplete()
```

[Разбор связанной реализации](symbols-0156.md#sym-155158)

<a id="sym-155490"></a>

## FBuildInfoHelper::RebuildBuildInfos

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildInfoHelper.h, строка 103 · prototype

```
void FBuildInfoHelper::RebuildBuildInfos()
```

[Разбор связанной реализации](symbols-0156.md#sym-155169)

<a id="sym-155491"></a>

## FBuildSyncLaunchExtensionInstance::FBuildSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 21 · prototype

```
FBuildSyncLaunchExtensionInstance::FBuildSyncLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155183)

<a id="sym-155492"></a>

## FBuildSyncLaunchExtensionInstance::~FBuildSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 22 · prototype

```
FBuildSyncLaunchExtensionInstance::~FBuildSyncLaunchExtensionInstance()
```

[Разбор связанной реализации](symbols-0156.md#sym-155185)

<a id="sym-155493"></a>

## FBuildSyncLaunchExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 24 · prototype

```
void FBuildSyncLaunchExtensionInstance::InternalInitialize()
```

[Разбор связанной реализации](symbols-0156.md#sym-155243)

<a id="sym-155494"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 26 · prototype

```
void FBuildSyncLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155186)

<a id="sym-155495"></a>

## FBuildSyncLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 27 · prototype

```
void FBuildSyncLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155242)

<a id="sym-155496"></a>

## FBuildSyncLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 29 · prototype

```
void FBuildSyncLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155244)

<a id="sym-155497"></a>

## FBuildSyncLaunchExtensionInstance::OnOtherUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 30 · prototype

```
void FBuildSyncLaunchExtensionInstance::OnOtherUATCommandAdded(const ILauncherProfileUATCommandRef & UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155245)

<a id="sym-155498"></a>

## FBuildSyncLaunchExtensionInstance::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 33 · prototype

```
void FBuildSyncLaunchExtensionInstance::OnValidateProfile()
```

[Разбор связанной реализации](symbols-0156.md#sym-155240)

<a id="sym-155499"></a>

## FBuildSyncLaunchExtensionInstance::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 34 · prototype

```
void FBuildSyncLaunchExtensionInstance::OnProjectChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155238)

<a id="sym-155500"></a>

## FBuildSyncLaunchExtensionInstance::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 35 · prototype

```
void FBuildSyncLaunchExtensionInstance::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155239)

<a id="sym-155501"></a>

## FBuildSyncLaunchExtensionInstance::GetSelectedBuildBackends

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 37 · prototype

```
UE_API TArray<FString> FBuildSyncLaunchExtensionInstance::GetSelectedBuildBackends() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155246)

<a id="sym-155502"></a>

## FBuildSyncLaunchExtensionInstance::GetBuildServiceConnectionState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 40 · prototype

```
UE::Zen::Build::FBuildServiceInstance::EConnectionState FBuildSyncLaunchExtensionInstance::GetBuildServiceConnectionState() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155218)

<a id="sym-155503"></a>

## FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 41 · prototype

```
void FBuildSyncLaunchExtensionInstance::OnBuildsRefreshed()
```

[Разбор связанной реализации](symbols-0156.md#sym-155219)

<a id="sym-155504"></a>

## FBuildSyncLaunchExtensionInstance::RefreshFilteredBuilds

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 42 · prototype

```
void FBuildSyncLaunchExtensionInstance::RefreshFilteredBuilds()
```

[Разбор связанной реализации](symbols-0156.md#sym-155222)

<a id="sym-155505"></a>

## FBuildSyncLaunchExtensionInstance::SetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 44 · prototype

```
void FBuildSyncLaunchExtensionInstance::SetBuildType(FString InBuildType)
```

[Разбор связанной реализации](symbols-0156.md#sym-155227)

<a id="sym-155506"></a>

## FBuildSyncLaunchExtensionInstance::GetBuildType

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 45 · prototype

```
FString FBuildSyncLaunchExtensionInstance::GetBuildType() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155228)

<a id="sym-155507"></a>

## FBuildSyncLaunchExtensionInstance::SetNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 46 · prototype

```
void FBuildSyncLaunchExtensionInstance::SetNamedArtifacts(TArray<FString> InNamedArtifacts)
```

[Разбор связанной реализации](symbols-0156.md#sym-155229)

<a id="sym-155508"></a>

## FBuildSyncLaunchExtensionInstance::GetNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 47 · prototype

```
TArray<FString> FBuildSyncLaunchExtensionInstance::GetNamedArtifacts() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155230)

<a id="sym-155509"></a>

## FBuildSyncLaunchExtensionInstance::SetDestinationDirectory

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 48 · prototype

```
void FBuildSyncLaunchExtensionInstance::SetDestinationDirectory(FString InPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155231)

<a id="sym-155510"></a>

## FBuildSyncLaunchExtensionInstance::GetDestinationDirectory

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 49 · prototype

```
FString FBuildSyncLaunchExtensionInstance::GetDestinationDirectory() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155232)

<a id="sym-155511"></a>

## FBuildSyncLaunchExtensionInstance::AutoSelectBestBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 51 · prototype

```
void FBuildSyncLaunchExtensionInstance::AutoSelectBestBuild()
```

[Разбор связанной реализации](symbols-0156.md#sym-155233)

<a id="sym-155512"></a>

## FBuildSyncLaunchExtensionInstance::AutoSelectNamedArtifacts

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 52 · prototype

```
void FBuildSyncLaunchExtensionInstance::AutoSelectNamedArtifacts()
```

[Разбор связанной реализации](symbols-0156.md#sym-155235)

<a id="sym-155513"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 54 · prototype

```
TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateBuildStorageConnectionWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-155514"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 55 · prototype

```
TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateBuildFilterWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-155515"></a>

## FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 56 · prototype

```
TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateBuildTypeSelectionWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-155516"></a>

## FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 57 · prototype

```
TSharedRef<SWidget> FBuildSyncLaunchExtensionInstance::CreateNamedArtifactSelectionWidget()
```

[Разбор связанной реализации](symbols-0156.md#sym-155215)

<a id="sym-155517"></a>

## FBuildSyncLaunchExtensionInstance::SetSelectedBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 59 · prototype

```
void FBuildSyncLaunchExtensionInstance::SetSelectedBuild(TSharedPtr<FBuildInfoHelper::FBuildInfo> Build)
```

[Разбор связанной реализации](symbols-0156.md#sym-155223)

<a id="sym-155518"></a>

## FBuildSyncLaunchExtensionInstance::GetSelectedBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 60 · prototype

```
TSharedPtr<FBuildInfoHelper::FBuildInfo> FBuildSyncLaunchExtensionInstance::GetSelectedBuild() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155224)

<a id="sym-155519"></a>

## FBuildSyncLaunchExtensionInstance::GetAvailableArtifactsForSelectedBuild

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 61 · prototype

```
TArray<FString> FBuildSyncLaunchExtensionInstance::GetAvailableArtifactsForSelectedBuild() const
```

Реализация для этой записи пока не установлена.

<a id="sym-155520"></a>

## FBuildSyncLaunchExtensionInstance::GetBuildSuitability

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 63 · prototype

```
bool FBuildSyncLaunchExtensionInstance::GetBuildSuitability(TSharedPtr<FBuildInfoHelper::FBuildInfo> Build,FText * OutReason) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155225)

<a id="sym-155521"></a>

## FBuildSyncLaunchExtensionInstance::CacheUnsuitableBuilds

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 64 · prototype

```
void FBuildSyncLaunchExtensionInstance::CacheUnsuitableBuilds()
```

[Разбор связанной реализации](symbols-0156.md#sym-155226)

<a id="sym-155522"></a>

## FBuildSyncLaunchExtensionInstance::GetCookPlatforms

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 80 · prototype

```
TSet<const PlatformInfo::FTargetPlatformInfo * > FBuildSyncLaunchExtensionInstance::GetCookPlatforms() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155237)

<a id="sym-155523"></a>

## FBuildSyncLaunchExtension::FBuildSyncLaunchExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 88 · prototype

```
FBuildSyncLaunchExtension::FBuildSyncLaunchExtension()
```

[Разбор связанной реализации](symbols-0156.md#sym-155247)

<a id="sym-155524"></a>

## FBuildSyncLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 90 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FBuildSyncLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155248)

<a id="sym-155525"></a>

## FBuildSyncLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 91 · prototype

```
const TCHAR * FBuildSyncLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155249)

<a id="sym-155526"></a>

## FBuildSyncLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/BuildSyncLaunchExtension.h, строка 92 · prototype

```
FText FBuildSyncLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155250)

<a id="sym-155527"></a>

## SBuildSyncBuildCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 23 · prototype

```
SBuildSyncBuildCombo::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TSharedPtr<FBuildInfoHelper::FBuildInfo>)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TSharedPtr<FBuildInfoHelper::FBuildInfo>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-155528"></a>

## SBuildSyncBuildCombo::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 24 · prototype

```
SBuildSyncBuildCombo::DECLARE_DELEGATE_RetVal_TwoParams(bool,FGetItemSuitability,TSharedPtr<FBuildInfoHelper::FBuildInfo>,FText *)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetItemSuitability,TSharedPtr<FBuildInfoHelper::FBuildInfo>,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-155529"></a>

## SBuildSyncBuildCombo::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 26 · function

```
SBuildSyncBuildCombo::SLATE_BEGIN_ARGS(SBuildSyncBuildCombo)
```

AST · строки 26–29

```
27 Инициализирует — : _OptionsSource() , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) )
29 Пустое тело функции.
```

<a id="sym-155530"></a>

## SBuildSyncBuildCombo::SLATE_ARGUMENT

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 30 · prototype

```
SBuildSyncBuildCombo::SLATE_ARGUMENT(const TArray<TSharedPtr<FBuildInfoHelper::FBuildInfo>> *,OptionsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-155531"></a>

## SBuildSyncBuildCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 33 · prototype

```
SBuildSyncBuildCombo::SLATE_ATTRIBUTE(TSharedPtr<FBuildInfoHelper::FBuildInfo>,SelectedItem)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-155532"></a>

## SBuildSyncBuildCombo::Construct

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 41 · prototype

```
UE_API void SBuildSyncBuildCombo::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-155533"></a>

## SBuildSyncBuildCombo::RefreshOptions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 42 · prototype

```
UE_API void SBuildSyncBuildCombo::RefreshOptions()
```

[Разбор связанной реализации](symbols-0156.md#sym-155264)

<a id="sym-155534"></a>

## SBuildSyncBuildCombo::OnGenerateBuildInfoRow

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 51 · prototype

```
TSharedRef<ITableRow> SBuildSyncBuildCombo::OnGenerateBuildInfoRow(TSharedPtr<FBuildInfoHelper::FBuildInfo> BuildInfo,const TSharedRef<STableViewBase> & OwnerTable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-155535"></a>

## SBuildSyncBuildCombo::OnBuildInfoSelectionChanged

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 52 · prototype

```
void SBuildSyncBuildCombo::OnBuildInfoSelectionChanged(TSharedPtr<FBuildInfoHelper::FBuildInfo> BuildInfo,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0156.md#sym-155262)

<a id="sym-155536"></a>

## SBuildSyncBuildCombo::GetSelectedBuildInfoName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 53 · prototype

```
FText SBuildSyncBuildCombo::GetSelectedBuildInfoName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155263)

<a id="sym-155537"></a>

## SBuildSyncBuildCombo::GetAge

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/BuildSync/SBuildSyncBuildCombo.h, строка 58 · prototype

```
FText SBuildSyncBuildCombo::GetAge(const FDateTime & DateTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-155538"></a>

## FBackendRetriever::FBackendRetriever

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 16 · prototype

```
FBackendRetriever::FBackendRetriever()
```

[Разбор связанной реализации](symbols-0156.md#sym-155388)

<a id="sym-155539"></a>

## FBackendRetriever::GetBackendsAsync

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 18 · prototype

```
void FBackendRetriever::GetBackendsAsync(FOnBackendRetrievalComplete && InOnComplete)
```

[Разбор связанной реализации](symbols-0156.md#sym-155389)

<a id="sym-155540"></a>

## FBackendRetriever::IsGettingBackends

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 19 · prototype

```
bool FBackendRetriever::IsGettingBackends() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155393)

<a id="sym-155541"></a>

## FBackendRetriever::IsConfigured

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 20 · prototype

```
bool FBackendRetriever::IsConfigured() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155394)

<a id="sym-155542"></a>

## FBackendRetriever::GetBuildToBackendsMap

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 22 · prototype

```
const TMap<int32,TArray<FString>> & FBackendRetriever::GetBuildToBackendsMap() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155395)

<a id="sym-155543"></a>

## FBackendRetriever::GetErrorMessage

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 23 · prototype

```
const FString & FBackendRetriever::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155396)

<a id="sym-155544"></a>

## FBackendRetriever::ParseBackendFromOutput

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 27 · prototype

```
void FBackendRetriever::ParseBackendFromOutput(const FString & QueryResult)
```

[Разбор связанной реализации](symbols-0156.md#sym-155391)

<a id="sym-155545"></a>

## FBackendRetriever::Completed

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/BackendRetriever.h, строка 28 · prototype

```
void FBackendRetriever::Completed()
```

[Разбор связанной реализации](symbols-0156.md#sym-155392)

<a id="sym-155546"></a>

## FUGSBuildInfoRetriever::FUGSBuildInfoRetriever

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 45 · prototype

```
FUGSBuildInfoRetriever::FUGSBuildInfoRetriever()
```

[Разбор связанной реализации](symbols-0156.md#sym-155397)

<a id="sym-155547"></a>

## FUGSBuildInfoRetriever::GetUGSBuildInfoAsync

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 47 · prototype

```
void FUGSBuildInfoRetriever::GetUGSBuildInfoAsync(const FString & InProjectName,const TArrayView<int32> & InChangelists,FOnUGSBuildInfoRetrievalComplete && InOnComplete)
```

[Разбор связанной реализации](symbols-0156.md#sym-155398)

<a id="sym-155548"></a>

## FUGSBuildInfoRetriever::IsGettingUGSBuildInfo

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 48 · prototype

```
bool FUGSBuildInfoRetriever::IsGettingUGSBuildInfo() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155403)

<a id="sym-155549"></a>

## FUGSBuildInfoRetriever::IsConfigured

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 49 · prototype

```
bool FUGSBuildInfoRetriever::IsConfigured() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155404)

<a id="sym-155550"></a>

## FUGSBuildInfoRetriever::GetBuildToUGSBuildInfoMap

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 51 · prototype

```
const TMap<int32,TSharedRef<FUGSBuildInfo>> & FUGSBuildInfoRetriever::GetBuildToUGSBuildInfoMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-155551"></a>

## FUGSBuildInfoRetriever::GetErrorMessage

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 52 · prototype

```
const FString & FUGSBuildInfoRetriever::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155406)

<a id="sym-155552"></a>

## FUGSBuildInfoRetriever::ParseUGSBuildInfoFromQuery

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 56 · prototype

```
void FUGSBuildInfoRetriever::ParseUGSBuildInfoFromQuery(const FString & Text,const FString & ProjectName)
```

[Разбор связанной реализации](symbols-0156.md#sym-155400)

<a id="sym-155553"></a>

## FUGSBuildInfoRetriever::ParseUGSBadgeState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 57 · prototype

```
FUGSBadge::EState FUGSBuildInfoRetriever::ParseUGSBadgeState(const FString & Text)
```

[Разбор связанной реализации](symbols-0156.md#sym-155401)

<a id="sym-155554"></a>

## FUGSBuildInfoRetriever::Completed

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/Shared/UGSBuildInfoRetriever.h, строка 58 · prototype

```
void FUGSBuildInfoRetriever::Completed()
```

[Разбор связанной реализации](symbols-0156.md#sym-155402)

<a id="sym-155555"></a>

## FUGSSyncLaunchExtensionInstance::FUGSSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 10 · prototype

```
FUGSSyncLaunchExtensionInstance::FUGSSyncLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155407)

<a id="sym-155556"></a>

## FUGSSyncLaunchExtensionInstance::~FUGSSyncLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 11 · prototype

```
FUGSSyncLaunchExtensionInstance::~FUGSSyncLaunchExtensionInstance()
```

[Разбор связанной реализации](symbols-0156.md#sym-155408)

<a id="sym-155557"></a>

## FUGSSyncLaunchExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 13 · prototype

```
void FUGSSyncLaunchExtensionInstance::InternalInitialize()
```

[Разбор связанной реализации](symbols-0156.md#sym-155409)

<a id="sym-155558"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 15 · prototype

```
void FUGSSyncLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155411)

<a id="sym-155559"></a>

## FUGSSyncLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 16 · prototype

```
void FUGSSyncLaunchExtensionInstance::CustomizeUATCommandLine(FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155418)

<a id="sym-155560"></a>

## FUGSSyncLaunchExtensionInstance::GetUATCommandInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 18 · prototype

```
const FString FUGSSyncLaunchExtensionInstance::GetUATCommandInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155410)

<a id="sym-155561"></a>

## FUGSSyncLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 21 · prototype

```
void FUGSSyncLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef InUATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155419)

<a id="sym-155562"></a>

## FUGSSyncLaunchExtensionInstance::OnSelectedChangelistCommitted

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 24 · prototype

```
void FUGSSyncLaunchExtensionInstance::OnSelectedChangelistCommitted(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0156.md#sym-155420)

<a id="sym-155563"></a>

## FUGSSyncLaunchExtensionInstance::RefreshLatestSyncedState

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 25 · prototype

```
void FUGSSyncLaunchExtensionInstance::RefreshLatestSyncedState()
```

[Разбор связанной реализации](symbols-0156.md#sym-155421)

<a id="sym-155564"></a>

## FUGSSyncLaunchExtensionInstance::IsDryRunEnabled

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 27 · function

```
bool FUGSSyncLaunchExtensionInstance::IsDryRunEnabled() const
```

AST · строки 27–27

```
27 Возвращает bDryRun
```

<a id="sym-155565"></a>

## FUGSSyncLaunchExtensionInstance::SetDryRunEnabled

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 28 · function

```
void FUGSSyncLaunchExtensionInstance::SetDryRunEnabled(bool Val)
```

Выполняет присваивание bDryRun из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bDryRun значение Val
```

<a id="sym-155566"></a>

## FUGSSyncLaunchExtension::FUGSSyncLaunchExtension

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 39 · prototype

```
FUGSSyncLaunchExtension::FUGSSyncLaunchExtension()
```

[Разбор связанной реализации](symbols-0156.md#sym-155422)

<a id="sym-155567"></a>

## FUGSSyncLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 40 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> FUGSSyncLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155423)

<a id="sym-155568"></a>

## FUGSSyncLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 41 · prototype

```
const TCHAR * FUGSSyncLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155424)

<a id="sym-155569"></a>

## FUGSSyncLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/Public/UgsSync/UgsSyncLaunchExtension.h, строка 42 · prototype

```
FText FUGSSyncLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155425)

<a id="sym-155570"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::FAutomatedTestLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 12 · function

```
ProjectLauncher::FAutomatedTestLaunchExtensionInstance::FAutomatedTestLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 12–16

```
13 Инициализирует — : FUATCommandLaunchExtensionInstanceBase(InArgs)
15 Вызывает check(UATCommand->AsAutomatedTest().IsValid())
```

<a id="sym-155571"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 18 · function

```
void ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnAdded()
```

AST · строки 18–31

```
20 Объявляет — ILauncherProfileAutomatedTestPtr AutomatedTest = GetTest();
23 Объявляет — FModel::FUATCommandsDetail UATCommandsDetail;
24 Вызывает GetModel()->GetUATCommandsDetail(GetProfile(), UATCommandsDetail)
25 Вызывает AutomatedTest->SetOrder( UATCommandsDetail.MaxOrder + 1 )
26 Вызывает AutomatedTest->SetDescription( GetExtension()->GetDisplayName().ToString() )
28 Вызывает OnTestAdded(AutomatedTest.ToSharedRef())
30 Вызывает BroadcastPropertyChanged()
```

<a id="sym-155572"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 33 · function

```
void ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnRemoved()
```

AST · строки 33–42

```
35 Объявляет — ILauncherProfileAutomatedTestPtr ExistingAutomatedTest = GetTest();
36 Если (ExistingAutomatedTest.IsValid())
38   Вызывает OnTestRemoved(ExistingAutomatedTest.ToSharedRef())
39   Вызывает GetProfile()->RemoveAutomatedTest(ExistingAutomatedTest->GetInternalName())
41 Вызывает BroadcastPropertyChanged()
```

<a id="sym-155573"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::GetTest

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 44 · function

```
ILauncherProfileAutomatedTestPtr ProjectLauncher::FAutomatedTestLaunchExtensionInstance::GetTest() const
```

Возвращает результат UATCommand->AsAutomatedTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает UATCommand->AsAutomatedTest()
```

<a id="sym-155574"></a>

## ProjectLauncher::FAutomatedTestLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 53 · function

```
void ProjectLauncher::FAutomatedTestLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

Выполняет присваивание MenuEntry из FExtensionsMenuEntry::AutomatedTests. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в MenuEntry значение FExtensionsMenuEntry::AutomatedTests
```

<a id="sym-155575"></a>

## ProjectLauncher::FAutomatedTestLaunchExtension::GetIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 58 · function

```
FSlateIcon ProjectLauncher::FAutomatedTestLaunchExtension::GetIcon() const
```

AST · строки 58–61

```
60 Возвращает FSlateIcon( FProjectLauncherStyle::GetStyleSetName(), "Icons.Task.TestAutomation")
```

<a id="sym-155576"></a>

## ProjectLauncher::FAutomatedTestLaunchExtension::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/AutomatedTestLaunchExtension.cpp, строка 63 · function

```
ILauncherProfileUATCommandRef ProjectLauncher::FAutomatedTestLaunchExtension::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

AST · строки 63–66

```
65 Возвращает InProfile->FindOrAddAutomatedTest( nullptr, GetInternalName() )
```

<a id="sym-155577"></a>

## ProjectLauncher::FBuildCookRunExtension::FBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 12 · function

```
ProjectLauncher::FBuildCookRunExtension::FBuildCookRunExtension(const FArgs & InArgs)
```

AST · строки 12–23

```
13 Инициализирует — : Profile(InArgs.Profile) , BuildCookRun(InArgs.BuildCookRun) , DefaultBuildCookRun(InArgs.DefaultBuildCookRun) , Model(InArgs.Model) , Extension(InArgs.Extension) , ExtensionInstance(InArgs.ExtensionInstance) , OwnerTreeData(InArgs.OwnerTreeData)
21 Вызывает Profile->OnCustomUATCommandValidation().AddRaw( this, &FBuildCookRunExtension::OnUATCommandValidation )
22 Вызывает Profile->OnProjectChanged().AddRaw( this, &FBuildCookRunExtension::OnProjectChanged)
```

<a id="sym-155578"></a>

## ProjectLauncher::FBuildCookRunExtension::~FBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 25 · function

```
ProjectLauncher::FBuildCookRunExtension::~FBuildCookRunExtension()
```

AST · строки 25–29

```
27 Вызывает Profile->OnCustomUATCommandValidation().RemoveAll(this)
28 Вызывает Profile->OnProjectChanged().RemoveAll(this)
```

<a id="sym-155579"></a>

## ProjectLauncher::FBuildCookRunExtension::OnUATCommandValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 31 · function

```
void ProjectLauncher::FBuildCookRunExtension::OnUATCommandValidation(ILauncherProfileUATCommandRef UATCommand)
```

AST · строки 31–37

```
33 Если (UATCommand == BuildCookRun && UATCommand->IsEnabled())
35   Вызывает OnValidate()
```

<a id="sym-155580"></a>

## ProjectLauncher::FBuildCookRunExtension::AddDefaultHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 39 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FBuildCookRunExtension::AddDefaultHeading(FLaunchProfileTreeNode & ProfileTreeData) const
```

Границы Ctags · строки 39–42

```
41 Возвращает ProfileTreeData.AddSubHeading(Extension->GetInternalName(), Extension->GetDisplayName(), INT32_MAX )
```

<a id="sym-155581"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 44 · function

```
FString ProjectLauncher::FBuildCookRunExtension::GetConfigString(EConfig Config,const TCHAR * Name,const TCHAR * DefaultValue) const
```

AST · строки 44–47

```
46 Возвращает ExtensionInstance->GetConfigString(Config, *GetConfigKeyName(Name), DefaultValue)
```

<a id="sym-155582"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 49 · function

```
bool ProjectLauncher::FBuildCookRunExtension::GetConfigBool(EConfig Config,const TCHAR * Name,bool DefaultValue) const
```

AST · строки 49–52

```
51 Возвращает ExtensionInstance->GetConfigBool(Config, *GetConfigKeyName(Name), DefaultValue)
```

<a id="sym-155583"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 54 · function

```
int32 ProjectLauncher::FBuildCookRunExtension::GetConfigInteger(EConfig Config,const TCHAR * Name,int32 DefaultValue) const
```

AST · строки 54–57

```
56 Возвращает ExtensionInstance->GetConfigInteger(Config, *GetConfigKeyName(Name), DefaultValue)
```

<a id="sym-155584"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 59 · function

```
float ProjectLauncher::FBuildCookRunExtension::GetConfigFloat(EConfig Config,const TCHAR * Name,float DefaultValue) const
```

AST · строки 59–62

```
61 Возвращает ExtensionInstance->GetConfigFloat(Config, *GetConfigKeyName(Name), DefaultValue)
```

<a id="sym-155585"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 64 · function

```
void ProjectLauncher::FBuildCookRunExtension::SetConfigString(EConfig Config,const TCHAR * Name,const FString & Value) const
```

AST · строки 64–67

```
66 Вызывает ExtensionInstance->SetConfigString(Config, *GetConfigKeyName(Name), Value)
```

<a id="sym-155586"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 69 · function

```
void ProjectLauncher::FBuildCookRunExtension::SetConfigBool(EConfig Config,const TCHAR * Name,const bool & Value) const
```

AST · строки 69–72

```
71 Вызывает ExtensionInstance->SetConfigBool(Config, *GetConfigKeyName(Name), Value)
```

<a id="sym-155587"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 74 · function

```
void ProjectLauncher::FBuildCookRunExtension::SetConfigInteger(EConfig Config,const TCHAR * Name,const int32 & Value) const
```

AST · строки 74–77

```
76 Вызывает ExtensionInstance->SetConfigInteger(Config, *GetConfigKeyName(Name), Value)
```

<a id="sym-155588"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 79 · function

```
void ProjectLauncher::FBuildCookRunExtension::SetConfigFloat(EConfig Config,const TCHAR * Name,const float & Value) const
```

AST · строки 79–82

```
81 Вызывает ExtensionInstance->SetConfigFloat(Config, *GetConfigKeyName(Name), Value)
```

<a id="sym-155589"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigKeyName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 84 · function

```
FString ProjectLauncher::FBuildCookRunExtension::GetConfigKeyName(const TCHAR * Name) const
```

AST · строки 84–87

```
86 Возвращает FString::Printf(TEXT("%s.%s"), BuildCookRun->GetInternalName(), Name)
```

<a id="sym-155590"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::FBuildCookRunCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 100 · function

```
ProjectLauncher::FBuildCookRunCommandExtensionInstance::FBuildCookRunCommandExtensionInstance(FArgs & InArgs)
```

AST · строки 100–106

```
101 Инициализирует — : FLaunchExtensionInstance(InArgs)
103 Вызывает GetProfile()->OnUATCommandAdded().AddRaw( this, &FBuildCookRunCommandExtensionInstance::OnUATCommandAdded)
104 Вызывает GetProfile()->OnUATCommandRemoved().AddRaw( this, &FBuildCookRunCommandExtensionInstance::OnUATCommandRemoved)
```

<a id="sym-155591"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::~FBuildCookRunCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 108 · function

```
ProjectLauncher::FBuildCookRunCommandExtensionInstance::~FBuildCookRunCommandExtensionInstance()
```

AST · строки 108–113

```
110 Вызывает BuildCookRunExtensions.Reset()
111 Вызывает GetProfile()->OnUATCommandAdded().RemoveAll(this )
112 Вызывает GetProfile()->OnUATCommandRemoved().RemoveAll(this )
```

<a id="sym-155592"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 115 · function

```
void ProjectLauncher::FBuildCookRunCommandExtensionInstance::InternalInitialize()
```

AST · строки 115–128

```
117 Вызывает FLaunchExtensionInstance::InternalInitialize()
120 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : GetProfile()->GetBuildCookRunCommands())
122   Объявляет — bool bEnabledByDefault = IsBuildCookRunExtensionEnabledByDefault(BuildCookRun);
123   Если (GetConfigBool(EConfig::PerProfile, *GetConfigKeyName(TEXT("Enabled"), BuildCookRun), bEnabledByDefault))
125     Вызывает CreateBuildCookRunExtensionInternal(BuildCookRun)
```

<a id="sym-155593"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 130 · function

```
void ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeTree(FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 130–148

```
132 Вызывает FLaunchExtensionInstance::CustomizeTree(ProfileTreeData)
134 Перебор — for (const TTuple<ILauncherProfileUATCommandPtr,TSharedRef<FBuildCookRunExtension>>& Pair : BuildCookRunExtensions)
136   Если (GetModel()->CanUseSimplifiedLayout(GetProfile()))
138     Вызывает Pair.Value->CustomizeTree(ProfileTreeData.GetHeading(FLaunchProfileTreeData::GeneralSettingsSectionName))
140   Иначе
142     Объявляет — const bool bIsPrimaryHeading = true;
143     Объявляет — FLaunchProfileTreeNode& ProfileTreeNode = ProfileTreeData.FindOrAddHeading(Pair.Key.ToSharedRef(), bIsPrimaryHeading);
145     Вызывает Pair.Value->CustomizeTree(ProfileTreeNode)
```

<a id="sym-155594"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::GetConfigKeyName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 150 · function

```
FString ProjectLauncher::FBuildCookRunCommandExtensionInstance::GetConfigKeyName(const TCHAR * Name,const ILauncherProfileBuildCookRunRef & BuildCookRun) const
```

AST · строки 150–153

```
152 Возвращает FString::Printf(TEXT("%s.%s"), BuildCookRun->GetInternalName(), Name)
```

<a id="sym-155595"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::HasActiveBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 155 · function

```
bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::HasActiveBuildCookRunExtension() const
```

AST · строки 155–158

```
157 Возвращает (BuildCookRunExtensions.Num() > 0)
```

<a id="sym-155596"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 160 · function

```
TSharedRef<FBuildCookRunExtension> ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtension(const FBuildCookRunExtension::FArgs & InArgs)
```

AST · строки 160–166

```
162 Вызывает checkNoEntry()
163 Объявляет — TSharedPtr<FBuildCookRunExtension> Invalid;
164 Возвращает Invalid.ToSharedRef()
```

<a id="sym-155597"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtensionInternal

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 168 · function

```
TSharedRef<FBuildCookRunExtension> ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtensionInternal(const ILauncherProfileBuildCookRunRef & InBuildCookRun)
```

AST · строки 168–192

```
170 Объявляет — TSharedRef<FBuildCookRunExtension>* ExistingInstancePtr = BuildCookRunExtensions.Find(InBuildCookRun.ToSharedPtr());
171 Если (ExistingInstancePtr != nullptr)
173   Возвращает (*ExistingInstancePtr)
176 Объявляет — FBuildCookRunExtension::FArgs Args { .Profile = GetProfile(), .BuildCookRun = InBuildCookRun, .DefaultBuildCookRun = GetModel()->GetCustomDefaultBuildCookRun(), .Model = GetModel(), .Extension = GetExtension(), .ExtensionInstance = AsShared(), .OwnerTreeData = GetOwnerTreeData(), };
187 Объявляет — TSharedRef<FBuildCookRunExtension> NewInstance = CreateBuildCookRunExtension(Args);
189 Вызывает BuildCookRunExtensions.Add(InBuildCookRun.ToSharedPtr(), NewInstance)
191 Возвращает NewInstance
```

<a id="sym-155598"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 194 · function

```
void ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu(FMenuBuilder & InMenuBuilder,const ILauncherProfileBuildCookRunRef & InBuildCookRun)
```

AST · строки 194–243

```
196 Объявляет — auto IsEnabled = [this, InBuildCookRun]() { return BuildCookRunExtensions.Contains(InBuildCookRun.ToSharedPtr()); };
201 Объявляет — auto ToggleEnabled = [this, InBuildCookRun, IsEnabled]() { bool bEnabled = !IsEnabled(); SetConfigBool(EConfig::PerProfile, *GetConfigKeyName(TEXT("Enabled"), InBuildCookRun), bEnabled); RequestFullTreeRebuild(); };
208 Объявляет — auto CanToggle = [this, InBuildCookRun, IsEnabled] { bool bWantToEnable = !IsEnabled(); return CanToggleBuildCookRunExtension(InBuildCookRun, bWantToEnable); };
214 Объявляет — auto GetToolTipText = [InBuildCookRun, CanToggle, IsEnabled] { bool bIsEnabled = IsEnabled(); bool bCanToggle = CanToggle(); if (bIsEnabled && !bCanToggle) { return LOCTEXT("CannotRemoveExtensionTooltip", "The extension cannot be removed at this time"); } else if (!bIsEnabled && !bCanToggle) { return LOCTEXT("CannotAddExtensionTooltip", "The extension cannot be added at this time"); } return FText::GetEmpty(); };
232 Вызывает InMenuBuilder.AddMenuEntry( GetExtension()->GetDisplayName(), GetToolTipText(), GetExtension()->GetIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleEnabled), FCanExecuteAction::CreateLambda(CanToggle), FIsActionChecked::CreateLambda(IsEnabled) ), NAME_None, EUserInterfaceActionType::Check)
```

<a id="sym-155599"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 197 · function

```
ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0102()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [this, InBuildCookRun]
198 Возвращает BuildCookRunExtensions.Contains(InBuildCookRun.ToSharedPtr())
```

<a id="sym-155600"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 202 · function

```
ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0202()
```

Лямбда AST · строки 202–206

```
201 Захват лямбды — [this, InBuildCookRun, IsEnabled]
203 Объявляет — bool bEnabled = !IsEnabled();
204 Вызывает SetConfigBool(EConfig::PerProfile, *GetConfigKeyName(TEXT("Enabled"), InBuildCookRun), bEnabled)
205 Вызывает RequestFullTreeRebuild()
```

<a id="sym-155601"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 209 · function

```
ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0302
```

Лямбда AST · строки 209–212

```
208 Захват лямбды — [this, InBuildCookRun, IsEnabled]
210 Объявляет — bool bWantToEnable = !IsEnabled();
211 Возвращает CanToggleBuildCookRunExtension(InBuildCookRun, bWantToEnable)
```

<a id="sym-155602"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 215 · function

```
ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu::__anonb9d429af0402
```

Лямбда AST · строки 215–229

```
214 Захват лямбды — [InBuildCookRun, CanToggle, IsEnabled]
216 Объявляет — bool bIsEnabled = IsEnabled();
217 Объявляет — bool bCanToggle = CanToggle();
219 Если (bIsEnabled && !bCanToggle)
221   Возвращает LOCTEXT("CannotRemoveExtensionTooltip", "The extension cannot be removed at this time")
223 Иначе
223   Если (!bIsEnabled && !bCanToggle)
225     Возвращает LOCTEXT("CannotAddExtensionTooltip", "The extension cannot be added at this time")
228 Возвращает FText::GetEmpty()
```

<a id="sym-155603"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 245 · function

```
bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–248

```
247 Возвращает false
```

<a id="sym-155604"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 250 · function

```
bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–253

```
252 Возвращает true
```

<a id="sym-155605"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 257 · function

```
void ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandAdded(const ILauncherProfileUATCommandRef & UATCommand)
```

AST · строки 257–268

```
259 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun();
260 Если (BuildCookRun.IsValid())
262   Если (!BuildCookRunExtensions.Contains(UATCommand.ToSharedPtr()) && IsBuildCookRunExtensionEnabledByDefault(BuildCookRun.ToSharedRef()))
264     Вызывает CreateBuildCookRunExtensionInternal(BuildCookRun.ToSharedRef())
265     Вызывает RequestFullTreeRebuild()
```

<a id="sym-155606"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 270 · function

```
void ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandRemoved(const ILauncherProfileUATCommandRef & UATCommand)
```

AST · строки 270–281

```
272 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun();
273 Если (BuildCookRun.IsValid())
275   Если (BuildCookRunExtensions.Contains(UATCommand.ToSharedPtr()))
277     Вызывает BuildCookRunExtensions.Remove(UATCommand.ToSharedPtr())
278     Вызывает RequestFullTreeRebuild()
```

<a id="sym-155607"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 283 · function

```
bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeUATCommandLine(const ILauncherProfileUATCommandRef & InUATCommand,FString & InOutCommandLine)
```

AST · строки 283–295

```
285 Объявляет — bool bResult = FLaunchExtensionInstance::CustomizeUATCommandLine(InUATCommand, InOutCommandLine);
287 Объявляет — TSharedRef<FBuildCookRunExtension>* ExistingInstancePtr = BuildCookRunExtensions.Find(InUATCommand.ToSharedPtr());
288 Если (ExistingInstancePtr != nullptr)
290   Вызывает (*ExistingInstancePtr)->CustomizeUATCommandLine(InOutCommandLine)
291   Возвращает true
294 Возвращает bResult
```

<a id="sym-155608"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunCommandExtension.cpp, строка 297 · function

```
void ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnPropertyChanged()
```

AST · строки 297–303

```
299 Перебор — for (const TTuple<ILauncherProfileUATCommandPtr,TSharedRef<FBuildCookRunExtension>>& Pair : BuildCookRunExtensions)
301   Вызывает Pair.Value->OnPropertyChanged()
```

<a id="sym-155609"></a>

## ProjectLauncher::FBuildCookRunLaunchExtensionInstance::FBuildCookRunLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 12 · function

```
ProjectLauncher::FBuildCookRunLaunchExtensionInstance::FBuildCookRunLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 12–16

```
13 Инициализирует — : FUATCommandLaunchExtensionInstanceBase(InArgs)
15 Вызывает check(UATCommand->AsBuildCookRun().IsValid())
```

<a id="sym-155610"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 20 · function

```
void ProjectLauncher::FBuildCookRunLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

Выполняет присваивание MenuEntry из FExtensionsMenuEntry::Default. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в MenuEntry значение FExtensionsMenuEntry::Default
```

<a id="sym-155611"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 25 · function

```
FSlateIcon ProjectLauncher::FBuildCookRunLaunchExtension::GetIcon() const
```

AST · строки 25–28

```
27 Возвращает FSlateIcon(FProjectLauncherStyle::GetStyleSetName(), "Icons.Task.Launch")
```

<a id="sym-155612"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 30 · function

```
ILauncherProfileUATCommandRef ProjectLauncher::FBuildCookRunLaunchExtension::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

AST · строки 30–38

```
32 Объявляет — ILauncherProfileBuildCookRunRef BuildCookRun = InProfile->FindOrAddBuildCookRunCommand( nullptr, GetInternalName() );
34 Вызывает InModel->SetDefaults(InProfile, BuildCookRun)
36 Возвращает BuildCookRun
```

<a id="sym-155613"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 40 · function

```
const TCHAR * ProjectLauncher::FBuildCookRunLaunchExtension::GetInternalName() const
```

Возвращает результат TEXT с аргументами "BuildCookRun". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("BuildCookRun")
```

<a id="sym-155614"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 45 · function

```
FText ProjectLauncher::FBuildCookRunLaunchExtension::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "BuildCookRunExtensionName", "Build, Cook & Run". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("BuildCookRunExtensionName", "Build, Cook & Run")
```

<a id="sym-155615"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 50 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ProjectLauncher::FBuildCookRunLaunchExtension::CreateInstanceForProfile(FLaunchExtensionInstance::FArgs & InArgs)
```

AST · строки 50–53

```
52 Возвращает MakeShared<FBuildCookRunLaunchExtensionInstance>(InArgs)
```

<a id="sym-155616"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::CanBeCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/BuildCookRunLaunchExtension.cpp, строка 55 · function

```
bool ProjectLauncher::FBuildCookRunLaunchExtension::CanBeCreated(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

AST · строки 55–59

```
58 Возвращает !InModel->IsBasicLaunchProfile(InProfile)
```

<a id="sym-155617"></a>

## ProjectLauncher::FCmdLineParametersExtension::FCmdLineParametersExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 12 · function

```
ProjectLauncher::FCmdLineParametersExtension::FCmdLineParametersExtension(const FArgs & InArgs)
```

AST · строки 12–25

```
13 Инициализирует — : Profile(InArgs.ExtensionInstance->GetProfile()) , Model(InArgs.Model) , Extension(InArgs.ExtensionInstance->GetExtension()) , ExtensionInstance(InArgs.ExtensionInstance) , SetCommandLineDelegate(InArgs.SetCommandLine) , GetCommandLineDelegate(InArgs.GetCommandLine) , TypeName(InArgs.TypeName)
21 Вызывает check(SetCommandLineDelegate.IsSet())
22 Вызывает check(GetCommandLineDelegate.IsSet())
24 Вызывает Profile->OnProjectChanged().AddRaw( this, &FCmdLineParametersExtension::OnProjectChanged)
```

<a id="sym-155618"></a>

## ProjectLauncher::FCmdLineParametersExtension::~FCmdLineParametersExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 27 · function

```
ProjectLauncher::FCmdLineParametersExtension::~FCmdLineParametersExtension()
```

AST · строки 27–30

```
29 Вызывает Profile->OnProjectChanged().RemoveAll(this)
```

<a id="sym-155619"></a>

## ProjectLauncher::FCmdLineParametersExtension::SetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 32 · function

```
void ProjectLauncher::FCmdLineParametersExtension::SetCommandLine(const FString & InCommandLine)
```

AST · строки 32–36

```
34 Вызывает SetCommandLineDelegate(InCommandLine)
35 Вызывает ExtensionInstance->BroadcastPropertyChanged()
```

<a id="sym-155620"></a>

## ProjectLauncher::FCmdLineParametersExtension::GetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 38 · function

```
FString ProjectLauncher::FCmdLineParametersExtension::GetCommandLine() const
```

Возвращает результат GetCommandLineDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetCommandLineDelegate()
```

<a id="sym-155621"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 46 · function

```
void ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu(FMenuBuilder & MenuBuilder,uint64 InstanceID,const FString & TypeName,TSharedRef<FModel> Model,TSharedRef<FLaunchExtensionInstance> ExtensionInstance,const FLaunchProfileTreeNode::FSetString & SetValue,const FLaunchProfileTreeNode::FGetString & GetValue)
```

AST · строки 46–124

```
48 Объявляет — ProjectLauncher::ICmdLineParametersExtensionFactory* CmdLineParametersFactory = ExtensionInstance->AsCmdLineParametersFactory();
49 Вызывает check(CmdLineParametersFactory)
52 Если (!GCmdLineParametersExtensions.Contains(InstanceID))
54   Вызывает GCmdLineParametersExtensions.Add(InstanceID)
56 Объявляет — TArray<TSharedRef<FCmdLineParametersExtension>>& CmdLineExtensions = GCmdLineParametersExtensions[InstanceID];
59 Объявляет — TSharedRef<FCmdLineParametersExtension>* CmdLineExtensionPtr = CmdLineExtensions.FindByPredicate( [ExtensionInstance]( const TSharedRef<FCmdLineParametersExtension>& CmdLineParametersInstance ) { return CmdLineParametersInstance->GetExtensionInstance() == ExtensionInstance; });
63 Объявляет — TSharedPtr<FCmdLineParametersExtension> CmdLineExtension;
64 Если (CmdLineExtensionPtr)
66   Записывает в CmdLineExtension значение (*CmdLineExtensionPtr)
68 Иначе
71   Объявляет — FCmdLineParametersExtension::FArgs Args { .Model = Model, .ExtensionInstance = ExtensionInstance, .SetCommandLine = SetValue, .GetCommandLine = GetValue, .TypeName = TypeName, };
80   Записывает в CmdLineExtension значение CmdLineParametersFactory->Create(Args)
81   Вызывает CmdLineExtensions.Add(CmdLineExtension.ToSharedRef())
85 Объявляет — TArray<FString> Parameters;
86 Вызывает CmdLineParametersFactory->GetCmdLineParameters(Parameters)
87 Если (Parameters.Num() > 0)
89   Объявляет — auto ToggleParameter = [CmdLineExtension]( FString Parameter ) { FString CommandLine = CmdLineExtension->GetCommandLine(); if (CmdLineUtils::IsParameterUsed(CommandLine, Parameter)) { CmdLineUtils::RemoveParameter(CommandLine, Parameter); } else { CmdLineUtils::AddParameter(CommandLine, Parameter); } CmdLineExtension->SetCommandLine(CommandLine); };
104   Перебор — for (const FString& Parameter : Parameters)
106     Объявляет — FText ParameterDisplayName = CmdLineParametersFactory->GetCmdLineParameterDisplayName(Parameter);
107     Объявляет — FText ParameterToolTip = FText::FromString(Parameter);
109     Вызывает MenuBuilder.AddMenuEntry( ParameterDisplayName, ParameterToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleParameter, Parameter), FCanExecuteAction(), FIsActionChecked::CreateLambda( [CmdLineExtension, Parameter]() { return CmdLineUtils::IsParameterUsed(CmdLineExtension->GetCommandLine(), Parameter); } ) ), NAME_None, EUserInterfaceActionType::Check)
123 Вызывает CmdLineExtension->CustomizeParametersSubmenu(MenuBuilder)
```

<a id="sym-155622"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu::__anonc5f440cf0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 60 · function

```
ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu::__anonc5f440cf0102( const TSharedRef<FCmdLineParametersExtension>& CmdLineParametersInstance )
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [ExtensionInstance]
61 Возвращает CmdLineParametersInstance->GetExtensionInstance() == ExtensionInstance
```

<a id="sym-155623"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu::__anonc5f440cf0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 90 · function

```
ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu::__anonc5f440cf0202( FString Parameter )
```

Лямбда AST · строки 90–101

```
89 Захват лямбды — [CmdLineExtension]
91 Объявляет — FString CommandLine = CmdLineExtension->GetCommandLine();
92 Если (CmdLineUtils::IsParameterUsed(CommandLine, Parameter))
94   Вызывает CmdLineUtils::RemoveParameter(CommandLine, Parameter)
96 Иначе
98   Вызывает CmdLineUtils::AddParameter(CommandLine, Parameter)
100 Вызывает CmdLineExtension->SetCommandLine(CommandLine)
```

<a id="sym-155624"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu::__anonc5f440cf0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 116 · function

```
ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu::__anonc5f440cf0302()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [CmdLineExtension, Parameter]
116 Возвращает CmdLineUtils::IsParameterUsed(CmdLineExtension->GetCommandLine(), Parameter)
```

<a id="sym-155625"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::Create

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 126 · function

```
TSharedRef<FCmdLineParametersExtension> ProjectLauncher::ICmdLineParametersExtensionFactory::Create(const FCmdLineParametersExtension::FArgs & InArgs)
```

AST · строки 126–129

```
128 Возвращает MakeShared<ProjectLauncher::FCmdLineParametersExtension>(InArgs)
```

<a id="sym-155626"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameterDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 131 · function

```
FText ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameterDisplayName(const FString & InParameter) const
```

Возвращает результат FText::FromString с аргументами InParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FText::FromString(InParameter)
```

<a id="sym-155627"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 136 · function

```
void ProjectLauncher::ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions(TSharedPtr<FLaunchExtensionInstance> Instance)
```

AST · строки 136–158

```
139 Объявляет — TSet<uint64> EmptyInstanceIDs;
140 Перебор — for (TTuple<uint64,TArray<TSharedRef<FCmdLineParametersExtension>>>& Pair : GCmdLineParametersExtensions)
142   Вызывает Pair.Value.RemoveAll( [Instance]( const TSharedRef<FCmdLineParametersExtension>& CmdLineParametersExtension ) { return CmdLineParametersExtension->GetExtensionInstance() == Instance; })
147   Если (Pair.Value.Num() == 0)
149     Вызывает EmptyInstanceIDs.Add(Pair.Key)
154 Перебор — for (uint64 EmptyInstanceID : EmptyInstanceIDs)
156   Вызывает GCmdLineParametersExtensions.Remove(EmptyInstanceID)
```

<a id="sym-155628"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions::__anonc5f440cf0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CmdLineParametersExtension.cpp, строка 143 · function

```
ProjectLauncher::ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions::__anonc5f440cf0402( const TSharedRef<FCmdLineParametersExtension>& CmdLineParametersExtension )
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [Instance]
144 Возвращает CmdLineParametersExtension->GetExtensionInstance() == Instance
```

<a id="sym-155629"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::FCustomUATCommandLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CustomUATCommandLaunchExtension.cpp, строка 11 · function

```
ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::FCustomUATCommandLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 11–14

```
12 Инициализирует — : FUATCommandLaunchExtensionInstanceBase(InArgs)
13 Пустое тело функции.
```

<a id="sym-155630"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CustomUATCommandLaunchExtension.cpp, строка 16 · function

```
void ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnAdded()
```

AST · строки 16–27

```
19 Объявляет — FModel::FUATCommandsDetail UATCommandsDetail;
20 Вызывает GetModel()->GetUATCommandsDetail(GetProfile(), UATCommandsDetail)
21 Вызывает UATCommand->SetOrder( UATCommandsDetail.MinOrder - 1 )
22 Вызывает UATCommand->SetDescription( GetExtension()->GetDisplayName().ToString() )
24 Вызывает OnUATCommandAdded(UATCommand)
26 Вызывает BroadcastPropertyChanged()
```

<a id="sym-155631"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CustomUATCommandLaunchExtension.cpp, строка 29 · function

```
void ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnRemoved()
```

AST · строки 29–35

```
31 Вызывает OnUATCommandRemoved(UATCommand)
32 Вызывает GetProfile()->RemoveUATCommand(UATCommand->GetInternalName())
34 Вызывает BroadcastPropertyChanged()
```

<a id="sym-155632"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CustomUATCommandLaunchExtension.cpp, строка 40 · function

```
void ProjectLauncher::FCustomUATCommandLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

Выполняет присваивание MenuEntry из FExtensionsMenuEntry::UATCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в MenuEntry значение FExtensionsMenuEntry::UATCommands
```

<a id="sym-155633"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtension::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/CustomUATCommandLaunchExtension.cpp, строка 45 · function

```
ILauncherProfileUATCommandRef ProjectLauncher::FCustomUATCommandLaunchExtension::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

AST · строки 45–48

```
47 Возвращает InProfile->FindOrAddUATCommand( nullptr, GetInternalName() )
```

<a id="sym-155634"></a>

## ProjectLauncher::GetProfileExtensionInstances

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 29 · function

```
TArray<TSharedPtr<FLaunchExtensionInstance>> ProjectLauncher::GetProfileExtensionInstances(ILauncherProfilePtr Profile)
```

AST · строки 29–41

```
32 Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>> ExtensionInstances;
34 Объявляет — FScopeLock Lock(&GExtensionsCS);
35 Если (GExtensionInstances.Contains(Profile))
37   Записывает в ExtensionInstances значение GExtensionInstances[Profile]
40 Возвращает ExtensionInstances
```

<a id="sym-155635"></a>

## ProjectLauncher::ShutdownLaunchExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 43 · function

```
void ProjectLauncher::ShutdownLaunchExtensions()
```

AST · строки 43–53

```
45 Если (!GExtensionsDestroyed)
47   Вызывает GExtensions.Reset()
48   Вызывает GExtensionInstances.Reset()
49   Вызывает GInstancesPerExtension.Reset()
51   Записывает в GExtensionsDestroyed значение true
```

<a id="sym-155636"></a>

## ProjectLauncher::RegisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 56 · function

```
void ProjectLauncher::RegisterExtension(TSharedRef<FLaunchExtension> Extension)
```

AST · строки 56–63

```
58 Вызывает check(!GExtensionsDestroyed)
60 Объявляет — FScopeLock Lock(&GExtensionsCS);
61 Вызывает GExtensions.Add(Extension)
62 Вызывает GInstancesPerExtension.Add(Extension)
```

<a id="sym-155637"></a>

## ProjectLauncher::UnregisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 65 · function

```
void ProjectLauncher::UnregisterExtension(TSharedRef<FLaunchExtension> Extension)
```

AST · строки 65–82

```
67 Если (!GExtensionsDestroyed)
69   Объявляет — FScopeLock Lock(&GExtensionsCS);
70   Вызывает GExtensions.Remove(Extension)
71   Вызывает GInstancesPerExtension.Remove(Extension)
73   Перебор — for (TTuple<ILauncherProfilePtr, TArray<TSharedPtr<FLaunchExtensionInstance>>>& Pair : GExtensionInstances)
75     Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>>& ExtensionInstances = Pair.Value;
76     Вызывает ExtensionInstances.RemoveAll( [Extension](TSharedPtr<FLaunchExtensionInstance> ExtensionInstance) { return ExtensionInstance->GetExtension() == Extension; })
```

<a id="sym-155638"></a>

## ProjectLauncher::UnregisterExtension::__anond12871ba0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 77 · function

```
ProjectLauncher::UnregisterExtension::__anond12871ba0102(TSharedPtr<FLaunchExtensionInstance> ExtensionInstance)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [Extension]
78 Возвращает ExtensionInstance->GetExtension() == Extension
```

<a id="sym-155639"></a>

## ProjectLauncher::ApplyExtensionVariables

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 85 · function

```
void ProjectLauncher::ApplyExtensionVariables(const ILauncherProfileRef & InProfile,FString & InOutCommandLine,TSharedRef<FModel> InModel,EBuildTargetType InBuildTargetType)
```

AST · строки 85–121

```
87 Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>> ExtensionInstances = GetProfileExtensionInstances(InProfile);
89 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : ExtensionInstances)
91   Если (ExtensionInstance.IsValid())
94     Объявляет — TArray<FString> Variables;
95     Если (ExtensionInstance->GetExtensionVariables(Variables))
97       Перебор — for (const FString& Variable : Variables)
99         Если (InOutCommandLine.Contains(Variable, ESearchCase::IgnoreCase))
101           Объявляет — FString VariableValue;
102           Если (ExtensionInstance->GetExtensionVariableValue( Variable, VariableValue ))
104             Вызывает InOutCommandLine.ReplaceInline( *Variable, *VariableValue, ESearchCase::IgnoreCase )
111     Если (InBuildTargetType == EBuildTargetType::Unknown)
113       Вызывает ExtensionInstance->CustomizeLaunchCommandLine( InOutCommandLine )
115     Иначе
117       Вызывает ExtensionInstance->CustomizeTargetLaunchCommandLine( InOutCommandLine, InBuildTargetType )
```

<a id="sym-155640"></a>

## ProjectLauncher::ApplyExtensionVariablesForUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 124 · function

```
void ProjectLauncher::ApplyExtensionVariablesForUATCommand(FUATCommandPostProcessParameters & InPostProcessParameters,TSharedRef<FModel> InModel)
```

AST · строки 124–156

```
126 Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>> ExtensionInstances = GetProfileExtensionInstances(InPostProcessParameters.Profile);
128 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : ExtensionInstances)
130   Если (ExtensionInstance.IsValid())
133     Объявляет — TArray<FString> Variables;
134     Если (ExtensionInstance->GetExtensionVariables(Variables))
136       Перебор — for (const FString& Variable : Variables)
138         Если (InPostProcessParameters.UATCommandLine.Contains(Variable, ESearchCase::IgnoreCase))
140           Объявляет — FString VariableValue;
141           Если (ExtensionInstance->GetExtensionVariableValue( Variable, VariableValue ))
143             Вызывает InPostProcessParameters.UATCommandLine.ReplaceInline( *Variable, *VariableValue, ESearchCase::IgnoreCase )
150     Объявляет — bool bKnownCommand = ExtensionInstance->CustomizeUATCommandLine( InPostProcessParameters.UATCommand, InPostProcessParameters.UATCommandLine );
153     Обновляет InPostProcessParameters.bShouldBeSkipped операцией &= с !bKnownCommand
```

<a id="sym-155641"></a>

## ProjectLauncher::RemoveExtensionInstancesForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 160 · function

```
void ProjectLauncher::RemoveExtensionInstancesForProfile(const ILauncherProfileRef & Profile)
```

AST · строки 160–186

```
162 Объявляет — FScopeLock Lock(&GExtensionsCS);
164 Если (GExtensionInstances.Contains(Profile))
166   Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>>& ExtensionInstances = GExtensionInstances.FindChecked(Profile.ToSharedPtr());
167   Перебор — for (TSharedPtr<FLaunchExtensionInstance>& ExtensionInstance : ExtensionInstances)
169     Если (ExtensionInstance->GetProfile() == Profile)
171       Вызывает ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions(ExtensionInstance)
175   Вызывает GExtensionInstances.Remove(Profile.ToSharedPtr())
178 Перебор — for (TTuple<TSharedPtr<FLaunchExtension>,TArray<TSharedPtr<FLaunchExtensionInstance>>>& Pair : GInstancesPerExtension)
180   Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>>& ExtensionInstances = Pair.Value;
181   Вызывает ExtensionInstances.RemoveAll( [Profile](TSharedPtr<FLaunchExtensionInstance> ExtensionInstance) { return ExtensionInstance->GetProfile() == Profile; })
```

<a id="sym-155642"></a>

## ProjectLauncher::RemoveExtensionInstancesForProfile::__anond12871ba0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 182 · function

```
ProjectLauncher::RemoveExtensionInstancesForProfile::__anond12871ba0202(TSharedPtr<FLaunchExtensionInstance> ExtensionInstance)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [Profile]
183 Возвращает ExtensionInstance->GetProfile() == Profile
```

<a id="sym-155643"></a>

## ProjectLauncher::FLaunchExtension::GetExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 190 · function

```
TArray<TSharedRef<FLaunchExtension>> ProjectLauncher::FLaunchExtension::GetExtensions()
```

AST · строки 190–201

```
192 Объявляет — FScopeLock Lock(&GExtensionsCS);
194 Объявляет — TArray<TSharedRef<FLaunchExtension>> Result;
195 Перебор — for ( const TSharedPtr<FLaunchExtension>& Extension : GExtensions)
197   Вызывает Result.Add(Extension.ToSharedRef())
200 Возвращает Result
```

<a id="sym-155644"></a>

## ProjectLauncher::FLaunchExtension::CreateExtensionInstancesForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 204 · function

```
TArray<TSharedPtr<FLaunchExtensionInstance>> ProjectLauncher::FLaunchExtension::CreateExtensionInstancesForProfile(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData)
```

AST · строки 204–275

```
206 Вызывает check(!GExtensionsDestroyed)
210 Объявляет — FScopeLock Lock(&GExtensionsCS);
211 Объявляет — const TArray<TSharedPtr<FLaunchExtensionInstance>>* ExistingInstances = GExtensionInstances.Find(InProfile.ToSharedPtr());
212 Если (ExistingInstances != nullptr)
214   Возвращает (*ExistingInstances)
219 Объявляет — TArray<TSharedPtr<FLaunchExtension>> Extensions;
221 Объявляет — FScopeLock Lock(&GExtensionsCS);
222 Записывает в Extensions значение GExtensions
226 Объявляет — TMap<FString,TArray<ILauncherProfileUATCommandRef>> UATCommandsByInternalName;
227 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : InProfile->GetUATCommands() )
229   Если (!UATCommandsByInternalName.Contains(UATCommand->GetUserTypeName()))
231     Вызывает UATCommandsByInternalName.Add(UATCommand->GetUserTypeName())
233   Вызывает UATCommandsByInternalName[UATCommand->GetUserTypeName()].Add(UATCommand)
238 Перебор — for (TSharedPtr<FLaunchExtension> Extension : Extensions)
240   Если (Extension->IsUATCommandManager())
242     Объявляет — const TArray<ILauncherProfileUATCommandRef>* UATCommandsPtr = UATCommandsByInternalName.Find(Extension->GetInternalName());
243     Если (UATCommandsPtr)
245       Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : (*UATCommandsPtr))
247         Вызывает CreateExtensionInstance(Extension.ToSharedRef(), InProfile, InModel, InOwnerTreeData, UATCommand.ToSharedPtr())
252   Иначе
254     Объявляет — const bool* ValuePtr = InProfile->GetCustomBoolProperties().Find( FString::Printf(TEXT("%s.Instantiated"), Extension->GetInternalName() ) );
255     Объявляет — bool bEnabled = ValuePtr && (*ValuePtr);
257     Если (Extension->IsAlwaysCreated(InProfile, InModel) || Extension->IsCreatedByDefault(InProfile, InModel) || bEnabled)
259       Вызывает CreateExtensionInstance(Extension.ToSharedRef(), InProfile, InModel, InOwnerTreeData)
266 Объявляет — FScopeLock Lock(&GExtensionsCS);
267 Объявляет — const TArray<TSharedPtr<FLaunchExtensionInstance>>* ExistingInstances = GExtensionInstances.Find(InProfile.ToSharedPtr());
268 Если (ExistingInstances != nullptr)
270   Возвращает (*ExistingInstances)
274 Возвращает TArray<TSharedPtr<FLaunchExtensionInstance>>()
```

<a id="sym-155645"></a>

## ProjectLauncher::FLaunchExtension::CreateExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 277 · function

```
TSharedPtr<FLaunchExtensionInstance> ProjectLauncher::FLaunchExtension::CreateExtensionInstance(TSharedRef<FLaunchExtension> InExtension,ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData,ILauncherProfileUATCommandPtr InUATCommand)
```

AST · строки 277–332

```
279 Вызывает check(!GExtensionsDestroyed)
281 Объявляет — TSharedPtr<FLaunchExtensionInstance> ExistingInstance = GetExtensionInstance(InExtension, InProfile);
282 Если (ExistingInstance.IsValid())
284   Возвращает ExistingInstance
287 Если (!InExtension->CanBeCreated(InProfile, InModel))
289   Возвращает nullptr
293 Объявляет — ILauncherProfileRef DefaultProfile = InModel->IsBasicLaunchProfile(InProfile) ? InModel->GetDefaultBasicLaunchProfile() : InModel->GetDefaultCustomLaunchProfile();
297 Объявляет — FLaunchExtensionInstance::FArgs Args { .Profile = InProfile, .DefaultProfile = DefaultProfile, .Model = InModel, .Extension = InExtension, .OwnerTreeData = InOwnerTreeData, .UATCommand = InUATCommand, };
306 Объявляет — TSharedPtr<FLaunchExtensionInstance> ExtensionInstance = InExtension->CreateInstanceForProfile(Args);
308 Если (ExtensionInstance.IsValid())
310   Вызывает ExtensionInstance->InternalInitialize()
313   Если (!InExtension->IsAlwaysCreated(InProfile, InModel) && !InExtension->IsUATCommandManager())
315     Вызывает InProfile->GetCustomBoolProperties().Add( FString::Printf(TEXT("%s.Instantiated"), InExtension->GetInternalName() ), true )
316     Вызывает ExtensionInstance->OnAdded()
321   Объявляет — FScopeLock Lock(&GExtensionsCS);
322   Если (!GExtensionInstances.Contains(InProfile.ToSharedPtr()))
324     Вызывает GExtensionInstances.Add(InProfile.ToSharedPtr())
326   Вызывает GExtensionInstances.FindChecked(InProfile.ToSharedPtr()).Add(ExtensionInstance)
327   Вызывает GInstancesPerExtension.FindChecked(InExtension.ToSharedPtr()).Add(ExtensionInstance)
331 Возвращает ExtensionInstance
```

<a id="sym-155646"></a>

## ProjectLauncher::FLaunchExtension::DestroyExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 334 · function

```
void ProjectLauncher::FLaunchExtension::DestroyExtensionInstance(TSharedRef<FLaunchExtensionInstance> InExtensionInstance,ILauncherProfileRef InProfile,TSharedRef<FModel> InModel)
```

AST · строки 334–355

```
336 Вызывает check(!GExtensionsDestroyed)
338 Объявляет — TSharedRef<FLaunchExtension> Extension = InExtensionInstance->GetExtension();
341 Вызывает check(!Extension->IsAlwaysCreated(InProfile, InModel))
343 Если (!Extension->IsUATCommandManager())
345   Вызывает InProfile->GetCustomBoolProperties().Add( FString::Printf(TEXT("%s.Instantiated"), Extension->GetInternalName() ), false )
349 Вызывает InExtensionInstance->OnRemoved()
351 Объявляет — FScopeLock Lock(&GExtensionsCS);
352 Вызывает GExtensionInstances.FindChecked(InProfile.ToSharedPtr()).Remove(InExtensionInstance)
353 Вызывает GInstancesPerExtension.FindChecked(Extension.ToSharedPtr()).Remove(InExtensionInstance)
```

<a id="sym-155647"></a>

## ProjectLauncher::FLaunchExtension::DestroyExtensionInstancesForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 357 · function

```
void ProjectLauncher::FLaunchExtension::DestroyExtensionInstancesForProfile(ILauncherProfilePtr InProfile)
```

AST · строки 357–363

```
359 Если (!GExtensionsDestroyed && InProfile.IsValid())
361   Вызывает RemoveExtensionInstancesForProfile(InProfile.ToSharedRef())
```

<a id="sym-155648"></a>

## ProjectLauncher::FLaunchExtension::GetExtensionInstances

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 365 · function

```
TArray<TSharedRef<FLaunchExtensionInstance>> ProjectLauncher::FLaunchExtension::GetExtensionInstances(TSharedRef<FLaunchExtension> InExtension,ILauncherProfileRef InProfile)
```

AST · строки 365–387

```
367 Вызывает check(!GExtensionsDestroyed)
369 Объявляет — FScopeLock Lock(&GExtensionsCS);
371 Объявляет — TArray<TSharedRef<FLaunchExtensionInstance>> Result;
373 Объявляет — const TArray<TSharedPtr<FLaunchExtensionInstance>>* InstancesForProfile = GExtensionInstances.Find(InProfile.ToSharedPtr());
374 Объявляет — const TArray<TSharedPtr<FLaunchExtensionInstance>>* InstancesForExtension = GInstancesPerExtension.Find(InExtension.ToSharedPtr());
375 Если (InstancesForProfile != nullptr && InstancesForExtension != nullptr)
377   Перебор — for (const TSharedPtr<FLaunchExtensionInstance>& ExtensionInstance : *InstancesForProfile)
379     Если (InstancesForExtension->Contains(ExtensionInstance))
381       Вызывает Result.Add(ExtensionInstance.ToSharedRef())
386 Возвращает MoveTemp(Result)
```

<a id="sym-155649"></a>

## ProjectLauncher::FLaunchExtension::GetExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 389 · function

```
TSharedPtr<FLaunchExtensionInstance> ProjectLauncher::FLaunchExtension::GetExtensionInstance(TSharedRef<FLaunchExtension> InExtension,ILauncherProfileRef InProfile)
```

AST · строки 389–403

```
391 Если (InExtension->IsUATCommandManager())
393   Возвращает nullptr
396 Объявляет — TArray<TSharedRef<FLaunchExtensionInstance>> ExtensionInstances = GetExtensionInstances(InExtension, InProfile);
397 Если (ExtensionInstances.Num() == 0)
399   Возвращает nullptr
401 Вызывает check(ExtensionInstances.Num() == 1)
402 Возвращает ExtensionInstances[0]
```

<a id="sym-155650"></a>

## ProjectLauncher::FLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 406 · function

```
void ProjectLauncher::FLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

Выполняет присваивание MenuEntry из FExtensionsMenuEntry::Default. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 406–409

```
408 Записывает в MenuEntry значение FExtensionsMenuEntry::Default
```

<a id="sym-155651"></a>

## ProjectLauncher::FLaunchExtension::GetIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 411 · function

```
FSlateIcon ProjectLauncher::FLaunchExtension::GetIcon() const
```

AST · строки 411–414

```
413 Возвращает FSlateIcon( FProjectLauncherStyle::GetStyleSetName(), "Icons.Plugins" )
```

<a id="sym-155652"></a>

## ProjectLauncher::FLaunchExtensionInstance::FLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 480 · function

```
ProjectLauncher::FLaunchExtensionInstance::FLaunchExtensionInstance(FArgs & InArgs)
```

AST · строки 480–489

```
481 Инициализирует — : Profile(InArgs.Profile) , DefaultProfile(InArgs.DefaultProfile) , Model(InArgs.Model) , Extension(InArgs.Extension) , OwnerTreeData(InArgs.OwnerTreeData)
487 Вызывает Profile->OnCustomValidation().AddRaw( this, &FLaunchExtensionInstance::OnCustomValidation)
488 Вызывает Profile->OnProjectChanged().AddRaw( this, &FLaunchExtensionInstance::OnProjectChanged)
```

<a id="sym-155653"></a>

## ProjectLauncher::FLaunchExtensionInstance::~FLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 491 · function

```
ProjectLauncher::FLaunchExtensionInstance::~FLaunchExtensionInstance()
```

AST · строки 491–495

```
493 Вызывает Profile->OnCustomValidation().RemoveAll(this)
494 Вызывает Profile->OnProjectChanged().RemoveAll(this)
```

<a id="sym-155654"></a>

## ProjectLauncher::FLaunchExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 497 · function

```
void ProjectLauncher::FLaunchExtensionInstance::InternalInitialize()
```

AST · строки 497–499

```
498 Пустое тело функции.
```

<a id="sym-155655"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 501 · function

```
void ProjectLauncher::FLaunchExtensionInstance::CustomizeTree()
```

AST · строки 501–504

```
503 Вызывает CustomizeTree(GetOwnerTreeData())
```

<a id="sym-155656"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 507 · function

```
void ProjectLauncher::FLaunchExtensionInstance::CustomizeTree(FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 507–509

```
508 Пустое тело функции.
```

<a id="sym-155657"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariables

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 511 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariables(TArray<FString> & OutVariables) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 511–514

```
513 Возвращает false
```

<a id="sym-155658"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariableValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 516 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariableValue(const FString & InParameter,FString & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 516–519

```
518 Возвращает false
```

<a id="sym-155659"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameterDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 521 · function

```
FText ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameterDisplayName(const FString & InParameter) const
```

Возвращает результат FText::FromString с аргументами InParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает FText::FromString(InParameter)
```

<a id="sym-155660"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameters

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 526 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameters(TArray<FString> & OutParameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 526–529

```
528 Возвращает false
```

<a id="sym-155661"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 531 · function

```
FString ProjectLauncher::FLaunchExtensionInstance::GetParameterValue(const FString & InParameter) const
```

AST с фрагментами · строки 531–536

```
533 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CmdLineUtils::GetParameterValue(GetCommandLine(), InParameter);
535 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155662"></a>

## ProjectLauncher::FLaunchExtensionInstance::UpdateParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 538 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::UpdateParameterValue(const FString & InParameter,const FString & NewValue)
```

AST с фрагментами · строки 538–550

```
540 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString CommandLine = GetCommandLine();
542 Если (CmdLineUtils::UpdateParameterValue(CommandLine, InParameter, NewValue))
544   Вызывает SetCommandLine(CommandLine)
545   Возвращает true
547 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
```

<a id="sym-155663"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetFinalParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 554 · function

```
FString ProjectLauncher::FLaunchExtensionInstance::GetFinalParameter(const FString & InParameter) const
```

AST с фрагментами · строки 554–559

```
556 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CmdLineUtils::GetFinalParameter(GetCommandLine(), InParameter);
558 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155664"></a>

## ProjectLauncher::FLaunchExtensionInstance::AddParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 561 · function

```
void ProjectLauncher::FLaunchExtensionInstance::AddParameter(const FString & InParameter)
```

AST с фрагментами · строки 561–568

```
563 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString CommandLine = GetCommandLine();
565 Вызывает CmdLineUtils::AddParameter(CommandLine, InParameter)
566 Вызывает SetCommandLine(CommandLine)
567 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155665"></a>

## ProjectLauncher::FLaunchExtensionInstance::RemoveParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 570 · function

```
void ProjectLauncher::FLaunchExtensionInstance::RemoveParameter(const FString & InParameter)
```

AST с фрагментами · строки 570–579

```
572 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString CommandLine = GetCommandLine();
574 Если (CmdLineUtils::RemoveParameter(CommandLine, InParameter))
576   Вызывает SetCommandLine(CommandLine)
578 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155666"></a>

## ProjectLauncher::FLaunchExtensionInstance::IsParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 582 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::IsParameterUsed(const FString & InParameter) const
```

AST с фрагментами · строки 582–587

```
584 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CmdLineUtils::IsParameterUsed(GetCommandLine(), InParameter);
586 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155667"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 589 · function

```
void ProjectLauncher::FLaunchExtensionInstance::SetParameterUsed(const FString & InParameter,bool bUsed)
```

AST с фрагментами · строки 589–596

```
591 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString CommandLine = GetCommandLine();
593 Вызывает CmdLineUtils::SetParameterUsed(CommandLine, InParameter, bUsed)
594 Вызывает SetCommandLine(CommandLine)
595 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155668"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 600 · function

```
FString ProjectLauncher::FLaunchExtensionInstance::GetCommandLine() const
```

AST с фрагментами · строки 600–605

```
602 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Profile->GetAdditionalCommandLineParameters();
604 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155669"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 607 · function

```
void ProjectLauncher::FLaunchExtensionInstance::SetCommandLine(const FString & CommandLine)
```

AST с фрагментами · строки 607–613

```
609 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Profile->SetAdditionalCommandLineParameters(CommandLine);
611 Вызывает BroadcastPropertyChanged()
612 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-155670"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetLaunchPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 615 · function

```
FName ProjectLauncher::FLaunchExtensionInstance::GetLaunchPlatformName() const
```

AST · строки 615–655

```
617 Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> Infos;
619 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
621   Перебор — for (const PlatformInfo::FTargetPlatformInfo* Info : GetModel()->GetPlatformInfos(BuildCookRun))
623     Вызывает Infos.AddUnique(Info)
627 Если (Infos.Num() == 0)
629   Возвращает NAME_None
631 Если (Infos.Num() == 1)
633   Возвращает Infos[0]->IniPlatformName
636 Объявляет — auto FindType = [Infos]( EBuildTargetType Type ) { for (const PlatformInfo::FTargetPlatformInfo* Info : Infos) { if (Info->PlatformType == Type) { return Info; } } return (const PlatformInfo::FTargetPlatformInfo*)nullptr; };
649 Объявляет — const PlatformInfo::FTargetPlatformInfo* Result = FindType(EBuildTargetType::Game);
650 Записывает в Result значение Result ? Result : FindType(EBuildTargetType::Client)
651 Записывает в Result значение Result ? Result : FindType(EBuildTargetType::Server)
652 Записывает в Result значение Result ? Result : FindType(EBuildTargetType::Editor)
654 Возвращает Result ? Result->IniPlatformName : NAME_None
```

<a id="sym-155671"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetLaunchPlatformName::__anond12871ba0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 637 · function

```
ProjectLauncher::FLaunchExtensionInstance::GetLaunchPlatformName::__anond12871ba0402( EBuildTargetType Type )
```

Лямбда AST · строки 637–647

```
636 Захват лямбды — [Infos]
638 Перебор — for (const PlatformInfo::FTargetPlatformInfo* Info : Infos)
640   Если (Info->PlatformType == Type)
642     Возвращает Info
646 Возвращает (const PlatformInfo::FTargetPlatformInfo*)nullptr
```

<a id="sym-155672"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 657 · function

```
FString ProjectLauncher::FLaunchExtensionInstance::GetConfigString(EConfig Config,const TCHAR * Name,const TCHAR * DefaultValue) const
```

AST · строки 657–671

```
659 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
661 Если (Config == EConfig::PerProfile)
663   Объявляет — const FString* ValuePtr = Profile->GetCustomStringProperties().Find( KeyName );
664   Возвращает ValuePtr ? *ValuePtr : DefaultValue
666 Иначе
668   Объявляет — FString Value;
669   Возвращает GConfig->GetString( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() ) ? Value : DefaultValue
```

<a id="sym-155673"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 673 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::GetConfigBool(EConfig Config,const TCHAR * Name,bool DefaultValue) const
```

AST · строки 673–688

```
675 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
677 Если (Config == EConfig::PerProfile)
679   Объявляет — const bool* ValuePtr = Profile->GetCustomBoolProperties().Find( KeyName );
680   Возвращает ValuePtr ? *ValuePtr : DefaultValue
683 Иначе
685   Объявляет — bool Value;
686   Возвращает GConfig->GetBool( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() ) ? Value : DefaultValue
```

<a id="sym-155674"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 690 · function

```
int32 ProjectLauncher::FLaunchExtensionInstance::GetConfigInteger(EConfig Config,const TCHAR * Name,int32 DefaultValue) const
```

AST · строки 690–705

```
692 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
694 Если (Config == EConfig::PerProfile)
696   Объявляет — const FString* ValuePtr = Profile->GetCustomStringProperties().Find( KeyName );
697   Возвращает ValuePtr ? FCString::Atoi(ValuePtr->GetCharArray().GetData()) : DefaultValue
700 Иначе
702   Объявляет — int32 Value;
703   Возвращает GConfig->GetInt( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() ) ? Value : DefaultValue
```

<a id="sym-155675"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 707 · function

```
float ProjectLauncher::FLaunchExtensionInstance::GetConfigFloat(EConfig Config,const TCHAR * Name,float DefaultValue) const
```

AST · строки 707–722

```
709 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
711 Если (Config == EConfig::PerProfile)
713   Объявляет — const FString* ValuePtr = Profile->GetCustomStringProperties().Find( KeyName );
714   Возвращает ValuePtr ? FCString::Atof(ValuePtr->GetCharArray().GetData()) : DefaultValue
717 Иначе
719   Объявляет — float Value;
720   Возвращает GConfig->GetFloat( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() ) ? Value : DefaultValue
```

<a id="sym-155676"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 725 · function

```
void ProjectLauncher::FLaunchExtensionInstance::SetConfigString(EConfig Config,const TCHAR * Name,const FString & Value) const
```

AST · строки 725–738

```
727 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
729 Если (Config == EConfig::PerProfile)
731   Вызывает Profile->GetCustomStringProperties().Add(KeyName, Value)
732   Вызывает BroadcastPropertyChanged()
734 Иначе
736   Вызывает GConfig->SetString( Model->GetConfigSection(), *KeyName, *Value, Model->GetConfigIni() )
```

<a id="sym-155677"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 740 · function

```
void ProjectLauncher::FLaunchExtensionInstance::SetConfigBool(EConfig Config,const TCHAR * Name,const bool & Value) const
```

AST · строки 740–753

```
742 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
744 Если (Config == EConfig::PerProfile)
746   Вызывает Profile->GetCustomBoolProperties().Add(KeyName, Value)
747   Вызывает BroadcastPropertyChanged()
749 Иначе
751   Вызывает GConfig->SetBool( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() )
```

<a id="sym-155678"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 755 · function

```
void ProjectLauncher::FLaunchExtensionInstance::SetConfigInteger(EConfig Config,const TCHAR * Name,const int32 & Value) const
```

AST · строки 755–768

```
757 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
759 Если (Config == EConfig::PerProfile)
761   Вызывает Profile->GetCustomStringProperties().Add(KeyName, ::LexToString(Value) )
762   Вызывает BroadcastPropertyChanged()
764 Иначе
766   Вызывает GConfig->SetInt( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() )
```

<a id="sym-155679"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 770 · function

```
void ProjectLauncher::FLaunchExtensionInstance::SetConfigFloat(EConfig Config,const TCHAR * Name,const float & Value) const
```

AST · строки 770–783

```
772 Объявляет — FString KeyName = GetConfigKeyName(Config, Name);
774 Если (Config == EConfig::PerProfile)
776   Вызывает Profile->GetCustomStringProperties().Add(KeyName, ::LexToString(Value) )
777   Вызывает BroadcastPropertyChanged()
779 Иначе
781   Вызывает GConfig->SetFloat( Model->GetConfigSection() , *KeyName, Value, Model->GetConfigIni() )
```

<a id="sym-155680"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigKeyName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 785 · function

```
FString ProjectLauncher::FLaunchExtensionInstance::GetConfigKeyName(EConfig Config,const TCHAR * Name) const
```

AST · строки 785–804

```
787 Выбор ветви — switch (Config)
789   Ветка EConfig::PerProfile
790   Ветка EConfig::User_Common
792     Возвращает FString::Printf(TEXT("%s.%s"), GetInternalName(), Name )
795   Ветка EConfig::User_PerProfile
797     Объявляет — FGuid ProfileId = Profile->GetId();
798     Возвращает FString::Printf(TEXT("%s.%s.%s"), GetInternalName(), *ProfileId.ToString(), Name )
802 Вызывает checkNoEntry()
803 Возвращает Name
```

<a id="sym-155681"></a>

## ProjectLauncher::FLaunchExtensionInstance::BroadcastPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 806 · function

```
void ProjectLauncher::FLaunchExtensionInstance::BroadcastPropertyChanged() const
```

Передаёт управление PropertyChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 806–809

```
808 Вызывает PropertyChangedDelegate.Broadcast()
```

<a id="sym-155682"></a>

## ProjectLauncher::FLaunchExtensionInstance::RequestTreeRefresh

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 811 · function

```
void ProjectLauncher::FLaunchExtensionInstance::RequestTreeRefresh()
```

Передаёт управление OwnerTreeData.RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает OwnerTreeData.RequestTreeRefresh()
```

<a id="sym-155683"></a>

## ProjectLauncher::FLaunchExtensionInstance::RequestFullTreeRebuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 816 · function

```
void ProjectLauncher::FLaunchExtensionInstance::RequestFullTreeRebuild()
```

Передаёт управление OwnerTreeData.RequestFullTreeRebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 816–819

```
818 Вызывает OwnerTreeData.RequestFullTreeRebuild()
```

<a id="sym-155684"></a>

## ProjectLauncher::FLaunchExtensionInstance::AddDefaultHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 821 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchExtensionInstance::AddDefaultHeading(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData) const
```

Границы Ctags · строки 821–825

```
823 Возвращает ProfileTreeData.GetHeading(FLaunchProfileTreeData::GeneralSettingsSectionName) .AddSubHeading(GetInternalName(), Extension->GetDisplayName(), INT32_MAX )
```

<a id="sym-155685"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 827 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::CustomizeUATCommandLine(const ILauncherProfileUATCommandRef & InUATCommand,FString & InOutCommandLine)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 827–830

```
829 Возвращает false
```

<a id="sym-155686"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 832 · function

```
void ProjectLauncher::FLaunchExtensionInstance::OnPropertyChanged()
```

AST · строки 832–834

```
833 Пустое тело функции.
```

<a id="sym-155687"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnCustomValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 836 · function

```
void ProjectLauncher::FLaunchExtensionInstance::OnCustomValidation()
```

Передаёт управление OnValidateProfile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 836–839

```
838 Вызывает OnValidateProfile()
```

<a id="sym-155688"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 841 · function

```
const TCHAR * ProjectLauncher::FLaunchExtensionInstance::GetInternalName() const
```

Возвращает результат Extension->GetInternalName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–844

```
843 Возвращает Extension->GetInternalName()
```

<a id="sym-155689"></a>

## ProjectLauncher::FLaunchExtensionInstance::BroadcastEvent

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 846 · function

```
void ProjectLauncher::FLaunchExtensionInstance::BroadcastEvent(const FString & EventName,void * EventData)
```

AST · строки 846–857

```
848 Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>> ExtensionInstances = GetProfileExtensionInstances(Profile);
849 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : ExtensionInstances)
852   Если (ExtensionInstance.IsValid() && ExtensionInstance.Get() != this && ExtensionInstance->GetProfile() == GetProfile())
854     Вызывает ExtensionInstance->HandleEventCallback(FString::Printf(TEXT("%s_%s"), GetInternalName(), *EventName), EventData)
```

<a id="sym-155690"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetProfileExtensionInstancesByName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/LaunchExtension.cpp, строка 859 · function

```
TArray<TSharedPtr<FLaunchExtensionInstance>> ProjectLauncher::FLaunchExtensionInstance::GetProfileExtensionInstancesByName(const FString & InternalName,ILauncherProfileRef InProfile)
```

AST · строки 859–875

```
861 Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>> ExtensionInstances = GetProfileExtensionInstances(InProfile);
862 Объявляет — TArray<TSharedPtr<FLaunchExtensionInstance>> MatchedExtensionInstances;
863 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : ExtensionInstances)
865   Если (ExtensionInstance.IsValid())
867     Объявляет — TSharedRef<FLaunchExtension> Extension = ExtensionInstance->GetExtension();
868     Если (FString(Extension->GetInternalName()) == InternalName)
870       Вызывает MatchedExtensionInstances.Add(ExtensionInstance)
874 Возвращает MatchedExtensionInstances
```

<a id="sym-155691"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::FUATCommandLaunchExtensionInstanceBase

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 10 · function

```
ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::FUATCommandLaunchExtensionInstanceBase(FArgs & InArgs)
```

AST · строки 10–14

```
11 Инициализирует — : FLaunchExtensionInstance(InArgs) , UATCommand(InArgs.UATCommand.ToSharedRef())
13 Пустое тело функции.
```

<a id="sym-155692"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::ManagesUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 16 · function

```
bool ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::ManagesUATCommand(const ILauncherProfileUATCommandRef & InUATCommand) const
```

Результат определяет оператор == для левого операнда UATCommand и правого операнда InUATCommand.

AST · строки 16–19

```
18 Возвращает UATCommand == InUATCommand
```

<a id="sym-155693"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 21 · function

```
ILauncherProfileUATCommandPtr ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetUATCommand() const
```

AST · строки 21–24

```
23 Возвращает UATCommand
```

<a id="sym-155694"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::OnCustomValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 26 · function

```
void ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::OnCustomValidation()
```

AST · строки 26–32

```
28 Если (UATCommand->IsEnabled())
30   Вызывает OnValidateProfile()
```

<a id="sym-155695"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 35 · function

```
bool ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::CustomizeUATCommandLine(const ILauncherProfileUATCommandRef & InUATCommand,FString & InOutCommandLine)
```

AST · строки 35–44

```
37 Если (InUATCommand == UATCommand)
39   Вызывает CustomizeUATCommandLine(InOutCommandLine)
40   Возвращает true
43 Возвращает false
```

<a id="sym-155696"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::AddDefaultHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 47 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::AddDefaultHeading(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData) const
```

Возвращает результат ProfileTreeData.FindOrAddHeading с аргументами UATCommand, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает ProfileTreeData.FindOrAddHeading(UATCommand, true)
```

<a id="sym-155697"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 52 · function

```
const TCHAR * ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetInternalName() const
```

Возвращает результат UATCommand->GetInternalName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UATCommand->GetInternalName()
```

<a id="sym-155698"></a>

## ProjectLauncher::FUATCommandLaunchExtensionBase::CreateUATCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Extension/UATCommandLaunchExtension.cpp, строка 59 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ProjectLauncher::FUATCommandLaunchExtensionBase::CreateUATCommandExtensionInstance(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData)
```

AST · строки 59–66

```
61 Объявляет — ILauncherProfileUATCommandRef NewUATCommand = CreateUATCommand(InProfile, InModel);
62 Объявляет — TSharedPtr<FLaunchExtensionInstance> ExtensionInstance = FLaunchExtension::CreateExtensionInstance(AsShared(), InProfile, InModel, InOwnerTreeData, NewUATCommand.ToSharedPtr());
63 Вызывает ExtensionInstance->OnAdded()
65 Возвращает ExtensionInstance
```

<a id="sym-155699"></a>

## ProjectLauncher::FModel::FModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 45 · function

```
ProjectLauncher::FModel::FModel(const TSharedRef<ITargetDeviceProxyManager> & InDeviceProxyManager,const TSharedRef<ILauncher> & InLauncher,const TSharedRef<ILauncherProfileManager> & InProfileManager)
```

AST · строки 45–50

```
46 Инициализирует — : DeviceProxyManager(InDeviceProxyManager) , Launcher(InLauncher) , ProfileManager(InProfileManager)
49 Пустое тело функции.
```

<a id="sym-155700"></a>

## ProjectLauncher::FModel::Init

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 52 · function

```
void ProjectLauncher::FModel::Init()
```

AST · строки 52–107

```
55 Записывает в ConfigFileName значение FPaths::EngineSavedDir() / TEXT("Config") / TEXT("ProjectLauncher") / TEXT("UserSettings.ini")
56 Вызывает FConfigContext::ReadSingleIntoGConfig().Load(*ConfigFileName)
57 Вызывает LoadConfig()
60 Вызывает ProfileManager->OnPostProcessLaunchCommandLine().AddRaw( this, &FModel::OnModifyLaunchCommandLine )
61 Вызывает ProfileManager->OnPostProcessUATCommandLine().AddRaw( this, &FModel::OnModifyUATCommandLine )
63 Вызывает ProfileManager->OnProfileAdded().AddRaw(this, &FModel::HandleProfileManagerProfileAdded)
64 Вызывает ProfileManager->OnProfileRemoved().AddRaw(this, &FModel::HandleProfileManagerProfileRemoved)
65 Вызывает ProfileManager->OnProjectChanged().AddRaw(this, &FModel::HandleProfileManagerFallbackProjectChanged)
67 Вызывает DeviceProxyManager->OnProxyAdded().AddRaw(this, &FModel::HandleDeviceProxyAdded)
68 Вызывает DeviceProxyManager->OnProxyRemoved().AddRaw(this, &FModel::HandleDeviceProxyRemoved)
70 Вызывает ProjectSettingsReady.AddRaw(this, &FModel::HandleProjectSettingsReady)
74 Если (GIsEditor && FPaths::IsProjectFilePathSet())
76   Вызывает ProfileManager->SetProjectPath(FPaths::GetProjectFilePath())
78 Вызывает GetProjectSettings(ProfileManager->GetProjectPath(), false)
81 Записывает в BasicLaunchProfile значение CreateBasicLaunchProfile()
82 Записывает в bHasSetBasicLaunchProfilePlatform значение (BasicLaunchProfile->GetFirstBuildCookRun()->GetDeployedDeviceGroup()->GetDeviceIDs().Num() > 0)
84 Записывает в AllProfiles значение ProfileManager->GetAllProfiles()
85 Перебор — for (const ILauncherProfilePtr& Profile : AllProfiles)
87   Вызывает Profile->OnProjectChanged().AddRaw(this, &FModel::HandleProfileProjectChanged, Profile)
89   Вызывает Profile->SetBuildUAT(false)
92 Вызывает AllProfiles.Add(BasicLaunchProfile)
93 Вызывает SortProfiles()
95 Записывает в DefaultBasicLaunchProfile значение CreateBasicLaunchProfile()
96 Записывает в DefaultCustomLaunchProfile значение CreateCustomProfile(TEXT("DefaultCustomProfile"))
98 Объявляет — FString LastProfileId;
99 Если (GConfig->GetString(GetConfigSection(), LastProfileKey, LastProfileId, GetConfigIni()))
101   Объявляет — ILauncherProfilePtr LastProfile = ProfileManager->GetProfile(FGuid(LastProfileId));
102   Если (LastProfile.IsValid())
104     Вызывает SelectProfile(LastProfile)
```

<a id="sym-155701"></a>

## ProjectLauncher::ShutdownLaunchExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 111 · prototype

```
void ProjectLauncher::ShutdownLaunchExtensions()
```

[Разбор связанной реализации](symbols-0156.md#sym-155635)

<a id="sym-155702"></a>

## ProjectLauncher::FModel::~FModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 113 · function

```
ProjectLauncher::FModel::~FModel()
```

AST · строки 113–141

```
115 Перебор — for (TPair<FString, FProjectSettings>& Pair : CachedProjectSettings)
117   Вызывает FPlatformProcess::ReturnSynchEventToPool(Pair.Value.Pending)
118   Операция — delete Pair.Value.Config
121 Перебор — for (const ILauncherProfilePtr& Profile : AllProfiles)
123   Вызывает Profile->OnProjectChanged().RemoveAll(this)
126 Вызывает ProfileManager->OnPostProcessLaunchCommandLine().RemoveAll(this)
127 Вызывает ProfileManager->OnPostProcessUATCommandLine().RemoveAll(this)
129 Вызывает ProfileManager->OnProfileAdded().RemoveAll(this)
130 Вызывает ProfileManager->OnProfileRemoved().RemoveAll(this)
131 Вызывает ProfileManager->OnProjectChanged().RemoveAll(this)
134 Вызывает DeviceProxyManager->OnProxyAdded().RemoveAll(this)
135 Вызывает DeviceProxyManager->OnProxyRemoved().RemoveAll(this)
137 Вызывает SaveConfig()
140 Вызывает ShutdownLaunchExtensions()
```

<a id="sym-155703"></a>

## ProjectLauncher::FModel::SelectProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 144 · function

```
void ProjectLauncher::FModel::SelectProfile(const ILauncherProfilePtr & NewProfile)
```

AST · строки 144–164

```
146 Если (SelectedProfile != NewProfile)
148   Объявляет — ILauncherProfilePtr PreviousProfile = SelectedProfile;
149   Записывает в SelectedProfile значение NewProfile
152   Если (SelectedProfile.IsValid())
154     Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : SelectedProfile->GetBuildCookRunCommands())
156       Вызывает EnsureValidBuildTarget(SelectedProfile.ToSharedRef(), BuildCookRun)
159     Вызывает GConfig->SetString(GetConfigSection(), LastProfileKey, *LexToString(SelectedProfile->GetId()), GetConfigIni())
162   Вызывает ProfileSelectedDelegate.Broadcast(SelectedProfile, PreviousProfile)
```

<a id="sym-155704"></a>

## ProjectLauncher::FModel::GetProfileType

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 167 · function

```
EProfileType ProjectLauncher::FModel::GetProfileType(const ILauncherProfileRef & Profile) const
```

AST · строки 167–181

```
169 Если (IsAdvancedProfile(Profile))
171   Возвращает EProfileType::Advanced
173 Иначе
173   Если (Profile == BasicLaunchProfile)
175     Возвращает EProfileType::Basic
177   Иначе
179     Возвращает EProfileType::Custom
```

<a id="sym-155705"></a>

## ProjectLauncher::FModel::IsAdvancedProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 183 · function

```
bool ProjectLauncher::FModel::IsAdvancedProfile(const ILauncherProfileRef & Profile) const
```

AST · строки 183–196

```
185 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
187   Если (BuildCookRun->GetPackagingMode() == ELauncherProfilePackagingModes::SharedRepository || BuildCookRun->GetDeploymentMode() == ELauncherProfileDeploymentModes::CopyRepository || BuildCookRun->GetLaunchMode() == ELauncherProfileLaunchModes::CustomRoles)
191     Возвращает true
195 Возвращает false
```

<a id="sym-155706"></a>

## ProjectLauncher::FModel::GetConfigSection

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 201 · function

```
const TCHAR * ProjectLauncher::FModel::GetConfigSection() const
```

Возвращает результат TEXT с аргументами "ProjectLauncher". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает TEXT("ProjectLauncher")
```

<a id="sym-155707"></a>

## ProjectLauncher::FModel::GetConfigIni

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 206 · function

```
const FString & ProjectLauncher::FModel::GetConfigIni() const
```

Границы Ctags · строки 206–209

```
208 Возвращает ConfigFileName
```

<a id="sym-155708"></a>

## ProjectLauncher::FModel::LoadConfig

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 211 · function

```
void ProjectLauncher::FModel::LoadConfig()
```

AST · строки 211–233

```
213 Если (!GIsEditor)
216   Объявляет — FString ProjectPath;
218   Если (FPaths::IsProjectFilePathSet())
220     Записывает в ProjectPath значение FPaths::GetProjectFilePath()
222   Иначе
222     Если (FGameProjectHelper::IsGameAvailable(FApp::GetProjectName()))
224       Записывает в ProjectPath значение FPaths::RootDir() / FApp::GetProjectName() / FApp::GetProjectName() + TEXT(".uproject")
226     Иначе
226       Если (GConfig != nullptr)
228         Вызывает GConfig->GetString(GetConfigSection(), TEXT("SelectedProjectPath"), ProjectPath, GetConfigIni())
231   Вызывает ProfileManager->SetProjectPath(ProjectPath)
```

<a id="sym-155709"></a>

## ProjectLauncher::FModel::SaveConfig

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 237 · function

```
void ProjectLauncher::FModel::SaveConfig()
```

AST · строки 237–244

```
239 Если (!GIsEditor && GConfig != nullptr && !FPaths::IsProjectFilePathSet() && !FGameProjectHelper::IsGameAvailable(FApp::GetProjectName()))
241   Объявляет — FString ProjectPath = ProfileManager->GetProjectPath();
242   Вызывает GConfig->SetString(GetConfigSection(), TEXT("SelectedProjectPath"), *ProjectPath, GetConfigIni())
```

<a id="sym-155710"></a>

## ProjectLauncher::FModel::GetPlatformInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 248 · function

```
const PlatformInfo::FTargetPlatformInfo * ProjectLauncher::FModel::GetPlatformInfo(const ILauncherProfilePtr & Profile)
```

AST · строки 248–257

```
250 Если (Profile.IsValid() && Profile->GetFirstBuildCookRun() && Profile->GetFirstBuildCookRun()->GetCookedPlatforms().Num() > 0)
252   Объявляет — FString SelectedPlatform = Profile->GetFirstBuildCookRun()->GetCookedPlatforms()[0];
253   Возвращает PlatformInfo::FindPlatformInfo(FName(SelectedPlatform))
256 Возвращает nullptr
```

<a id="sym-155711"></a>

## ProjectLauncher::FModel::GetPlatformInfos

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 259 · function

```
TArray<const PlatformInfo::FTargetPlatformInfo * > ProjectLauncher::FModel::GetPlatformInfos(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 259–272

```
261 Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> Result;
262 Перебор — for (const FString& Platform : BuildCookRun->GetCookedPlatforms())
264   Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(Platform));
265   Если (PlatformInfo != nullptr)
267     Вызывает Result.Add(PlatformInfo)
271 Возвращает MoveTemp(Result)
```

<a id="sym-155712"></a>

## ProjectLauncher::FModel::GetPlatformInfosForAllCommands

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 274 · function

```
TArray<const PlatformInfo::FTargetPlatformInfo * > ProjectLauncher::FModel::GetPlatformInfosForAllCommands(const ILauncherProfilePtr & Profile)
```

AST · строки 274–290

```
276 Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> Result;
278 Если (Profile.IsValid())
280   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
282     Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : GetPlatformInfos(BuildCookRun))
284       Вызывает Result.AddUnique(PlatformInfo)
289 Возвращает MoveTemp(Result)
```

<a id="sym-155713"></a>

## ProjectLauncher::FModel::GetPlatformInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 293 · function

```
const PlatformInfo::FTargetPlatformInfo * ProjectLauncher::FModel::GetPlatformInfo(FName PlatformName,const FTargetInfo & BuildTargetInfo)
```

AST · строки 293–324

```
295 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformName);
296 Если (PlatformInfo == nullptr)
298   Возвращает nullptr
302 Если (BuildTargetInfo.Name.IsEmpty() || PlatformInfo->PlatformType == BuildTargetInfo.Type)
304   Возвращает PlatformInfo
308 Если (PlatformInfo->VanillaInfo != nullptr)
310   Если (PlatformInfo->VanillaInfo->PlatformType == BuildTargetInfo.Type && PlatformInfo->VanillaInfo->PlatformFlavor == PlatformInfo->PlatformFlavor)
312     Возвращает PlatformInfo->VanillaInfo
314   Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfoFlavor : PlatformInfo->VanillaInfo->Flavors)
316     Если (PlatformInfoFlavor->PlatformType == BuildTargetInfo.Type && PlatformInfoFlavor->PlatformFlavor == PlatformInfo->PlatformFlavor)
318       Возвращает PlatformInfoFlavor
323 Возвращает nullptr
```

<a id="sym-155714"></a>

## ProjectLauncher::FModel::IsHostPlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 329 · function

```
bool ProjectLauncher::FModel::IsHostPlatform(const ILauncherProfilePtr & Profile)
```

AST · строки 329–338

```
331 Если (Profile.IsValid() && Profile->GetFirstBuildCookRun() && Profile->GetFirstBuildCookRun()->GetCookedPlatforms().Num() > 0)
333   Объявляет — FString SelectedPlatform = Profile->GetFirstBuildCookRun()->GetCookedPlatforms()[0];
334   Возвращает IsHostPlatform(FName(SelectedPlatform))
337 Возвращает false
```

<a id="sym-155715"></a>

## ProjectLauncher::FModel::IsHostPlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 340 · function

```
bool ProjectLauncher::FModel::IsHostPlatform(FName PlatformName)
```

AST · строки 340–350

```
342 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformName);
344 Если (PlatformInfo != nullptr && PlatformInfo->IniPlatformName == FPlatformProperties::IniPlatformName())
346   Возвращает true
349 Возвращает false
```

<a id="sym-155716"></a>

## ProjectLauncher::FModel::IsUsingRemotePlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 352 · function

```
bool ProjectLauncher::FModel::IsUsingRemotePlatform(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 352–363

```
354 Перебор — for (const FString& Platform : BuildCookRun->GetCookedPlatforms())
356   Если (!IsHostPlatform(FName(Platform)))
358     Возвращает true
362 Возвращает false
```

<a id="sym-155717"></a>

## ProjectLauncher::FModel::GetBuildTargetInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 367 · function

```
FTargetInfo ProjectLauncher::FModel::GetBuildTargetInfo(FString BuildTargetName,const FString & ProjectPath)
```

AST · строки 367–389

```
369 Если (BuildTargetName.IsEmpty())
371   Записывает в BuildTargetName значение GetProjectSettings(ProjectPath).DefaultBuildTargetName
374 Объявляет — FTargetInfo Result;
375 Если (!BuildTargetName.IsEmpty())
377   Объявляет — const TArray<FTargetInfo>& BuildTargets = FDesktopPlatformModule::Get()->GetTargetsForProject(ProjectPath);
378   Перебор — for (const FTargetInfo& BuildTarget : BuildTargets)
380     Если (BuildTarget.Name == BuildTargetName)
382       Записывает в Result значение BuildTarget
383       Выходит из ближайшего цикла или switch — break;
388 Возвращает MoveTemp(Result)
```

<a id="sym-155718"></a>

## ProjectLauncher::FModel::GetBuildTargetInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 391 · function

```
FTargetInfo ProjectLauncher::FModel::GetBuildTargetInfo(const ILauncherProfileRef & Profile)
```

AST с фрагментами · строки 391–398

```
393 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString& BuildTargetName = Profile->GetBuildTarget();
395 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FString& ProjectPath = Profile->GetProjectPath();
397 Возвращает GetBuildTargetInfo(BuildTargetName, ProjectPath)
```

<a id="sym-155719"></a>

## ProjectLauncher::FModel::GetBuildTargetInfos

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 400 · function

```
TArray<FTargetInfo> ProjectLauncher::FModel::GetBuildTargetInfos(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 400–416

```
402 Объявляет — const FString& ProjectPath = Profile->GetProjectPath();
403 Объявляет — const TArray<FString> BuildTargets = BuildCookRun->GetBuildTargets();
405 Объявляет — TArray<FTargetInfo> Result;
406 Если (BuildTargets.Num() == 0 || BuildTargets.Contains(FString()))
408   Вызывает Result.Add( GetBuildTargetInfo(FString(), ProjectPath) )
410 Иначе
410   Перебор — for (const FString& BuildTarget : BuildTargets)
412     Вызывает Result.Add( GetBuildTargetInfo(BuildTarget, ProjectPath) )
415 Возвращает MoveTemp(Result)
```

<a id="sym-155720"></a>

## ProjectLauncher::FModel::GetVanillaPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 419 · function

```
FString ProjectLauncher::FModel::GetVanillaPlatformName(const FString & PlatformName)
```

AST · строки 419–428

```
421 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(*PlatformName);
422 Если (PlatformInfo != nullptr && PlatformInfo->VanillaInfo != nullptr)
424   Возвращает PlatformInfo->VanillaInfo->Name.ToString()
427 Возвращает PlatformName
```

<a id="sym-155721"></a>

## ProjectLauncher::FModel::GetPlatformNameWithFlavor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 430 · function

```
FString ProjectLauncher::FModel::GetPlatformNameWithFlavor(const FString & PlatformName)
```

AST · строки 430–452

```
432 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(*PlatformName);
433 Если (PlatformInfo != nullptr && PlatformInfo->VanillaInfo != nullptr)
435   Если (PlatformInfo->IsFlavor())
437     Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformFlavorInfo : PlatformInfo->VanillaInfo->Flavors)
439       Если (PlatformFlavorInfo->PlatformFlavor == PlatformInfo->PlatformFlavor && PlatformFlavorInfo->PlatformType == EBuildTargetType::Game)
441         Возвращает PlatformFlavorInfo->Name.ToString()
445   Иначе
447     Возвращает PlatformInfo->VanillaInfo->Name.ToString()
451 Возвращает PlatformName
```

<a id="sym-155722"></a>

## ProjectLauncher::FModel::GetBuildTargetPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 454 · function

```
FString ProjectLauncher::FModel::GetBuildTargetPlatformName(const FString & PlatformName,const FTargetInfo & BuildTargetInfo)
```

AST · строки 454–464

```
456 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = ProjectLauncher::FModel::GetPlatformInfo(*PlatformName, BuildTargetInfo);
457 Если (PlatformInfo != nullptr)
459   Возвращает PlatformInfo->Name.ToString()
462 Возвращает PlatformName
```

<a id="sym-155723"></a>

## ProjectLauncher::FModel::SortProfiles

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 468 · function

```
void ProjectLauncher::FModel::SortProfiles()
```

AST · строки 468–485

```
470 Вызывает AllProfiles.Sort( [this](const ILauncherProfilePtr& ProfileA, const ILauncherProfilePtr& ProfileB ) { if (ProfileA == BasicLaunchProfile) { return true; } else if (ProfileB == BasicLaunchProfile) { return false; } else { return ProfileA->GetName() < ProfileB->GetName(); } })
```

<a id="sym-155724"></a>

## ProjectLauncher::FModel::SortProfiles::__anonf598bdf00102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 471 · function

```
ProjectLauncher::FModel::SortProfiles::__anonf598bdf00102(const ILauncherProfilePtr& ProfileA, const ILauncherProfilePtr& ProfileB )
```

Лямбда AST · строки 471–484

```
470 Захват лямбды — [this]
472 Если (ProfileA == BasicLaunchProfile)
474   Возвращает true
476 Иначе
476   Если (ProfileB == BasicLaunchProfile)
478     Возвращает false
480   Иначе
482     Возвращает ProfileA->GetName() < ProfileB->GetName()
```

<a id="sym-155725"></a>

## ProjectLauncher::FModel::HandleProfileManagerProfileAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 487 · function

```
void ProjectLauncher::FModel::HandleProfileManagerProfileAdded(const ILauncherProfileRef & Profile)
```

AST · строки 487–492

```
489 Вызывает AllProfiles.Add(Profile)
491 Вызывает Profile->OnProjectChanged().AddRaw(this, &FModel::HandleProfileProjectChanged, Profile.ToSharedPtr())
```

<a id="sym-155726"></a>

## ProjectLauncher::RemoveExtensionInstancesForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 494 · prototype

```
void ProjectLauncher::RemoveExtensionInstancesForProfile(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155641)

<a id="sym-155727"></a>

## ProjectLauncher::FModel::HandleProfileManagerProfileRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 497 · function

```
void ProjectLauncher::FModel::HandleProfileManagerProfileRemoved(const ILauncherProfileRef & Profile)
```

AST · строки 497–509

```
499 Вызывает Profile->OnProjectChanged().RemoveAll(this)
501 Вызывает RemoveExtensionInstancesForProfile(Profile)
503 Вызывает AllProfiles.Remove(Profile)
505 Если (Profile == SelectedProfile)
507   Вызывает SelectProfile(BasicLaunchProfile)
```

<a id="sym-155728"></a>

## ProjectLauncher::FModel::HandleProfileManagerFallbackProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 511 · function

```
void ProjectLauncher::FModel::HandleProfileManagerFallbackProjectChanged()
```

AST · строки 511–520

```
513 Если (SelectedProfile.IsValid() && !SelectedProfile->HasProjectSpecified() && AreProjectSettingsReady(SelectedProfile.ToSharedRef()))
515   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : SelectedProfile->GetBuildCookRunCommands())
517     Вызывает UpdateCookedPlatformsFromBuildTarget(SelectedProfile.ToSharedRef(), BuildCookRun)
```

<a id="sym-155729"></a>

## ProjectLauncher::FModel::HandleProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 522 · function

```
void ProjectLauncher::FModel::HandleProjectSettingsReady(const FString & ProjectPath)
```

AST · строки 522–528

```
524 Если (ProjectPath == ProfileManager->GetProjectPath())
526   Вызывает HandleProfileManagerFallbackProjectChanged()
```

<a id="sym-155730"></a>

## ProjectLauncher::FModel::HandleDeviceProxyAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 532 · function

```
void ProjectLauncher::FModel::HandleDeviceProxyAdded(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

AST · строки 532–539

```
534 Если (!bHasSetBasicLaunchProfilePlatform && DeviceProxy->HasTargetPlatform(FPlatformProperties::IniPlatformName()) && ensure(BasicLaunchProfile->GetFirstBuildCookRun().IsValid()))
536   Вызывает UpdatedCookedPlatformsFromDeployDeviceProxy(BasicLaunchProfile.ToSharedRef(), BasicLaunchProfile->GetFirstBuildCookRun().ToSharedRef(), DeviceProxy)
537   Записывает в bHasSetBasicLaunchProfilePlatform значение (BasicLaunchProfile->GetFirstBuildCookRun()->GetDeployedDeviceGroup()->GetDeviceIDs().Num() > 0)
```

<a id="sym-155731"></a>

## ProjectLauncher::FModel::HandleDeviceProxyRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 541 · function

```
void ProjectLauncher::FModel::HandleDeviceProxyRemoved(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

AST · строки 541–543

```
542 Пустое тело функции.
```

<a id="sym-155732"></a>

## ProjectLauncher::FModel::HandleProfileProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 545 · function

```
void ProjectLauncher::FModel::HandleProfileProjectChanged(ILauncherProfilePtr InProfile)
```

AST · строки 545–566

```
547 Если (InProfile.IsValid())
549   Объявляет — FString GlobalProjectPath;
550   Если (FPaths::IsProjectFilePathSet())
552     Записывает в GlobalProjectPath значение FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath())
555   Объявляет — FString ProjectPath = FPaths::ConvertRelativePathToFull(InProfile->GetProjectPath());
556   Если (!GlobalProjectPath.IsEmpty() && GlobalProjectPath == ProjectPath )
560   Иначе
563     Вызывает GetProjectSettings(InProfile->GetProjectPath(), false)
```

<a id="sym-155733"></a>

## ProjectLauncher::FModel::GetDeviceProxy

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 569 · function

```
TSharedPtr<ITargetDeviceProxy> ProjectLauncher::FModel::GetDeviceProxy(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 569–582

```
571 Объявляет — ILauncherDeviceGroupPtr DeployedDeviceGroup = BuildCookRun->GetDeployedDeviceGroup();
572 Если (DeployedDeviceGroup != nullptr && DeployedDeviceGroup->GetDeviceIDs().Num() > 0)
574   Объявляет — const FString& DeviceID = DeployedDeviceGroup->GetDeviceIDs()[0];
576   Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>("TargetDeviceServices");
578   Возвращает TargetDeviceServicesModule.GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(DeviceID)
581 Возвращает nullptr
```

<a id="sym-155734"></a>

## ProjectLauncher::FModel::CreateCustomProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 585 · function

```
ILauncherProfileRef ProjectLauncher::FModel::CreateCustomProfile(const TCHAR * Name)
```

AST · строки 585–603

```
588 Объявляет — ILauncherProfileRef Profile = ProfileManager->CreateUnsavedProfile(Name);
591 Если (!ProfileManager->GetProjectPath().IsEmpty())
593   Вызывает Profile->SetProjectPath(ProfileManager->GetProjectPath())
594   Вызывает Profile->SetProjectSpecified(true)
598 Вызывает check(Profile->GetFirstBuildCookRun().IsValid())
599 Объявляет — ILauncherProfileBuildCookRunRef BuildCookRun = Profile->GetFirstBuildCookRun().ToSharedRef();
600 Вызывает SetDefaults(Profile, BuildCookRun)
602 Возвращает Profile
```

<a id="sym-155735"></a>

## ProjectLauncher::FModel::SetDefaults

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 605 · function

```
void ProjectLauncher::FModel::SetDefaults(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 605–644

```
608 Объявляет — FProjectSettings ProjectSettings = GetProjectSettings(Profile->GetProjectPath());
609 Если (ProjectSettings.bUseZenStore && ProjectSettings.bAllowRemoteNetworkService)
611   Вызывает SetProfileContentScheme(EContentScheme::ZenStreaming, ProjectSettings, BuildCookRun )
613 Иначе
615   Вызывает SetProfileContentScheme(EContentScheme::PakFiles, ProjectSettings, BuildCookRun )
617 Вызывает BuildCookRun->SetBuildConfiguration(EBuildConfiguration::Development)
618 Вызывает BuildCookRun->SetLaunchMode(ELauncherProfileLaunchModes::DefaultRole)
619 Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::Auto)
625 Если (BuildCookRun->GetDeployedDeviceGroup() == nullptr)
627   Объявляет — ILauncherDeviceGroupRef DeployDeviceGroup = ProfileManager->AddNewDeviceGroup();
628   Вызывает BuildCookRun->SetDeployedDeviceGroup(DeployDeviceGroup)
631 Объявляет — TArray<TSharedPtr<ITargetDeviceProxy>> DeviceProxies;
632 Вызывает DeviceProxyManager->GetProxies(NAME_None, true, DeviceProxies)
634 Если (DeviceProxies.Num() > 0 && DeviceProxies[0].IsValid())
636   Вызывает UpdatedCookedPlatformsFromDeployDeviceProxy(Profile, BuildCookRun, DeviceProxies[0].ToSharedRef())
638 Иначе
640   Вызывает BuildCookRun->AddCookedPlatform(FPlatformProperties::IniPlatformName())
643 Вызывает EnsureValidBuildTarget(Profile, BuildCookRun)
```

<a id="sym-155736"></a>

## ProjectLauncher::FModel::CreateBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 646 · function

```
ILauncherProfileRef ProjectLauncher::FModel::CreateBasicLaunchProfile()
```

AST · строки 646–657

```
648 Объявляет — const FText BasicLaunchProfileName = LOCTEXT("BasicLaunchProfileName", "Basic Launch");
649 Объявляет — const FText BasicLaunchProfileDescription = LOCTEXT("BasicLaunchProfileDescription", "Use this profile to launch on a device with the recommended defaults");
651 Объявляет — ILauncherProfileRef Profile = CreateCustomProfile(*BasicLaunchProfileName.ToString());
652 Вызывает Profile->SetDescription(*BasicLaunchProfileDescription.ToString())
653 Вызывает Profile->SetProjectSpecified(false)
654 Вызывает Profile->GetFirstBuildCookRun()->SetBuildTargetSpecified(false)
656 Возвращает Profile
```

<a id="sym-155737"></a>

## ProjectLauncher::FModel::UpdateDeployDeviceProxyFromCookedPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 660 · function

```
void ProjectLauncher::FModel::UpdateDeployDeviceProxyFromCookedPlatforms(const ILauncherProfileRef & Profile)
```

AST · строки 660–711

```
662 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
664   Объявляет — ILauncherDeviceGroupPtr DeviceGroup = BuildCookRun->GetDeployedDeviceGroup();
665   Если (DeviceGroup.IsValid())
667     Объявляет — TSet<FString> DeviceIDs( DeviceGroup->GetDeviceIDs() );
669     Объявляет — TArray<FString> Platforms = BuildCookRun->GetCookedPlatforms();
671     Объявляет — TSet<FString> NewDeviceIDs;
672     Перебор — for ( const FString& DeviceID : DeviceIDs)
674       Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DeviceID);
675       Если (DeviceProxy.IsValid())
677         Объявляет — TArray<FName> Variants;
678         Вызывает DeviceProxy->GetVariants(Variants)
680         Перебор — for (const FString& Platform : Platforms)
682           Перебор — for( const FName& Variant : Variants)
684             Объявляет — FString TargetPlatformName = DeviceProxy->GetTargetPlatformName(Variant);
685             Если (Platform == TargetPlatformName)
687               Объявляет — const TSet<FString>& TargetDeviceIds = DeviceProxy->GetTargetDeviceIds(Variant);
688               Вызывает NewDeviceIDs.Append(TargetDeviceIds)
693       Иначе
695         Вызывает NewDeviceIDs.Add(DeviceID)
700     Если (NewDeviceIDs.Difference(DeviceIDs).Num() > 0 || DeviceIDs.Difference(NewDeviceIDs).Num() > 0)
702       Вызывает DeviceGroup->RemoveAllDevices()
704       Перебор — for (const FString& NewDeviceID : NewDeviceIDs)
706         Вызывает DeviceGroup->AddDevice(NewDeviceID)
```

<a id="sym-155738"></a>

## ProjectLauncher::FModel::UpdatedCookedPlatformsFromDeployDeviceProxy

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 713 · function

```
void ProjectLauncher::FModel::UpdatedCookedPlatformsFromDeployDeviceProxy(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun,TSharedPtr<ITargetDeviceProxy> DeviceProxy)
```

AST · строки 713–745

```
715 Если (DeviceProxy.IsValid())
717   Вызывает BuildCookRun->GetDeployedDeviceGroup()->RemoveAllDevices()
718   Вызывает BuildCookRun->GetDeployedDeviceGroup()->AddDevice(DeviceProxy->GetTargetDeviceId(NAME_None))
720 Иначе
720   Если (BuildCookRun->GetDeployedDeviceGroup()->GetNumDevices() > 0)
722     Записывает в DeviceProxy значение GetDeviceProxy(BuildCookRun)
725 Если (DeviceProxy.IsValid())
727   Вызывает BuildCookRun->ClearCookedPlatforms()
729   Объявляет — TArray<FTargetInfo> BuildTargetInfos = GetBuildTargetInfos(Profile, BuildCookRun);
730   Перебор — for (const FTargetInfo& BuildTargetInfo : BuildTargetInfos)
732     Объявляет — FString PlatformName = DeviceProxy->GetTargetPlatformName(NAME_None);
733     Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = GetPlatformInfo(*PlatformName, BuildTargetInfo);
735     Если (PlatformInfo != nullptr)
737       Вызывает BuildCookRun->AddCookedPlatform(PlatformInfo->Name.ToString())
739     Иначе
741       Вызывает BuildCookRun->AddCookedPlatform(DeviceProxy->GetTargetPlatformName(NAME_None))
```

<a id="sym-155739"></a>

## ProjectLauncher::FModel::UpdateCookedPlatformsFromBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 747 · function

```
void ProjectLauncher::FModel::UpdateCookedPlatformsFromBuildTarget(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 747–771

```
749 Объявляет — TArray<FTargetInfo> BuildTargetInfos = GetBuildTargetInfos(Profile, BuildCookRun);
751 Если (BuildTargetInfos.Num() != 1)
753   Завершает вызов без значения
755 Объявляет — const FTargetInfo& BuildTargetInfo = BuildTargetInfos[0];
757 Объявляет — TArray<FString> Platforms = BuildCookRun->GetCookedPlatforms();
758 Вызывает BuildCookRun->ClearCookedPlatforms()
759 Перебор — for (const FString& Platform : Platforms)
761   Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = GetPlatformInfo(*Platform, BuildTargetInfo);
762   Если (PlatformInfo != nullptr)
764     Вызывает BuildCookRun->AddCookedPlatform(PlatformInfo->Name.ToString())
766   Иначе
768     Вызывает BuildCookRun->AddCookedPlatform(Platform)
```

<a id="sym-155740"></a>

## ProjectLauncher::FModel::EnsureValidBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 774 · function

```
void ProjectLauncher::FModel::EnsureValidBuildTarget(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 774–788

```
776 Если (Profile->HasProjectSpecified() && AreProjectSettingsReady(Profile))
778   Объявляет — const FProjectSettings& ProjectSettings = GetProjectSettings(Profile);
779   Если (!ProjectSettings.FallbackDefaultBuildTarget.IsEmpty() && (BuildCookRun->GetBuildTargets().Num() == 0 || BuildCookRun->GetBuildTargets().Contains(FString())))
781     Вызывает BuildCookRun->ClearBuildTargets()
782     Вызывает BuildCookRun->AddBuildTarget(ProjectSettings.FallbackDefaultBuildTarget)
783     Вызывает BuildCookRun->SetBuildTargetSpecified(true)
785     Вызывает UpdateCookedPlatformsFromBuildTarget(Profile, BuildCookRun)
```

<a id="sym-155741"></a>

## ProjectLauncher::FModel::CloneCustomProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 791 · function

```
ILauncherProfilePtr ProjectLauncher::FModel::CloneCustomProfile(const ILauncherProfileRef & Profile)
```

AST · строки 791–832

```
794 Объявляет — FString ExistingProfileJson;
795 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ExistingProfileJson);
796 Вызывает Profile->Save(JsonWriter.Get())
797 Вызывает JsonWriter->Close()
800 Объявляет — TSharedPtr<FJsonObject> ProfileJsonObject;
801 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(ExistingProfileJson);
802 Если (FJsonSerializer::Deserialize(JsonReader, ProfileJsonObject) && ProfileJsonObject.IsValid())
805   Объявляет — ILauncherProfilePtr NewProfile = CreateCustomProfile(TEXT("Cloned"));
806   Если (NewProfile.IsValid() && NewProfile->Load(*ProfileJsonObject.Get()))
809     Вызывает NewProfile->AssignId(true)
812     Перебор — for (ILauncherProfileBuildCookRunRef NewBuildCookRun : NewProfile->GetBuildCookRunCommands())
814       Объявляет — ILauncherDeviceGroupRef DeployDeviceGroup = ProfileManager->AddNewDeviceGroup();
815       Вызывает NewBuildCookRun->SetDeployedDeviceGroup(DeployDeviceGroup)
817       Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = Profile->GetBuildCookRunCommand(NewBuildCookRun->GetInternalName());
818       Если (BuildCookRun.IsValid())
820         Перебор — for (const FString& DeviceID : BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs())
822           Вызывает DeployDeviceGroup->AddDevice(DeviceID)
827     Возвращает NewProfile
831 Возвращает nullptr
```

<a id="sym-155742"></a>

## ProjectLauncher::FModel::DetermineProfileContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 836 · function

```
EContentScheme ProjectLauncher::FModel::DetermineProfileContentScheme(const ILauncherProfileBuildCookRunRef & BuildCookRun) const
```

AST · строки 836–873

```
838 Если (BuildCookRun->GetCookMode() == ELauncherProfileCookModes::OnTheFly)
840   Возвращает EContentScheme::CookOnTheFly
842 Иначе
842   Если (BuildCookRun->IsUsingPreStagedBuild())
844     Возвращает EContentScheme::PreStagedBuild
846   Иначе
846     Если (BuildCookRun->GetPackagingMode() != ELauncherProfilePackagingModes::DoNotPackage)
848       Если (BuildCookRun->IsCreatingReleaseVersion() || BuildCookRun->IsGeneratingPatch() || BuildCookRun->IsCreatingDLC())
850         Возвращает EContentScheme::SubmissionPackage
852       Иначе
854         Возвращает EContentScheme::DevelopmentPackage
857     Иначе
857       Если (BuildCookRun->IsPackingWithUnrealPak())
859         Возвращает EContentScheme::PakFiles
861       Иначе
861         Если (BuildCookRun->IsUsingZenPakStreaming())
863           Возвращает EContentScheme::ZenPakStreaming
865         Иначе
865           Если (BuildCookRun->IsUsingZenStore())
867             Возвращает EContentScheme::ZenStreaming
869           Иначе
871             Возвращает EContentScheme::LooseFiles
```

<a id="sym-155743"></a>

## ProjectLauncher::FModel::SetProfileContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 877 · function

```
void ProjectLauncher::FModel::SetProfileContentScheme(EContentScheme ContentScheme,const FProjectSettings & ProjectSettings,const ILauncherProfileBuildCookRunRef & BuildCookRun,bool bWantToCook,ELauncherProfileDeploymentModes::Type DefaultDeploymentMode)
```

AST · строки 877–934

```
881 Объявляет — bool bPakFiles = (ContentScheme == EContentScheme::PakFiles || ContentScheme == EContentScheme::DevelopmentPackage || ContentScheme == EContentScheme::SubmissionPackage);
882 Объявляет — bool bUseZen = (ContentScheme == EContentScheme::ZenStreaming || ContentScheme == EContentScheme::ZenPakStreaming) || (ContentScheme != EContentScheme::LooseFiles && ProjectSettings.bUseZenStore);
884 Объявляет — bool bUseZenStreaming = (ContentScheme == EContentScheme::ZenStreaming);
885 Объявляет — bool bCOTF = (ContentScheme == EContentScheme::CookOnTheFly);
886 Объявляет — bool bPackage = (ContentScheme == EContentScheme::DevelopmentPackage || ContentScheme == EContentScheme::SubmissionPackage);
887 Объявляет — bool bZenPakStreaming = (ContentScheme == EContentScheme::ZenPakStreaming);
888 Объявляет — bool bSubmissionPackage = (ContentScheme == EContentScheme::SubmissionPackage);
889 Объявляет — bool bPreStagedBuild = (ContentScheme == EContentScheme::PreStagedBuild);
895 Вызывает BuildCookRun->SetUseZenStreaming(bUseZenStreaming)
896 Вызывает BuildCookRun->SetUsePreStagedBuild(bPreStagedBuild)
897 Вызывает BuildCookRun->SetUseZenPakStreaming(bZenPakStreaming)
898 Вызывает BuildCookRun->SetDeployWithUnrealPak(bPakFiles)
899 Вызывает BuildCookRun->SetUseZenStore(bUseZen)
900 Вызывает BuildCookRun->SetCreateReleaseVersion(bSubmissionPackage)
901 Вызывает BuildCookRun->SetGeneratePatch(false)
902 Вызывает BuildCookRun->SetCreateDLC(false)
903 Если (!bPakFiles)
905   Вызывает BuildCookRun->SetGenerateChunks(false)
906   Вызывает BuildCookRun->SetUseIoStore(false)
909 Объявляет — ELauncherProfileDeploymentModes::Type DeploymentMode = DefaultDeploymentMode;
910 Если (bCOTF)
912   Вызывает BuildCookRun->SetCookMode(ELauncherProfileCookModes::OnTheFly)
913   Записывает в DeploymentMode значение ELauncherProfileDeploymentModes::FileServer
915 Иначе
915   Если (bZenPakStreaming || !bWantToCook)
917     Вызывает BuildCookRun->SetCookMode(ELauncherProfileCookModes::DoNotCook)
919   Иначе
921     Вызывает BuildCookRun->SetCookMode(ELauncherProfileCookModes::ByTheBook)
924 Если (bPackage)
926   Вызывает BuildCookRun->SetDeploymentMode(ELauncherProfileDeploymentModes::DoNotDeploy)
927   Вызывает BuildCookRun->SetPackagingMode(ELauncherProfilePackagingModes::Locally)
929 Иначе
931   Вызывает BuildCookRun->SetDeploymentMode(DeploymentMode)
932   Вызывает BuildCookRun->SetPackagingMode(ELauncherProfilePackagingModes::DoNotPackage)
```

<a id="sym-155744"></a>

## ProjectLauncher::FModel::ReadProjectSettingsFromConfig

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 937 · function

```
void ProjectLauncher::FModel::ReadProjectSettingsFromConfig(FConfigCacheIni & InConfig,const FString & InProjectPath,FProjectSettings & OutResult)
```

AST · строки 937–997

```
940 Объявляет — const TCHAR* BuildSettings = TEXT("/Script/BuildSettings.BuildSettings");
941 Вызывает InConfig.GetString(BuildSettings, TEXT("DefaultEditorTarget"), OutResult.DefaultEditorTargetName, GEngineIni)
942 Вызывает InConfig.GetString(BuildSettings, TEXT("DefaultServerTarget"), OutResult.DefaultServerTargetName, GEngineIni)
943 Вызывает InConfig.GetString(BuildSettings, TEXT("DefaultClientTarget"), OutResult.DefaultClientTargetName, GEngineIni)
946 Объявляет — const TCHAR* ProjectPackagingConfigSection = TEXT("/Script/UnrealEd.ProjectPackagingSettings");
947 Вызывает InConfig.GetBool(ProjectPackagingConfigSection, TEXT("bUseZenStore"), OutResult.bUseZenStore, GGameIni)
948 Вызывает InConfig.GetBool(ProjectPackagingConfigSection, TEXT("bUseIoStore"), OutResult.bUseIoStore, GGameIni)
949 Вызывает InConfig.GetBool(ProjectPackagingConfigSection, TEXT("bEnablePakStreaming"), OutResult.bHasAutomaticZenPakStreamingWorkspaceCreation, GGameIni)
950 Вызывает InConfig.GetString(ProjectPackagingConfigSection, TEXT("BuildTarget"), OutResult.DefaultBuildTargetName, GGameIni)
952 Если (OutResult.DefaultBuildTargetName.IsEmpty())
954   Объявляет — const TArray<FTargetInfo>& BuildTargets = FDesktopPlatformModule::Get()->GetTargetsForProject(*InProjectPath);
955   Объявляет — const TArray<FTargetInfo> GameBuildTargets = BuildTargets.FilterByPredicate([](const FTargetInfo& TargetInfo) { return TargetInfo.Type == EBuildTargetType::Game; });
959   Если (GameBuildTargets.Num() == 1)
961     Записывает в OutResult.DefaultBuildTargetName значение GameBuildTargets[0].Name
968   Если (OutResult.DefaultBuildTargetName.IsEmpty())
970     Если (GameBuildTargets.Num() > 0)
972       Записывает в OutResult.FallbackDefaultBuildTarget значение GameBuildTargets[0].Name
974     Иначе
974       Если (!OutResult.DefaultClientTargetName.IsEmpty())
976         Записывает в OutResult.FallbackDefaultBuildTarget значение OutResult.DefaultClientTargetName
978       Иначе
980         Объявляет — const TArray<FTargetInfo> ClientBuildTargets = BuildTargets.FilterByPredicate([](const FTargetInfo& TargetInfo) { return TargetInfo.Type == EBuildTargetType::Client; });
984         Если (ClientBuildTargets.Num() > 0)
986           Записывает в OutResult.FallbackDefaultBuildTarget значение ClientBuildTargets[0].Name
994 Объявляет — using namespace UE::Zen;
995 Объявляет — const FServiceSettings& ZenServiceSettings = GetDefaultServiceInstance().GetServiceSettings();
996 Записывает в OutResult.bAllowRemoteNetworkService значение ZenServiceSettings.IsAutoLaunch() && ZenServiceSettings.GetRemoteNetworkService() != ERemoteNetworkService::None
```

<a id="sym-155745"></a>

## ProjectLauncher::FModel::ReadProjectSettingsFromConfig::__anonf598bdf00202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 956 · function

```
ProjectLauncher::FModel::ReadProjectSettingsFromConfig::__anonf598bdf00202(const FTargetInfo& TargetInfo)
```

Лямбда AST · строки 956–958

```
955 Захват лямбды — []
957 Возвращает TargetInfo.Type == EBuildTargetType::Game
```

<a id="sym-155746"></a>

## ProjectLauncher::FModel::ReadProjectSettingsFromConfig::__anonf598bdf00302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 981 · function

```
ProjectLauncher::FModel::ReadProjectSettingsFromConfig::__anonf598bdf00302(const FTargetInfo& TargetInfo)
```

Лямбда AST · строки 981–983

```
980 Захват лямбды — []
982 Возвращает TargetInfo.Type == EBuildTargetType::Client
```

<a id="sym-155747"></a>

## ProjectLauncher::FModel::AreProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1000 · function

```
bool ProjectLauncher::FModel::AreProjectSettingsReady(const FString & ProjectPath)
```

AST · строки 1000–1004

```
1002 Объявляет — FScopeLock Lock(&CachedProjectSettingsCS);
1003 Возвращает GetProjectSettings(ProjectPath, false).bIsReady
```

<a id="sym-155748"></a>

## ProjectLauncher::FModel::AreProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1006 · function

```
bool ProjectLauncher::FModel::AreProjectSettingsReady(const ILauncherProfileRef & Profile)
```

AST · строки 1006–1009

```
1008 Возвращает AreProjectSettingsReady(*Profile->GetProjectPath())
```

<a id="sym-155749"></a>

## ProjectLauncher::FModel::GetProjectSettings

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1013 · function

```
const FProjectSettings ProjectLauncher::FModel::GetProjectSettings(const FString & InProjectPath,bool bWait)
```

AST · строки 1013–1123

```
1015 Объявляет — FProjectSettings Result;
1016 Записывает в Result.bIsReady значение true
1018 Объявляет — FString ProjectPath = FPaths::ConvertRelativePathToFull(InProjectPath);
1019 Объявляет — FString ProjectName = FPaths::GetBaseFilename(ProjectPath);
1021 Объявляет — FString GlobalProjectPath;
1022 Если (FPaths::IsProjectFilePathSet())
1024   Записывает в GlobalProjectPath значение FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath())
1027 Если (!GlobalProjectPath.IsEmpty() && GlobalProjectPath == ProjectPath )
1030   Записывает в Result.bIsCurrentEditorProject значение true
1031   Записывает в Result.Config значение GConfig
1032   Вызывает ReadProjectSettingsFromConfig(*GConfig, InProjectPath, Result)
1035   Объявляет — const UProjectPackagingSettings* ProjectPackagingSettings = UProjectPackagingSettings::StaticClass()->GetDefaultObject<UProjectPackagingSettings>();
1036   Записывает в Result.bUseZenStore значение ProjectPackagingSettings->bUseZenStore
1037   Записывает в Result.bUseIoStore значение ProjectPackagingSettings->bUseIoStore
1038   Если (!ProjectPackagingSettings->BuildTarget.IsEmpty())
1040     Записывает в Result.DefaultBuildTargetName значение ProjectPackagingSettings->BuildTarget
1045 Иначе
1045   Если (!ProjectName.IsEmpty())
1047     Объявляет — FEvent* WaitEvent = nullptr;
1051     Объявляет — FScopeLock Lock(&CachedProjectSettingsCS);
1054     Если (!CachedProjectSettings.Contains(ProjectName))
1057       Объявляет — FProjectSettings& Settings = CachedProjectSettings.Emplace( ProjectName );
1058       Записывает в Settings.Pending значение FPlatformProcess::GetSynchEventFromPool(true)
1059       Записывает в WaitEvent значение Settings.Pending
1062       Вызывает AsyncTask(ENamedThreads::AnyHiPriThreadNormalTask, [WeakThis = AsWeak(), ProjectName, ProjectPath = InProjectPath]() { TSharedPtr<FModel> StrongThis = WeakThis.Pin(); if (StrongThis.IsValid()) { FProjectSettings NewSettings; // load the other project's ini files into a temporary config cache
							NewSettings.Config = new FConfigCacheIni(EConfigCacheType::Temporary);
							FConfigContext Context = FConfigContext::ReadIntoConfigSystem(NewSettings.Config, FString());
							Context.ProjectConfigDir = FPaths::Combine(FPaths::GetPath(ProjectPath), TEXT("Config/"));

							const TCHAR* IniNames[] = { *GEngineIni, *GGameIni }; // only need a subset of the other project's config files for (const TCHAR* IniName : IniNames) { Context.Load(IniName); } // read the ini settings NewSettings.bIsCurrentEditorProject = false; StrongThis->ReadProjectSettingsFromConfig(*NewSettings.Config, ProjectPath, NewSettings); // cache the result { FScopeLock Lock(&StrongThis->CachedProjectSettingsCS); NewSettings.Pending = StrongThis->CachedProjectSettings[ProjectName].Pending; StrongThis->CachedProjectSettings[ProjectName] = MoveTemp(NewSettings); StrongThis->CachedProjectSettings[ProjectName].bIsReady = true; } // signal completion StrongThis->CachedProjectSettings[ProjectName].Pending->Trigger(); ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis, ProjectPath]() { TSharedPtr<FModel> StrongThis = WeakThis.Pin(); if (StrongThis.IsValid()) { StrongThis->ProjectSettingsReady.Broadcast(ProjectPath); } }); } })
1106     Записывает в WaitEvent значение CachedProjectSettings[ProjectName].Pending
1110     Если (bWait && WaitEvent != nullptr)
1112       Вызывает WaitEvent->Wait()
1117     Объявляет — FScopeLock Lock(&CachedProjectSettingsCS);
1118     Записывает в Result значение CachedProjectSettings[ProjectName]
1122 Возвращает MoveTemp(Result)
```

<a id="sym-155750"></a>

## ProjectLauncher::FModel::GetProjectSettings::__anonf598bdf00402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1063 · function

```
ProjectLauncher::FModel::GetProjectSettings::__anonf598bdf00402()
```

Лямбда AST · строки 1063–1103

```
1062 Захват лямбды — [WeakThis = AsWeak(), ProjectName, ProjectPath = InProjectPath]
1064 Объявляет — TSharedPtr<FModel> StrongThis = WeakThis.Pin();
1065 Если (StrongThis.IsValid())
1067   Объявляет — FProjectSettings NewSettings;
1070   Записывает в NewSettings.Config значение new FConfigCacheIni(EConfigCacheType::Temporary)
1071   Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(NewSettings.Config, FString());
1072   Записывает в Context.ProjectConfigDir значение FPaths::Combine(FPaths::GetPath(ProjectPath), TEXT("Config/"))
1074   Объявляет — const TCHAR* IniNames[] = { *GEngineIni, *GGameIni };
1075   Перебор — for (const TCHAR* IniName : IniNames)
1077     Вызывает Context.Load(IniName)
1081   Записывает в NewSettings.bIsCurrentEditorProject значение false
1082   Вызывает StrongThis->ReadProjectSettingsFromConfig(*NewSettings.Config, ProjectPath, NewSettings)
1086   Объявляет — FScopeLock Lock(&StrongThis->CachedProjectSettingsCS);
1087   Записывает в NewSettings.Pending значение StrongThis->CachedProjectSettings[ProjectName].Pending
1088   Записывает в StrongThis->CachedProjectSettings[ProjectName] значение MoveTemp(NewSettings)
1089   Записывает в StrongThis->CachedProjectSettings[ProjectName].bIsReady значение true
1093   Вызывает StrongThis->CachedProjectSettings[ProjectName].Pending->Trigger()
1094   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis, ProjectPath]() { TSharedPtr<FModel> StrongThis = WeakThis.Pin(); if (StrongThis.IsValid()) { StrongThis->ProjectSettingsReady.Broadcast(ProjectPath); } })
```

<a id="sym-155751"></a>

## ProjectLauncher::FModel::GetProjectSettings::__anonf598bdf00402::__anonf598bdf00502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1095 · function

```
ProjectLauncher::FModel::GetProjectSettings::__anonf598bdf00402::__anonf598bdf00502()
```

Лямбда AST · строки 1095–1101

```
1094 Захват лямбды — [WeakThis, ProjectPath]
1096 Объявляет — TSharedPtr<FModel> StrongThis = WeakThis.Pin();
1097 Если (StrongThis.IsValid())
1099   Вызывает StrongThis->ProjectSettingsReady.Broadcast(ProjectPath)
```

<a id="sym-155752"></a>

## ProjectLauncher::FModel::GetProjectSettings

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1128 · function

```
const FProjectSettings ProjectLauncher::FModel::GetProjectSettings(const ILauncherProfileRef & Profile,bool bWait)
```

AST · строки 1128–1131

```
1130 Возвращает GetProjectSettings(*Profile->GetProjectPath(), bWait)
```

<a id="sym-155753"></a>

## ProjectLauncher::FModel::GetProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1133 · function

```
FString ProjectLauncher::FModel::GetProjectPath(const ILauncherProfileRef & Profile) const
```

AST · строки 1133–1156

```
1135 Если (IsBasicLaunchProfile(Profile))
1137   Если (Profile->HasProjectSpecified())
1139     Возвращает Profile->GetProjectPath()
1141   Иначе
1143     Возвращает GetProfileManager()->GetProjectPath()
1146 Иначе
1148   Если (Profile->HasProjectSpecified())
1150     Возвращает Profile->GetProjectPath()
1153   Возвращает FString()
```

<a id="sym-155754"></a>

## ProjectLauncher::FModel::IsBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1158 · function

```
bool ProjectLauncher::FModel::IsBasicLaunchProfile(const ILauncherProfilePtr & Profile) const
```

AST · строки 1158–1161

```
1160 Возвращает (Profile == BasicLaunchProfile)
```

<a id="sym-155755"></a>

## ProjectLauncher::FModel::GetDefaultBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1164 · function

```
const ILauncherProfileRef ProjectLauncher::FModel::GetDefaultBasicLaunchProfile() const
```

Возвращает результат DefaultBasicLaunchProfile.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1164–1167

```
1166 Возвращает DefaultBasicLaunchProfile.ToSharedRef()
```

<a id="sym-155756"></a>

## ProjectLauncher::FModel::GetDefaultCustomLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1169 · function

```
const ILauncherProfileRef ProjectLauncher::FModel::GetDefaultCustomLaunchProfile() const
```

Возвращает результат DefaultCustomLaunchProfile.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает DefaultCustomLaunchProfile.ToSharedRef()
```

<a id="sym-155757"></a>

## ProjectLauncher::FModel::GetBasicDefaultBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1175 · function

```
const ILauncherProfileBuildCookRunRef ProjectLauncher::FModel::GetBasicDefaultBuildCookRun() const
```

AST · строки 1175–1178

```
1177 Возвращает DefaultBasicLaunchProfile->GetFirstBuildCookRun().ToSharedRef()
```

<a id="sym-155758"></a>

## ProjectLauncher::FModel::GetCustomDefaultBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1180 · function

```
const ILauncherProfileBuildCookRunRef ProjectLauncher::FModel::GetCustomDefaultBuildCookRun() const
```

AST · строки 1180–1183

```
1182 Возвращает DefaultCustomLaunchProfile->GetFirstBuildCookRun().ToSharedRef()
```

<a id="sym-155759"></a>

## ProjectLauncher::FModel::AddLogMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1186 · function

```
TSharedPtr<FLaunchLogMessage> ProjectLauncher::FModel::AddLogMessage(const FString & InMessage,ELogVerbosity::Type InVerbosity)
```

AST · строки 1186–1191

```
1188 Объявляет — TSharedPtr<FLaunchLogMessage> Message = MakeShared<FLaunchLogMessage>(InMessage, InVerbosity);
1189 Вызывает LaunchLogMessages.Add(Message)
1190 Возвращает Message
```

<a id="sym-155760"></a>

## ProjectLauncher::FModel::ClearLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1193 · function

```
void ProjectLauncher::FModel::ClearLogMessages()
```

Передаёт управление LaunchLogMessages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1193–1196

```
1195 Вызывает LaunchLogMessages.Reset()
```

<a id="sym-155761"></a>

## ProjectLauncher::ApplyExtensionVariables

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1200 · prototype

```
void ProjectLauncher::ApplyExtensionVariables(const ILauncherProfileRef & InProfile,FString & InOutCommandLine,TSharedRef<FModel> InModel,EBuildTargetType InBuildTargetType)
```

[Разбор связанной реализации](symbols-0156.md#sym-155639)

<a id="sym-155762"></a>

## ProjectLauncher::FModel::OnModifyLaunchCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1202 · function

```
void ProjectLauncher::FModel::OnModifyLaunchCommandLine(const ILauncherProfileRef & InProfile,EBuildTargetType InBuildTargetType,FString & InOutCommandLine)
```

AST · строки 1202–1205

```
1204 Вызывает ApplyExtensionVariables(InProfile, InOutCommandLine, AsShared(), InBuildTargetType )
```

<a id="sym-155763"></a>

## ProjectLauncher::ApplyExtensionVariablesForUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1208 · prototype

```
void ProjectLauncher::ApplyExtensionVariablesForUATCommand(FUATCommandPostProcessParameters & PostProcessParameters,TSharedRef<FModel> Model)
```

[Разбор связанной реализации](symbols-0156.md#sym-155640)

<a id="sym-155764"></a>

## ProjectLauncher::FModel::OnModifyUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1210 · function

```
void ProjectLauncher::FModel::OnModifyUATCommandLine(FUATCommandPostProcessParameters & PostProcessParameters)
```

AST · строки 1210–1213

```
1212 Вызывает ApplyExtensionVariablesForUATCommand(PostProcessParameters, AsShared())
```

<a id="sym-155765"></a>

## ProjectLauncher::FModel::AreExtensionsEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1215 · function

```
bool ProjectLauncher::FModel::AreExtensionsEnabled() const
```

AST · строки 1215–1228

```
1217 Ветка препроцессора — #if WITH_EDITOR
1219   Объявляет — bool bEnableProjectLauncherExtensions = false;
1220   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.EditorExperimentalSettings"), TEXT("bEnableProjectLauncherExtensions"), bEnableProjectLauncherExtensions, GEditorPerProjectIni)
1222   Возвращает bEnableProjectLauncherExtensions
1223   Ветка препроцессора — #else
1226     Возвращает true
```

<a id="sym-155766"></a>

## ProjectLauncher::FModel::CanUseSimplifiedLayout

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1230 · function

```
bool ProjectLauncher::FModel::CanUseSimplifiedLayout(const ILauncherProfileRef & Profile)
```

AST · строки 1230–1243

```
1232 Если (IsBasicLaunchProfile(Profile))
1234   Возвращает true
1237 Если (!ProjectLauncher::bUseClassicView)
1239   Возвращает false
1242 Возвращает (Profile->GetBuildCookRunCommands().Num() == 1 && Profile->GetAutomatedTests().Num() == 0 && Profile->GetUATCommands().Num() == 1)
```

<a id="sym-155767"></a>

## ProjectLauncher::FModel::GetAndCacheMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1245 · function

```
TArray<FString> ProjectLauncher::FModel::GetAndCacheMapPaths(const FString & InContentDir,bool bIncludeNonContentDirMaps)
```

AST · строки 1245–1303

```
1248 Ветка препроцессора — #if WITH_EDITOR
1249   Если (FPaths::IsProjectFilePathSet())
1251     Объявляет — FString GlobalProjectPath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(FPaths::GetProjectFilePath()));
1252     Объявляет — FString EngineDir = FPaths::ConvertRelativePathToFull(FPaths::EngineDir());
1253     Объявляет — FString ContentDirFull = FPaths::ConvertRelativePathToFull(InContentDir);
1257     Если (!GlobalProjectPath.IsEmpty() && (FPaths::IsUnderDirectory(ContentDirFull, GlobalProjectPath) || FPaths::IsUnderDirectory(ContentDirFull, EngineDir) || bIncludeNonContentDirMaps))
1260       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1261       Объявляет — TArray<FAssetData> MapAssets;
1262       Вызывает AssetRegistryModule.Get().GetAssetsByClass(UWorld::StaticClass()->GetClassPathName(), MapAssets, true)
1265       Объявляет — TArray<FString> MapFileList;
1266       Перебор — for (const FAssetData& MapAsset : MapAssets)
1268         Объявляет — FString MapFileName = FPackageName::LongPackageNameToFilename(MapAsset.PackageName.ToString(), FPackageName::GetMapPackageExtension());
1269         Записывает в MapFileName значение FPaths::ConvertRelativePathToFull(MapFileName)
1271         Если (FPaths::IsUnderDirectory(MapFileName, ContentDirFull) || bIncludeNonContentDirMaps)
1273           Вызывает MapFileList.Add( MapFileName )
1277       Вызывает MapFileList.Sort()
1278       Возвращает MapFileList
1284 Объявляет — const TArray<FString>* CachedMapListPtr = CachedMapPaths.Find(InContentDir);
1285 Если (CachedMapListPtr != nullptr)
1287   Возвращает *CachedMapListPtr
1292 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("CacheProjectMapsDesc","Caching project maps"));
1293 Вызывает SlowTask.MakeDialog()
1296 Объявляет — TArray<FString> MapFileList;
1297 Объявляет — const FString WildCard = FString::Printf(TEXT("*%s"), *FPackageName::GetMapPackageExtension());
1298 Вызывает IFileManager::Get().FindFilesRecursive(MapFileList, *InContentDir, *WildCard, true, false)
1300 Вызывает MapFileList.Sort()
1301 Вызывает CachedMapPaths.Add(InContentDir, MapFileList)
1302 Возвращает MapFileList
```

<a id="sym-155768"></a>

## ProjectLauncher::FModel::GetAvailableProjectMapNames

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1305 · function

```
TArray<FString> ProjectLauncher::FModel::GetAvailableProjectMapNames(const FString & InProjectPath,bool bIncludeNonContentDirMaps)
```

AST · строки 1305–1313

```
1307 Объявляет — TArray<FString> Maps = GetAvailableProjectMapPaths(InProjectPath, bIncludeNonContentDirMaps);
1308 Перебор — for (FString& Map : Maps)
1310   Записывает в Map значение FPaths::GetBaseFilename(Map)
1312 Возвращает MoveTemp(Maps)
```

<a id="sym-155769"></a>

## ProjectLauncher::FModel::GetAvailableProjectMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1315 · function

```
TArray<FString> ProjectLauncher::FModel::GetAvailableProjectMapPaths(const FString & InProjectPath,bool bIncludeNonContentDirMaps)
```

AST · строки 1315–1320

```
1317 Объявляет — const FString ProjectPath = FPaths::IsRelative(InProjectPath) ? FPaths::Combine(FPaths::RootDir(), InProjectPath) : InProjectPath;
1318 Объявляет — const FString ContentDir = FPaths::Combine(ProjectPath, TEXT("Content"));
1319 Возвращает GetAndCacheMapPaths(ContentDir, bIncludeNonContentDirMaps)
```

<a id="sym-155770"></a>

## ProjectLauncher::FModel::GetAvailableEngineMapNames

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1322 · function

```
TArray<FString> ProjectLauncher::FModel::GetAvailableEngineMapNames()
```

AST · строки 1322–1331

```
1324 Объявляет — TArray<FString> Maps = GetAvailableEngineMapPaths();
1325 Перебор — for (FString& Map : Maps)
1327   Записывает в Map значение FPaths::GetBaseFilename(Map)
1329 Возвращает MoveTemp(Maps)
```

<a id="sym-155771"></a>

## ProjectLauncher::FModel::GetAvailableEngineMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1333 · function

```
TArray<FString> ProjectLauncher::FModel::GetAvailableEngineMapPaths()
```

AST · строки 1333–1336

```
1335 Возвращает GetAndCacheMapPaths(FPaths::Combine(FPaths::EngineContentDir(), TEXT("Maps")))
```

<a id="sym-155772"></a>

## ProjectLauncher::FModel::GetAvailablePluginMapNames

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1338 · function

```
TArray<FString> ProjectLauncher::FModel::GetAvailablePluginMapNames(const FString & PluginContentDir)
```

AST · строки 1338–1346

```
1340 Объявляет — TArray<FString> Maps = GetAvailablePluginMapPaths(PluginContentDir);
1341 Перебор — for (FString& Map : Maps)
1343   Записывает в Map значение FPaths::GetBaseFilename(Map)
1345 Возвращает MoveTemp(Maps)
```

<a id="sym-155773"></a>

## ProjectLauncher::FModel::GetAvailablePluginMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1348 · function

```
TArray<FString> ProjectLauncher::FModel::GetAvailablePluginMapPaths(const FString & PluginContentDir)
```

Возвращает результат GetAndCacheMapPaths с аргументами PluginContentDir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1351

```
1350 Возвращает GetAndCacheMapPaths(PluginContentDir)
```

<a id="sym-155774"></a>

## ProjectLauncher::FModel::GetUATCommandsDetail

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1353 · function

```
void ProjectLauncher::FModel::GetUATCommandsDetail(const ILauncherProfileRef & Profile,FUATCommandsDetail & OutUATCommandsDetail)
```

AST · строки 1353–1370

```
1355 Объявляет — const TArray<ILauncherProfileUATCommandRef>& UATCommands = Profile->GetUATCommands();
1356 Записывает в OutUATCommandsDetail.NumUATCommands значение UATCommands.Num()
1357 Если (OutUATCommandsDetail.NumUATCommands > 0)
1359   Записывает в OutUATCommandsDetail.MaxOrder значение INT32_MIN
1360   Записывает в OutUATCommandsDetail.MinOrder значение INT32_MAX
1362   Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
1364     Объявляет — int32 Order = UATCommand->GetOrder();
1366     Записывает в OutUATCommandsDetail.MaxOrder значение FMath::Max(OutUATCommandsDetail.MaxOrder, Order)
1367     Записывает в OutUATCommandsDetail.MinOrder значение FMath::Min(OutUATCommandsDetail.MinOrder, Order)
```

<a id="sym-155775"></a>

## ProjectLauncher::GetAllContentSchemes

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1378 · function

```
TArray<EContentScheme> ProjectLauncher::GetAllContentSchemes()
```

AST · строки 1378–1387

```
1380 Объявляет — TArray<EContentScheme> ContentSchemes;
1381 Цикл — for (uint8 Index = 0; Index < (uint8)EContentScheme::MAX; Index++)
1383   Вызывает ContentSchemes.Add((EContentScheme)Index)
1386 Возвращает MoveTemp(ContentSchemes)
```

<a id="sym-155776"></a>

## ProjectLauncher::GetContentSchemeDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1389 · function

```
FText ProjectLauncher::GetContentSchemeDisplayName(EContentScheme ContentScheme)
```

AST · строки 1389–1406

```
1391 Выбор ветви — switch (ContentScheme)
1393   Ветка EContentScheme::PakFiles
1393     Возвращает LOCTEXT("ContentSchemePakFiles","Pak Files")
1394   Ветка EContentScheme::ZenStreaming
1394     Возвращает LOCTEXT("ContentSchemeZenStreaming","Zen Streaming")
1395   Ветка EContentScheme::ZenPakStreaming
1395     Возвращает LOCTEXT("ContentSchemeZenPakStreaming","Zen Pak Streaming")
1396   Ветка EContentScheme::DevelopmentPackage
1396     Возвращает LOCTEXT("ContentSchemeDevPackage","Development Package")
1397   Ветка EContentScheme::SubmissionPackage
1397     Возвращает LOCTEXT("ContentSchemeSubPackage","Submission Package")
1398   Ветка EContentScheme::LooseFiles
1398     Возвращает LOCTEXT("ContentSchemeLooseFiles","Loose Files (legacy)")
1399   Ветка EContentScheme::CookOnTheFly
1399     Возвращает LOCTEXT("ContentSchemeCOTF","Cook On The Fly")
1400   Ветка EContentScheme::PreStagedBuild
1400     Возвращает LOCTEXT("ContentSchemePreStaged", "Use Current Staged Build")
1403 Вызывает checkNoEntry()
1404 Возвращает FText::GetEmpty()
```

<a id="sym-155777"></a>

## ProjectLauncher::GetContentSchemeToolTip

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1408 · function

```
FText ProjectLauncher::GetContentSchemeToolTip(EContentScheme ContentScheme)
```

AST · строки 1408–1425

```
1410 Выбор ветви — switch (ContentScheme)
1412   Ветка EContentScheme::PakFiles
1412     Возвращает LOCTEXT("ContentSchemeTipPakFiles","Store cooked game content in one or more large Pak Files")
1413   Ветка EContentScheme::ZenStreaming
1413     Возвращает LOCTEXT("ContentSchemeTipZenStreaming","Stream cooked game content from Zen Server")
1414   Ветка EContentScheme::ZenPakStreaming
1414     Возвращает LOCTEXT("ContentSchemeTipZenPakStreaming","Stream an existing Pak Files build via a Zen")
1415   Ветка EContentScheme::DevelopmentPackage
1415     Возвращает LOCTEXT("ContentSchemeTipDevPackage","Package cooked game content into a single installable package file for development purposes, where available")
1416   Ветка EContentScheme::SubmissionPackage
1416     Возвращает LOCTEXT("ContentSchemeTipSubPackage","Package cooked game content into a single package or patch for submission to a game store, where available")
1417   Ветка EContentScheme::LooseFiles
1417     Возвращает LOCTEXT("ContentSchemeTipLooseFiles","Store cooked game assets in individual files (legacy - recommend moving to Zen Streaming. This option will not work if the project is already configured with 'Use Zen Store')")
1418   Ветка EContentScheme::CookOnTheFly
1418     Возвращает LOCTEXT("ContentSchemeTipCOTF","Only cook game assets when the game requires them, and send them over the network (legacy - slow)")
1419   Ветка EContentScheme::PreStagedBuild
1419     Возвращает LOCTEXT("ContentSchemeTipPreStaged","Use the existing staged build as-is. Works best with the Build Sync extension or Build Storage Tool etc")
1422 Вызывает checkNoEntry()
1423 Возвращает FText::GetEmpty()
```

<a id="sym-155778"></a>

## ProjectLauncher::LexToString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1430 · function

```
const TCHAR * ProjectLauncher::LexToString(const ProjectLauncher::EContentScheme & ContentScheme)
```

AST · строки 1430–1444

```
1432 Выбор ветви — switch (ContentScheme)
1434   Ветка ProjectLauncher::EContentScheme::PakFiles
1434     Возвращает TEXT("PakFiles")
1435   Ветка ProjectLauncher::EContentScheme::ZenStreaming
1435     Возвращает TEXT("ZenStreaming")
1436   Ветка ProjectLauncher::EContentScheme::ZenPakStreaming
1436     Возвращает TEXT("ZenPakStreaming")
1437   Ветка ProjectLauncher::EContentScheme::DevelopmentPackage
1437     Возвращает TEXT("DevelopmentPackage")
1438   Ветка ProjectLauncher::EContentScheme::SubmissionPackage
1438     Возвращает TEXT("SubmissionPackage")
1439   Ветка ProjectLauncher::EContentScheme::LooseFiles
1439     Возвращает TEXT("LooseFiles")
1440   Ветка ProjectLauncher::EContentScheme::CookOnTheFly
1440     Возвращает TEXT("CookOnTheFly")
1441   Ветка ProjectLauncher::EContentScheme::PreStagedBuild
1441     Возвращает TEXT("PreStagedBuild")
1442   Ветка default
1442     Возвращает TEXT("Unknown")
```

<a id="sym-155779"></a>

## ProjectLauncher::LexTryParseString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1448 · function

```
bool ProjectLauncher::LexTryParseString(ProjectLauncher::EContentScheme & OutContentScheme,const TCHAR * String)
```

AST · строки 1448–1494

```
1450 Если (FCString::Stricmp(String, TEXT("PakFiles")) == 0)
1452   Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::PakFiles
1453   Возвращает true
1455 Иначе
1455   Если (FCString::Stricmp(String, TEXT("ZenStreaming")) == 0)
1457     Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::ZenStreaming
1458     Возвращает true
1460   Иначе
1460     Если (FCString::Stricmp(String, TEXT("ZenPakStreaming")) == 0)
1462       Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::ZenPakStreaming
1463       Возвращает true
1465     Иначе
1465       Если (FCString::Stricmp(String, TEXT("DevelopmentPackage")) == 0)
1467         Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::DevelopmentPackage
1468         Возвращает true
1470       Иначе
1470         Если (FCString::Stricmp(String, TEXT("SubmissionPackage")) == 0)
1472           Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::SubmissionPackage
1473           Возвращает true
1475         Иначе
1475           Если (FCString::Stricmp(String, TEXT("LooseFiles")) == 0)
1477             Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::LooseFiles
1478             Возвращает true
1480           Иначе
1480             Если (FCString::Stricmp(String, TEXT("CookOnTheFly")) == 0)
1482               Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::CookOnTheFly
1483               Возвращает true
1485             Иначе
1485               Если (FCString::Stricmp(String, TEXT("PreStagedBuild")) == 0)
1487                 Записывает в OutContentScheme значение ProjectLauncher::EContentScheme::PreStagedBuild
1488                 Возвращает true
1490               Иначе
1492                 Возвращает false
```

<a id="sym-155780"></a>

## ProjectLauncher::GetUATCommandErrorMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1499 · function

```
void ProjectLauncher::GetUATCommandErrorMessage(FTextBuilder & MsgTextBuilder,ILauncherProfilePtr Profile,const ILauncherProfileUATCommandPtr & UATCommand,bool bWithAnnotations,bool bWithUATCommand,bool & bOutHasErrors,bool & bOutHasWarnings)
```

AST · строки 1499–1541

```
1501 Объявляет — TArray<FString> CustomErrors = Profile->GetAllCustomErrors(UATCommand);
1502 Объявляет — TArray<FString> CustomWarnings = Profile->GetAllCustomWarnings(UATCommand);
1504 Объявляет — bool bShowUATCommand = (bWithUATCommand && UATCommand.IsValid() && (CustomErrors.Num() > 0 || CustomWarnings.Num() > 0 || Profile->HasValidationError(UATCommand)));
1505 Если (bShowUATCommand)
1507   Вызывает MsgTextBuilder.AppendLine(FText::FromString(UATCommand->GetDescription()))
1510 Если (CustomErrors.Num() > 0 || Profile->HasValidationError(UATCommand))
1512   Записывает в bOutHasErrors значение true
1513   Цикл — for (int i = 0; i < (int)ELauncherProfileValidationErrors::Count; i++)
1515     Объявляет — ELauncherProfileValidationErrors::Type Error = (ELauncherProfileValidationErrors::Type)i;
1516     Если (Profile->HasValidationError(Error, UATCommand))
1518       Вызывает MsgTextBuilder.AppendLineFormat(LOCTEXT("ValidationErrFmt", "Error: {0}"), FText::FromString(LexToStringLocalized(Error)))
1521   Перебор — for (const FString& CustomError : CustomErrors)
1523     Вызывает MsgTextBuilder.AppendLineFormat(LOCTEXT("CustomErrFmt", "Error: {0}"), Profile->GetCustomErrorText(CustomError, UATCommand))
1527 Если (CustomWarnings.Num() > 0)
1529   Записывает в bOutHasWarnings значение true
1530   Перебор — for (const FString& CustomWarning : CustomWarnings)
1532     Вызывает MsgTextBuilder.AppendLineFormat(LOCTEXT("CustomWarnFmt", "Warning: {0}"), Profile->GetCustomWarningText(CustomWarning, UATCommand))
1536 Если (bShowUATCommand)
1538   Вызывает MsgTextBuilder.Unindent()
1539   Вызывает MsgTextBuilder.AppendLine()
```

<a id="sym-155781"></a>

## ProjectLauncher::GetProfileLaunchErrorMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1543 · function

```
FText ProjectLauncher::GetProfileLaunchErrorMessage(ILauncherProfilePtr Profile,bool bWithAnnotations)
```

AST · строки 1543–1584

```
1545 Если (!Profile.IsValid())
1547   Возвращает LOCTEXT("LaunchErrNoProfileTip", "There is no profile selected")
1550 Объявляет — bool bHasErrors = false;
1551 Объявляет — bool bHasWarnings = false;
1552 Объявляет — FTextBuilder MsgTextBuilder;
1554 Если (Profile->GetFirstBuildCookRun() == nullptr)
1557   Вызывает GetUATCommandErrorMessage(MsgTextBuilder, Profile, nullptr, bWithAnnotations, false, bHasErrors, bHasWarnings)
1560 Объявляет — bool bWithUATCommand = (Profile->GetUATCommands().Num() > 1);
1561 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : Profile->GetUATCommands())
1563   Вызывает GetUATCommandErrorMessage(MsgTextBuilder, Profile, UATCommand.ToSharedPtr(), bWithAnnotations, bWithUATCommand, bHasErrors, bHasWarnings)
1566 Если (bWithAnnotations)
1568   Если (bHasErrors)
1570     Вызывает MsgTextBuilder.AppendLine(LOCTEXT("LaunchErrValidation", "There are validation errors with this profile. Please fix them before launching."))
1572   Если (bHasWarnings)
1574     Вызывает MsgTextBuilder.AppendLine(LOCTEXT("LaunchWarnValidation", "There are validation warnings with this profile but these will not prevent launching."))
1576   Если (!bHasErrors)
1578     Вызывает MsgTextBuilder.AppendLine(LOCTEXT("LaunchProfileTip", "Launch this profile now"))
1583 Возвращает MsgTextBuilder.ToText()
```

<a id="sym-155782"></a>

## ProjectLauncher::GetUserConfirmation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Model/ProjectLauncherModel.cpp, строка 1588 · function

```
bool ProjectLauncher::GetUserConfirmation(const FText & Message,const FText & Title,bool bDefaultValue)
```

AST · строки 1588–1603

```
1590 Объявляет — TSharedRef<SMessageDialog> Dialog = SNew(SMessageDialog) .Title(Title) .Message(Message) .Buttons({SMessageDialog::FButton(LOCTEXT("YES","Yes")), SMessageDialog::FButton(LOCTEXT("NO","No"))}) ;
1596 Объявляет — int32 DefaultButtonIndex = bDefaultValue ? 0 : 1;
1597 Если (Dialog->ShowModal(DefaultButtonIndex) != 0)
1599   Возвращает false
1602 Возвращает true
```

<a id="sym-155783"></a>

## ProjectLauncher::FBasicProfileTreeBuilder::FBasicProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/BasicProfileTreeBuilder.cpp, строка 9 · function

```
ProjectLauncher::FBasicProfileTreeBuilder::FBasicProfileTreeBuilder(const ILauncherProfileRef & InProfile,const TSharedRef<FModel> & InModel)
```

AST · строки 9–13

```
10 Инициализирует — : FGenericProfileTreeBuilder( InProfile, InModel->GetDefaultBasicLaunchProfile(), InModel )
12 Записывает в DefaultBuildCookRun значение Model->GetBasicDefaultBuildCookRun()
```

<a id="sym-155784"></a>

## ProjectLauncher::FBasicProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/BasicProfileTreeBuilder.cpp, строка 16 · function

```
void ProjectLauncher::FBasicProfileTreeBuilder::Construct()
```

AST · строки 16–32

```
18 Вызывает FGenericProfileTreeBuilder::Construct()
20 Объявляет — ILauncherProfileBuildCookRunRef UATCommand = Profile->GetFirstBuildCookRun().ToSharedRef();
21 Объявляет — FBuildCookRun& BuildCookRun = Get(UATCommand);
23 Объявляет — FLaunchProfileTreeNode& GeneralSettingsHeader = TreeData->AddHeading( FLaunchProfileTreeData::GeneralSettingsSectionName, LOCTEXT("GeneralSettingsHeading", "General Settings"), FLaunchProfileTreeData::GeneralSettingsSortOrder );
24 Записывает в GeneralSettingsHeader.UATCommand значение UATCommand
26 Вызывает AddProjectProperty(GeneralSettingsHeader)
27 Вызывает BuildCookRun.AddTargetProperty(GeneralSettingsHeader)
28 Вызывает BuildCookRun.AddConfigurationProperty(GeneralSettingsHeader)
29 Вызывает BuildCookRun.AddContentSchemeProperty(GeneralSettingsHeader)
30 Вызывает BuildCookRun.AddTargetDeviceProperty(GeneralSettingsHeader)
31 Вызывает BuildCookRun.AddCommandLineProperty(GeneralSettingsHeader)
```

<a id="sym-155785"></a>

## ProjectLauncher::FBasicProfileTreeBuilderFactory::TryCreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/BasicProfileTreeBuilder.cpp, строка 36 · function

```
TSharedPtr<ILaunchProfileTreeBuilder> ProjectLauncher::FBasicProfileTreeBuilderFactory::TryCreateTreeBuilder(const ILauncherProfileRef & InProfile,const TSharedRef<FModel> & InModel)
```

AST · строки 36–39

```
38 Возвращает MakeShared<FBasicProfileTreeBuilder>(InProfile, InModel)
```

<a id="sym-155786"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::FCustomProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/CustomProfileTreeBuilder.cpp, строка 13 · function

```
ProjectLauncher::FCustomProfileTreeBuilder::FCustomProfileTreeBuilder(const ILauncherProfileRef & InProfile,const TSharedRef<FModel> & InModel)
```

AST · строки 13–16

```
14 Инициализирует — : FGenericProfileTreeBuilder( InProfile, InModel->GetDefaultCustomLaunchProfile(), InModel )
15 Пустое тело функции.
```

<a id="sym-155787"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/CustomProfileTreeBuilder.cpp, строка 18 · function

```
void ProjectLauncher::FCustomProfileTreeBuilder::Construct()
```

AST · строки 18–88

```
20 Вызывает FGenericProfileTreeBuilder::Construct()
24 Объявляет — bool bClassicView = Model->CanUseSimplifiedLayout(Profile);
25 Объявляет — auto AddHeading = [this, bClassicView]( FLaunchProfileTreeNode& GeneralBuildCookRunHeader, const TCHAR* Name, const FText& Heading ) -> FLaunchProfileTreeNode& { if (bClassicView) { FLaunchProfileTreeNode& Header = TreeData->AddHeading( Name, Heading ); Header.UATCommand = Profile->GetFirstBuildCookRun(); return Header; } else { return GeneralBuildCookRunHeader.AddSubHeading( Name, Heading ); } };
39 Объявляет — FLaunchProfileTreeNode& GeneralSettingsHeader = TreeData->AddHeading( FLaunchProfileTreeData::GeneralSettingsSectionName, LOCTEXT("GeneralSettingsHeading", "General Settings"), FLaunchProfileTreeData::GeneralSettingsSortOrder );
40 Если (bClassicView)
42   Записывает в GeneralSettingsHeader.UATCommand значение Profile->GetFirstBuildCookRun()
45 Вызывает AddProjectProperty(GeneralSettingsHeader)
46 Перебор — for (ILauncherProfileBuildCookRunRef UATCommand : Profile->GetBuildCookRunCommands())
48   Объявляет — FBuildCookRun& BuildCookRun = Get(UATCommand);
50   Объявляет — const bool bIsPrimaryHeading = true;
51   Объявляет — FLaunchProfileTreeNode& GeneralBuildCookRunHeader = bClassicView ? GeneralSettingsHeader : TreeData->FindOrAddHeading(UATCommand, bIsPrimaryHeading);
53   Вызывает BuildCookRun.AddTargetProperty(GeneralBuildCookRunHeader)
54   Вызывает BuildCookRun.AddPlatformProperty(GeneralBuildCookRunHeader)
55   Вызывает BuildCookRun.AddArchitectureProperty(GeneralBuildCookRunHeader)
56   Вызывает BuildCookRun.AddConfigurationProperty(GeneralBuildCookRunHeader)
57   Вызывает BuildCookRun.AddContentSchemeProperty(GeneralBuildCookRunHeader)
59   Объявляет — FLaunchProfileTreeNode& ContentSchemeHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("ContentScheme"), LOCTEXT("ContentSchemeHeading", "Content Scheme") );
60   Вызывает BuildCookRun.AddCompressPakFilesProperty(ContentSchemeHeader)
61   Вызывает BuildCookRun.AddGenerateChunksProperty(ContentSchemeHeader)
62   Вызывает BuildCookRun.AddZenPakStreamingPathProperty(ContentSchemeHeader)
64   Объявляет — FLaunchProfileTreeNode& SubmissionHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("Release"), LOCTEXT("ReleaseHeading", "Release / DLC / Patching") );
65   Вызывает BuildCookRun.AddSubmissionPackageProperty(SubmissionHeader)
67   Объявляет — FLaunchProfileTreeNode& CookingHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("Cooking"), LOCTEXT("CookingHeading", "Cook") );
68   Вызывает BuildCookRun.AddCookProperty(CookingHeader)
69   Вызывает BuildCookRun.AddIncrementalCookProperty(CookingHeader)
71   Объявляет — FLaunchProfileTreeNode& AdvCookingHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("AdvancedCook"), LOCTEXT("AdvancedCookingHeading", "Advanced Cooking Options") );
72   Объявляет — FLaunchProfileTreeNode& BuildHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("Build"), LOCTEXT("BuildHeading", "Build") );
73   Вызывает BuildCookRun.AddBuildProperty(BuildHeader)
74   Вызывает BuildCookRun.AddForceBuildProperty(BuildHeader)
76   Объявляет — FLaunchProfileTreeNode& DirectoryHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("Directory"), LOCTEXT("DirectoryHeading", "Directory") );
77   Вызывает BuildCookRun.AddArchiveBuildProperty(DirectoryHeader)
78   Вызывает BuildCookRun.AddArchiveBuildDirectoryProperty(DirectoryHeader)
79   Вызывает BuildCookRun.AddStagingDirectoryProperty(DirectoryHeader)
81   Объявляет — FLaunchProfileTreeNode& DeployAndRunHeader = AddHeading( GeneralBuildCookRunHeader, TEXT("DeployAndRun"), LOCTEXT("DeployAndRunHeading", "Deploy And Run") );
82   Вызывает BuildCookRun.AddDeployProperty(DeployAndRunHeader)
83   Вызывает BuildCookRun.AddTargetDeviceProperty(DeployAndRunHeader)
84   Вызывает BuildCookRun.AddRunProperty(DeployAndRunHeader)
85   Вызывает BuildCookRun.AddInitialMapProperty(DeployAndRunHeader)
86   Вызывает BuildCookRun.AddCommandLineProperty(DeployAndRunHeader)
```

<a id="sym-155788"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::Construct::__anon2e17e4690102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/CustomProfileTreeBuilder.cpp, строка 26 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FCustomProfileTreeBuilder::Construct::__anon2e17e4690102( FLaunchProfileTreeNode& GeneralBuildCookRunHeader, const TCHAR* Name, const FText& Heading )
```

Лямбда AST · строки 26–37

```
25 Захват лямбды — [this, bClassicView]
27 Если (bClassicView)
29   Объявляет — FLaunchProfileTreeNode& Header = TreeData->AddHeading( Name, Heading );
30   Записывает в Header.UATCommand значение Profile->GetFirstBuildCookRun()
31   Возвращает Header
33 Иначе
35   Возвращает GeneralBuildCookRunHeader.AddSubHeading( Name, Heading )
```

<a id="sym-155789"></a>

## ProjectLauncher::FCustomProfileTreeBuilderFactory::TryCreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/CustomProfileTreeBuilder.cpp, строка 92 · function

```
TSharedPtr<ILaunchProfileTreeBuilder> ProjectLauncher::FCustomProfileTreeBuilderFactory::TryCreateTreeBuilder(const ILauncherProfileRef & InProfile,const TSharedRef<FModel> & InModel)
```

AST · строки 92–95

```
94 Возвращает MakeShared<FCustomProfileTreeBuilder>(InProfile, InModel)
```

<a id="sym-155790"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FGenericProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 30 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FGenericProfileTreeBuilder(const ILauncherProfileRef & InProfile,const ILauncherProfileRef & InDefaultProfile,const TSharedRef<FModel> & InModel)
```

AST · строки 30–49

```
31 Инициализирует — : TreeData( MakeShared<FLaunchProfileTreeData>(InProfile, InModel, this) ) , Profile(InProfile) , DefaultProfile(InDefaultProfile) , Model(InModel)
36 Записывает в ProfileType значение Model->GetProfileType(Profile)
37 Записывает в DefaultBuildCookRun значение Model->GetCustomDefaultBuildCookRun()
39 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : InProfile->GetBuildCookRunCommands())
41   Вызывает BuildCookRunData.Add(BuildCookRun, MakeShared<FBuildCookRun>(*this, BuildCookRun, Model))
44 Вызывает Profile->OnUATCommandAdded().AddRaw( this, &FGenericProfileTreeBuilder::OnUATCommandAdded )
45 Вызывает Profile->OnUATCommandRemoved().AddRaw( this, &FGenericProfileTreeBuilder::OnUATCommandRemoved )
47 Вызывает Model->OnProjectSettingsReady().AddRaw(this, &FGenericProfileTreeBuilder::ValidateBuildTargets )
```

<a id="sym-155791"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::~FGenericProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 51 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::~FGenericProfileTreeBuilder()
```

AST · строки 51–56

```
53 Вызывает Model->OnProjectSettingsReady().RemoveAll(this)
54 Вызывает Profile->OnUATCommandAdded().RemoveAll(this)
55 Вызывает Profile->OnUATCommandRemoved().RemoveAll(this)
```

<a id="sym-155792"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 60 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun(FGenericProfileTreeBuilder & InOwner,ILauncherProfileBuildCookRunRef InBuildCookRun,const TSharedRef<FModel> & InModel)
```

Границы Ctags · строки 60–128

```
66 Записывает в ForPak значение [this]() { return (ContentScheme == EContentScheme::PakFiles || ContentScheme == EContentScheme::DevelopmentPackage || ContentScheme == EContentScheme::SubmissionPackage); }
71 Записывает в ForZen значение [this]() { return (ContentScheme == EContentScheme::ZenStreaming || ContentScheme == EContentScheme::ZenPakStreaming); }
76 Записывает в ForZenWS значение [this]() { return (ContentScheme == EContentScheme::ZenPakStreaming); }
81 Записывает в ForCooked значение [this]() { return (ContentScheme != EContentScheme::ZenPakStreaming && ContentScheme != EContentScheme::CookOnTheFly && ContentScheme != EContentScheme::PreStagedBuild); }
86 Записывает в ForEnabledCooked значение [this]() { return (bShouldCook && ContentScheme != EContentScheme::ZenPakStreaming && ContentScheme != EContentScheme::CookOnTheFly && ContentScheme != EContentScheme::PreStagedBuild); }
91 Записывает в ForContent значение [this]() { return (ContentScheme != EContentScheme::ZenPakStreaming && ContentScheme != EContentScheme::PreStagedBuild); }
96 Записывает в ForCode значение [this]() { return GetBuild(); }
101 Записывает в ForCodeBuild значение [this]() { return (ContentScheme != EContentScheme::PreStagedBuild); }
106 Записывает в ForDeployment значение [this]() { return GetDeployToDevice(); }
111 Записывает в ForRun значение [this]() { return GetIsRunning(); }
116 Записывает в ForSubmissionPackage значение [this]() { return (ContentScheme == EContentScheme::SubmissionPackage); }
121 Записывает в EmptyString значение []() { return FString(); }
126 Вызывает Owner.Profile->OnCustomUATCommandValidation().AddRaw( this, &FBuildCookRun::OnValidateProfile )
127 Вызывает Model->OnProjectSettingsReady().AddRaw( this, &FBuildCookRun::OnProjectSettingsReady )
```

<a id="sym-155793"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 67 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0102()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this]
68 Возвращает (ContentScheme == EContentScheme::PakFiles || ContentScheme == EContentScheme::DevelopmentPackage || ContentScheme == EContentScheme::SubmissionPackage)
```

<a id="sym-155794"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 72 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0202()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Возвращает (ContentScheme == EContentScheme::ZenStreaming || ContentScheme == EContentScheme::ZenPakStreaming)
```

<a id="sym-155795"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 77 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0302()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает (ContentScheme == EContentScheme::ZenPakStreaming)
```

<a id="sym-155796"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 82 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0402()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Возвращает (ContentScheme != EContentScheme::ZenPakStreaming && ContentScheme != EContentScheme::CookOnTheFly && ContentScheme != EContentScheme::PreStagedBuild)
```

<a id="sym-155797"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 87 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0502()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this]
88 Возвращает (bShouldCook && ContentScheme != EContentScheme::ZenPakStreaming && ContentScheme != EContentScheme::CookOnTheFly && ContentScheme != EContentScheme::PreStagedBuild)
```

<a id="sym-155798"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 92 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0602()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this]
93 Возвращает (ContentScheme != EContentScheme::ZenPakStreaming && ContentScheme != EContentScheme::PreStagedBuild)
```

<a id="sym-155799"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 97 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0702()
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this]
98 Возвращает GetBuild()
```

<a id="sym-155800"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 102 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0802()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает (ContentScheme != EContentScheme::PreStagedBuild)
```

<a id="sym-155801"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 107 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0902()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this]
108 Возвращает GetDeployToDevice()
```

<a id="sym-155802"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 112 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0a02()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Возвращает GetIsRunning()
```

<a id="sym-155803"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 117 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0b02()
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Возвращает (ContentScheme == EContentScheme::SubmissionPackage)
```

<a id="sym-155804"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 122 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun::__anon4a7aa54b0c02()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает FString()
```

<a id="sym-155805"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::~FBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 130 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::~FBuildCookRun()
```

Границы Ctags · строки 130–134

```
132 Вызывает Owner.Profile->OnCustomUATCommandValidation().RemoveAll( this )
133 Вызывает Model->OnProjectSettingsReady().RemoveAll( this )
```

<a id="sym-155806"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 137 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::Construct()
```

AST · строки 137–143

```
139 Перебор — for (const TPair<ILauncherProfileBuildCookRunRef,TSharedRef<FBuildCookRun>>& Pair : BuildCookRunData)
141   Вызывает Pair.Value->Construct()
```

<a id="sym-155807"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 145 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::Construct()
```

Границы Ctags · строки 145–169

```
147 Объявляет — const TArray<FString>& DeviceIDs = BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs();
149 Записывает в bShouldCook значение GetCook()
150 Записывает в bHasAdvancedPlatformTargets значение (BuildCookRun->GetCookedPlatforms().Num() > 1 || BuildCookRun->GetBuildTargets().Num() > 1)
151 Записывает в ContentScheme значение Model->DetermineProfileContentScheme(BuildCookRun)
154 Если (BuildCookRun->GetDefaultDeployPlatform() != NAME_None && !GetSelectedPlatforms().Contains(BuildCookRun->GetDefaultDeployPlatform().ToString()) )
156   Объявляет — FString DeployPlatform = (GetSelectedPlatforms().Num() > 0) ? GetSelectedPlatforms()[0] : FPlatformProperties::IniPlatformName();
157   Вызывает BuildCookRun->SetDefaultDeployPlatform(FName(*DeployPlatform))
160 Если (InitalMapCombo.IsValid())
162   Вызывает InitalMapCombo->SetSelectedItem( GetInitialMap(), ESelectInfo::Direct )
163   Вызывает InitalMapCombo->RefreshOptions()
166 Вызывает CacheArchitectures()
167 Вызывает CacheBuildTargets()
```

<a id="sym-155808"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::AddProjectProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 176 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::AddProjectProperty(FLaunchProfileTreeNode & HeadingNode)
```

AST · строки 176–210

```
178 Если (ProfileType == EProfileType::Basic)
183   Вызывает HeadingNode.AddWidget( LOCTEXT("ProjectLabel", "Project"), { .Validation = FValidation( {ELauncherProfileValidationErrors::NoProjectSelected} ), }, SNew(SCustomLaunchProjectCombo) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::SetProjectName) .SelectedProject(this, &FGenericProfileTreeBuilder::GetProjectPath) .HasProject(this, &FGenericProfileTreeBuilder::HasProject) .CurrentProjectOption(SCustomLaunchProjectCombo::ECurrentProjectOption::Empty) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) )
195 Иначе
197   Вызывает HeadingNode.AddWidget( LOCTEXT("ProjectLabel", "Project"), { .Validation = FValidation( {ELauncherProfileValidationErrors::NoProjectSelected} ), }, SNew(SCustomLaunchProjectCombo) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::SetProjectName) .SelectedProject(this, &FGenericProfileTreeBuilder::GetProjectPath) .HasProject(this, &FGenericProfileTreeBuilder::HasProject) .ShowAnyProjectOption(true) .CurrentProjectOption(SCustomLaunchProjectCombo::ECurrentProjectOption::ActualProject) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) )
```

<a id="sym-155809"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 212 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 212–251

```
214 Если (Owner.ProfileType == EProfileType::Basic)
219   Вызывает HeadingNode.AddWidget( LOCTEXT("TargetLabel", "Target"), { .IsDefault = [this]() { return !BuildCookRun->HasBuildTargetSpecified() || (BuildCookRun->GetBuildTargets().Num() == 0); }, .SetToDefault = [this]() { SetBuildTargets(TArray<FString>()); }, .IsEnabled = [this]() { return Model->AreProjectSettingsReady(Owner.Profile); }, .Validation = FValidation( {ELauncherProfileValidationErrors::BuildTargetCookVariantMismatch, ELauncherProfileValidationErrors::BuildTargetIsRequired, ELauncherProfileValidationErrors::CookOnTheFlyDoesntSupportServer} ), }, SAssignNew(BuildTargetCombo, SCustomLaunchBuildTargetCombo, Model) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetBuildTargets) .SelectedBuildTargets(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetBuildTargets) .SelectedProject(Owner.AsShared(), &FGenericProfileTreeBuilder::GetProjectPath) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) )
233 Иначе
235   Вызывает HeadingNode.AddWidget( LOCTEXT("TargetLabel", "Target"), { .IsDefault = [this]() { return !BuildCookRun->HasBuildTargetSpecified() || (BuildCookRun->GetBuildTargets().Num() == 0); }, .SetToDefault = [this]() { SetBuildTargets(TArray<FString>()); }, .IsEnabled = [this]() { return Owner.Profile->HasProjectSpecified() && Model->AreProjectSettingsReady(Owner.Profile); }, .Validation = FValidation( {ELauncherProfileValidationErrors::BuildTargetCookVariantMismatch, ELauncherProfileValidationErrors::BuildTargetIsRequired, ELauncherProfileValidationErrors::CookOnTheFlyDoesntSupportServer}, {TEXT("Validation_GameAndClientTargetsDisallowed")}), }, SAssignNew(BuildTargetCombo, SCustomLaunchBuildTargetCombo, Model) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetBuildTargets) .SelectedBuildTargets(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetBuildTargets) .SelectedProject(Owner.AsShared(), &FGenericProfileTreeBuilder::GetProjectPath) //.SetAdvancedPlatformsOption(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetHasAdvancedPlatformTargets) // @todo: prevent this from being toggled until the final design on client/server build configuration. only exising multi-target/multi-platform profiles will have multiselectable platforms/target controls .GetAdvancedPlatformsOption(this, &FGenericProfileTreeBuilder::FBuildCookRun::HasAdvancedPlatformTargets) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) )
```

<a id="sym-155810"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b0d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 221 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b0d02()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Возвращает !BuildCookRun->HasBuildTargetSpecified() || (BuildCookRun->GetBuildTargets().Num() == 0)
```

<a id="sym-155811"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b0e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 222 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b0e02()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Вызывает SetBuildTargets(TArray<FString>())
```

<a id="sym-155812"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b0f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 223 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b0f02()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Возвращает Model->AreProjectSettingsReady(Owner.Profile)
```

<a id="sym-155813"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b1002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 237 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b1002()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [this]
237 Возвращает !BuildCookRun->HasBuildTargetSpecified() || (BuildCookRun->GetBuildTargets().Num() == 0)
```

<a id="sym-155814"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b1102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 238 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b1102()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [this]
238 Вызывает SetBuildTargets(TArray<FString>())
```

<a id="sym-155815"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b1202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 239 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty::__anon4a7aa54b1202()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Возвращает Owner.Profile->HasProjectSpecified() && Model->AreProjectSettingsReady(Owner.Profile)
```

<a id="sym-155816"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 253 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 253–267

```
255 Вызывает HeadingNode.AddWidget( LOCTEXT("PlatformLabel", "Platform"), { .IsEnabled = [this]() { return Model->AreProjectSettingsReady(Owner.Profile); }, .Validation = FValidation({ELauncherProfileValidationErrors::NoPlatformSelected, ELauncherProfileValidationErrors::NoPlatformSDKInstalled}), }, SAssignNew(PlatformCombo, SCustomLaunchPlatformCombo) .SelectedPlatforms(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetSelectedPlatforms) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetSelectedPlatforms) .GetAdvancedPlatformsOption(this, &FGenericProfileTreeBuilder::FBuildCookRun::HasAdvancedPlatformTargets) .SupportedBuildTargets_Lambda( [this]() { return CachedBuildTargetTypes; } ) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) )
```

<a id="sym-155817"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty::__anon4a7aa54b1302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 257 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty::__anon4a7aa54b1302()
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [this]
257 Возвращает Model->AreProjectSettingsReady(Owner.Profile)
```

<a id="sym-155818"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty::__anon4a7aa54b1402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 264 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty::__anon4a7aa54b1402()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Возвращает CachedBuildTargetTypes
```

<a id="sym-155819"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddConfigurationProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 270 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddConfigurationProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 270–293

```
272 Объявляет — TArray<EBuildConfiguration> ValidConfigurations;
274 Объявляет — static const EBuildConfiguration AllConfigurations[] = { EBuildConfiguration::Debug, EBuildConfiguration::DebugGame, EBuildConfiguration::Development, EBuildConfiguration::Test, EBuildConfiguration::Shipping };
275 Перебор — for (EBuildConfiguration Configuration : AllConfigurations)
278   Если (FInstalledPlatformInfo::Get().IsValidConfiguration(Configuration))
280     Вызывает ValidConfigurations.Add(Configuration)
284 Вызывает HeadingNode.AddWidget( LOCTEXT("ConfigurationLabel", "Configuration"), { .Validation = FValidation({ELauncherProfileValidationErrors::NoBuildConfigurationSelected, ELauncherProfileValidationErrors::ShippingDoesntSupportCommandlineOptionsCantUseCookOnTheFly}), }, SNew(SCustomLaunchLexToStringCombo<EBuildConfiguration>) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetBuildConfiguration) .SelectedItem(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetBuildConfiguration) .Items(ValidConfigurations) )
```

<a id="sym-155820"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddContentSchemeProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 295 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddContentSchemeProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 295–308

```
297 Вызывает HeadingNode.AddWidget( LOCTEXT("ContentSchemeLabel", "Content Scheme"), { .Validation = FValidation( {ELauncherProfileValidationErrors::CookOnTheFlyDoesntSupportServer, ELauncherProfileValidationErrors::ShippingDoesntSupportCommandlineOptionsCantUseCookOnTheFly, ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch}, {TEXT("Validation_ZenNeedsIoStore"), TEXT("Validation_ZenNeedsRemotePermission")} ), }, SNew(SCustomLaunchContentSchemeCombo) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetContentScheme) .SelectedContentScheme_Lambda( [this]() { return ContentScheme; } ) .IsContentSchemeAvailable(this, &FGenericProfileTreeBuilder::FBuildCookRun::IsContentSchemeAvailable) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) )
```

<a id="sym-155821"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddContentSchemeProperty::__anon4a7aa54b1502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 304 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddContentSchemeProperty::__anon4a7aa54b1502()
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [this]
304 Возвращает ContentScheme
```

<a id="sym-155822"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 310 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 310–322

```
314 Вызывает HeadingNode.AddBoolean( LOCTEXT("CompressPakFilesLabel", "Compress Pak Files"), { .GetValue = [this]() { return BuildCookRun->IsCompressed(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetCompressed(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsCompressed(); }, .IsVisible = ForPak, } )
```

<a id="sym-155823"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty::__anon4a7aa54b1602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 316 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty::__anon4a7aa54b1602()
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [this]
316 Возвращает BuildCookRun->IsCompressed()
```

<a id="sym-155824"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty::__anon4a7aa54b1702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 317 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty::__anon4a7aa54b1702(bool bValue)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Вызывает BuildCookRun->SetCompressed(bValue)
```

<a id="sym-155825"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty::__anon4a7aa54b1802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 318 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty::__anon4a7aa54b1802()
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [this]
318 Возвращает Owner.DefaultBuildCookRun->IsCompressed()
```

<a id="sym-155826"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 324 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 324–335

```
326 Вызывает HeadingNode.AddBoolean( LOCTEXT("GenerateChunksLabel", "Generate Chunks"), { .GetValue = [this]() { return BuildCookRun->IsGeneratingChunks(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetGenerateChunks(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsGeneratingChunks(); }, .IsVisible = ForPak, .Validation = FValidation({ELauncherProfileValidationErrors::GeneratingChunksRequiresCookByTheBook, ELauncherProfileValidationErrors::GeneratingChunksRequiresUnrealPak}), } )
```

<a id="sym-155827"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty::__anon4a7aa54b1902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 328 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty::__anon4a7aa54b1902()
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [this]
328 Возвращает BuildCookRun->IsGeneratingChunks()
```

<a id="sym-155828"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty::__anon4a7aa54b1a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 329 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty::__anon4a7aa54b1a02(bool bValue)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [this]
329 Вызывает BuildCookRun->SetGenerateChunks(bValue)
```

<a id="sym-155829"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty::__anon4a7aa54b1b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 330 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty::__anon4a7aa54b1b02()
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — [this]
330 Возвращает Owner.DefaultBuildCookRun->IsGeneratingChunks()
```

<a id="sym-155830"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenSnapshotProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 337 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenSnapshotProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 337–346

```
339 Вызывает HeadingNode.AddWidget(LOCTEXT("ZenSnapshotLabel", "Closest Zen Snapshot"), { .IsVisible = [this]() { return ForContent(); } }, SNew(STextBlock) .Text(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetZenSnapshotText) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")))
```

<a id="sym-155831"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenSnapshotProperty::__anon4a7aa54b1c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 341 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenSnapshotProperty::__anon4a7aa54b1c02()
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [this]
341 Возвращает ForContent()
```

<a id="sym-155832"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetZenSnapshotText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 348 · function

```
FText ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetZenSnapshotText() const
```

Границы Ctags · строки 348–352

```
350 Объявляет — int32 Build = Owner.Profile->GetZenSnapshot();
351 Возвращает FText::FromString(FString::FromInt(Build))
```

<a id="sym-155833"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 354 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 354–365

```
356 Вызывает HeadingNode.AddBoolean( LOCTEXT("ImportZenSnapshotLabel", "Import Best Match Zen Snapshot"), { .GetValue = [this]() { return BuildCookRun->IsImportingZenSnapshot(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetImportingZenSnapshot(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsImportingZenSnapshot(); }, .IsVisible = ForContent, .Validation = FValidation({ELauncherProfileValidationErrors::CopyToDeviceRequiresCookByTheBook}), } )
```

<a id="sym-155834"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty::__anon4a7aa54b1d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 358 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty::__anon4a7aa54b1d02()
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [this]
358 Возвращает BuildCookRun->IsImportingZenSnapshot()
```

<a id="sym-155835"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty::__anon4a7aa54b1e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 359 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty::__anon4a7aa54b1e02(bool bValue)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [this]
359 Вызывает BuildCookRun->SetImportingZenSnapshot(bValue)
```

<a id="sym-155836"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty::__anon4a7aa54b1f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 360 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty::__anon4a7aa54b1f02()
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [this]
360 Возвращает Owner.DefaultBuildCookRun->IsImportingZenSnapshot()
```

<a id="sym-155837"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 367 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 367–378

```
369 Вызывает HeadingNode.AddDirectoryString( LOCTEXT("ZenPakStreamingPathLabel", "Zen Pak Streaming Path"), { .GetValue = [this]() { return BuildCookRun->GetZenPakStreamingPath(); }, .SetValue = [this](FString Value) { BuildCookRun->SetZenPakStreamingPath(Value); }, .GetDefaultValue = EmptyString, .IsVisible = ForZenWS, .Validation = FValidation({ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch}), } )
```

<a id="sym-155838"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty::__anon4a7aa54b2002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 371 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty::__anon4a7aa54b2002()
```

Лямбда AST · строки 371–371

```
371 Захват лямбды — [this]
371 Возвращает BuildCookRun->GetZenPakStreamingPath()
```

<a id="sym-155839"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty::__anon4a7aa54b2102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 372 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty::__anon4a7aa54b2102(FString Value)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [this]
372 Вызывает BuildCookRun->SetZenPakStreamingPath(Value)
```

<a id="sym-155840"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 380 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 380–554

```
382 Объявляет — auto TryGetTargetPlatform = [this](const ITargetPlatform*& OutPlatform) { const TArray<FString>& CookedPlatforms = BuildCookRun->GetCookedPlatforms(); if (CookedPlatforms.Num() == 1) { const TArray<ITargetPlatform*>& TargetPlatforms = GetTargetPlatformManager()->GetTargetPlatforms(); for (const ITargetPlatform* TargetPlatform : TargetPlatforms) { if (CookedPlatforms[0] == TargetPlatform->PlatformName()) { OutPlatform = TargetPlatform; return true; } } } OutPlatform = nullptr; return false; };
402 Объявляет — auto HasNonTrivialPatchGeneration = [TryGetTargetPlatform]() { const ITargetPlatform* Platform; return TryGetTargetPlatform(Platform) && Platform->HasNonTrivialPatchGeneration(); };
408 Объявляет — auto IsBasedOnReleaseVersionVisible = [this] { return ForSubmissionPackage() && (BuildCookRun->IsCreatingDLC() || BuildCookRun->IsGeneratingPatch()); };
413 Объявляет — auto IsOriginalReleaseVersionVisible = [this, TryGetTargetPlatform] { const ITargetPlatform* Platform; return ForSubmissionPackage() && TryGetTargetPlatform(Platform) && Platform->RequiresOriginalReleaseVersionForPatch() && BuildCookRun->IsGeneratingPatch(); };
421 Вызывает HeadingNode.AddWidget( FText::GetEmpty(), { .IsVisible = [this,HasNonTrivialPatchGeneration]() { return ForSubmissionPackage() && HasNonTrivialPatchGeneration(); } }, SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.LightGroupBorder")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Warning")) [ SNew(STextBlock) .Margin(FMargin(8,2)) .ColorAndOpacity(FLinearColor::White) .AutoWrapText(true) .Text(LOCTEXT("ComplexPkgInfo", "This platform has some additional complexities for creating submission packages and patches. Please refer to the relevant documentation for details.")) ] ) // ... release version ... .AddBoolean( LOCTEXT("CreateReleaseLabel", "Create Release Version"), { .GetValue = [this]() { return BuildCookRun->IsCreatingReleaseVersion(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetCreateReleaseVersion(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsCreatingReleaseVersion(); }, .IsVisible = ForSubmissionPackage, } ) .AddString( LOCTEXT("ReleaseVersionNameLabel", "Release Version Name"), { .GetValue = [this]() { return BuildCookRun->GetCreateReleaseVersionName(); }, .SetValue = [this](FString Value) { BuildCookRun->SetCreateReleaseVersionName(Value); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->GetCreateReleaseVersionName(); }, .IsVisible = ForSubmissionPackage, .IsEnabled = [this]() { return BuildCookRun->IsCreatingReleaseVersion() || BuildCookRun->IsGeneratingPatch(); }, } ) // ... various release/distribution options .... .AddBoolean( LOCTEXT("EncryptIniLabel", "Encrypt ini files"), { .GetValue = [this]() { return BuildCookRun->IsEncryptingIniFiles(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetEncryptingIniFiles(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsEncryptingIniFiles(); }, .IsVisible = ForSubmissionPackage, } ) .AddBoolean( LOCTEXT("ForDistributionLabel", "This build is for distribution to the public"), { .GetValue = [this]() { return BuildCookRun->IsForDistribution(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetForDistribution(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsForDistribution(); }, .IsVisible = ForSubmissionPackage, } ) .AddBoolean( LOCTEXT("IncludePrereqLabel", "Include an installer for prerequisites"), { .GetValue = [this]() { return BuildCookRun->IsIncludingPrerequisites(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetIncludePrerequisites(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsIncludingPrerequisites(); }, .IsVisible = ForSubmissionPackage, } ) .AddBoolean( LOCTEXT("BinaryConfigLabel", "Make a binary config file for faster runtime settings"), { .GetValue = [this]() { return BuildCookRun->MakeBinaryConfig(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetMakeBinaryConfig(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->MakeBinaryConfig(); }, .IsVisible = ForSubmissionPackage, } ) // ... patch/DLC options ... .AddBoolean( LOCTEXT("CreatePatchLabel", "Create Patch"), { .GetValue = [this]() { return BuildCookRun->IsGeneratingPatch(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetGeneratePatch(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsGeneratingPatch(); }, .IsVisible = [this]() { return ForSubmissionPackage(); }, .IsEnabled = [this]() { return !BuildCookRun->IsCreatingDLC(); }, } ) .AddBoolean( LOCTEXT("CreateDLCLabel", "Create DLC"), { .GetValue = [this]() { return BuildCookRun->IsCreatingDLC(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetCreateDLC(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsCreatingDLC(); }, .IsVisible = [this]() { return ForSubmissionPackage(); }, .IsEnabled = [this]() { return !BuildCookRun->IsGeneratingPatch(); }, } ) .AddString( LOCTEXT("BasedOnReleaseVersionNameLabel", "Based On Release Version Name"), { .GetValue = [this]() { return BuildCookRun->GetBasedOnReleaseVersionName(); }, .SetValue = [this](FString Value) { BuildCookRun->SetBasedOnReleaseVersionName(Value); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->GetBasedOnReleaseVersionName(); }, .IsVisible = IsBasedOnReleaseVersionVisible, } ) .AddString( LOCTEXT("OriginalReleaseVersionNameLabel", "Original Release Version Name"), { .GetValue = [this]() { return BuildCookRun->GetOriginalReleaseVersionName(); }, .SetValue = [this](FString Value) { BuildCookRun->SetOriginalReleaseVersionName(Value); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->GetOriginalReleaseVersionName(); }, .IsVisible = IsOriginalReleaseVersionVisible, } ) .AddBoolean( LOCTEXT("AddPatchLevelLabel", "Add Patch Level (not generally needed)"), { .GetValue = [this]() { return BuildCookRun->ShouldAddPatchLevel(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetAddPatchLevel(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->ShouldAddPatchLevel(); }, .IsVisible = [this]() { return ForSubmissionPackage() && BuildCookRun->IsGeneratingPatch(); }, } ) .AddString( LOCTEXT("DLCNameLabel", "DLC Name"), { .GetValue = [this]() { return BuildCookRun->GetDLCName(); }, .SetValue = [this](FString Value) { BuildCookRun->SetDLCName(Value); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->GetDLCName(); }, .IsVisible = [this]() { return ForSubmissionPackage() && BuildCookRun->IsCreatingDLC(); }, } ) .AddBoolean( LOCTEXT("DLCIncludeEngineLabel", "DLC Includes Engine Content"), { .GetValue = [this]() { return BuildCookRun->IsDLCIncludingEngineContent(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetDLCIncludeEngineContent(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsDLCIncludingEngineContent(); }, .IsVisible = [this]() { return ForSubmissionPackage() && BuildCookRun->IsCreatingDLC(); }, } )
```

<a id="sym-155841"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 383 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2202(const ITargetPlatform*& OutPlatform)
```

Лямбда AST · строки 383–400

```
382 Захват лямбды — [this]
384 Объявляет — const TArray<FString>& CookedPlatforms = BuildCookRun->GetCookedPlatforms();
385 Если (CookedPlatforms.Num() == 1)
387   Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = GetTargetPlatformManager()->GetTargetPlatforms();
388   Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms)
390     Если (CookedPlatforms[0] == TargetPlatform->PlatformName())
392       Записывает в OutPlatform значение TargetPlatform
393       Возвращает true
398 Записывает в OutPlatform значение nullptr
399 Возвращает false
```

<a id="sym-155842"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 403 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2302()
```

Лямбда AST · строки 403–406

```
402 Захват лямбды — [TryGetTargetPlatform]
404 Объявляет — const ITargetPlatform* Platform;
405 Возвращает TryGetTargetPlatform(Platform) && Platform->HasNonTrivialPatchGeneration()
```

<a id="sym-155843"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 409 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2402
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [this]
410 Возвращает ForSubmissionPackage() && (BuildCookRun->IsCreatingDLC() || BuildCookRun->IsGeneratingPatch())
```

<a id="sym-155844"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 414 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2502
```

Лямбда AST · строки 414–417

```
413 Захват лямбды — [this, TryGetTargetPlatform]
415 Объявляет — const ITargetPlatform* Platform;
416 Возвращает ForSubmissionPackage() && TryGetTargetPlatform(Platform) && Platform->RequiresOriginalReleaseVersionForPatch() && BuildCookRun->IsGeneratingPatch()
```

<a id="sym-155845"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 423 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2602()
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this,HasNonTrivialPatchGeneration]
423 Возвращает ForSubmissionPackage() && HasNonTrivialPatchGeneration()
```

<a id="sym-155846"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 440 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2702()
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Возвращает BuildCookRun->IsCreatingReleaseVersion()
```

<a id="sym-155847"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 441 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2802(bool bValue)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [this]
441 Вызывает BuildCookRun->SetCreateReleaseVersion(bValue)
```

<a id="sym-155848"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 442 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2902()
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [this]
442 Возвращает Owner.DefaultBuildCookRun->IsCreatingReleaseVersion()
```

<a id="sym-155849"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 448 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2a02()
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [this]
448 Возвращает BuildCookRun->GetCreateReleaseVersionName()
```

<a id="sym-155850"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 449 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2b02(FString Value)
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [this]
449 Вызывает BuildCookRun->SetCreateReleaseVersionName(Value)
```

<a id="sym-155851"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 450 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2c02()
```

Лямбда AST · строки 450–450

```
450 Захват лямбды — [this]
450 Возвращает Owner.DefaultBuildCookRun->GetCreateReleaseVersionName()
```

<a id="sym-155852"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 452 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2d02()
```

Лямбда AST · строки 452–452

```
452 Захват лямбды — [this]
452 Возвращает BuildCookRun->IsCreatingReleaseVersion() || BuildCookRun->IsGeneratingPatch()
```

<a id="sym-155853"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 459 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2e02()
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [this]
459 Возвращает BuildCookRun->IsEncryptingIniFiles()
```

<a id="sym-155854"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 460 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b2f02(bool bValue)
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — [this]
460 Вызывает BuildCookRun->SetEncryptingIniFiles(bValue)
```

<a id="sym-155855"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 461 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3002()
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [this]
461 Возвращает Owner.DefaultBuildCookRun->IsEncryptingIniFiles()
```

<a id="sym-155856"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 467 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3102()
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [this]
467 Возвращает BuildCookRun->IsForDistribution()
```

<a id="sym-155857"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 468 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3202(bool bValue)
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — [this]
468 Вызывает BuildCookRun->SetForDistribution(bValue)
```

<a id="sym-155858"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 469 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3302()
```

Лямбда AST · строки 469–469

```
469 Захват лямбды — [this]
469 Возвращает Owner.DefaultBuildCookRun->IsForDistribution()
```

<a id="sym-155859"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 475 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3402()
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [this]
475 Возвращает BuildCookRun->IsIncludingPrerequisites()
```

<a id="sym-155860"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 476 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3502(bool bValue)
```

Лямбда AST · строки 476–476

```
476 Захват лямбды — [this]
476 Вызывает BuildCookRun->SetIncludePrerequisites(bValue)
```

<a id="sym-155861"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 477 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3602()
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [this]
477 Возвращает Owner.DefaultBuildCookRun->IsIncludingPrerequisites()
```

<a id="sym-155862"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 483 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3702()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [this]
483 Возвращает BuildCookRun->MakeBinaryConfig()
```

<a id="sym-155863"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 484 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3802(bool bValue)
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — [this]
484 Вызывает BuildCookRun->SetMakeBinaryConfig(bValue)
```

<a id="sym-155864"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 485 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3902()
```

Лямбда AST · строки 485–485

```
485 Захват лямбды — [this]
485 Возвращает Owner.DefaultBuildCookRun->MakeBinaryConfig()
```

<a id="sym-155865"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 493 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3a02()
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — [this]
493 Возвращает BuildCookRun->IsGeneratingPatch()
```

<a id="sym-155866"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 494 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3b02(bool bValue)
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — [this]
494 Вызывает BuildCookRun->SetGeneratePatch(bValue)
```

<a id="sym-155867"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 495 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3c02()
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — [this]
495 Возвращает Owner.DefaultBuildCookRun->IsGeneratingPatch()
```

<a id="sym-155868"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 496 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3d02()
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — [this]
496 Возвращает ForSubmissionPackage()
```

<a id="sym-155869"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 497 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3e02()
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — [this]
497 Возвращает !BuildCookRun->IsCreatingDLC()
```

<a id="sym-155870"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 502 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b3f02()
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — [this]
502 Возвращает BuildCookRun->IsCreatingDLC()
```

<a id="sym-155871"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 503 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4002(bool bValue)
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — [this]
503 Вызывает BuildCookRun->SetCreateDLC(bValue)
```

<a id="sym-155872"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 504 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4102()
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — [this]
504 Возвращает Owner.DefaultBuildCookRun->IsCreatingDLC()
```

<a id="sym-155873"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 505 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4202()
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [this]
505 Возвращает ForSubmissionPackage()
```

<a id="sym-155874"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 506 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4302()
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — [this]
506 Возвращает !BuildCookRun->IsGeneratingPatch()
```

<a id="sym-155875"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 512 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4402()
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [this]
512 Возвращает BuildCookRun->GetBasedOnReleaseVersionName()
```

<a id="sym-155876"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 513 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4502(FString Value)
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [this]
513 Вызывает BuildCookRun->SetBasedOnReleaseVersionName(Value)
```

<a id="sym-155877"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 514 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4602()
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — [this]
514 Возвращает Owner.DefaultBuildCookRun->GetBasedOnReleaseVersionName()
```

<a id="sym-155878"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 520 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4702()
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [this]
520 Возвращает BuildCookRun->GetOriginalReleaseVersionName()
```

<a id="sym-155879"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 521 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4802(FString Value)
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [this]
521 Вызывает BuildCookRun->SetOriginalReleaseVersionName(Value)
```

<a id="sym-155880"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 522 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4902()
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [this]
522 Возвращает Owner.DefaultBuildCookRun->GetOriginalReleaseVersionName()
```

<a id="sym-155881"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 529 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4a02()
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — [this]
529 Возвращает BuildCookRun->ShouldAddPatchLevel()
```

<a id="sym-155882"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 530 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4b02(bool bValue)
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — [this]
530 Вызывает BuildCookRun->SetAddPatchLevel(bValue)
```

<a id="sym-155883"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 531 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4c02()
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [this]
531 Возвращает Owner.DefaultBuildCookRun->ShouldAddPatchLevel()
```

<a id="sym-155884"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 532 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4d02()
```

Лямбда AST · строки 532–532

```
532 Захват лямбды — [this]
532 Возвращает ForSubmissionPackage() && BuildCookRun->IsGeneratingPatch()
```

<a id="sym-155885"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 538 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4e02()
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — [this]
538 Возвращает BuildCookRun->GetDLCName()
```

<a id="sym-155886"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 539 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b4f02(FString Value)
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — [this]
539 Вызывает BuildCookRun->SetDLCName(Value)
```

<a id="sym-155887"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 540 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5002()
```

Лямбда AST · строки 540–540

```
540 Захват лямбды — [this]
540 Возвращает Owner.DefaultBuildCookRun->GetDLCName()
```

<a id="sym-155888"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 541 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5102()
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — [this]
541 Возвращает ForSubmissionPackage() && BuildCookRun->IsCreatingDLC()
```

<a id="sym-155889"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 546 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5202()
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [this]
546 Возвращает BuildCookRun->IsDLCIncludingEngineContent()
```

<a id="sym-155890"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 547 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5302(bool bValue)
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — [this]
547 Вызывает BuildCookRun->SetDLCIncludeEngineContent(bValue)
```

<a id="sym-155891"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 548 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5402()
```

Лямбда AST · строки 548–548

```
548 Захват лямбды — [this]
548 Возвращает Owner.DefaultBuildCookRun->IsDLCIncludingEngineContent()
```

<a id="sym-155892"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 549 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty::__anon4a7aa54b5502()
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [this]
549 Возвращает ForSubmissionPackage() && BuildCookRun->IsCreatingDLC()
```

<a id="sym-155893"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 557 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 557–568

```
559 Вызывает HeadingNode.AddBoolean( LOCTEXT("IncrementalCookLabel", "Incremental Cook"), { .GetValue = [this]() { return BuildCookRun->IsCookingIncrementally(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetIncrementalCooking(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsCookingIncrementally(); }, .IsVisible = ForEnabledCooked, .Validation = FValidation({ELauncherProfileValidationErrors::UnversionedAndIncremental}), } )
```

<a id="sym-155894"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty::__anon4a7aa54b5602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 561 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty::__anon4a7aa54b5602()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [this]
561 Возвращает BuildCookRun->IsCookingIncrementally()
```

<a id="sym-155895"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty::__anon4a7aa54b5702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 562 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty::__anon4a7aa54b5702(bool bValue)
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — [this]
562 Вызывает BuildCookRun->SetIncrementalCooking(bValue)
```

<a id="sym-155896"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty::__anon4a7aa54b5802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 563 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty::__anon4a7aa54b5802()
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [this]
563 Возвращает Owner.DefaultBuildCookRun->IsCookingIncrementally()
```

<a id="sym-155897"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 572 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 572–583

```
574 Вызывает HeadingNode.AddBoolean( LOCTEXT("CookLabel", "Cook Content"), { .GetValue = [this]() { return GetCook(); }, .SetValue = [this](bool bValue) { SetCook(bValue); }, .GetDefaultValue = [this]() { return GetCook(Owner.DefaultBuildCookRun); }, .IsVisible = ForCooked, .Validation = FValidation({ELauncherProfileValidationErrors::CopyToDeviceRequiresCookByTheBook, ELauncherProfileValidationErrors::GeneratingPatchesCanOnlyRunFromByTheBookCookMode, ELauncherProfileValidationErrors::GeneratingChunksRequiresCookByTheBook}), } )
```

<a id="sym-155898"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty::__anon4a7aa54b5902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 576 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty::__anon4a7aa54b5902()
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — [this]
576 Возвращает GetCook()
```

<a id="sym-155899"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty::__anon4a7aa54b5a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 577 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty::__anon4a7aa54b5a02(bool bValue)
```

Лямбда AST · строки 577–577

```
577 Захват лямбды — [this]
577 Вызывает SetCook(bValue)
```

<a id="sym-155900"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty::__anon4a7aa54b5b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 578 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty::__anon4a7aa54b5b02()
```

Лямбда AST · строки 578–578

```
578 Захват лямбды — [this]
578 Возвращает GetCook(Owner.DefaultBuildCookRun)
```

<a id="sym-155901"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 585 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 585–595

```
587 Вызывает HeadingNode.AddBoolean( LOCTEXT("BuildLabel", "Build the game"), { .GetValue = [this]() { return GetBuild(); }, .SetValue = [this](bool bValue) { SetBuild(bValue); }, .GetDefaultValue = [this]() { return GetBuild(Owner.DefaultBuildCookRun); }, .IsVisible = ForCodeBuild, } )
```

<a id="sym-155902"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty::__anon4a7aa54b5c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 589 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty::__anon4a7aa54b5c02()
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — [this]
589 Возвращает GetBuild()
```

<a id="sym-155903"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty::__anon4a7aa54b5d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 590 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty::__anon4a7aa54b5d02(bool bValue)
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — [this]
590 Вызывает SetBuild(bValue)
```

<a id="sym-155904"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty::__anon4a7aa54b5e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 591 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty::__anon4a7aa54b5e02()
```

Лямбда AST · строки 591–591

```
591 Захват лямбды — [this]
591 Возвращает GetBuild(Owner.DefaultBuildCookRun)
```

<a id="sym-155905"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 597 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 597–608

```
599 Вызывает HeadingNode.AddBoolean( LOCTEXT("ForceBuildLabel", "Build even if a pre-built target exists"), { .GetValue = [this]() { return GetForceBuild(); }, .SetValue = [this](bool bValue) { SetForceBuild(bValue); }, .GetDefaultValue = [this]() { return GetForceBuild(Owner.DefaultBuildCookRun); }, .IsVisible = ForCodeBuild, .IsEnabled = ForCode, } )
```

<a id="sym-155906"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty::__anon4a7aa54b5f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 601 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty::__anon4a7aa54b5f02()
```

Лямбда AST · строки 601–601

```
601 Захват лямбды — [this]
601 Возвращает GetForceBuild()
```

<a id="sym-155907"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty::__anon4a7aa54b6002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 602 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty::__anon4a7aa54b6002(bool bValue)
```

Лямбда AST · строки 602–602

```
602 Захват лямбды — [this]
602 Вызывает SetForceBuild(bValue)
```

<a id="sym-155908"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty::__anon4a7aa54b6102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 603 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty::__anon4a7aa54b6102()
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — [this]
603 Возвращает GetForceBuild(Owner.DefaultBuildCookRun)
```

<a id="sym-155909"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 610 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 610–643

```
612 Объявляет — static const struct { EBuildTargetType TargetType; FText Label; } PerTargetTypeArchitectures[] = { { EBuildTargetType::Game, LOCTEXT("GameArchitectureLabel", "Game Architecture") }, { EBuildTargetType::Client, LOCTEXT("ClientArchitectureLabel", "Client Architecture") }, { EBuildTargetType::Server, LOCTEXT("ServerArchitectureLabel", "Server Architecture") }, { EBuildTargetType::Editor, LOCTEXT("EditorArchitectureLabel", "Edtor Architecture") }, };
625 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(PerTargetTypeArchitectures); Index++)
627   Объявляет — EBuildTargetType TargetType = PerTargetTypeArchitectures[Index].TargetType;
629   Вызывает HeadingNode.AddWidget( PerTargetTypeArchitectures[Index].Label, { .IsDefault = [this, TargetType]() { return GetArchitecture(TargetType).IsEmpty(); }, .SetToDefault = [this, TargetType]() { SetArchitecture(FString(), TargetType); }, .IsVisible = [this, TargetType]() { return CachedBuildTargetTypes.Contains(TargetType) && CachedBuildTargetArchitectures[TargetType].Num() > 0; } }, SNew(SCustomLaunchStringCombo) .OnSelectionChanged( this, &FGenericProfileTreeBuilder::FBuildCookRun::SetArchitecture, TargetType ) .SelectedItem( this, &FGenericProfileTreeBuilder::FBuildCookRun::GetArchitecture, TargetType) .GetDisplayName( this, &FGenericProfileTreeBuilder::FBuildCookRun::GetArchitectureDisplayName ) .Items_Lambda( [this, TargetType]() { return CachedBuildTargetArchitectures[TargetType];} ) )
```

<a id="sym-155910"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 631 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6302()
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — [this, TargetType]
631 Возвращает GetArchitecture(TargetType).IsEmpty()
```

<a id="sym-155911"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 632 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6402()
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — [this, TargetType]
632 Вызывает SetArchitecture(FString(), TargetType)
```

<a id="sym-155912"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 633 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6502()
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — [this, TargetType]
633 Возвращает CachedBuildTargetTypes.Contains(TargetType) && CachedBuildTargetArchitectures[TargetType].Num() > 0
```

<a id="sym-155913"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 639 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty::__anon4a7aa54b6602()
```

Лямбда AST · строки 639–639

```
639 Захват лямбды — [this, TargetType]
639 Возвращает CachedBuildTargetArchitectures[TargetType]
```

<a id="sym-155914"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 648 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 648–659

```
650 Вызывает HeadingNode.AddDirectoryString( LOCTEXT("CustomStagingPathLabel", "Stage Directory Override"), { .GetValue = [this]() { return BuildCookRun->GetPackageDirectory(); }, .SetValue = [this](FString Value) { BuildCookRun->SetPackageDirectory(Value); }, .GetDefaultValue = EmptyString, .IsVisible = ForCooked, .Validation = FValidation({ELauncherProfileValidationErrors::NoPackageDirectorySpecified}), } )
```

<a id="sym-155915"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty::__anon4a7aa54b6702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 652 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty::__anon4a7aa54b6702()
```

Лямбда AST · строки 652–652

```
652 Захват лямбды — [this]
652 Возвращает BuildCookRun->GetPackageDirectory()
```

<a id="sym-155916"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty::__anon4a7aa54b6802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 653 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty::__anon4a7aa54b6802(FString Value)
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — [this]
653 Вызывает BuildCookRun->SetPackageDirectory(Value)
```

<a id="sym-155917"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 661 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 661–671

```
663 Вызывает HeadingNode.AddBoolean( LOCTEXT("ArchiveBuildLabel", "Archive Build"), { .GetValue = [this]() { return BuildCookRun->IsArchiving(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetArchive(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsArchiving(); }, .IsVisible = ForCooked, } )
```

<a id="sym-155918"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty::__anon4a7aa54b6902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 665 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty::__anon4a7aa54b6902()
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [this]
665 Возвращает BuildCookRun->IsArchiving()
```

<a id="sym-155919"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty::__anon4a7aa54b6a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 666 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty::__anon4a7aa54b6a02(bool bValue)
```

Лямбда AST · строки 666–666

```
666 Захват лямбды — [this]
666 Вызывает BuildCookRun->SetArchive(bValue)
```

<a id="sym-155920"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty::__anon4a7aa54b6b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 667 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty::__anon4a7aa54b6b02()
```

Лямбда AST · строки 667–667

```
667 Захват лямбды — [this]
667 Возвращает Owner.DefaultBuildCookRun->IsArchiving()
```

<a id="sym-155921"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 674 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 674–686

```
676 Вызывает HeadingNode.AddDirectoryString( LOCTEXT("ArchivePathLabel", "Archive Directory"), { .GetValue = [this]() { return BuildCookRun->GetArchiveDirectory(); }, .SetValue = [this](FString Value) { BuildCookRun->SetArchiveDirectory(Value); }, .GetDefaultValue = EmptyString, .IsVisible = ForCooked, .IsEnabled = [this]() { return BuildCookRun->IsArchiving(); }, .Validation = FValidation({ELauncherProfileValidationErrors::NoArchiveDirectorySpecified}), } )
```

<a id="sym-155922"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty::__anon4a7aa54b6c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 678 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty::__anon4a7aa54b6c02()
```

Лямбда AST · строки 678–678

```
678 Захват лямбды — [this]
678 Возвращает BuildCookRun->GetArchiveDirectory()
```

<a id="sym-155923"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty::__anon4a7aa54b6d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 679 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty::__anon4a7aa54b6d02(FString Value)
```

Лямбда AST · строки 679–679

```
679 Захват лямбды — [this]
679 Вызывает BuildCookRun->SetArchiveDirectory(Value)
```

<a id="sym-155924"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty::__anon4a7aa54b6e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 682 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty::__anon4a7aa54b6e02()
```

Лямбда AST · строки 682–682

```
682 Захват лямбды — [this]
682 Возвращает BuildCookRun->IsArchiving()
```

<a id="sym-155925"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 690 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 690–701

```
692 Вызывает HeadingNode.AddBoolean( LOCTEXT("DeployLabel", "Deploy To Device"), { .GetValue = [this]() { return GetDeployToDevice(); }, .SetValue = [this](bool bValue) { SetDeployToDevice(bValue); }, .GetDefaultValue = [this]() { return GetDeployToDevice(Owner.DefaultBuildCookRun); }, .IsVisible = [this]() { return (ContentScheme != EContentScheme::CookOnTheFly) && (ContentScheme != EContentScheme::SubmissionPackage); }, .Validation = FValidation({ELauncherProfileValidationErrors::CopyToDeviceRequiresCookByTheBook, ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch, ELauncherProfileValidationErrors::DeployedDeviceGroupRequired }), } )
```

<a id="sym-155926"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b6f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 694 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b6f02()
```

Лямбда AST · строки 694–694

```
694 Захват лямбды — [this]
694 Возвращает GetDeployToDevice()
```

<a id="sym-155927"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b7002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 695 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b7002(bool bValue)
```

Лямбда AST · строки 695–695

```
695 Захват лямбды — [this]
695 Вызывает SetDeployToDevice(bValue)
```

<a id="sym-155928"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b7102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 696 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b7102()
```

Лямбда AST · строки 696–696

```
696 Захват лямбды — [this]
696 Возвращает GetDeployToDevice(Owner.DefaultBuildCookRun)
```

<a id="sym-155929"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b7202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 697 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty::__anon4a7aa54b7202()
```

Лямбда AST · строки 697–697

```
697 Захват лямбды — [this]
697 Возвращает (ContentScheme != EContentScheme::CookOnTheFly) && (ContentScheme != EContentScheme::SubmissionPackage)
```

<a id="sym-155930"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 703 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 703–714

```
705 Вызывает HeadingNode.AddBoolean( LOCTEXT("DeployModifiedLabel", "Only Deploy Modified Content"), { .GetValue = [this]() { return BuildCookRun->IsDeployingIncrementally(); }, .SetValue = [this](bool bValue) { BuildCookRun->SetIncrementalDeploying(bValue); }, .GetDefaultValue = [this]() { return Owner.DefaultBuildCookRun->IsDeployingIncrementally(); }, .IsVisible = [this]() { return (ContentScheme != EContentScheme::CookOnTheFly) && (ContentScheme != EContentScheme::SubmissionPackage); }, .IsEnabled = ForDeployment, } )
```

<a id="sym-155931"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 707 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7302()
```

Лямбда AST · строки 707–707

```
707 Захват лямбды — [this]
707 Возвращает BuildCookRun->IsDeployingIncrementally()
```

<a id="sym-155932"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 708 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7402(bool bValue)
```

Лямбда AST · строки 708–708

```
708 Захват лямбды — [this]
708 Вызывает BuildCookRun->SetIncrementalDeploying(bValue)
```

<a id="sym-155933"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 709 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7502()
```

Лямбда AST · строки 709–709

```
709 Захват лямбды — [this]
709 Возвращает Owner.DefaultBuildCookRun->IsDeployingIncrementally()
```

<a id="sym-155934"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 710 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty::__anon4a7aa54b7602()
```

Лямбда AST · строки 710–710

```
710 Захват лямбды — [this]
710 Возвращает (ContentScheme != EContentScheme::CookOnTheFly) && (ContentScheme != EContentScheme::SubmissionPackage)
```

<a id="sym-155935"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetDeviceProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 716 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetDeviceProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 716–726

```
718 Вызывает HeadingNode.AddWidget( LOCTEXT("TargetDeviceLabel", "Target Device"), { .IsVisible = [this]() { return (ContentScheme != EContentScheme::CookOnTheFly) && (ContentScheme != EContentScheme::SubmissionPackage); }, .IsEnabled = ForDeployment, .Validation = FValidation( {ELauncherProfileValidationErrors::BuildTargetCookVariantMismatch, ELauncherProfileValidationErrors::LaunchDeviceIsUnauthorized} ), }, CreateDeployDeviceWidget() )
```

<a id="sym-155936"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetDeviceProperty::__anon4a7aa54b7702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 720 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetDeviceProperty::__anon4a7aa54b7702()
```

Лямбда AST · строки 720–720

```
720 Захват лямбды — [this]
720 Возвращает (ContentScheme != EContentScheme::CookOnTheFly) && (ContentScheme != EContentScheme::SubmissionPackage)
```

<a id="sym-155937"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 729 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 729–740

```
731 Вызывает HeadingNode.AddBoolean( LOCTEXT("RunLabel", "Run"), { .GetValue = [this]() { return GetIsRunning(); }, .SetValue = [this](bool bValue) { SetIsRunning(bValue); }, .GetDefaultValue = [this]() { return GetIsRunning(Owner.DefaultBuildCookRun); }, .IsVisible = [this]() { return (ContentScheme != EContentScheme::SubmissionPackage) && Owner.Profile->GetAutomatedTests().Num() == 0; }, // run is implied when there are automated tests .Validation = FValidation({ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch, ELauncherProfileValidationErrors::NoLaunchRoleDeviceAssigned}), } )
```

<a id="sym-155938"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 733 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7802()
```

Лямбда AST · строки 733–733

```
733 Захват лямбды — [this]
733 Возвращает GetIsRunning()
```

<a id="sym-155939"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 734 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7902(bool bValue)
```

Лямбда AST · строки 734–734

```
734 Захват лямбды — [this]
734 Вызывает SetIsRunning(bValue)
```

<a id="sym-155940"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 735 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7a02()
```

Лямбда AST · строки 735–735

```
735 Захват лямбды — [this]
735 Возвращает GetIsRunning(Owner.DefaultBuildCookRun)
```

<a id="sym-155941"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 736 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty::__anon4a7aa54b7b02()
```

Лямбда AST · строки 736–736

```
736 Захват лямбды — [this]
736 Возвращает (ContentScheme != EContentScheme::SubmissionPackage) && Owner.Profile->GetAutomatedTests().Num() == 0
```

<a id="sym-155942"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 743 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 743–766

```
746 Вызывает HeadingNode.AddWidget( LOCTEXT("InitialMapLabel", "Initial Map"), { .IsDefault = [this]() { return BuildCookRun->GetDefaultLaunchRole()->GetInitialMap().IsEmpty(); }, .SetToDefault = [this]() { BuildCookRun->GetDefaultLaunchRole()->SetInitialMap(FString()); InitalMapCombo->SetSelectedItem(GetInitialMap()); }, .IsVisible = [this]() { return (ContentScheme != EContentScheme::SubmissionPackage); }, .IsEnabled = ForRun, .Validation = FValidation({ELauncherProfileValidationErrors::InitialMapNotAvailable}), }, SAssignNew(InitalMapCombo, SSearchableComboBox) .OptionsSource(&Owner.CachedStartupMaps) .OnSelectionChanged( this, &FGenericProfileTreeBuilder::FBuildCookRun::OnInitialMapChanged ) .OnGenerateWidget( Owner.AsShared(), &FGenericProfileTreeBuilder::OnGenerateComboWidget ) .OnComboBoxOpening( Owner.AsShared(), &FGenericProfileTreeBuilder::CacheStartupMapList ) .Content() [ SNew(STextBlock) .Text_Lambda( [this]() { return FText::FromString( *BuildCookRun->GetDefaultLaunchRole()->GetInitialMap() ); } ) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] )
```

<a id="sym-155943"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 748 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7c02()
```

Лямбда AST · строки 748–748

```
748 Захват лямбды — [this]
748 Возвращает BuildCookRun->GetDefaultLaunchRole()->GetInitialMap().IsEmpty()
```

<a id="sym-155944"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 749 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7d02()
```

Лямбда AST · строки 749–749

```
749 Захват лямбды — [this]
749 Вызывает BuildCookRun->GetDefaultLaunchRole()->SetInitialMap(FString())
749 Вызывает InitalMapCombo->SetSelectedItem(GetInitialMap())
```

<a id="sym-155945"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 750 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7e02()
```

Лямбда AST · строки 750–750

```
750 Захват лямбды — [this]
750 Возвращает (ContentScheme != EContentScheme::SubmissionPackage)
```

<a id="sym-155946"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 762 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty::__anon4a7aa54b7f02()
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — [this]
762 Возвращает FText::FromString( *BuildCookRun->GetDefaultLaunchRole()->GetInitialMap() )
```

<a id="sym-155947"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 769 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty(FLaunchProfileTreeNode & HeadingNode)
```

Границы Ctags · строки 769–813

```
771 Вызывает HeadingNode.AddCommandLineString( LOCTEXT("CommandLineLabel", "Additional Command Line"), { .GetValue = [this]() { return GetCommandLine(EBuildTargetType::Unknown); }, .SetValue = [this](FString Value) { SetCommandLine(Value, EBuildTargetType::Unknown); }, .GetDefaultValue = EmptyString, .IsVisible = [this]() { return (ContentScheme != EContentScheme::SubmissionPackage); }, .IsEnabled = ForRun, .Validation = FValidation({ELauncherProfileValidationErrors::MalformedLaunchCommandLine}), } )
785 Объявляет — static const struct { EBuildTargetType TargetType; FText Label; } PerTargetTypeCmdLine[] = { { EBuildTargetType::Game, LOCTEXT("CommandLineLabelGame", "Game Command Line") }, { EBuildTargetType::Client, LOCTEXT("CommandLineLabelClient", "Client Command Line") }, { EBuildTargetType::Server, LOCTEXT("CommandLineLabelServer", "Server Command Line") }, { EBuildTargetType::Editor, LOCTEXT("CommandLineLabelEditor", "Editor Command Line") }, };
798 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(PerTargetTypeCmdLine); Index++)
800   Объявляет — EBuildTargetType TargetType = PerTargetTypeCmdLine[Index].TargetType;
802   Вызывает HeadingNode.AddCommandLineString( PerTargetTypeCmdLine[Index].Label, { .GetValue = [this, TargetType]() { return GetCommandLine(TargetType); }, .SetValue = [this, TargetType](FString Value) { SetCommandLine(Value, TargetType); }, .GetDefaultValue = EmptyString, .IsVisible = [this, TargetType]() { return HasAdvancedPlatformTargets() && CachedBuildTargetTypes.Contains(TargetType); }, .IsEnabled = ForRun, } )
```

<a id="sym-155948"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 773 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8002()
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — [this]
773 Возвращает GetCommandLine(EBuildTargetType::Unknown)
```

<a id="sym-155949"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 774 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8102(FString Value)
```

Лямбда AST · строки 774–774

```
774 Захват лямбды — [this]
774 Вызывает SetCommandLine(Value, EBuildTargetType::Unknown)
```

<a id="sym-155950"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 776 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8202()
```

Лямбда AST · строки 776–776

```
776 Захват лямбды — [this]
776 Возвращает (ContentScheme != EContentScheme::SubmissionPackage)
```

<a id="sym-155951"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 804 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8402()
```

Лямбда AST · строки 804–804

```
804 Захват лямбды — [this, TargetType]
804 Возвращает GetCommandLine(TargetType)
```

<a id="sym-155952"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 805 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8502(FString Value)
```

Лямбда AST · строки 805–805

```
805 Захват лямбды — [this, TargetType]
805 Вызывает SetCommandLine(Value, TargetType)
```

<a id="sym-155953"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 807 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty::__anon4a7aa54b8602()
```

Лямбда AST · строки 807–807

```
807 Захват лямбды — [this, TargetType]
807 Возвращает HasAdvancedPlatformTargets() && CachedBuildTargetTypes.Contains(TargetType)
```

<a id="sym-155954"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 836 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnValidateProfile(ILauncherProfileUATCommandRef UATCommand)
```

Границы Ctags · строки 836–866

```
838 Если (UATCommand != BuildCookRun)
840   Завершает вызов без значения
843 Если (!Model->AreProjectSettingsReady(Owner.Profile))
845   Завершает вызов без значения
849 Если ((ContentScheme == EContentScheme::ZenStreaming || ContentScheme == EContentScheme::ZenPakStreaming))
851   Если (!Model->GetProjectSettings(Owner.Profile).bUseIoStore)
853     Вызывает Owner.Profile->AddCustomError(TEXT("Validation_ZenNeedsIoStore"), LOCTEXT("Error_ZenNeedsIoStore", "Zen Workflows require IoStore to be enabled in your project's Packaging Settings. It cannot be overridden in a profile"), BuildCookRun.ToSharedPtr())
856   Если (!Model->GetProjectSettings(Owner.Profile).bAllowRemoteNetworkService && Model->IsUsingRemotePlatform(BuildCookRun))
858     Вызывает Owner.Profile->AddCustomError(TEXT("Validation_ZenNeedsRemotePermission"), LOCTEXT("Error_ZenNeedsRemotePermission", "Zen Workflows for remote devices need [Zen.AutoLaunch]:RemoteNetworkService to be a non-None value. It cannot be overridden in a profile"), BuildCookRun.ToSharedPtr())
862 Если (CachedBuildTargetTypes.Contains(EBuildTargetType::Game) && CachedBuildTargetTypes.Contains(EBuildTargetType::Client))
864   Вызывает Owner.Profile->AddCustomError(TEXT("Validation_GameAndClientTargetsDisallowed"), LOCTEXT("Error_NoGameAndClient", "Cannot specify Game and Client targets to be built together"), BuildCookRun.ToSharedPtr())
```

<a id="sym-155955"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 868 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnProjectSettingsReady(const FString & ProjectPath)
```

Границы Ctags · строки 868–875

```
870 Если (ProjectPath == Owner.Profile->GetProjectPath())
872   Вызывает CacheBuildTargets()
873   Вызывает OnValidateProfile(BuildCookRun)
```

<a id="sym-155956"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 877 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandAdded(const ILauncherProfileUATCommandRef & UATCommand)
```

AST · строки 877–884

```
879 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun();
880 Если (BuildCookRun.IsValid())
882   Вызывает BuildCookRunData.Add(BuildCookRun.ToSharedRef(), MakeShared<FBuildCookRun>(*this, BuildCookRun.ToSharedRef(), Model))
```

<a id="sym-155957"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 886 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandRemoved(const ILauncherProfileUATCommandRef & UATCommand)
```

AST · строки 886–893

```
888 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun();
889 Если (BuildCookRun.IsValid())
891   Вызывает BuildCookRunData.Remove(BuildCookRun.ToSharedRef())
```

<a id="sym-155958"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 895 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::OnPropertyChanged()
```

AST · строки 895–909

```
897 Если (ProfileType == EProfileType::Basic)
901 Иначе
903   Вызывает Model->GetProfileManager()->SaveJSONProfile(Profile)
906 Вызывает TreeData->OnPropertyChanged()
908 Записывает в bStartupMapCacheDirty значение true
```

<a id="sym-155959"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::CacheStartupMapList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 912 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::CacheStartupMapList() const
```

AST · строки 912–952

```
914 Если (!bStartupMapCacheDirty)
916   Завершает вызов без значения
918 Записывает в bStartupMapCacheDirty значение false
920 Вызывает CachedStartupMaps.Reset()
921 Вызывает CachedStartupMaps.Add(MakeShared<FString>())
923 Объявляет — TSet<FString> AddedMaps;
924 Перебор — for (const FString& Map : Model->GetAvailableProjectMapNames(Profile->GetProjectBasePath()))
926   Вызывает CachedStartupMaps.Add(MakeShared<FString>(Map))
927   Вызывает AddedMaps.Add(Map)
932 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
934   Перебор — for (const FString& CookedMap : BuildCookRun->GetCookedMaps())
936     Если (!AddedMaps.Contains(CookedMap))
938       Вызывает CachedStartupMaps.Add(MakeShared<FString>(CookedMap))
939       Вызывает AddedMaps.Add(CookedMap)
945 Перебор — for (const TPair<ILauncherProfileBuildCookRunRef,TSharedRef<FBuildCookRun>>& Pair : BuildCookRunData)
947   Если (Pair.Value->InitalMapCombo.IsValid())
949     Вызывает Pair.Value->InitalMapCombo->RefreshOptions()
```

<a id="sym-155960"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheArchitectures

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 954 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheArchitectures()
```

Границы Ctags · строки 954–990

```
956 Вызывает CachedBuildTargetArchitectures.Reset()
957 Вызывает CachedBuildTargetArchitectures.Add(EBuildTargetType::Game)
958 Вызывает CachedBuildTargetArchitectures.Add(EBuildTargetType::Client)
959 Вызывает CachedBuildTargetArchitectures.Add(EBuildTargetType::Server)
960 Вызывает CachedBuildTargetArchitectures.Add(EBuildTargetType::Editor)
963 Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : Model->GetPlatformInfos(BuildCookRun))
965   Объявляет — const ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(PlatformInfo->IniPlatformName);
966   Если (TargetPlatform)
968     Объявляет — TArray<FString> PossibleArchitectures;
969     Вызывает TargetPlatform->GetPossibleArchitectures(PossibleArchitectures)
971     Перебор — for (const FString& PossibleArchitecture : PossibleArchitectures)
973       Вызывает CachedBuildTargetArchitectures[PlatformInfo->PlatformType].AddUnique(PossibleArchitecture)
979 Объявляет — auto InsertProjectDefault = []( TArray<FString>& Architectures ) { if (Architectures.Num() > 0) { Architectures.Insert(FString(), 0); } };
986 Вызывает InsertProjectDefault( CachedBuildTargetArchitectures[EBuildTargetType::Game] )
987 Вызывает InsertProjectDefault( CachedBuildTargetArchitectures[EBuildTargetType::Client] )
988 Вызывает InsertProjectDefault( CachedBuildTargetArchitectures[EBuildTargetType::Server] )
989 Вызывает InsertProjectDefault( CachedBuildTargetArchitectures[EBuildTargetType::Editor] )
```

<a id="sym-155961"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheArchitectures::__anon4a7aa54b8702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 980 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheArchitectures::__anon4a7aa54b8702( TArray<FString>& Architectures )
```

Лямбда AST · строки 980–985

```
979 Захват лямбды — []
981 Если (Architectures.Num() > 0)
983   Вызывает Architectures.Insert(FString(), 0)
```

<a id="sym-155962"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 992 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheBuildTargets()
```

Границы Ctags · строки 992–1009

```
994 Вызывает CachedBuildTargetTypes.Reset()
996 Если (Model->AreProjectSettingsReady(Owner.Profile))
998   Объявляет — TArray<FTargetInfo> TargetInfos = Model->GetBuildTargetInfos(Owner.Profile, BuildCookRun);
999   Перебор — for (const FTargetInfo& TargetInfo : TargetInfos)
1001     Вызывает CachedBuildTargetTypes.Add(TargetInfo.Type)
1004   Если (bHasAdvancedPlatformTargets && PlatformCombo.IsValid())
1006     Вызывает PlatformCombo->RefreshPlatformsList()
```

<a id="sym-155963"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnGenerateComboWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1013 · function

```
TSharedRef<SWidget> ProjectLauncher::FGenericProfileTreeBuilder::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 1013–1019

```
1015 Возвращает SNew(STextBlock) .Text(InComboString.IsValid() ? FText::FromString(*InComboString) : FText::GetEmpty() ) .Font(FCoreStyle::Get().GetFontStyle("SmallFont"))
```

<a id="sym-155964"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetSelectedPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1023 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetSelectedPlatforms(TArray<FString> SelectedPlatforms)
```

Границы Ctags · строки 1023–1062

```
1025 Если (bHasAdvancedPlatformTargets)
1027   Вызывает BuildCookRun->ClearCookedPlatforms()
1028   Перебор — for (const FString& Platform : SelectedPlatforms)
1030     Вызывает BuildCookRun->AddCookedPlatform(Platform)
1033 Иначе
1035   Вызывает BuildCookRun->ClearCookedPlatforms()
1037   Объявляет — FString BuildTarget = (GetBuildTargets().Num() > 0) ? GetBuildTargets()[0] : FString();
1038   Объявляет — FTargetInfo BuildTargetInfo = Model->GetBuildTargetInfo(BuildTarget, Owner.GetProjectPath());
1040   Перебор — for (const FString& Platform : SelectedPlatforms)
1042     Вызывает BuildCookRun->AddCookedPlatform( FModel::GetBuildTargetPlatformName(Platform, BuildTargetInfo))
1046 Если (BuildCookRun->GetDefaultDeployPlatform() != NAME_None)
1048   Объявляет — FString DeployPlatform = (GetSelectedPlatforms().Num() > 0) ? GetSelectedPlatforms()[0] : FPlatformProperties::IniPlatformName();
1049   Вызывает BuildCookRun->SetDefaultDeployPlatform(FName(*DeployPlatform))
1052 Вызывает ValidateArchitectures()
1054 Вызывает Owner.OnPropertyChanged()
1056 Если (DeployDeviceListView)
1058   Вызывает DeployDeviceListView->OnSelectedPlatformChanged()
1061 Вызывает CacheArchitectures()
```

<a id="sym-155965"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetSelectedPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1064 · function

```
TArray<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetSelectedPlatforms() const
```

Границы Ctags · строки 1064–1081

```
1066 Объявляет — TArray<FString> Platforms;
1068 Если (bHasAdvancedPlatformTargets)
1070   Записывает в Platforms значение BuildCookRun->GetCookedPlatforms()
1072 Иначе
1074   Перебор — for (const FString& Platform : BuildCookRun->GetCookedPlatforms())
1076     Вызывает Platforms.Add(FModel::GetPlatformNameWithFlavor(Platform))
1080 Возвращает MoveTemp(Platforms)
```

<a id="sym-155966"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::GetProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1084 · function

```
FString ProjectLauncher::FGenericProfileTreeBuilder::GetProjectPath() const
```

Возвращает результат Model->GetProjectPath с аргументами Profile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает Model->GetProjectPath(Profile)
```

<a id="sym-155967"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::SetProjectName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1089 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::SetProjectName(FString ProjectPath)
```

AST · строки 1089–1100

```
1091 Вызывает Profile->SetProjectPath(ProjectPath)
1092 Вызывает Profile->SetProjectSpecified(!ProjectPath.IsEmpty())
1094 Если (Model->AreProjectSettingsReady(Profile))
1096   Вызывает ValidateBuildTargets(ProjectPath)
1099 Вызывает OnPropertyChanged()
```

<a id="sym-155968"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::HasProject

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1102 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::HasProject() const
```

Возвращает результат Profile->HasProjectSpecified без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1102–1105

```
1104 Возвращает Profile->HasProjectSpecified()
```

<a id="sym-155969"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::ValidateBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1107 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::ValidateBuildTargets(const FString & InProjectPath)
```

AST · строки 1107–1122

```
1109 Если (InProjectPath == Profile->GetProjectPath())
1111   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
1113     Вызывает Model->EnsureValidBuildTarget(Profile, BuildCookRun)
1115     Если (ProfileType != EProfileType::Basic )
1117       Вызывает Model->UpdateCookedPlatformsFromBuildTarget(Profile, BuildCookRun)
1120   Вызывает OnPropertyChanged()
```

<a id="sym-155970"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1124 · function

```
TArray<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildTargets() const
```

Границы Ctags · строки 1124–1142

```
1126 Если (Owner.ProfileType == EProfileType::Basic)
1128   Вызывает check(!bHasAdvancedPlatformTargets)
1129   Если (BuildCookRun->HasBuildTargetSpecified())
1131     Возвращает BuildCookRun->GetBuildTargets()
1133   Иначе
1135     Возвращает TArray<FString>{Model->GetProfileManager()->GetBuildTarget()}
1138 Иначе
1140   Возвращает BuildCookRun->GetBuildTargets()
```

<a id="sym-155971"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1144 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildTargets(TArray<FString> BuildTargets)
```

Границы Ctags · строки 1144–1178

```
1146 Вызывает BuildCookRun->ClearBuildTargets()
1147 Если (BuildTargets.Num() == 0 || BuildTargets.Contains(FString()))
1149   Вызывает BuildCookRun->SetBuildTargetSpecified(false)
1151 Иначе
1153   Вызывает BuildCookRun->SetBuildTargetSpecified(true)
1155   Перебор — for (const FString& BuildTarget : BuildTargets)
1157     Вызывает BuildCookRun->AddBuildTarget(BuildTarget)
1160 Вызывает CacheBuildTargets()
1163 Если (!bHasAdvancedPlatformTargets)
1165   Если (Owner.ProfileType == EProfileType::Basic )
1167     Вызывает Model->UpdatedCookedPlatformsFromDeployDeviceProxy(Owner.Profile, BuildCookRun)
1169   Иначе
1171     Вызывает Model->UpdateCookedPlatformsFromBuildTarget(Owner.Profile, BuildCookRun)
1175 Вызывает ValidateArchitectures()
1177 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155972"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildConfiguration

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1181 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildConfiguration(EBuildConfiguration BuildConfiguration)
```

Границы Ctags · строки 1181–1185

```
1183 Вызывает BuildCookRun->SetBuildConfiguration(BuildConfiguration)
1184 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155973"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildConfiguration

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1187 · function

```
EBuildConfiguration ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildConfiguration() const
```

Возвращает результат BuildCookRun->GetBuildConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1187–1190

```
1189 Возвращает BuildCookRun->GetBuildConfiguration()
```

<a id="sym-155974"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::RefreshContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1194 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::RefreshContentScheme()
```

Границы Ctags · строки 1194–1198

```
1196 Объявляет — EContentScheme CurrentContentScheme = Model->DetermineProfileContentScheme(BuildCookRun);
1197 Вызывает SetContentScheme(CurrentContentScheme)
```

<a id="sym-155975"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1200 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetContentScheme(EContentScheme InContentScheme)
```

Границы Ctags · строки 1200–1211

```
1202 Объявляет — FProjectSettings ProjectSettings = Model->GetProjectSettings(Owner.Profile);
1204 Объявляет — ELauncherProfileDeploymentModes::Type DeploymentMode = GetDeployToDevice() ? ELauncherProfileDeploymentModes::CopyToDevice : ELauncherProfileDeploymentModes::DoNotDeploy;
1205 Вызывает Model->SetProfileContentScheme(InContentScheme, ProjectSettings, BuildCookRun, bShouldCook, DeploymentMode )
1208 Записывает в ContentScheme значение Model->DetermineProfileContentScheme(BuildCookRun)
1210 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155976"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::IsContentSchemeAvailable

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1213 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::IsContentSchemeAvailable(EContentScheme InContentScheme,FText & OutReason) const
```

Границы Ctags · строки 1213–1262

```
1215 Объявляет — FProjectSettings ProjectSettings = Model->GetProjectSettings(Owner.Profile);
1218 Если (Owner.ProfileType == EProfileType::Basic && InContentScheme == EContentScheme::ZenPakStreaming)
1221   Возвращает false
1225 Если (Owner.ProfileType == EProfileType::Basic && InContentScheme == EContentScheme::SubmissionPackage)
1228   Возвращает false
1232 Если (InContentScheme == EContentScheme::LooseFiles && ProjectSettings.bUseZenStore)
1234   Записывает в OutReason значение LOCTEXT("NoLooseFilesReason", "Loose Files cannot be used when Zen Store is enabled in Project Settings")
1235   Возвращает false
1240 Если (InContentScheme == EContentScheme::ZenPakStreaming && !ProjectSettings.bHasAutomaticZenPakStreamingWorkspaceCreation)
1242   Записывает в OutReason значение LOCTEXT("NoZenPakReason", "Automatic Zen Pak streaming workspace creation has not been enabled in Project Settings")
1243   Возвращает false
1247 Если ((InContentScheme == EContentScheme::ZenStreaming || InContentScheme == EContentScheme::ZenPakStreaming) && !ProjectSettings.bAllowRemoteNetworkService && Model->IsUsingRemotePlatform(BuildCookRun))
1250   Записывает в OutReason значение LOCTEXT("NoZenReason", "Zen Streaming to a remote device requires RemoteNetworkService")
1251   Возвращает false
1255 Если (InContentScheme == EContentScheme::SubmissionPackage && BuildCookRun->GetBuildConfiguration() != EBuildConfiguration::Shipping)
1257   Записывает в OutReason значение LOCTEXT("SubPkgShippingOnly", "Submission packages require a Shipping build")
1258   Возвращает false
1261 Возвращает true
```

<a id="sym-155977"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1266 · function

```
FString ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCommandLine(EBuildTargetType BuildTarget) const
```

Границы Ctags · строки 1266–1281

```
1268 Если (BuildTarget == EBuildTargetType::Unknown)
1272   Объявляет — FString CommandLine = BuildCookRun->GetAdditionalCommandLineParameters().TrimStartAndEnd() + TEXT(" ") + BuildCookRun->GetDefaultLaunchRole()->GetUATCommandLine().TrimStartAndEnd();
1273   Вызывает CommandLine.TrimStartAndEndInline()
1275   Возвращает CommandLine
1277 Иначе
1279   Возвращает BuildCookRun->GetAdditionalTargetCommandLineParameters(BuildTarget).TrimStartAndEnd()
```

<a id="sym-155978"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1283 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCommandLine(const FString & NewCommandLine,EBuildTargetType BuildTarget)
```

Границы Ctags · строки 1283–1295

```
1285 Если (BuildTarget == EBuildTargetType::Unknown)
1287   Вызывает BuildCookRun->SetAdditionalCommandLineParameters(NewCommandLine)
1288   Вызывает BuildCookRun->GetDefaultLaunchRole()->SetCommandLine(TEXT(""))
1290 Иначе
1292   Вызывает BuildCookRun->SetAdditionalTargetCommandLineParameters(NewCommandLine, BuildTarget)
1294 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155979"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCook

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1303 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCook(bool bCook)
```

Границы Ctags · строки 1303–1307

```
1305 Записывает в bShouldCook значение bCook
1306 Вызывает RefreshContentScheme()
```

<a id="sym-155980"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCook

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1309 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCook(ILauncherProfileBuildCookRunPtr InBuildCookRun) const
```

Границы Ctags · строки 1309–1316

```
1311 Если (InBuildCookRun == nullptr)
1313   Записывает в InBuildCookRun значение BuildCookRun
1315 Возвращает (InBuildCookRun->GetCookMode() != ELauncherProfileCookModes::DoNotCook)
```

<a id="sym-155981"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CreateDeployDeviceWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1324 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CreateDeployDeviceWidget()
```

Границы Ctags · строки 1324–1394

```
1326 Если (Owner.ProfileType == EProfileType::Basic)
1328   Возвращает SNew(SCustomLaunchDeviceListView) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceIDs) .SelectedDevices(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceIDs) .AllPlatforms(true) .SingleSelect(true)
1335 Иначе
1337   Возвращает SNew(SVerticalBox) // device picker options +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EDeployDeviceOption>) .Value( this, &FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceOption) .OnValueChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceOption) +SSegmentedControl<EDeployDeviceOption>::Slot(EDeployDeviceOption::Default) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DefaultDeviceLabel", "Default Device")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] +SSegmentedControl<EDeployDeviceOption>::Slot(EDeployDeviceOption::Selected) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectedDevicesLabel", "Selected Devices")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ] ] // device picker list +SVerticalBox::Slot() .FillHeight(1) [ SNew(SVerticalResizeBox) .Visibility_Lambda([this](){ return (GetDeployDeviceOption() == EDeployDeviceOption::Selected) ? EVisibility::Visible : EVisibility::Collapsed; } ) .HandleHeight(4) .ContentHeight(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceListHeight) .ContentHeightChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceListHeight) .HandleColor( FAppStyle::Get().GetSlateColor("Colors.Secondary").GetSpecifiedColor() ) [ SAssignNew(DeployDeviceListView, SCustomLaunchDeviceListView) .OnSelectionChanged(this, &FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceIDs) .SelectedDevices(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceIDs) .Platforms(this, &FGenericProfileTreeBuilder::FBuildCookRun::GetSelectedPlatforms) ] ]
```

<a id="sym-155982"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CreateDeployDeviceWidget::__anon4a7aa54b8802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1380 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CreateDeployDeviceWidget::__anon4a7aa54b8802()
```

Лямбда AST · строки 1380–1380

```
1380 Захват лямбды — [this]
1380 Возвращает (GetDeployDeviceOption() == EDeployDeviceOption::Selected) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-155983"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceIDs

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1398 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceIDs(TArray<FString> DeployDeviceIDs)
```

Границы Ctags · строки 1398–1417

```
1400 Если (BuildCookRun->GetDeployedDeviceGroup() == nullptr)
1402   Вызывает BuildCookRun->SetDeployedDeviceGroup(Model->GetProfileManager()->AddNewDeviceGroup())
1405 Вызывает BuildCookRun->GetDeployedDeviceGroup()->RemoveAllDevices()
1406 Перебор — for ( const FString& DeviceID : DeployDeviceIDs )
1408   Вызывает BuildCookRun->GetDeployedDeviceGroup()->AddDevice(DeviceID)
1411 Если (Owner.ProfileType == EProfileType::Basic)
1413   Вызывает Model->UpdatedCookedPlatformsFromDeployDeviceProxy(Owner.Profile, BuildCookRun)
1416 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155984"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceIDs

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1419 · function

```
TArray<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceIDs() const
```

Границы Ctags · строки 1419–1422

```
1421 Возвращает BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs()
```

<a id="sym-155985"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceListHeight

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1424 · function

```
float ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceListHeight() const
```

Границы Ctags · строки 1424–1427

```
1426 Возвращает DeployDeviceListHeight
```

<a id="sym-155986"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceListHeight

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1429 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceListHeight(float NewHeight)
```

Границы Ctags · строки 1429–1436

```
1431 Объявляет — static const float MinDeployDeviceListHeight = 100.0f;
1433 Записывает в DeployDeviceListHeight значение FMath::Max(NewHeight, MinDeployDeviceListHeight)
1435 Вызывает Owner.TreeData->RequestTreeRefresh()
```

<a id="sym-155987"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceOption

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1438 · function

```
FGenericProfileTreeBuilder::FBuildCookRun::EDeployDeviceOption ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceOption() const
```

Границы Ctags · строки 1438–1441

```
1440 Возвращает (BuildCookRun->GetDefaultDeployPlatform() == NAME_None) ? EDeployDeviceOption::Selected : EDeployDeviceOption::Default
1440 Операция — ;
```

<a id="sym-155988"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceOption

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1443 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceOption(EDeployDeviceOption NewDeployDeviceOption)
```

Границы Ctags · строки 1443–1474

```
1445 Объявляет — bool bShow = (NewDeployDeviceOption == EDeployDeviceOption::Selected);
1447 Если (bShow)
1449   Вызывает BuildCookRun->SetDefaultDeployPlatform(NAME_None)
1452   Если (CachedDeployDeviceIDs.Num() > 0 && BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs().Num() == 0)
1454     Вызывает SetDeployDeviceIDs(BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs())
1455     Вызывает CachedDeployDeviceIDs.Reset()
1458 Иначе
1461   Записывает в CachedDeployDeviceIDs значение BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs()
1462   Вызывает SetDeployDeviceIDs(TArray<FString>())
1464   Объявляет — FString DeployPlatform = (GetSelectedPlatforms().Num() > 0) ? GetSelectedPlatforms()[0] : FPlatformProperties::IniPlatformName();
1465   Вызывает BuildCookRun->SetDefaultDeployPlatform(FName(*DeployPlatform))
1468 Вызывает Owner.OnPropertyChanged()
1470 Если (DeployDeviceListView)
1472   Вызывает DeployDeviceListView->RefreshDeviceList()
```

<a id="sym-155989"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1477 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuild(bool bBuild)
```

Границы Ctags · строки 1477–1493

```
1479 Если (!bBuild)
1481   Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::DoNotBuild)
1483 Иначе
1483   Если (GetForceBuild(BuildCookRun))
1485     Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::Build)
1487   Иначе
1489     Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::Auto)
1492 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155990"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1495 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuild(ILauncherProfileBuildCookRunPtr InBuildCookRun) const
```

Границы Ctags · строки 1495–1502

```
1497 Если (InBuildCookRun == nullptr)
1499   Записывает в InBuildCookRun значение BuildCookRun
1501 Возвращает (InBuildCookRun->GetBuildMode() != ELauncherProfileBuildModes::DoNotBuild)
```

<a id="sym-155991"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetForceBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1504 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetForceBuild(bool bForceBuild)
```

Границы Ctags · строки 1504–1520

```
1506 Если (!GetBuild())
1508   Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::DoNotBuild)
1510 Иначе
1510   Если (bForceBuild)
1512     Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::Build)
1514   Иначе
1516     Вызывает BuildCookRun->SetBuildMode(ELauncherProfileBuildModes::Auto)
1519 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155992"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetForceBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1522 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetForceBuild(ILauncherProfileBuildCookRunPtr InBuildCookRun) const
```

Границы Ctags · строки 1522–1529

```
1524 Если (InBuildCookRun == nullptr)
1526   Записывает в InBuildCookRun значение BuildCookRun
1528 Возвращает (InBuildCookRun->GetBuildMode() == ELauncherProfileBuildModes::Build)
```

<a id="sym-155993"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetArchitecture

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1531 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetArchitecture(FString Architecture,EBuildTargetType BuildTargetType)
```

Границы Ctags · строки 1531–1555

```
1534 Объявляет — TArray<FString> Architectures;
1535 Если (!Architecture.IsEmpty())
1537   Вызывает Architectures.Add(Architecture)
1541 Если (BuildTargetType == EBuildTargetType::Game || BuildTargetType == EBuildTargetType::Client)
1543   Вызывает BuildCookRun->SetClientArchitectures(Architectures)
1545 Иначе
1545   Если (BuildTargetType == EBuildTargetType::Server)
1547     Вызывает BuildCookRun->SetServerArchitectures(Architectures)
1549   Иначе
1549     Если (BuildTargetType == EBuildTargetType::Editor)
1551       Вызывает BuildCookRun->SetEditorArchitectures(Architectures)
1554 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155994"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitecture

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1557 · function

```
FString ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitecture(EBuildTargetType BuildTargetType) const
```

Границы Ctags · строки 1557–1570

```
1560 Объявляет — TArray<FString> Architectures;
1561 Выбор ветви — switch (BuildTargetType)
1563   Ветка EBuildTargetType::Server
1563     Записывает в Architectures значение BuildCookRun->GetServerArchitectures()
1563     Выходит из ближайшего цикла или switch — break;
1564   Ветка EBuildTargetType::Editor
1564     Записывает в Architectures значение BuildCookRun->GetEditorArchitectures()
1564     Выходит из ближайшего цикла или switch — break;
1565   Ветка default
1565     Записывает в Architectures значение BuildCookRun->GetClientArchitectures()
1565     Выходит из ближайшего цикла или switch — break;
1569 Возвращает (Architectures.Num() > 0) ? Architectures[0] : FString()
```

<a id="sym-155995"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitectureDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1572 · function

```
FText ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitectureDisplayName(FString Architecture)
```

Границы Ctags · строки 1572–1586

```
1574 Если (Architecture.IsEmpty())
1576   Возвращает LOCTEXT("DefaultArchName", "Project Default")
1578 Иначе
1578   Если (Architecture == FPlatformMisc::GetHostArchitecture())
1580     Возвращает FText::Format(LOCTEXT("HostArchLabel", "{0} (this platform)"), FText::FromString(Architecture) )
1582   Иначе
1584     Возвращает FText::FromString(Architecture)
```

<a id="sym-155996"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::ValidateArchitectures

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1588 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::ValidateArchitectures()
```

Границы Ctags · строки 1588–1606

```
1590 Вызывает CacheArchitectures()
1594 Если (CachedBuildTargetArchitectures[EBuildTargetType::Game].Num() == 0 && CachedBuildTargetArchitectures[EBuildTargetType::Client].Num() == 0)
1596   Вызывает BuildCookRun->SetClientArchitectures(TArray<FString>())
1598 Если (CachedBuildTargetArchitectures[EBuildTargetType::Server].Num() == 0)
1600   Вызывает BuildCookRun->SetServerArchitectures(TArray<FString>())
1602 Если (CachedBuildTargetArchitectures[EBuildTargetType::Editor].Num() == 0)
1604   Вызывает BuildCookRun->SetEditorArchitectures(TArray<FString>())
```

<a id="sym-155997"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployToDevice

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1609 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployToDevice(bool bDeployToDevice)
```

Границы Ctags · строки 1609–1616

```
1611 Если (ContentScheme != EContentScheme::CookOnTheFly)
1613   Вызывает BuildCookRun->SetDeploymentMode(bDeployToDevice ? ELauncherProfileDeploymentModes::CopyToDevice : ELauncherProfileDeploymentModes::DoNotDeploy )
1614   Вызывает Owner.OnPropertyChanged()
```

<a id="sym-155998"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployToDevice

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1618 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployToDevice(ILauncherProfileBuildCookRunPtr InBuildCookRun) const
```

Границы Ctags · строки 1618–1625

```
1620 Если (InBuildCookRun == nullptr)
1622   Записывает в InBuildCookRun значение BuildCookRun
1624 Возвращает InBuildCookRun->GetDeploymentMode() != ELauncherProfileDeploymentModes::DoNotDeploy
```

<a id="sym-155999"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetIsRunning

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1628 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetIsRunning(bool bRun)
```

Передаёт управление BuildCookRun->SetLaunchMode с аргументами bRun ? ELauncherProfileLaunchModes::DefaultRole : ELauncherProfileLaunchModes::DoNotLaunch. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1628–1631

```
1630 Вызывает BuildCookRun->SetLaunchMode(bRun ? ELauncherProfileLaunchModes::DefaultRole : ELauncherProfileLaunchModes::DoNotLaunch)
```

<a id="sym-156000"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetIsRunning

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1633 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetIsRunning(ILauncherProfileBuildCookRunPtr InBuildCookRun) const
```

Границы Ctags · строки 1633–1641

```
1635 Если (InBuildCookRun == nullptr)
1637   Записывает в InBuildCookRun значение BuildCookRun
1640 Возвращает InBuildCookRun->GetLaunchMode() != ELauncherProfileLaunchModes::DoNotLaunch
```

