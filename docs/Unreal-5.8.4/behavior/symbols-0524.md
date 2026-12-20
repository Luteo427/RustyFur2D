# Записи 523001–524000

[По модулям](README.md) · [Предыдущий том](symbols-0523.md) · [Следующий том](symbols-0525.md)

<a id="sym-523001"></a>

## UCustomizableObjectNodeTable::GetAnimationColumns

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1101 · function

```
void UCustomizableObjectNodeTable::GetAnimationColumns(const FString & ColumnDisplayName,FString & AnimBPColumnName,FString & AnimSlotColumnName,FString & AnimTagColumnName) const
```

AST · строки 1101–1111

```
1103 Если (PinColumnDataMap.Contains(ColumnDisplayName))
1105   Объявляет — const FTableNodeColumnData& ColumnData = PinColumnDataMap[ColumnDisplayName];
1107   Записывает в AnimBPColumnName значение ColumnData.AnimInstanceColumnName
1108   Записывает в AnimSlotColumnName значение ColumnData.AnimSlotColumnName
1109   Записывает в AnimTagColumnName значение ColumnData.AnimTagColumnName
```

<a id="sym-523002"></a>

## UCustomizableObjectNodeTable::CheckPinUpdated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1114 · function

```
bool UCustomizableObjectNodeTable::CheckPinUpdated(const FString & PinName,const FName & PinType) const
```

AST · строки 1114–1129

```
1116 Если (UEdGraphPin* Pin = FindPin(PinName))
1118   Если (Pin->PinType.PinCategory != PinType)
1120     Возвращает true
1123 Иначе
1125   Возвращает true
1128 Возвращает false
```

<a id="sym-523003"></a>

## UCustomizableObjectNodeTable::GetSkeletalMeshAt

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1132 · function

```
FSoftObjectPtr UCustomizableObjectNodeTable::GetSkeletalMeshAt(const UEdGraphPin * Pin,const UDataTable * DataTable,const FName & RowName) const
```

AST · строки 1132–1162

```
1134 Если (!DataTable || !DataTable->GetRowStruct() || !Pin || !DataTable->GetRowNames().Contains(RowName))
1136   Возвращает {}
1139 Объявляет — const UScriptStruct* TableStruct = DataTable->GetRowStruct();
1143 Объявляет — FProperty* ColumnProperty = FindPinProperty(*Pin);
1145 Если (!ColumnProperty)
1147   Возвращает {}
1150 Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty))
1152   Если (uint8* RowData = DataTable->FindRowUnchecked(RowName))
1154     Если (uint8* CellData = ColumnProperty->ContainerPtrToValuePtr<uint8>(RowData, 0))
1156       Возвращает SoftObjectProperty->GetPropertyValue(CellData)
1161 Возвращает {}
```

<a id="sym-523004"></a>

## UCustomizableObjectNodeTable::GetAnimInstanceAt

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1165 · function

```
TSoftClassPtr<UAnimInstance> UCustomizableObjectNodeTable::GetAnimInstanceAt(const UEdGraphPin * Pin,const UDataTable * DataTable,const FName & RowName) const
```

AST · строки 1165–1210

```
1167 Если (!DataTable || !DataTable->GetRowStruct() || !Pin || !DataTable->GetRowNames().Contains(RowName))
1169   Возвращает TSoftClassPtr<UAnimInstance>()
1172 Объявляет — const UCustomizableObjectNodeTableObjectPinData* PinData = Cast<UCustomizableObjectNodeTableObjectPinData>(GetPinData(*Pin));
1174 Если (!PinData)
1176   Возвращает TSoftClassPtr<UAnimInstance>()
1179 Если (const FTableNodeColumnData* ColumnData = PinColumnDataMap.Find(PinData->ColumnDisplayName))
1181   Объявляет — FString AnimColumn = ColumnData->AnimInstanceColumnName;
1185   Объявляет — FProperty* ColumnProperty = FindColumnProperty(FName(*AnimColumn));
1187   Если (!ColumnProperty)
1189     Возвращает TSoftClassPtr<UAnimInstance>()
1192   Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(ColumnProperty))
1194     Если (uint8* RowData = DataTable->FindRowUnchecked(RowName))
1196       Если (uint8* CellData = ColumnProperty->ContainerPtrToValuePtr<uint8>(RowData, 0))
1198         Объявляет — TSoftClassPtr<UAnimInstance> AnimInstance(SoftClassProperty->GetPropertyValue(CellData).ToSoftObjectPath());
1200         Если (!AnimInstance.IsNull())
1202           Возвращает AnimInstance
1209 Возвращает TSoftClassPtr<UAnimInstance>()
```

<a id="sym-523005"></a>

## UCustomizableObjectNodeTableImagePinData::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1213 · function

```
void UCustomizableObjectNodeTableImagePinData::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 1213–1225

```
1215 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
1217 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddedAnyTextureTypeToPassThroughTextures)
1219   Если (bIsArrayTexture_DEPRECATED)
1221     Записывает в bIsNotTexture2D значение true
1222     Записывает в bIsArrayTexture_DEPRECATED значение false
```

<a id="sym-523006"></a>

## UCustomizableObjectNodeTableImagePinData::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1228 · function

```
void UCustomizableObjectNodeTableImagePinData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1228–1239

```
1230 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1232 Если (const FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
1234   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTableImagePinData, ImageMode))
1236     Вызывает NodeTable->ReconstructNode()
```

<a id="sym-523007"></a>

## UCustomizableObjectNodeTableImagePinData::CanEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1242 · function

```
bool UCustomizableObjectNodeTableImagePinData::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1242–1250

```
1244 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTableImagePinData, ImageMode))
1246   Возвращает !NodeTable->GetPin(*this)->LinkedTo.Num() && !bIsNotTexture2D
1249 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-523008"></a>

## UCustomizableObjectNodeTable::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1253 · function

```
UCustomizableObjectNodeTableRemapPins * UCustomizableObjectNodeTable::CreateRemapPinsDefault() const
```

AST · строки 1253–1256

```
1255 Возвращает NewObject<UCustomizableObjectNodeTableRemapPins>()
```

<a id="sym-523009"></a>

## UCustomizableObjectNodeTable::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1259 · function

```
bool UCustomizableObjectNodeTable::HasPinViewer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1259–1262

```
1261 Возвращает true
```

<a id="sym-523010"></a>

## UCustomizableObjectNodeTable::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1265 · function

```
TSharedPtr<IDetailsView> UCustomizableObjectNodeTable::CustomizePinDetails(const UEdGraphPin & Pin) const
```

AST · строки 1265–1284

```
1267 Если (UCustomizableObjectNodeTableImagePinData* PinData = Cast<UCustomizableObjectNodeTableImagePinData>(GetPinData(Pin)))
1269   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1271   Объявляет — FDetailsViewArgs DetailsViewArgs;
1272   Записывает в DetailsViewArgs.bAllowSearch значение false
1273   Записывает в DetailsViewArgs.bHideSelectionTip значение true
1275   Объявляет — const TSharedRef<IDetailsView> SettingsView = EditModule.CreateDetailView(DetailsViewArgs);
1276   Вызывает SettingsView->SetObject(PinData)
1278   Возвращает SettingsView
1280 Иначе
1282   Возвращает nullptr
```

<a id="sym-523011"></a>

## UCustomizableObjectNodeTable::GetColumnImageMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1287 · function

```
ETableTextureType UCustomizableObjectNodeTable::GetColumnImageMode(const FString & ColumnPropertyName) const
```

AST · строки 1287–1302

```
1289 Перебор — for (const UEdGraphPin* Pin : Pins)
1291   Если (const UCustomizableObjectNodeTableImagePinData* PinData = Cast<UCustomizableObjectNodeTableImagePinData>(GetPinData(*(Pin))))
1293     Если (PinData->ColumnPropertyName == ColumnPropertyName)
1295       Возвращает PinData->ImageMode
1300 Вызывает unimplemented()
1301 Возвращает {}
```

<a id="sym-523012"></a>

## UCustomizableObjectNodeTable::GetPinMeshType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1305 · function

```
ETableMeshPinType UCustomizableObjectNodeTable::GetPinMeshType(const UEdGraphPin * Pin) const
```

AST · строки 1305–1325

```
1307 Если ( Pin && Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Mesh)
1309   Объявляет — FProperty* Property = FindPinProperty(*Pin);
1311   Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
1313     Если (SoftObjectProperty->PropertyClass->IsChildOf(USkeletalMesh::StaticClass()))
1315       Возвращает ETableMeshPinType::SKELETAL_MESH
1317     Иначе
1317       Если (SoftObjectProperty->PropertyClass->IsChildOf(UStaticMesh::StaticClass()))
1319         Возвращает ETableMeshPinType::STATIC_MESH
1324 Возвращает ETableMeshPinType::NONE
```

<a id="sym-523013"></a>

## UCustomizableObjectNodeTable::GenerateSkeletalMeshMutableColumName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1328 · function

```
FString UCustomizableObjectNodeTable::GenerateSkeletalMeshMutableColumName(const FString & PinName,int32 LODIndex,int32 MaterialIndex) const
```

AST · строки 1328–1331

```
1330 Возвращает PinName + FString::Printf(TEXT(" LOD_%d "), LODIndex) + FString::Printf(TEXT("Mat_%d"), MaterialIndex)
```

<a id="sym-523014"></a>

## UCustomizableObjectNodeTable::GenerateStaticMeshMutableColumName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1334 · function

```
FString UCustomizableObjectNodeTable::GenerateStaticMeshMutableColumName(const FString & PinName,int32 MaterialIndex) const
```

AST · строки 1334–1337

```
1336 Возвращает PinName + FString::Printf(TEXT(" Mat_%d"), MaterialIndex)
```

<a id="sym-523015"></a>

## UCustomizableObjectNodeTable::GetTableNodeStruct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1340 · function

```
const UScriptStruct * UCustomizableObjectNodeTable::GetTableNodeStruct() const
```

AST · строки 1340–1360

```
1342 Объявляет — const UScriptStruct* TableStruct = nullptr;
1344 Если (TableDataGatheringMode == ETableDataGatheringSource::ETDGM_AssetRegistry)
1346   Если (TObjectPtr<UScriptStruct> LoadedStructure = UE::Mutable::Private::LoadObject(Structure))
1348     Записывает в TableStruct значение LoadedStructure
1351 Иначе
1353   Если (TObjectPtr<UDataTable> LoadedTable = UE::Mutable::Private::LoadObject(Table))
1355     Записывает в TableStruct значение LoadedTable->GetRowStruct()
1359 Возвращает TableStruct
```

<a id="sym-523016"></a>

## UCustomizableObjectNodeTable::GetColumnTitles

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1363 · function

```
TArray<FString> UCustomizableObjectNodeTable::GetColumnTitles() const
```

AST · строки 1363–1382

```
1365 Объявляет — TArray<FString> Result;
1366 Вызывает Result.Add(TEXT("Name"))
1368 Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
1370 Если (TableStruct)
1372   Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
1374     Объявляет — FProperty* Prop = *It;
1375     Вызывает check(Prop != nullptr)
1376     Объявляет — const FString DisplayName = DataTableUtils::GetPropertyExportName(Prop);
1377     Вызывает Result.Add(DisplayName)
1381 Возвращает Result
```

<a id="sym-523017"></a>

## UCustomizableObjectNodeTable::FindTableProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1385 · function

```
FProperty * UCustomizableObjectNodeTable::FindTableProperty(const FName & PropertyName) const
```

AST · строки 1385–1417

```
1387 Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
1389 Если (!TableStruct)
1391   Возвращает nullptr
1394 Объявляет — FProperty* Property = nullptr;
1396 Записывает в Property значение TableStruct->FindPropertyByName(PropertyName)
1397 Если (Property == nullptr && TableStruct->IsA<UUserDefinedStruct>())
1399   Объявляет — const FString PropertyNameStr = PropertyName.ToString();
1401   Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
1403     Если (PropertyNameStr == TableStruct->GetAuthoredNameForField(*It))
1405       Записывает в Property значение *It
1406       Выходит из ближайшего цикла или switch — break;
1411 Если (!DataTableUtils::IsSupportedTableProperty(Property))
1413   Записывает в Property значение nullptr
1416 Возвращает Property
```

<a id="sym-523018"></a>

## UCustomizableObjectNodeTable::FindPinProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1420 · function

```
FProperty * UCustomizableObjectNodeTable::FindPinProperty(const UEdGraphPin & Pin) const
```

AST · строки 1420–1428

```
1422 Если (UCustomizableObjectNodeTableObjectPinData* PinData = Cast<UCustomizableObjectNodeTableObjectPinData>(GetPinData(Pin)))
1424   Возвращает FindTableProperty(FName(*PinData->ColumnPropertyName))
1427 Возвращает nullptr
```

<a id="sym-523019"></a>

## UCustomizableObjectNodeTable::FindColumnProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1431 · function

```
FProperty * UCustomizableObjectNodeTable::FindColumnProperty(const FName & ColumnDisplayName) const
```

AST · строки 1431–1457

```
1433 Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
1435 Если (!TableStruct)
1437   Возвращает nullptr
1440 Объявляет — FProperty* Property = nullptr;
1442 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
1444   Если (ColumnDisplayName == FName(*It->GetDisplayNameText().ToString()))
1446     Записывает в Property значение *It
1447     Выходит из ближайшего цикла или switch — break;
1451 Если (!DataTableUtils::IsSupportedTableProperty(Property))
1453   Записывает в Property значение nullptr
1456 Возвращает Property
```

<a id="sym-523020"></a>

## UCustomizableObjectNodeTable::GetParentTables

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1460 · function

```
TArray<FAssetData> UCustomizableObjectNodeTable::GetParentTables() const
```

AST · строки 1460–1496

```
1462 Объявляет — TArray<FAssetData> DataTableAssets;
1463 Если (TableDataGatheringMode == ETableDataGatheringSource::ETDGM_AssetRegistry)
1465   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1466   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.GetRegistry();
1468   Объявляет — FARFilter Filter;
1469   Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(UDataTable::StaticClass()))
1470   Записывает в Filter.bRecursivePaths значение true
1471   Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
1473   Если (TObjectPtr<UScriptStruct> LoadedStructure = UE::Mutable::Private::LoadObject(Structure))
1475     Объявляет — TArray<FName> ReferencedTables;
1476     Вызывает AssetRegistry.Get()->GetReferencers(LoadedStructure.GetPackage().GetFName(), ReferencedTables, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::NoRequirements)
1478     Перебор — for (const FName& ReferencedTable : ReferencedTables)
1480       Вызывает Filter.PackageNames.Add(ReferencedTable)
1484   Цикл — for (int32 PathIndex = 0; PathIndex < FilterPaths.Num(); ++PathIndex)
1486     Вызывает Filter.PackagePaths.Add(FilterPaths[PathIndex])
1489   Если (!Filter.IsEmpty())
1491     Вызывает AssetRegistry.Get()->GetAssets(Filter, DataTableAssets)
1495 Возвращает DataTableAssets
```

<a id="sym-523021"></a>

## UCustomizableObjectNodeTable::GetDefaultSkeletalMeshSectionFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1498 · function

```
const FSkelMeshSection * UCustomizableObjectNodeTable::GetDefaultSkeletalMeshSectionFor(const UEdGraphPin & MeshPin) const
```

AST · строки 1498–1530

```
1500 Объявляет — USkeletalMesh* SkeletalMesh = GetColumnDefaultAssetByType<USkeletalMesh>(&MeshPin);
1502 Если (!SkeletalMesh)
1504   Возвращает nullptr
1506 Объявляет — const FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
1508 Если (!ImportedModel)
1510   Возвращает nullptr
1513 Объявляет — int32 LODIndex;
1514 Объявляет — int32 SectionIndex;
1515 Вызывает GetPinLODAndSection(&MeshPin, LODIndex, SectionIndex)
1517 Если (!ImportedModel->LODModels.IsValidIndex(LODIndex))
1519   Возвращает nullptr
1522 Объявляет — const FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
1524 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
1526   Возвращает nullptr
1529 Возвращает &LODModel.Sections[SectionIndex]
```

<a id="sym-523022"></a>

## UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1532 · function

```
FSkeletalMaterial * UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialFor(const UEdGraphPin & MeshPin) const
```

AST · строки 1532–1548

```
1534 Объявляет — USkeletalMesh* SkeletalMesh = GetColumnDefaultAssetByType<USkeletalMesh>(&MeshPin);
1536 Если (!SkeletalMesh)
1538   Возвращает nullptr
1541 Объявляет — const int32 SkeletalMeshMaterialIndex = GetDefaultSkeletalMaterialIndexFor(MeshPin);
1542 Если (SkeletalMesh->GetMaterials().IsValidIndex(SkeletalMeshMaterialIndex))
1544   Возвращает &SkeletalMesh->GetMaterials()[SkeletalMeshMaterialIndex]
1547 Возвращает nullptr
```

<a id="sym-523023"></a>

## UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1551 · function

```
int32 UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialIndexFor(const UEdGraphPin & MeshPin) const
```

AST · строки 1551–1588

```
1553 Объявляет — USkeletalMesh* SkeletalMesh = GetColumnDefaultAssetByType<USkeletalMesh>(&MeshPin);
1555 Если (!SkeletalMesh)
1557   Возвращает INDEX_NONE
1560 Объявляет — int32 LODIndex;
1561 Объявляет — int32 SectionIndex;
1562 Вызывает GetPinLODAndSection(&MeshPin, LODIndex, SectionIndex)
1565 Объявляет — int32 SkeletalMeshMaterialIndex = INDEX_NONE;
1568 Если (const FSkeletalMeshLODInfo* LodInfo = SkeletalMesh->GetLODInfo(LODIndex))
1570   Если (LodInfo->LODMaterialMap.IsValidIndex(SectionIndex))
1572     Записывает в SkeletalMeshMaterialIndex значение LodInfo->LODMaterialMap[SectionIndex]
1577 Если (SkeletalMeshMaterialIndex == INDEX_NONE)
1579   Объявляет — const FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
1581   Если (ImportedModel && ImportedModel->LODModels.IsValidIndex(LODIndex) && ImportedModel->LODModels[LODIndex].Sections.IsValidIndex(SectionIndex))
1583     Записывает в SkeletalMeshMaterialIndex значение ImportedModel->LODModels[LODIndex].Sections[SectionIndex].MaterialIndex
1587 Возвращает SkeletalMeshMaterialIndex
```

<a id="sym-523024"></a>

## UCustomizableObjectNodeTable::GetCellData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1591 · function

```
uint8 * UCustomizableObjectNodeTable::GetCellData(const FName & RowName,const UDataTable & DataTable,const FProperty & ColumnProperty)
```

AST · строки 1591–1602

```
1594 Объявляет — uint8* RowData = DataTable.FindRowUnchecked(RowName);
1596 Если (RowData)
1598   Возвращает ColumnProperty.ContainerPtrToValuePtr<uint8>(RowData, 0)
1601 Возвращает nullptr
```

<a id="sym-523025"></a>

## UCustomizableObjectNodeTable::GetEnabledRows

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1605 · function

```
TArray<FName> UCustomizableObjectNodeTable::GetEnabledRows(const UDataTable & DataTable) const
```

AST · строки 1605–1704

```
1607 Объявляет — TArray<FName> RowNames;
1608 Объявляет — const UScriptStruct* TableStruct = DataTable.GetRowStruct();
1610 Если (!TableStruct)
1612   Возвращает TArray<FName>()
1615 Объявляет — TArray<FName> TableRowNames = DataTable.GetRowNames();
1619 Вызывает TableRowNames.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
1622 Если (CompilationFilterOptions.IsEmpty())
1624   Возвращает TableRowNames
1627 Вызывает RowNames.Reserve(TableRowNames.Num())
1629 Цикл — for (int32 FilterIndex = 0; FilterIndex < CompilationFilterOptions.Num(); ++FilterIndex)
1631   Объявляет — FProperty* ColumnProperty = FindColumnProperty(CompilationFilterOptions[FilterIndex].FilterColumn);
1633   Если (!ColumnProperty)
1635     Переходит к следующей итерации — continue;
1638   Если (UCustomizableObjectNodeTable::SupportedFilterTypes.Contains(ColumnProperty->GetClass()))
1640     Цикл — for (int32 RowIndex = 0; RowIndex < TableRowNames.Num(); ++RowIndex)
1642       Если (uint8* CellData = UCustomizableObjectNodeTable::GetCellData(TableRowNames[RowIndex], DataTable, *ColumnProperty))
1645         Объявляет — FString Value = DataTableUtils::GetPropertyValueAsTextDirect(ColumnProperty, CellData).ToString();
1647         Если (CompilationFilterOptions[FilterIndex].Filters.Contains(Value))
1649           Вызывает RowNames.Add(TableRowNames[RowIndex])
1655   Иначе
1655     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ColumnProperty))
1657       Объявляет — FProperty* InnerProperty = ArrayProperty->Inner;
1658       Вызывает check(InnerProperty)
1660       Если (UCustomizableObjectNodeTable::SupportedFilterTypes.Contains(InnerProperty->GetClass()))
1662         Цикл — for (int32 RowIndex = 0; RowIndex < TableRowNames.Num(); ++RowIndex)
1664           Если (uint8* CellData = UCustomizableObjectNodeTable::GetCellData(TableRowNames[RowIndex], DataTable, *ArrayProperty))
1666             Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, CellData);
1667             Объявляет — int32 NumMatchingFilters = 0;
1669             Цикл — for (int32 NameIndex = 0; NameIndex < ArrayHelper.Num(); ++NameIndex)
1672               Объявляет — FString Value = DataTableUtils::GetPropertyValueAsTextDirect(InnerProperty, ArrayHelper.GetRawPtr(NameIndex)).ToString();
1674               Если (CompilationFilterOptions[FilterIndex].Filters.Contains(Value))
1676                 Если (CompilationFilterOptions[FilterIndex].OperationType == ETableCompilationFilterOperationType::TCFOT_OR)
1678                   Вызывает RowNames.Add(TableRowNames[RowIndex])
1679                   Выходит из ближайшего цикла или switch — break;
1681                 Иначе
1683                   Операция — NumMatchingFilters++
1685                   Если (NumMatchingFilters == CompilationFilterOptions[FilterIndex].Filters.Num())
1687                     Вызывает RowNames.Add(TableRowNames[RowIndex])
1688                     Выходит из ближайшего цикла или switch — break;
1699   Записывает в TableRowNames значение RowNames
1700   Вызывает RowNames.Reset()
1703 Возвращает TableRowNames
```

<a id="sym-523026"></a>

## UCustomizableObjectNodeTable::GetEnabledRows::__anone19669100202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.cpp, строка 1619 · function

```
UCustomizableObjectNodeTable::GetEnabledRows::__anone19669100202(const FName& A, const FName& B)
```

Лямбда AST · строки 1619–1619

```
1619 Захват лямбды — []
1619 Возвращает A.ToString() < B.ToString()
```

<a id="sym-523027"></a>

## FTableNodeColumnData::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 74 · prototype

```
FTableNodeColumnData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-523028"></a>

## UCustomizableObjectNodeTableImagePinData::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 124 · prototype

```
UE_API void UCustomizableObjectNodeTableImagePinData::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523005)

Комментарий исходника

```
UObject interface
```

<a id="sym-523029"></a>

## UCustomizableObjectNodeTableImagePinData::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 125 · prototype

```
UE_API void UCustomizableObjectNodeTableImagePinData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523006)

<a id="sym-523030"></a>

## UCustomizableObjectNodeTableImagePinData::CanEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 126 · prototype

```
UE_API bool UCustomizableObjectNodeTableImagePinData::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523007)

<a id="sym-523031"></a>

## UCustomizableObjectNodeTableRemapPins::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 186 · prototype

```
bool UCustomizableObjectNodeTableRemapPins::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522980)

Комментарий исходника

```
Specific method to decide when two pins are equal
```

<a id="sym-523032"></a>

## UCustomizableObjectNodeTableRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 189 · prototype

```
void UCustomizableObjectNodeTableRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0523.md#sym-522981)

Комментарий исходника

```
Method to use in the RemapPins step of the node reconstruction process
```

<a id="sym-523033"></a>

## FTableNodeCompilationFilter::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 196 · prototype

```
FTableNodeCompilationFilter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-523034"></a>

## FTableNodeCompilationFilter::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 212 · prototype

```
bool FTableNodeCompilationFilter::operator ==(const FTableNodeCompilationFilter &) const
```

Явное объявление · строки 212–212

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-523035"></a>

## UCustomizableObjectNodeTable::PreEditChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 297 · prototype

```
UE_API void UCustomizableObjectNodeTable::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0523.md#sym-522983)

Комментарий исходника

```
UObject interface
```

<a id="sym-523036"></a>

## UCustomizableObjectNodeTable::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 298 · prototype

```
UE_API void UCustomizableObjectNodeTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0523.md#sym-522988)

<a id="sym-523037"></a>

## UCustomizableObjectNodeTable::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 301 · prototype

```
UE_API FText UCustomizableObjectNodeTable::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522984)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-523038"></a>

## UCustomizableObjectNodeTable::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 302 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTable::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522985)

<a id="sym-523039"></a>

## UCustomizableObjectNodeTable::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 303 · prototype

```
UE_API FText UCustomizableObjectNodeTable::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522986)

<a id="sym-523040"></a>

## UCustomizableObjectNodeTable::OnRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 304 · prototype

```
UE_API void UCustomizableObjectNodeTable::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0523.md#sym-522987)

<a id="sym-523041"></a>

## UCustomizableObjectNodeTable::GetCanRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 305 · function

```
bool UCustomizableObjectNodeTable::GetCanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–305

```
305 Возвращает true
```

<a id="sym-523042"></a>

## UCustomizableObjectNodeTable::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 308 · prototype

```
UE_API void UCustomizableObjectNodeTable::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0523.md#sym-522982)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523043"></a>

## UCustomizableObjectNodeTable::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 309 · prototype

```
UE_API void UCustomizableObjectNodeTable::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0523.md#sym-522989)

<a id="sym-523044"></a>

## UCustomizableObjectNodeTable::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 310 · prototype

```
UE_API bool UCustomizableObjectNodeTable::IsNodeOutDatedAndNeedsRefresh()
```

[Разбор связанной реализации](symbols-0523.md#sym-522991)

<a id="sym-523045"></a>

## UCustomizableObjectNodeTable::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 311 · prototype

```
UE_API FString UCustomizableObjectNodeTable::GetRefreshMessage() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522992)

<a id="sym-523046"></a>

## UCustomizableObjectNodeTable::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 312 · prototype

```
UE_API bool UCustomizableObjectNodeTable::ProvidesCustomPinRelevancyTest() const
```

[Разбор связанной реализации](symbols-0523.md#sym-522994)

<a id="sym-523047"></a>

## UCustomizableObjectNodeTable::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 313 · prototype

```
UE_API bool UCustomizableObjectNodeTable::IsPinRelevant(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522995)

<a id="sym-523048"></a>

## UCustomizableObjectNodeTable::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 314 · prototype

```
UE_API UCustomizableObjectNodeTableRemapPins * UCustomizableObjectNodeTable::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523008)

<a id="sym-523049"></a>

## UCustomizableObjectNodeTable::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 315 · prototype

```
UE_API bool UCustomizableObjectNodeTable::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523009)

<a id="sym-523050"></a>

## UCustomizableObjectNodeTable::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 316 · prototype

```
UE_API TSharedPtr<IDetailsView> UCustomizableObjectNodeTable::CustomizePinDetails(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523010)

<a id="sym-523051"></a>

## UCustomizableObjectNodeTable::RemapPinsData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 319 · prototype

```
UE_API void UCustomizableObjectNodeTable::RemapPinsData(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

[Разбор связанной реализации](symbols-0523.md#sym-522993)

Комментарий исходника

```
* Allows to perform work when remapping the pin data.
```

<a id="sym-523052"></a>

## UCustomizableObjectNodeTable::FindReferenceTextureParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 323 · prototype

```
UE_API UTexture2D * UCustomizableObjectNodeTable::FindReferenceTextureParameter(const UEdGraphPin * Pin,FString ParameterImageName) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522996)

Комментарий исходника

```
Own interface
Returns the reference Texture parameter from a Material
```

<a id="sym-523053"></a>

## UCustomizableObjectNodeTable::GetDefaultMeshForLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 326 · prototype

```
UE_API UStreamableRenderAsset * UCustomizableObjectNodeTable::GetDefaultMeshForLayout(const UCustomizableObjectLayout * Layout) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522997)

Комментарий исходника

```
Methods to get the UVs of the skeletal mesh
```

<a id="sym-523054"></a>

## UCustomizableObjectNodeTable::GetLayouts

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 329 · prototype

```
UE_API TArray<UCustomizableObjectLayout * > UCustomizableObjectNodeTable::GetLayouts(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522998)

Комментарий исходника

```
Methods to provide the Layouts to the Layout block editors
```

<a id="sym-523055"></a>

## UCustomizableObjectNodeTable::GetPinColumnName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 332 · prototype

```
UE_API FString UCustomizableObjectNodeTable::GetPinColumnName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0523.md#sym-522999)

Комментарий исходника

```
Returns the name of the table column related to a pin
```

<a id="sym-523056"></a>

## UCustomizableObjectNodeTable::GetPinLODAndSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 335 · prototype

```
UE_API void UCustomizableObjectNodeTable::GetPinLODAndSection(const UEdGraphPin * Pin,int32 & LODIndex,int32 & SectionIndex) const
```

[Разбор связанной реализации](symbols-0523.md#sym-523000)

Комментарий исходника

```
Returns the LOD of the mesh associated to the input pin
```

<a id="sym-523057"></a>

## UCustomizableObjectNodeTable::GetAnimationColumns

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 338 · prototype

```
UE_API void UCustomizableObjectNodeTable::GetAnimationColumns(const FString & ColumnPropertyName,FString & AnimBPColumnName,FString & AnimSlotColumnName,FString & AnimTagColumnName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523001)

Комментарий исходника

```
Get the anim blueprint and anim slot columns related to a mesh
```

<a id="sym-523058"></a>

## UCustomizableObjectNodeTable::GetColumnDefaultAssetByType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 341 · function

```
T * UCustomizableObjectNodeTable::GetColumnDefaultAssetByType(FString ColumnPropertyName) const
```

AST · строки 341–385

```
343 Объявляет — T* ObjectToReturn = nullptr;
344 Объявляет — const UScriptStruct* TableStruct = GetTableNodeStruct();
346 Если (TableStruct)
350   Объявляет — TArray<int8> DeafaultDataArray;
351   Вызывает DeafaultDataArray.SetNumZeroed(TableStruct->GetStructureSize())
352   Вызывает TableStruct->InitializeStruct(DeafaultDataArray.GetData())
354   Объявляет — FProperty* Property = FindTableProperty(FName(*ColumnPropertyName));
356   Если (Property)
358     Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
360       Объявляет — UObject* Object = nullptr;
363       Объявляет — uint8* CellData = SoftObjectProperty->ContainerPtrToValuePtr<uint8>(DeafaultDataArray.GetData());
365       Если (CellData)
367         Записывает в Object значение UE::Mutable::Private::LoadObject(SoftObjectProperty->GetPropertyValue(CellData))
370       Если (Object)
372         Если (Object->IsA(T::StaticClass()))
374           Записывает в ObjectToReturn значение Cast <T>(Object)
381   Вызывает TableStruct->DestroyStruct(DeafaultDataArray.GetData())
384 Возвращает ObjectToReturn
```

<a id="sym-523059"></a>

## UCustomizableObjectNodeTable::GetColumnDefaultAssetByType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 388 · function

```
T * UCustomizableObjectNodeTable::GetColumnDefaultAssetByType(const UEdGraphPin * Pin) const
```

AST · строки 388–399

```
390 Если (Pin)
392   Если (const UCustomizableObjectNodeTableObjectPinData* PinData = Cast<UCustomizableObjectNodeTableObjectPinData >(GetPinData(*Pin)))
394     Возвращает GetColumnDefaultAssetByType<T>(PinData->ColumnPropertyName)
398 Возвращает nullptr
```

<a id="sym-523060"></a>

## UCustomizableObjectNodeTable::GetSkeletalMeshAt

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 403 · prototype

```
UE_API FSoftObjectPtr UCustomizableObjectNodeTable::GetSkeletalMeshAt(const UEdGraphPin * Pin,const UDataTable * DataTable,const FName & RowName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523003)

Комментарий исходника

```
Generation Mutable Source Methods
We should do this in a template!
```

<a id="sym-523061"></a>

## UCustomizableObjectNodeTable::GetAnimInstanceAt

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 404 · prototype

```
UE_API TSoftClassPtr<UAnimInstance> UCustomizableObjectNodeTable::GetAnimInstanceAt(const UEdGraphPin * Pin,const UDataTable * DataTable,const FName & RowName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523004)

<a id="sym-523062"></a>

## UCustomizableObjectNodeTable::GetColumnImageMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 407 · prototype

```
UE_API ETableTextureType UCustomizableObjectNodeTable::GetColumnImageMode(const FString & ColumnPropertyName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523011)

Комментарий исходника

```
Returns the image mode of the column
```

<a id="sym-523063"></a>

## UCustomizableObjectNodeTable::GetPinMeshType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 410 · prototype

```
UE_API ETableMeshPinType UCustomizableObjectNodeTable::GetPinMeshType(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523012)

Комментарий исходника

```
Returns the mesh type of the Pin
```

<a id="sym-523064"></a>

## UCustomizableObjectNodeTable::GenerateSkeletalMeshMutableColumName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 413 · prototype

```
UE_API FString UCustomizableObjectNodeTable::GenerateSkeletalMeshMutableColumName(const FString & PinName,int32 LODIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523013)

Комментарий исходника

```
Functions to generate the names of a mutable table's column
```

<a id="sym-523065"></a>

## UCustomizableObjectNodeTable::GenerateStaticMeshMutableColumName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 414 · prototype

```
UE_API FString UCustomizableObjectNodeTable::GenerateStaticMeshMutableColumName(const FString & PinName,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523014)

<a id="sym-523066"></a>

## UCustomizableObjectNodeTable::GetTableNodeStruct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 417 · prototype

```
UE_API const UScriptStruct * UCustomizableObjectNodeTable::GetTableNodeStruct() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523015)

Комментарий исходника

```
Returns the struct pointer used to gather data
```

<a id="sym-523067"></a>

## UCustomizableObjectNodeTable::GetColumnTitles

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 421 · prototype

```
UE_API TArray<FString> UCustomizableObjectNodeTable::GetColumnTitles() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523016)

Комментарий исходника

```
Get an array of all the column titles, using the friendly display name from the property
```

<a id="sym-523068"></a>

## UCustomizableObjectNodeTable::FindTableProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 424 · prototype

```
UE_API FProperty * UCustomizableObjectNodeTable::FindTableProperty(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523017)

Комментарий исходника

```
Returns the property using its name.
```

<a id="sym-523069"></a>

## UCustomizableObjectNodeTable::FindPinProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 427 · prototype

```
UE_API FProperty * UCustomizableObjectNodeTable::FindPinProperty(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523018)

Комментарий исходника

```
Returns the property linked to a pin
```

<a id="sym-523070"></a>

## UCustomizableObjectNodeTable::FindColumnProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 430 · prototype

```
UE_API FProperty * UCustomizableObjectNodeTable::FindColumnProperty(const FName & ColumnDisplayName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523019)

Комментарий исходника

```
Returns the property linked to a column display name. Useful for properties that do not generate a pin.
```

<a id="sym-523071"></a>

## UCustomizableObjectNodeTable::GetParentTables

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 433 · prototype

```
UE_API TArray<FAssetData> UCustomizableObjectNodeTable::GetParentTables() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523020)

Комментарий исходника

```
Return the list of UDataTable that will be used to compose the final UDataTable.
```

<a id="sym-523072"></a>

## UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 436 · prototype

```
UE_API FSkeletalMaterial * UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialFor(const UEdGraphPin & MeshPin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523022)

Комментарий исходника

```
Returns the skeletal material associated to the given skeletal mesh output pin.
```

<a id="sym-523073"></a>

## UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialIndexFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 439 · prototype

```
UE_API int32 UCustomizableObjectNodeTable::GetDefaultSkeletalMaterialIndexFor(const UEdGraphPin & MeshPin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523023)

Комментарий исходника

```
Returns the index of the skeletal material associated to the given skeletal mesh output pin.
```

<a id="sym-523074"></a>

## UCustomizableObjectNodeTable::GetDefaultSkeletalMeshSectionFor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 442 · prototype

```
UE_API const FSkelMeshSection * UCustomizableObjectNodeTable::GetDefaultSkeletalMeshSectionFor(const UEdGraphPin & MeshPin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523021)

Комментарий исходника

```
Returns the SkeletalMesh section associated to the given skeletal mesh output pin.
```

<a id="sym-523075"></a>

## UCustomizableObjectNodeTable::GetEnabledRows

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 445 · prototype

```
UE_API TArray<FName> UCustomizableObjectNodeTable::GetEnabledRows(const UDataTable & DataTable) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523025)

<a id="sym-523076"></a>

## UCustomizableObjectNodeTable::GetCellData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 448 · prototype

```
UE_API uint8 * UCustomizableObjectNodeTable::GetCellData(const FName & RowName,const UDataTable & DataTable,const FProperty & ColumnProperty)
```

[Разбор связанной реализации](symbols-0524.md#sym-523024)

<a id="sym-523077"></a>

## UCustomizableObjectNodeTable::CheckPinUpdated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTable.h, строка 458 · prototype

```
UE_API bool UCustomizableObjectNodeTable::CheckPinUpdated(const FString & PinName,const FName & PinType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523002)

Комментарий исходника

```
Checks if a pin already exists and if it has the same type as before the node refresh
```

<a id="sym-523078"></a>

## FCustomizableObjectNodeTableDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeTableDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectNodeTableDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает MakeShareable(new FCustomizableObjectNodeTableDetails)
```

<a id="sym-523079"></a>

## FCustomizableObjectNodeTableDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 37 · function

```
void FCustomizableObjectNodeTableDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 37–246

```
39 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
41 Записывает в Node значение 0
43 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder->GetDetailsViewSharedPtr();
45 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
47   Записывает в Node значение Cast<UCustomizableObjectNodeTable>(DetailsView->GetSelectedObjects()[0].Get())
50 Если (Node.IsValid())
52   Объявляет — IDetailCategoryBuilder& CustomizableObjectCategory = DetailBuilder->EditCategory("TableProperties");
53   Объявляет — IDetailCategoryBuilder& CompilationRestrictionsCategory = DetailBuilder->EditCategory("CompilationRestrictions");
54   Вызывает DetailBuilder->HideProperty("VersionColumn")
55   Вызывает DetailBuilder->HideProperty("CompilationFilterColumn")
56   Объявляет — IDetailCategoryBuilder& UICategory = DetailBuilder->EditCategory("UI");
57   Вызывает DetailBuilder->HideProperty("ParamUIMetadataColumn")
58   Вызывает DetailBuilder->HideProperty("ThumbnailColumn")
59   Объявляет — IDetailCategoryBuilder& AnimationCategory = DetailBuilder->EditCategory("AnimationProperties");
62   Вызывает Node->PostReconstructNodeDelegate.AddSP(this, &FCustomizableObjectNodeTableDetails::OnNodePinValueChanged)
64   Вызывает GenerateMeshColumnComboBoxOptions()
65   Объявляет — TSharedPtr<FString> CurrentMutableMetadataColumn = GenerateMutableMetaDataColumnComboBoxOptions();
66   Объявляет — TSharedPtr<FString> CurrentVersionColumn = GenerateVersionColumnComboBoxOptions();
67   Объявляет — TSharedPtr<FString> CurrentThumbnailColumn = GenerateThumbnailColumnComboBoxOptions();
69   Вызывает CustomizableObjectCategory.AddProperty("ParameterName")
70   Объявляет — TSharedRef<IPropertyHandle> AddNoneOptionProperty = DetailBuilder->GetProperty("bAddNoneOption");
71   Объявляет — TSharedRef<IPropertyHandle> UseMaterialColorProperty = DetailBuilder->GetProperty("bUseMaterialColor");
73   Объявляет — IDetailGroup& AddNoneGroup = CustomizableObjectCategory.AddGroup(TEXT("TableNode_NoneOptionGroup"), LOCTEXT("TableNode_NoneOptionGroup", "Add None Option"), false, true);
74   Вызывает AddNoneGroup.HeaderProperty(AddNoneOptionProperty)
75   Вызывает AddNoneGroup.AddPropertyRow(UseMaterialColorProperty)
77   Вызывает CompilationRestrictionsCategory.AddCustomRow(LOCTEXT("VersionColumn_Selector", "VersionColumn")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("VersionColumn_SelectorText", "Version Column")) .ToolTipText(LOCTEXT("VersionColumn_SelectorTooltip", "Select the column that contains the version of each row.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(VersionColumnsComboBox, STextComboBox) .InitiallySelectedItem(CurrentVersionColumn) .OptionsSource(&VersionColumnsOptionNames) .OnComboBoxOpening(this, &FCustomizableObjectNodeTableDetails::OnOpenVersionColumnComboBox) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(this, &FCustomizableObjectNodeTableDetails::GetVersionColumnComboBoxTextColor, &VersionColumnsOptionNames) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionReset)))
97   Вызывает UICategory.AddCustomRow(LOCTEXT("MutableUIMetadataColumn_Selector", "MutableUIMetadataColumn")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("MutableUIMetadataColumn_SelectorText", "Options UI Metadata Column")) .ToolTipText(LOCTEXT("MutableUIMetadataColumn_SelectorTooltip", "Select a column that contains a Parameter UI Metadata for each Parameter Option (table row).")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(MutableMetaDataComboBox, STextComboBox) .InitiallySelectedItem(CurrentMutableMetadataColumn) .OptionsSource(&MutableMetaDataColumnsOptionNames) .OnComboBoxOpening(this, &FCustomizableObjectNodeTableDetails::OnOpenMutableMetadataComboBox) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(this, &FCustomizableObjectNodeTableDetails::GetComboBoxTextColor, &MutableMetaDataColumnsOptionNames, Node->ParamUIMetadataColumn) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionReset)))
117   Вызывает UICategory.AddCustomRow(LOCTEXT("ThumbnailColumn_Selector", "ThumbnailColumn")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ThumbnailColumn_SelectorText", "Options Thumbnail Column")) .ToolTipText(LOCTEXT("ThumbnailColumn_SelectorTooltip", "Select a column that contains the assets to use its thumbnails as Option thumbnails.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(ThumbnailComboBox, STextComboBox) .InitiallySelectedItem(CurrentThumbnailColumn) .OptionsSource(&ThumbnailColumnOptionNames) .OnComboBoxOpening(this, &FCustomizableObjectNodeTableDetails::OnOpenThumbnailComboBox) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(this, &FCustomizableObjectNodeTableDetails::GetComboBoxTextColor, &MutableMetaDataColumnsOptionNames, Node->ThumbnailColumn) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionReset)))
142   Вызывает AnimationCategory.AddCustomRow(LOCTEXT("AnimationProperties", "Animation Properties")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("AnimMeshColumnText", "Mesh Column: ")) .ToolTipText(LOCTEXT("AnimMeshColumnTooltip", "Select a mesh column from the Data Table to edit its animation options (Applied to all LODs).")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(AnimMeshColumnComboBox, STextComboBox) .OptionsSource(&AnimMeshColumnOptionNames) .InitiallySelectedItem(AnimMeshColumnOptionNames[0]) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnAnimMeshColumnComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnAnimMeshCustomRowResetButtonClicked)))
163   Вызывает AnimationCategory.AddCustomRow(LOCTEXT("AnimationProperties", "Animation Properties")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("AnimBPText", "Animation Blueprint Column: ")) .ToolTipText(LOCTEXT("AnimBlueprintColumnTooltip", "Select an animation blueprint column from the Data Table that will be applied to the mesh selected")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(AnimComboBox, STextComboBox) .OptionsSource(&AnimOptionNames) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnAnimInstanceComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked, EAnimColumnType::EACT_BluePrintColumn))) .Visibility(TAttribute<EVisibility>(this, &FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility))
184   Вызывает AnimationCategory.AddCustomRow(LOCTEXT("AnimationProperties", "Animation Properties")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("AnimSlotText", "Animation Slot Column: ")) .ToolTipText(LOCTEXT("AnimSlotColumnTooltip", "Select an animation slot column from the Data Table that will set to the slot value of the animation blueprint")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(AnimSlotComboBox, STextComboBox) .OptionsSource(&AnimSlotOptionNames) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnAnimSlotComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked, EAnimColumnType::EACT_SlotColumn))) .Visibility(TAttribute<EVisibility>(this, &FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility))
205   Вызывает AnimationCategory.AddCustomRow(LOCTEXT("AnimationProperties", "Animation Properties")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("AnimTagsText", "Animation Tags Column: ")) .ToolTipText(LOCTEXT("AnimTagColumnTooltip", "Select an animation tag column from the Data Table that will set to the animation tags of the animation blueprint")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(AnimTagsComboBox, STextComboBox) .OptionsSource(&AnimTagsOptionNames) .OnSelectionChanged(this, &FCustomizableObjectNodeTableDetails::OnAnimTagsComboBoxSelectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked, EAnimColumnType::EACT_TagsColumn))) .Visibility(TAttribute<EVisibility>(this, &FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility))
225   Объявляет — TArray<FLayoutEditorMeshSection> MeshSectionsAndLayouts;
226   Вызывает GenerateMeshSectionOptions(MeshSectionsAndLayouts)
228   Объявляет — TSharedPtr<SCustomizableObjectLayoutEditor> LayoutBlocksEditor = SNew(SCustomizableObjectLayoutEditor) .Node(Node.Get()) .MeshSections(MeshSectionsAndLayouts);
232   Объявляет — FCustomizableObjectLayoutEditorDetailsBuilder LayoutEditorBuilder;
233   Записывает в LayoutEditorBuilder.LayoutEditor значение LayoutBlocksEditor
234   Записывает в LayoutEditorBuilder.bShowLayoutSelector значение true
235   Записывает в LayoutEditorBuilder.bShowPackagingStrategy значение true
236   Записывает в LayoutEditorBuilder.bShowAutomaticGenerationSettings значение true
237   Записывает в LayoutEditorBuilder.bShowGridSize значение true
238   Записывает в LayoutEditorBuilder.bShowMaxGridSize значение true
239   Записывает в LayoutEditorBuilder.bShowReductionMethods значение true
240   Записывает в LayoutEditorBuilder.bShowWarningSettings значение true
242   Вызывает LayoutEditorBuilder.CustomizeDetails(*DetailBuilder.Get())
244   Вызывает LayoutBlocksEditor->UpdateLayout(nullptr)
```

<a id="sym-523080"></a>

## FCustomizableObjectNodeTableDetails::GenerateMeshColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 249 · function

```
void FCustomizableObjectNodeTableDetails::GenerateMeshColumnComboBoxOptions()
```

AST · строки 249–283

```
251 Вызывает AnimMeshColumnOptionNames.Empty()
254 Вызывает AnimMeshColumnOptionNames.Add(MakeShareable(new FString("- Nothing Selected -")))
256 Объявляет — const UScriptStruct* TableStruct = Node->GetTableNodeStruct();
258 Если (!TableStruct)
260   Завершает вызов без значения
264 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
266   Объявляет — FProperty* ColumnProperty = *It;
268   Если (!ColumnProperty)
270     Переходит к следующей итерации — continue;
273   Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty))
275     Если (SoftObjectProperty->PropertyClass->IsChildOf(USkeletalMesh::StaticClass()) || SoftObjectProperty->PropertyClass->IsChildOf(UStaticMesh::StaticClass()))
278       Объявляет — FString MeshColumnName = ColumnProperty->GetDisplayNameText().ToString();
279       Вызывает AnimMeshColumnOptionNames.Add(MakeShareable(new FString(MeshColumnName)))
```

<a id="sym-523081"></a>

## FCustomizableObjectNodeTableDetails::GenerateMeshSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 286 · function

```
void FCustomizableObjectNodeTableDetails::GenerateMeshSectionOptions(TArray<FLayoutEditorMeshSection> & OutMeshSections)
```

AST · строки 286–338

```
289 Вызывает OutMeshSections.Empty()
291 Объявляет — const UScriptStruct* TableStruct = Node->GetTableNodeStruct();
293 Если (!TableStruct)
295   Завершает вызов без значения
299 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
301   Объявляет — FProperty* ColumnProperty = *It;
303   Если (!ColumnProperty)
305     Переходит к следующей итерации — continue;
308   Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty))
310     Если (SoftObjectProperty->PropertyClass->IsChildOf(USkeletalMesh::StaticClass()) || SoftObjectProperty->PropertyClass->IsChildOf(UStaticMesh::StaticClass()))
313       Объявляет — FString MeshColumnName = ColumnProperty->GetAuthoredName();
315       Перебор — for (const UEdGraphPin* Pin : Node->GetAllNonOrphanPins())
317         Объявляет — const UCustomizableObjectNodeTableMeshPinData* PinData = Cast<UCustomizableObjectNodeTableMeshPinData >(Node->GetPinData(*Pin));
319         Если (!PinData || PinData->ColumnPropertyName != MeshColumnName || Node->GetPinMeshType(Pin) != ETableMeshPinType::SKELETAL_MESH)
321           Переходит к следующей итерации — continue;
324         Если (PinData && PinData->ColumnPropertyName == MeshColumnName)
326           Объявляет — FLayoutEditorMeshSection& MeshSection = OutMeshSections.AddDefaulted_GetRef();
327           Записывает в MeshSection.MeshName значение MakeShareable(new FString(Pin->PinName.ToString()))
329           Перебор — for (UCustomizableObjectLayout* Layout : PinData->Layouts)
331             Вызывает MeshSection.Layouts.Add(Layout)
```

<a id="sym-523082"></a>

## FCustomizableObjectNodeTableDetails::OnNodePinValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 341 · function

```
void FCustomizableObjectNodeTableDetails::OnNodePinValueChanged()
```

Передаёт управление RefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает RefreshDetails()
```

<a id="sym-523083"></a>

## FCustomizableObjectNodeTableDetails::GenerateAnimInstanceComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 349 · function

```
void FCustomizableObjectNodeTableDetails::GenerateAnimInstanceComboBoxOptions()
```

AST · строки 349–416

```
352 Вызывает AnimOptionNames.Empty()
353 Вызывает AnimSlotOptionNames.Empty()
354 Вызывает AnimTagsOptionNames.Empty()
357 Вызывает AnimComboBox->ClearSelection()
358 Вызывает AnimSlotComboBox->ClearSelection()
359 Вызывает AnimTagsComboBox->ClearSelection()
361 Объявляет — const UScriptStruct* TableStruct = Node->GetTableNodeStruct();
363 Если (!TableStruct || !AnimMeshColumnComboBox.IsValid())
365   Завершает вызов без значения
368 Объявляет — FString ColumnName = *AnimMeshColumnComboBox->GetSelectedItem();
369 Объявляет — FTableNodeColumnData* MeshColumnData = Node->PinColumnDataMap.Find(ColumnName);
372 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
374   Если (FProperty* ColumnProperty = *It)
376     Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(ColumnProperty))
378       Если (SoftClassProperty->MetaClass->IsChildOf(UAnimInstance::StaticClass()))
380         Объявляет — TSharedPtr<FString> Option = MakeShareable(new FString(ColumnProperty->GetDisplayNameText().ToString()));
381         Вызывает AnimOptionNames.Add(Option)
383         Если (MeshColumnData && MeshColumnData->AnimInstanceColumnName == *Option)
385           Вызывает AnimComboBox->SetSelectedItem(Option)
390     Иначе
390       Если (CastField<FIntProperty>(ColumnProperty) || CastField<FNameProperty>(ColumnProperty))
392         Объявляет — TSharedPtr<FString> Option = MakeShareable(new FString(ColumnProperty->GetDisplayNameText().ToString()));
393         Вызывает AnimSlotOptionNames.Add(Option)
395         Если (MeshColumnData && MeshColumnData->AnimSlotColumnName == *Option)
397           Вызывает AnimSlotComboBox->SetSelectedItem(Option)
401       Иначе
401         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ColumnProperty))
403           Если (StructProperty->Struct == TBaseStructure<FGameplayTagContainer>::Get())
405             Объявляет — TSharedPtr<FString> Option = MakeShareable(new FString(ColumnProperty->GetDisplayNameText().ToString()));
406             Вызывает AnimTagsOptionNames.Add(Option)
408             Если (MeshColumnData && MeshColumnData->AnimTagColumnName == *Option)
410               Вызывает AnimTagsComboBox->SetSelectedItem(Option)
```

<a id="sym-523084"></a>

## FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 419 · function

```
EVisibility FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility() const
```

AST · строки 419–427

```
421 Если (AnimMeshColumnComboBox.IsValid() && AnimMeshColumnComboBox->GetSelectedItem() != AnimMeshColumnOptionNames[0])
423   Возвращает EVisibility::Visible
426 Возвращает EVisibility::Collapsed
```

<a id="sym-523085"></a>

## FCustomizableObjectNodeTableDetails::OnAnimMeshColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 430 · function

```
void FCustomizableObjectNodeTableDetails::OnAnimMeshColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 430–436

```
432 Если (Selection.IsValid())
434   Вызывает GenerateAnimInstanceComboBoxOptions()
```

<a id="sym-523086"></a>

## FCustomizableObjectNodeTableDetails::OnAnimInstanceComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 439 · function

```
void FCustomizableObjectNodeTableDetails::OnAnimInstanceComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 439–462

```
441 Объявляет — bool bIsMeshSelectionValid = AnimMeshColumnComboBox->GetSelectedItem() != AnimMeshColumnOptionNames[0] && AnimMeshColumnComboBox->GetSelectedItem().IsValid();
443 Если (bIsMeshSelectionValid && Selection.IsValid() && SelectInfo != ESelectInfo::Direct)
445   Объявляет — FString ColumnName = *AnimMeshColumnComboBox->GetSelectedItem();
446   Объявляет — FTableNodeColumnData* MeshColumnData = Node->PinColumnDataMap.Find(ColumnName);
448   Если (MeshColumnData)
450     Записывает в MeshColumnData->AnimInstanceColumnName значение *Selection
452   Иначе
452     Если (!ColumnName.IsEmpty())
454       Объявляет — FTableNodeColumnData NewMeshColumnData;
455       Записывает в NewMeshColumnData.AnimInstanceColumnName значение *Selection
457       Вызывает Node->PinColumnDataMap.Add(ColumnName, NewMeshColumnData)
460   Вызывает Node->MarkPackageDirty()
```

<a id="sym-523087"></a>

## FCustomizableObjectNodeTableDetails::OnAnimSlotComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 465 · function

```
void FCustomizableObjectNodeTableDetails::OnAnimSlotComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 465–488

```
467 Объявляет — bool bIsMeshSelectionValid = AnimMeshColumnComboBox->GetSelectedItem() != AnimMeshColumnOptionNames[0] && AnimMeshColumnComboBox->GetSelectedItem().IsValid();
469 Если (bIsMeshSelectionValid && Selection.IsValid() && SelectInfo != ESelectInfo::Direct)
471   Объявляет — FString ColumnName = *AnimMeshColumnComboBox->GetSelectedItem();
472   Объявляет — FTableNodeColumnData* MeshColumnData = Node->PinColumnDataMap.Find(ColumnName);
474   Если (MeshColumnData)
476     Записывает в MeshColumnData->AnimSlotColumnName значение *Selection
478   Иначе
478     Если (!ColumnName.IsEmpty())
480       Объявляет — FTableNodeColumnData NewMeshColumnData;
481       Записывает в NewMeshColumnData.AnimSlotColumnName значение *Selection
483       Вызывает Node->PinColumnDataMap.Add(ColumnName, NewMeshColumnData)
486   Вызывает Node->MarkPackageDirty()
```

<a id="sym-523088"></a>

## FCustomizableObjectNodeTableDetails::OnAnimTagsComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 491 · function

```
void FCustomizableObjectNodeTableDetails::OnAnimTagsComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 491–514

```
493 Объявляет — bool bIsMeshSelectionValid = AnimMeshColumnComboBox->GetSelectedItem() != AnimMeshColumnOptionNames[0] && AnimMeshColumnComboBox->GetSelectedItem().IsValid();
495 Если (bIsMeshSelectionValid && Selection.IsValid() && SelectInfo != ESelectInfo::Direct)
497   Объявляет — FString ColumnName = *AnimMeshColumnComboBox->GetSelectedItem();
498   Объявляет — FTableNodeColumnData* MeshColumnData = Node->PinColumnDataMap.Find(ColumnName);
500   Если (MeshColumnData)
502     Записывает в MeshColumnData->AnimTagColumnName значение *Selection
504   Иначе
504     Если (!ColumnName.IsEmpty())
506       Объявляет — FTableNodeColumnData NewMeshColumnData;
507       Записывает в NewMeshColumnData.AnimTagColumnName значение *Selection
509       Вызывает Node->PinColumnDataMap.Add(ColumnName, NewMeshColumnData)
512   Вызывает Node->MarkPackageDirty()
```

<a id="sym-523089"></a>

## FCustomizableObjectNodeTableDetails::OnAnimMeshCustomRowResetButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 517 · function

```
void FCustomizableObjectNodeTableDetails::OnAnimMeshCustomRowResetButtonClicked()
```

AST · строки 517–523

```
519 Если (AnimMeshColumnOptionNames.Num())
521   Вызывает AnimMeshColumnComboBox->SetSelectedItem(AnimMeshColumnOptionNames[0])
```

<a id="sym-523090"></a>

## FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 526 · function

```
void FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked(EAnimColumnType ColumnType)
```

AST · строки 526–569

```
528 Если (!AnimMeshColumnComboBox->GetSelectedItem().IsValid())
530   Завершает вызов без значения
533 Объявляет — FString ColumnName = *AnimMeshColumnComboBox->GetSelectedItem();
534 Объявляет — FTableNodeColumnData* MeshColumnData = Node->PinColumnDataMap.Find(ColumnName);
536 Если (!MeshColumnData)
538   Завершает вызов без значения
541 Выбор ветви — switch (ColumnType)
543   Ветка EAnimColumnType::EACT_BluePrintColumn
545     Вызывает MeshColumnData->AnimInstanceColumnName.Reset()
546     Вызывает AnimComboBox->ClearSelection()
548     Выходит из ближайшего цикла или switch — break;
550   Ветка EAnimColumnType::EACT_SlotColumn
552     Вызывает MeshColumnData->AnimSlotColumnName.Reset()
553     Вызывает AnimSlotComboBox->ClearSelection()
555     Выходит из ближайшего цикла или switch — break;
557   Ветка EAnimColumnType::EACT_TagsColumn
559     Вызывает MeshColumnData->AnimTagColumnName.Reset()
560     Вызывает AnimTagsComboBox->ClearSelection()
562     Выходит из ближайшего цикла или switch — break;
564   Ветка default
565     Выходит из ближайшего цикла или switch — break;
568 Вызывает Node->MarkPackageDirty()
```

<a id="sym-523091"></a>

## FCustomizableObjectNodeTableDetails::GenerateMutableMetaDataColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 574 · function

```
TSharedPtr<FString> FCustomizableObjectNodeTableDetails::GenerateMutableMetaDataColumnComboBoxOptions()
```

AST · строки 574–617

```
576 Объявляет — const UScriptStruct* TableStruct = Node->GetTableNodeStruct();
577 Объявляет — TSharedPtr<FString> CurrentSelection;
578 Вызывает MutableMetaDataColumnsOptionNames.Reset()
580 Если (!TableStruct)
582   Возвращает CurrentSelection
586 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
588   Объявляет — FProperty* ColumnProperty = *It;
590   Если (!ColumnProperty)
592     Переходит к следующей итерации — continue;
595   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ColumnProperty))
597     Если (StructProperty->Struct == FMutableParamUIMetadata::StaticStruct())
599       Объявляет — TSharedPtr<FString> Option = MakeShareable(new FString(ColumnProperty->GetDisplayNameText().ToString()));
600       Вызывает MutableMetaDataColumnsOptionNames.Add(Option)
602       Если (*Option == Node->ParamUIMetadataColumn)
604         Записывает в CurrentSelection значение MutableMetaDataColumnsOptionNames.Last()
610 Если (!Node->ParamUIMetadataColumn.IsNone() && !CurrentSelection)
612   Вызывает MutableMetaDataColumnsOptionNames.Add(MakeShareable(new FString(Node->ParamUIMetadataColumn.ToString())))
613   Записывает в CurrentSelection значение MutableMetaDataColumnsOptionNames.Last()
616 Возвращает CurrentSelection
```

<a id="sym-523092"></a>

## FCustomizableObjectNodeTableDetails::OnOpenMutableMetadataComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 620 · function

```
void FCustomizableObjectNodeTableDetails::OnOpenMutableMetadataComboBox()
```

AST · строки 620–630

```
622 Объявляет — TSharedPtr<FString> CurrentSelection = GenerateMutableMetaDataColumnComboBoxOptions();
624 Если (MutableMetaDataComboBox.IsValid())
626   Вызывает MutableMetaDataComboBox->ClearSelection()
627   Вызывает MutableMetaDataComboBox->RefreshOptions()
628   Вызывает MutableMetaDataComboBox->SetSelectedItem(CurrentSelection)
```

<a id="sym-523093"></a>

## FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 633 · function

```
void FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 633–641

```
635 Если (Selection && Node->ParamUIMetadataColumn != FName(*Selection) && (SelectInfo == ESelectInfo::OnKeyPress || SelectInfo == ESelectInfo::OnMouseClick))
638   Записывает в Node->ParamUIMetadataColumn значение FName(*Selection)
639   Вызывает Node->MarkPackageDirty()
```

<a id="sym-523094"></a>

## FCustomizableObjectNodeTableDetails::GetComboBoxTextColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 644 · function

```
FSlateColor FCustomizableObjectNodeTableDetails::GetComboBoxTextColor(TArray<TSharedPtr<FString>> * CurrentOptions,const FName ColumnName) const
```

AST · строки 644–653

```
646 Если (Node->FindColumnProperty(ColumnName) || ColumnName.IsNone())
648   Возвращает FSlateColor::UseForeground()
652 Возвращает FSlateColor(FLinearColor(0.9f, 0.05f, 0.05f, 1.0f))
```

<a id="sym-523095"></a>

## FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 656 · function

```
void FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionReset()
```

AST · строки 656–666

```
658 Записывает в Node->ParamUIMetadataColumn значение NAME_None
660 Если (MutableMetaDataComboBox.IsValid())
662   Вызывает GenerateMutableMetaDataColumnComboBoxOptions()
663   Вызывает MutableMetaDataComboBox->ClearSelection()
664   Вызывает MutableMetaDataComboBox->RefreshOptions()
```

<a id="sym-523096"></a>

## FCustomizableObjectNodeTableDetails::GenerateThumbnailColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 669 · function

```
TSharedPtr<FString> FCustomizableObjectNodeTableDetails::GenerateThumbnailColumnComboBoxOptions()
```

AST · строки 669–709

```
671 Объявляет — const UScriptStruct* TableStruct = Node->GetTableNodeStruct();
672 Объявляет — TSharedPtr<FString> CurrentSelection;
673 Вызывает ThumbnailColumnOptionNames.Reset()
675 Если (!TableStruct)
677   Возвращает CurrentSelection
681 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
683   Объявляет — FProperty* ColumnProperty = *It;
685   Если (!ColumnProperty)
687     Переходит к следующей итерации — continue;
690   Если (const FSoftObjectProperty* ObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty))
692     Объявляет — TSharedPtr<FString> Option = MakeShareable(new FString(ColumnProperty->GetDisplayNameText().ToString()));
693     Вызывает ThumbnailColumnOptionNames.Add(Option)
695     Если (*Option == Node->ThumbnailColumn)
697       Записывает в CurrentSelection значение ThumbnailColumnOptionNames.Last()
702 Если (!Node->ThumbnailColumn.IsNone() && !CurrentSelection)
704   Вызывает ThumbnailColumnOptionNames.Add(MakeShareable(new FString(Node->ThumbnailColumn.ToString())))
705   Записывает в CurrentSelection значение ThumbnailColumnOptionNames.Last()
708 Возвращает CurrentSelection
```

<a id="sym-523097"></a>

## FCustomizableObjectNodeTableDetails::OnOpenThumbnailComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 712 · function

```
void FCustomizableObjectNodeTableDetails::OnOpenThumbnailComboBox()
```

AST · строки 712–722

```
714 Объявляет — TSharedPtr<FString> CurrentSelection = GenerateThumbnailColumnComboBoxOptions();
716 Если (ThumbnailComboBox.IsValid())
718   Вызывает ThumbnailComboBox->ClearSelection()
719   Вызывает ThumbnailComboBox->RefreshOptions()
720   Вызывает ThumbnailComboBox->SetSelectedItem(CurrentSelection)
```

<a id="sym-523098"></a>

## FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 725 · function

```
void FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 725–733

```
727 Если (Selection && Node->ThumbnailColumn != FName(*Selection) && (SelectInfo == ESelectInfo::OnKeyPress || SelectInfo == ESelectInfo::OnMouseClick))
730   Записывает в Node->ThumbnailColumn значение FName(*Selection)
731   Вызывает Node->MarkPackageDirty()
```

<a id="sym-523099"></a>

## FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 736 · function

```
void FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionReset()
```

AST · строки 736–746

```
738 Записывает в Node->ThumbnailColumn значение NAME_None
740 Если (ThumbnailComboBox.IsValid())
742   Вызывает GenerateThumbnailColumnComboBoxOptions()
743   Вызывает ThumbnailComboBox->ClearSelection()
744   Вызывает ThumbnailComboBox->RefreshOptions()
```

<a id="sym-523100"></a>

## FCustomizableObjectNodeTableDetails::GenerateVersionColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 751 · function

```
TSharedPtr<FString> FCustomizableObjectNodeTableDetails::GenerateVersionColumnComboBoxOptions()
```

AST · строки 751–788

```
753 Объявляет — const UScriptStruct* TableStruct = Node->GetTableNodeStruct();
754 Объявляет — TSharedPtr<FString> CurrentSelection;
755 Вызывает VersionColumnsOptionNames.Reset()
757 Если (!TableStruct)
759   Возвращает CurrentSelection
763 Цикл — for (TFieldIterator<FProperty> It(TableStruct); It; ++It)
765   Объявляет — FProperty* ColumnProperty = *It;
767   Если (!ColumnProperty)
769     Переходит к следующей итерации — continue;
772   Объявляет — TSharedPtr<FString> Option = MakeShareable(new FString(ColumnProperty->GetDisplayNameText().ToString()));
773   Вызывает VersionColumnsOptionNames.Add(Option)
775   Если (*Option == Node->VersionColumn)
777     Записывает в CurrentSelection значение VersionColumnsOptionNames.Last()
781 Если (!Node->VersionColumn.IsNone() && !CurrentSelection)
783   Вызывает VersionColumnsOptionNames.Add(MakeShareable(new FString(Node->VersionColumn.ToString())))
784   Записывает в CurrentSelection значение VersionColumnsOptionNames.Last()
787 Возвращает CurrentSelection
```

<a id="sym-523101"></a>

## FCustomizableObjectNodeTableDetails::OnOpenVersionColumnComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 791 · function

```
void FCustomizableObjectNodeTableDetails::OnOpenVersionColumnComboBox()
```

AST · строки 791–801

```
793 Объявляет — TSharedPtr<FString> CurrentSelection = GenerateVersionColumnComboBoxOptions();
795 Если (VersionColumnsComboBox.IsValid())
797   Вызывает VersionColumnsComboBox->ClearSelection()
798   Вызывает VersionColumnsComboBox->RefreshOptions()
799   Вызывает VersionColumnsComboBox->SetSelectedItem(CurrentSelection)
```

<a id="sym-523102"></a>

## FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 804 · function

```
void FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 804–812

```
806 Если (Selection && Node->VersionColumn != FName(*Selection) && (SelectInfo == ESelectInfo::OnKeyPress || SelectInfo == ESelectInfo::OnMouseClick))
809   Записывает в Node->VersionColumn значение FName(*Selection)
810   Вызывает Node->MarkPackageDirty()
```

<a id="sym-523103"></a>

## FCustomizableObjectNodeTableDetails::GetVersionColumnComboBoxTextColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 815 · function

```
FSlateColor FCustomizableObjectNodeTableDetails::GetVersionColumnComboBoxTextColor(TArray<TSharedPtr<FString>> * CurrentOptions) const
```

AST · строки 815–824

```
817 Если (Node->FindColumnProperty(Node->VersionColumn) || Node->VersionColumn.IsNone())
819   Возвращает FSlateColor::UseForeground()
823 Возвращает FSlateColor(FLinearColor(0.9f, 0.05f, 0.05f, 1.0f))
```

<a id="sym-523104"></a>

## FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.cpp, строка 827 · function

```
void FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionReset()
```

AST · строки 827–837

```
829 Записывает в Node->VersionColumn значение NAME_None
831 Если (VersionColumnsComboBox.IsValid())
833   Вызывает GenerateVersionColumnComboBoxOptions()
834   Вызывает VersionColumnsComboBox->ClearSelection()
835   Вызывает VersionColumnsComboBox->RefreshOptions()
```

<a id="sym-523105"></a>

## FCustomizableObjectNodeTableDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 40 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectNodeTableDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0524.md#sym-523078)

<a id="sym-523106"></a>

## FCustomizableObjectNodeTableDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 44 · prototype

```
void FCustomizableObjectNodeTableDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0524.md#sym-523079)

Комментарий исходника

```
Hides details copied from CustomizableObjectNodeMaterial.
```

<a id="sym-523107"></a>

## FCustomizableObjectNodeTableDetails::GenerateMeshColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 50 · prototype

```
void FCustomizableObjectNodeTableDetails::GenerateMeshColumnComboBoxOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523080)

Комментарий исходника

```
Details -------------
Generates Mesh columns combobox options
```

<a id="sym-523108"></a>

## FCustomizableObjectNodeTableDetails::GenerateMeshSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 51 · prototype

```
void FCustomizableObjectNodeTableDetails::GenerateMeshSectionOptions(TArray<FLayoutEditorMeshSection> & OutMeshSections)
```

[Разбор связанной реализации](symbols-0524.md#sym-523081)

<a id="sym-523109"></a>

## FCustomizableObjectNodeTableDetails::OnNodePinValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 54 · prototype

```
void FCustomizableObjectNodeTableDetails::OnNodePinValueChanged()
```

[Разбор связанной реализации](symbols-0524.md#sym-523082)

Комментарий исходника

```
Function called when the table node has been refreshed
```

<a id="sym-523110"></a>

## FCustomizableObjectNodeTableDetails::GenerateAnimInstanceComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 59 · prototype

```
void FCustomizableObjectNodeTableDetails::GenerateAnimInstanceComboBoxOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523083)

Комментарий исходника

```
Anim Category -------------
Generates Animation Instance combobox options
```

<a id="sym-523111"></a>

## FCustomizableObjectNodeTableDetails::OnAnimMeshColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 62 · prototype

```
void FCustomizableObjectNodeTableDetails::OnAnimMeshColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523085)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Layout ComboBox
```

<a id="sym-523112"></a>

## FCustomizableObjectNodeTableDetails::OnAnimInstanceComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 65 · prototype

```
void FCustomizableObjectNodeTableDetails::OnAnimInstanceComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523086)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for AnimInstance ComboBox
```

<a id="sym-523113"></a>

## FCustomizableObjectNodeTableDetails::OnAnimSlotComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 68 · prototype

```
void FCustomizableObjectNodeTableDetails::OnAnimSlotComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523087)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Anim Slot ComboBox
```

<a id="sym-523114"></a>

## FCustomizableObjectNodeTableDetails::OnAnimTagsComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 71 · prototype

```
void FCustomizableObjectNodeTableDetails::OnAnimTagsComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523088)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Anim Tags ComboBox
```

<a id="sym-523115"></a>

## FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 74 · prototype

```
EVisibility FCustomizableObjectNodeTableDetails::AnimWidgetsVisibility() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523084)

Комментарий исходника

```
Set the visibility of the animation column selector widgets
```

<a id="sym-523116"></a>

## FCustomizableObjectNodeTableDetails::OnAnimMeshCustomRowResetButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 77 · prototype

```
void FCustomizableObjectNodeTableDetails::OnAnimMeshCustomRowResetButtonClicked()
```

[Разбор связанной реализации](symbols-0524.md#sym-523089)

Комментарий исходника

```
Callback to clear the mesh column to edit its animation properties
```

<a id="sym-523117"></a>

## FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 80 · prototype

```
void FCustomizableObjectNodeTableDetails::OnAnimCustomRowResetButtonClicked(EAnimColumnType ColumnType)
```

[Разбор связанной реализации](symbols-0524.md#sym-523090)

Комментарий исходника

```
Callback to clear the animation combobox selections
```

<a id="sym-523118"></a>

## FCustomizableObjectNodeTableDetails::GenerateMutableMetaDataColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 87 · prototype

```
TSharedPtr<FString> FCustomizableObjectNodeTableDetails::GenerateMutableMetaDataColumnComboBoxOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523091)

Комментарий исходника

```
Generates MutableMetadata columns combobox options
Returns the current selected option or a null pointer
```

<a id="sym-523119"></a>

## FCustomizableObjectNodeTableDetails::GenerateThumbnailColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 91 · prototype

```
TSharedPtr<FString> FCustomizableObjectNodeTableDetails::GenerateThumbnailColumnComboBoxOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523096)

Комментарий исходника

```
Generates Thumbnail columns combobox options
Returns the current selected option or a null pointer
```

<a id="sym-523120"></a>

## FCustomizableObjectNodeTableDetails::OnOpenMutableMetadataComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 94 · prototype

```
void FCustomizableObjectNodeTableDetails::OnOpenMutableMetadataComboBox()
```

[Разбор связанной реализации](symbols-0524.md#sym-523092)

Комментарий исходника

```
Callbacks to regenerate the combobox options
```

<a id="sym-523121"></a>

## FCustomizableObjectNodeTableDetails::OnOpenThumbnailComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 95 · prototype

```
void FCustomizableObjectNodeTableDetails::OnOpenThumbnailComboBox()
```

[Разбор связанной реализации](symbols-0524.md#sym-523097)

<a id="sym-523122"></a>

## FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 98 · prototype

```
void FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523093)

Комментарий исходника

```
OnComboBoxSelectionChanged Callbacks
```

<a id="sym-523123"></a>

## FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 99 · prototype

```
void FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523098)

<a id="sym-523124"></a>

## FCustomizableObjectNodeTableDetails::GetComboBoxTextColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 102 · prototype

```
FSlateColor FCustomizableObjectNodeTableDetails::GetComboBoxTextColor(TArray<TSharedPtr<FString>> * CurrentOptions,const FName ColumnName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523094)

Комментарий исходника

```
If the property selected in the combobox does not exist anymore, returns a red color.
```

<a id="sym-523125"></a>

## FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 105 · prototype

```
void FCustomizableObjectNodeTableDetails::OnMutableMetaDataColumnComboBoxSelectionReset()
```

[Разбор связанной реализации](symbols-0524.md#sym-523095)

Комментарий исходника

```
OnComboBoxSelectionChanged Callbacks for ComboBox
```

<a id="sym-523126"></a>

## FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 106 · prototype

```
void FCustomizableObjectNodeTableDetails::OnThumbnailColumnComboBoxSelectionReset()
```

[Разбор связанной реализации](symbols-0524.md#sym-523099)

<a id="sym-523127"></a>

## FCustomizableObjectNodeTableDetails::GenerateVersionColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 113 · prototype

```
TSharedPtr<FString> FCustomizableObjectNodeTableDetails::GenerateVersionColumnComboBoxOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523100)

Комментарий исходника

```
Generates MutableMetadata columns combobox options
Returns the current selected option or a null pointer
```

<a id="sym-523128"></a>

## FCustomizableObjectNodeTableDetails::OnOpenVersionColumnComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 116 · prototype

```
void FCustomizableObjectNodeTableDetails::OnOpenVersionColumnComboBox()
```

[Разбор связанной реализации](symbols-0524.md#sym-523101)

Комментарий исходника

```
Callback to regenerate the combobox options
```

<a id="sym-523129"></a>

## FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 119 · prototype

```
void FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523102)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Layout ComboBox
```

<a id="sym-523130"></a>

## FCustomizableObjectNodeTableDetails::GetVersionColumnComboBoxTextColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 122 · prototype

```
FSlateColor FCustomizableObjectNodeTableDetails::GetVersionColumnComboBoxTextColor(TArray<TSharedPtr<FString>> * CurrentOptions) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523103)

Комментарий исходника

```
Sets the combo box selection color
```

<a id="sym-523131"></a>

## FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTableDetails.h, строка 125 · prototype

```
void FCustomizableObjectNodeTableDetails::OnVersionColumnComboBoxSelectionReset()
```

[Разбор связанной реализации](symbols-0524.md#sym-523104)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Layout ComboBox
```

<a id="sym-523132"></a>

## UCustomizableObjectNodeTextureBase::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 23 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeTextureBase::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeTexture, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SNew(SGraphNodeTexture, this)
```

<a id="sym-523133"></a>

## UCustomizableObjectNodeTexture::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 29 · function

```
void UCustomizableObjectNodeTexture::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 29–33

```
31 Записывает в TexturePin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture)
32 Записывает в PassthroughTexturePin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
```

<a id="sym-523134"></a>

## UCustomizableObjectNodeTexture::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 36 · function

```
void UCustomizableObjectNodeTexture::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 36–104

```
38 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
40 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
42   Если (UEdGraphPin* Pin = FindPin(TEXT("Image")))
43     Записывает в Pin->PinName значение TEXT("Texture")
44     Вызывает UCustomizableObjectNode::ReconstructNode()
48 Иначе
48   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::AddedAnyTextureTypeToPassThroughTextures)
52     Если (UEdGraphPin* OutputPin = FindPin(TEXT("Texture")))
54       Если (OutputPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
56         Если (Texture)
58           Записывает в PassThroughTexture_DEPRECATED значение Texture
64   Иначе
64     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
67       Если (UEdGraphPin* FoundPin = FindPin(TEXT("Texture")))
69         Если (FoundPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
71           Записывает в FoundPin->PinName значение TEXT("PassThrough Texture")
72           Записывает в FoundPin->PinFriendlyName значение LOCTEXT("PassThrough_Image_Pin_Category", "PassThrough Texture")
77     Иначе
77       Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MergerTextureNodes)
80         Объявляет — UEdGraphPin* Pin = FindPin(TEXT("Texture"));
81         Если (!Pin)
83           Записывает в Pin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture)
86         Записывает в TexturePin значение Pin
90         Объявляет — UEdGraphPin* Pin = FindPin(TEXT("PassThrough Texture"));
91         Если (!Pin)
93           Записывает в Pin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
96         Записывает в PassthroughTexturePin значение Pin
99         Если (PassThroughTexture_DEPRECATED)
101           Записывает в Texture значение PassThroughTexture_DEPRECATED
```

<a id="sym-523135"></a>

## UCustomizableObjectNodeTexture::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 107 · function

```
FText UCustomizableObjectNodeTexture::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 107–120

```
109 Если (Texture)
111   Объявляет — FFormatNamedArguments Args;
112   Вызывает Args.Add(TEXT("TextureName"), FText::FromString(Texture->GetName()))
114   Возвращает FText::Format(LOCTEXT("Texture_Title", "{TextureName}\nTexture"), Args)
116 Иначе
118   Возвращает LOCTEXT("Texture", "Texture")
```

<a id="sym-523136"></a>

## UCustomizableObjectNodeTexture::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 123 · function

```
FLinearColor UCustomizableObjectNodeTexture::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523137"></a>

## UCustomizableObjectNodeTexture::GetTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 129 · function

```
TObjectPtr<UTexture> UCustomizableObjectNodeTexture::GetTexture()
```

AST · строки 129–132

```
131 Возвращает Texture
```

<a id="sym-523138"></a>

## SGraphNodeTexture::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 135 · function

```
void SGraphNodeTexture::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 135–161

```
137 Записывает в NodeTexture значение Cast<UCustomizableObjectNodeTextureBase>(InGraphNode)
139 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
141 Объявляет — FSinglePropertyParams SingleDetails;
142 Записывает в SingleDetails.NamePlacement значение EPropertyNamePlacement::Hidden
143 Записывает в SingleDetails.bHideAssetThumbnail значение true
145 Если (Cast<UCustomizableObjectNodeTexture>(InGraphNode))
147   Записывает в TextureSelector значение PropPlugin.CreateSingleProperty(NodeTexture, "Texture", SingleDetails)
149 Иначе
152   Вызывает ensure(false)
155 Вызывает TextureBrush.SetResourceObject(NodeTexture->GetTexture())
156 Записывает в TextureBrush.ImageSize.X значение 128.0f
157 Записывает в TextureBrush.ImageSize.Y значение 128.0f
158 Записывает в TextureBrush.DrawAs значение ESlateBrushDrawType::Image
160 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-523139"></a>

## SGraphNodeTexture::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 164 · function

```
void SGraphNodeTexture::UpdateGraphNode()
```

Передаёт управление SGraphNode::UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-523140"></a>

## SGraphNodeTexture::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 170 · function

```
void SGraphNodeTexture::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 170–193

```
172 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGraphNodeTexture::OnExpressionPreviewChanged) .IsChecked(IsExpressionPreviewChecked()) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-523141"></a>

## SGraphNodeTexture::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 196 · function

```
void SGraphNodeTexture::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 196–230

```
198 Операция — LeftNodeBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) .Visibility(ExpressionPreviewVisibility()) + SVerticalBox::Slot() .Padding(5.0f,5.0f,0.0f,2.5f) .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SImage) .Image(&TextureBrush) ] ]
215 Операция — MainBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility(ExpressionPreviewVisibility()) + SHorizontalBox::Slot() .Padding(1.0f, 5.0f, 5.0f, 5.0f) .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ TextureSelector.ToSharedRef() ] ]
```

<a id="sym-523142"></a>

## SGraphNodeTexture::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 233 · function

```
void SGraphNodeTexture::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 233–237

```
235 Записывает в NodeTexture->bCollapsed значение (NewCheckedState != ECheckBoxState::Checked)
236 Вызывает UpdateGraphNode()
```

<a id="sym-523143"></a>

## SGraphNodeTexture::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 240 · function

```
ECheckBoxState SGraphNodeTexture::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию NodeTexture->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 240–243

```
242 Возвращает NodeTexture->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-523144"></a>

## SGraphNodeTexture::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 246 · function

```
const FSlateBrush * SGraphNodeTexture::GetExpressionPreviewArrow() const
```

AST · строки 246–249

```
248 Возвращает FCustomizableObjectEditorStyle::Get().GetBrush(NodeTexture->bCollapsed ? TEXT("Nodes.ArrowDown") : TEXT("Nodes.ArrowUp"))
```

<a id="sym-523145"></a>

## SGraphNodeTexture::ExpressionPreviewVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 252 · function

```
EVisibility SGraphNodeTexture::ExpressionPreviewVisibility() const
```

Выбирает возвращаемое выражение по условию NodeTexture->bCollapsed. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 252–255

```
254 Возвращает NodeTexture->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-523146"></a>

## SGraphNodeTexture::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.cpp, строка 258 · function

```
void SGraphNodeTexture::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 258–267

```
260 Если (NodeTexture)
262   Если (NodeTexture->GetTexture() != TextureBrush.GetResourceObject())
264     Вызывает TextureBrush.SetResourceObject(NodeTexture->GetTexture())
```

<a id="sym-523147"></a>

## SGraphNodeTexture::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 26 · function

```
SGraphNodeTexture::SLATE_BEGIN_ARGS(SGraphNodeTexture)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-523148"></a>

## SGraphNodeTexture::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 27 · prototype

```
SGraphNodeTexture::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523149"></a>

## SGraphNodeTexture::SGraphNodeTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 29 · function

```
SGraphNodeTexture::SGraphNodeTexture()
```

AST · строки 29–29

```
29 Инициализирует — : SCustomizableObjectNode()
29 Пустое тело функции.
```

<a id="sym-523150"></a>

## SGraphNodeTexture::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 32 · prototype

```
void SGraphNodeTexture::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523138)

Комментарий исходника

```
Builds the SGraphNodeTexture when needed
```

<a id="sym-523151"></a>

## SGraphNodeTexture::UpdateGraphNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 35 · prototype

```
void SGraphNodeTexture::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0524.md#sym-523139)

Комментарий исходника

```
Calls the needed functions to build the SGraphNode widgets
```

<a id="sym-523152"></a>

## SGraphNodeTexture::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 38 · prototype

```
void SGraphNodeTexture::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0524.md#sym-523140)

Комментарий исходника

```
Overriden functions to build the SGraphNode widgets
```

<a id="sym-523153"></a>

## SGraphNodeTexture::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 39 · prototype

```
void SGraphNodeTexture::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0524.md#sym-523141)

<a id="sym-523154"></a>

## SGraphNodeTexture::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 40 · prototype

```
void SGraphNodeTexture::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0524.md#sym-523146)

<a id="sym-523155"></a>

## SGraphNodeTexture::ShouldAllowCulling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 41 · function

```
bool SGraphNodeTexture::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-523156"></a>

## SGraphNodeTexture::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 44 · prototype

```
void SGraphNodeTexture::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0524.md#sym-523142)

Комментарий исходника

```
Callbacks for the widget
```

<a id="sym-523157"></a>

## SGraphNodeTexture::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 45 · prototype

```
ECheckBoxState SGraphNodeTexture::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523143)

<a id="sym-523158"></a>

## SGraphNodeTexture::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 46 · prototype

```
const FSlateBrush * SGraphNodeTexture::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523144)

<a id="sym-523159"></a>

## SGraphNodeTexture::ExpressionPreviewVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 47 · prototype

```
EVisibility SGraphNodeTexture::ExpressionPreviewVisibility() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523145)

<a id="sym-523160"></a>

## UCustomizableObjectNodeTextureBase::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 70 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNodeTextureBase::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0524.md#sym-523132)

Комментарий исходника

```
Creates the SGraph Node widget for the thumbnail
```

<a id="sym-523161"></a>

## UCustomizableObjectNodeTextureBase::GetTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 73 · prototype

```
TObjectPtr<UTexture> UCustomizableObjectNodeTextureBase::GetTexture()
```

Явное объявление · строки 73–73

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-523162"></a>

## UCustomizableObjectNodeTexture::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 84 · prototype

```
UE_API void UCustomizableObjectNodeTexture::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523133)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523163"></a>

## UCustomizableObjectNodeTexture::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 85 · prototype

```
UE_API void UCustomizableObjectNodeTexture::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523134)

<a id="sym-523164"></a>

## UCustomizableObjectNodeTexture::GetTexture

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 88 · prototype

```
UE_API TObjectPtr<UTexture> UCustomizableObjectNodeTexture::GetTexture()
```

[Разбор связанной реализации](symbols-0524.md#sym-523137)

Комментарий исходника

```
UCustomizableObjectNodeTextureBase interface
```

<a id="sym-523165"></a>

## UCustomizableObjectNodeTexture::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 91 · prototype

```
UE_API FText UCustomizableObjectNodeTexture::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523135)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523166"></a>

## UCustomizableObjectNodeTexture::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTexture.h, строка 92 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTexture::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523136)

<a id="sym-523167"></a>

## UCustomizableObjectNodeTextureBinarise::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureBinarise::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–24

```
17 Объявляет — UEdGraphPin* OutputPin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture);
18 Записывает в OutputPin->bDefaultValueIsIgnored значение true
20 Объявляет — UEdGraphPin* ImagePin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture);
21 Записывает в BaseImagePinReference значение FEdGraphPinReference(ImagePin)
23 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Threshold"), LOCTEXT("Threshold", "Threshold"))
```

<a id="sym-523168"></a>

## UCustomizableObjectNodeTextureBinarise::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 27 · function

```
void UCustomizableObjectNodeTextureBinarise::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 27–58

```
29 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
31 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
33   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
35     Записывает в TexturePin->PinName значение TEXT("Texture")
36     Вызывает UCustomizableObjectNode::ReconstructNode()
39   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Base Image")))
41     Записывает в TexturePin->PinName значение TEXT("Base Texture")
42     Вызывает UCustomizableObjectNode::ReconstructNode()
45 Иначе
45   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
47     Если (UEdGraphPin* InputTexturePin = FindPin(TEXT("Base Texture"), EGPD_Input))
49       Записывает в InputTexturePin->PinName значение TEXT("Texture")
50       Записывает в InputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
53     Если (UEdGraphPin* OutputTexturePin = FindPin(TEXT("Texture"), EGPD_Output))
55       Записывает в OutputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
```

<a id="sym-523169"></a>

## UCustomizableObjectNodeTextureBinarise::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 61 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureBinarise::GetBaseImagePin() const
```

Возвращает результат BaseImagePinReference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает BaseImagePinReference.Get()
```

<a id="sym-523170"></a>

## UCustomizableObjectNodeTextureBinarise::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 67 · function

```
FText UCustomizableObjectNodeTextureBinarise::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Binarise", "Texture Binarise". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("Texture_Binarise", "Texture Binarise")
```

<a id="sym-523171"></a>

## UCustomizableObjectNodeTextureBinarise::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 73 · function

```
FLinearColor UCustomizableObjectNodeTextureBinarise::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523172"></a>

## UCustomizableObjectNodeTextureBinarise::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 79 · function

```
FText UCustomizableObjectNodeTextureBinarise::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Binarise_Tooltip", "Turns a base texture into black and white using a threshold.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LOCTEXT("Texture_Binarise_Tooltip", "Turns a base texture into black and white using a threshold.")
```

<a id="sym-523173"></a>

## UCustomizableObjectNodeTextureBinarise::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.cpp, строка 85 · function

```
void UCustomizableObjectNodeTextureBinarise::Serialize(FArchive & Ar)
```

AST · строки 85–96

```
87 Вызывает Super::Serialize(Ar)
89 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
91 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PinsNamesImageToTexture)
93   Объявляет — const FName TargetPinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_Texture);
94   Записывает в BaseImagePinReference значение FEdGraphPinReference(FindPin(TargetPinName, EGPD_Input))
```

<a id="sym-523174"></a>

## UCustomizableObjectNodeTextureBinarise::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 23 · prototype

```
UE_API FText UCustomizableObjectNodeTextureBinarise::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523170)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523175"></a>

## UCustomizableObjectNodeTextureBinarise::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 24 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureBinarise::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523171)

<a id="sym-523176"></a>

## UCustomizableObjectNodeTextureBinarise::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeTextureBinarise::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523172)

<a id="sym-523177"></a>

## UCustomizableObjectNodeTextureBinarise::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 26 · prototype

```
UE_API void UCustomizableObjectNodeTextureBinarise::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0524.md#sym-523173)

<a id="sym-523178"></a>

## UCustomizableObjectNodeTextureBinarise::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 29 · prototype

```
UE_API void UCustomizableObjectNodeTextureBinarise::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523167)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523179"></a>

## UCustomizableObjectNodeTextureBinarise::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 30 · prototype

```
UE_API void UCustomizableObjectNodeTextureBinarise::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523168)

<a id="sym-523180"></a>

## UCustomizableObjectNodeTextureBinarise::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 32 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureBinarise::GetBaseImagePin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523169)

<a id="sym-523181"></a>

## UCustomizableObjectNodeTextureBinarise::GetThresholdPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureBinarise.h, строка 34 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureBinarise::GetThresholdPin() const
```

AST · строки 34–37

```
36 Возвращает FindPin(TEXT("Threshold"))
```

<a id="sym-523182"></a>

## UCustomizableObjectNodeTextureColorMap::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureColorMap::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–21

```
17 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Texture"), LOCTEXT("Texture", "Texture"))
18 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Base"), LOCTEXT("Base", "Base"))
19 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Mask"), LOCTEXT("Mask", "Mask"))
20 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Map"), LOCTEXT("Map", "Map"))
```

<a id="sym-523183"></a>

## UCustomizableObjectNodeTextureColorMap::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.cpp, строка 24 · function

```
void UCustomizableObjectNodeTextureColorMap::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 24–36

```
26 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
28 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
30   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
32     Записывает в TexturePin->PinName значение TEXT("Texture")
33     Вызывает UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-523184"></a>

## UCustomizableObjectNodeTextureColorMap::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.cpp, строка 39 · function

```
FText UCustomizableObjectNodeTextureColorMap::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Map", "Texture Color Map". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LOCTEXT("Texture_Map", "Texture Color Map")
```

<a id="sym-523185"></a>

## UCustomizableObjectNodeTextureColorMap::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.cpp, строка 45 · function

```
FLinearColor UCustomizableObjectNodeTextureColorMap::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523186"></a>

## UCustomizableObjectNodeTextureColorMap::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.cpp, строка 51 · function

```
FText UCustomizableObjectNodeTextureColorMap::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Gradient_Sample_Tooltip", "Map colors of map using values form image.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("Texture_Gradient_Sample_Tooltip", "Map colors of map using values form image.")
```

<a id="sym-523187"></a>

## UCustomizableObjectNodeTextureColorMap::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeTextureColorMap::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523184)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523188"></a>

## UCustomizableObjectNodeTextureColorMap::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 26 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureColorMap::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523185)

<a id="sym-523189"></a>

## UCustomizableObjectNodeTextureColorMap::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 27 · prototype

```
UE_API FText UCustomizableObjectNodeTextureColorMap::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523186)

<a id="sym-523190"></a>

## UCustomizableObjectNodeTextureColorMap::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 30 · prototype

```
UE_API void UCustomizableObjectNodeTextureColorMap::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523182)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523191"></a>

## UCustomizableObjectNodeTextureColorMap::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 31 · prototype

```
UE_API void UCustomizableObjectNodeTextureColorMap::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523183)

<a id="sym-523192"></a>

## UCustomizableObjectNodeTextureColorMap::GetMapPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 33 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureColorMap::GetMapPin() const
```

AST · строки 33–36

```
35 Возвращает FindPin(TEXT("Map"))
```

<a id="sym-523193"></a>

## UCustomizableObjectNodeTextureColorMap::GetBasePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 38 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureColorMap::GetBasePin() const
```

AST · строки 38–41

```
40 Возвращает FindPin(TEXT("Base"))
```

<a id="sym-523194"></a>

## UCustomizableObjectNodeTextureColorMap::GetMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureColorMap.h, строка 43 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureColorMap::GetMaskPin() const
```

AST · строки 43–46

```
45 Возвращает FindPin(TEXT("Mask"))
```

<a id="sym-523195"></a>

## UCustomizableObjectNodeTextureFromChannels::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureFromChannels::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–23

```
17 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Texture"), LOCTEXT("Texture", "Texture"))
19 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("R"), LOCTEXT("R", "R"))
20 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("G"), LOCTEXT("G", "G"))
21 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("B"), LOCTEXT("B", "B"))
22 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("A"), LOCTEXT("A", "A"))
```

<a id="sym-523196"></a>

## UCustomizableObjectNodeTextureFromChannels::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.cpp, строка 26 · function

```
void UCustomizableObjectNodeTextureFromChannels::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 26–38

```
28 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
30 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
32   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
34     Записывает в TexturePin->PinName значение TEXT("Texture")
35     Вызывает UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-523197"></a>

## UCustomizableObjectNodeTextureFromChannels::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.cpp, строка 41 · function

```
FText UCustomizableObjectNodeTextureFromChannels::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_From_Channels", "Texture Make". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("Texture_From_Channels", "Texture Make")
```

<a id="sym-523198"></a>

## UCustomizableObjectNodeTextureFromChannels::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.cpp, строка 47 · function

```
FLinearColor UCustomizableObjectNodeTextureFromChannels::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523199"></a>

## UCustomizableObjectNodeTextureFromChannels::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.cpp, строка 53 · function

```
FText UCustomizableObjectNodeTextureFromChannels::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_From_Channels_Tooltip", "Make a colored texture with transparency from four grayscale textures that represent the values of each RGBA channel.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("Texture_From_Channels_Tooltip", "Make a colored texture with transparency from four grayscale textures that represent the values of each RGBA channel.")
```

<a id="sym-523200"></a>

## UCustomizableObjectNodeTextureFromChannels::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeTextureFromChannels::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523197)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523201"></a>

## UCustomizableObjectNodeTextureFromChannels::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 26 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureFromChannels::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523198)

<a id="sym-523202"></a>

## UCustomizableObjectNodeTextureFromChannels::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 27 · prototype

```
UE_API FText UCustomizableObjectNodeTextureFromChannels::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523199)

<a id="sym-523203"></a>

## UCustomizableObjectNodeTextureFromChannels::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 30 · prototype

```
UE_API void UCustomizableObjectNodeTextureFromChannels::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523195)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523204"></a>

## UCustomizableObjectNodeTextureFromChannels::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 31 · prototype

```
UE_API void UCustomizableObjectNodeTextureFromChannels::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523196)

<a id="sym-523205"></a>

## UCustomizableObjectNodeTextureFromChannels::RPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 33 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromChannels::RPin() const
```

AST · строки 33–36

```
35 Возвращает FindPin(TEXT("R"))
```

<a id="sym-523206"></a>

## UCustomizableObjectNodeTextureFromChannels::GPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 38 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromChannels::GPin() const
```

AST · строки 38–41

```
40 Возвращает FindPin(TEXT("G"))
```

<a id="sym-523207"></a>

## UCustomizableObjectNodeTextureFromChannels::BPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 43 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromChannels::BPin() const
```

AST · строки 43–46

```
45 Возвращает FindPin(TEXT("B"))
```

<a id="sym-523208"></a>

## UCustomizableObjectNodeTextureFromChannels::APin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromChannels.h, строка 48 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromChannels::APin() const
```

AST · строки 48–51

```
50 Возвращает FindPin(TEXT("A"))
```

<a id="sym-523209"></a>

## UCustomizableObjectNodeTextureFromColor::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureFromColor::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–19

```
17 Записывает в TexturePin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture)
18 Записывает в ColorPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-523210"></a>

## UCustomizableObjectNodeTextureFromColor::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.cpp, строка 22 · function

```
void UCustomizableObjectNodeTextureFromColor::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 22–42

```
24 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
26 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
28   Если (UEdGraphPin* FoundTexturePin = FindPin(TEXT("Image")))
30     Записывает в FoundTexturePin->PinName значение TEXT("Texture")
31     Вызывает UCustomizableObjectNode::ReconstructNode()
34 Иначе
34   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::TextureFromColorPinCaching)
36     Записывает в ColorPin значение FindPin(TEXT("Color"))
37     Вызывает check(ColorPin.Get())
39     Записывает в TexturePin значение FindPin(TEXT("Texture"))
40     Вызывает check(TexturePin.Get())
```

<a id="sym-523211"></a>

## UCustomizableObjectNodeTextureFromColor::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.cpp, строка 45 · function

```
FText UCustomizableObjectNodeTextureFromColor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_From_Color", "Texture From Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("Texture_From_Color", "Texture From Color")
```

<a id="sym-523212"></a>

## UCustomizableObjectNodeTextureFromColor::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.cpp, строка 51 · function

```
FLinearColor UCustomizableObjectNodeTextureFromColor::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523213"></a>

## UCustomizableObjectNodeTextureFromColor::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.cpp, строка 57 · function

```
FText UCustomizableObjectNodeTextureFromColor::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_From_Color_Tooltip", "Creates a flat color texture from the color provided.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("Texture_From_Color_Tooltip", "Creates a flat color texture from the color provided.")
```

<a id="sym-523214"></a>

## UCustomizableObjectNodeTextureFromColor::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.h, строка 23 · prototype

```
FText UCustomizableObjectNodeTextureFromColor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523211)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523215"></a>

## UCustomizableObjectNodeTextureFromColor::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.h, строка 24 · prototype

```
FLinearColor UCustomizableObjectNodeTextureFromColor::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523212)

<a id="sym-523216"></a>

## UCustomizableObjectNodeTextureFromColor::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.h, строка 25 · prototype

```
FText UCustomizableObjectNodeTextureFromColor::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523213)

<a id="sym-523217"></a>

## UCustomizableObjectNodeTextureFromColor::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.h, строка 28 · prototype

```
void UCustomizableObjectNodeTextureFromColor::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523209)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523218"></a>

## UCustomizableObjectNodeTextureFromColor::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromColor.h, строка 29 · prototype

```
void UCustomizableObjectNodeTextureFromColor::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523210)

<a id="sym-523219"></a>

## UCustomizableObjectNodeTextureFromFloats::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureFromFloats::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–23

```
17 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Texture"), LOCTEXT("Texture", "Texture"))
19 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("R"), LOCTEXT("R", "R"))
20 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("G"), LOCTEXT("G", "G"))
21 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("B"), LOCTEXT("B", "B"))
22 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("A"), LOCTEXT("A", "A"))
```

<a id="sym-523220"></a>

## UCustomizableObjectNodeTextureFromFloats::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.cpp, строка 26 · function

```
FText UCustomizableObjectNodeTextureFromFloats::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_From_Floats", "Texture From Float Channels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("Texture_From_Floats", "Texture From Float Channels")
```

<a id="sym-523221"></a>

## UCustomizableObjectNodeTextureFromFloats::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.cpp, строка 32 · function

```
FLinearColor UCustomizableObjectNodeTextureFromFloats::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523222"></a>

## UCustomizableObjectNodeTextureFromFloats::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.cpp, строка 38 · function

```
FText UCustomizableObjectNodeTextureFromFloats::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_From_Floats_Tooltip", "Creates a flat color texture from the float channels provided.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("Texture_From_Floats_Tooltip", "Creates a flat color texture from the float channels provided.")
```

<a id="sym-523223"></a>

## UCustomizableObjectNodeTextureFromFloats::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeTextureFromFloats::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523220)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523224"></a>

## UCustomizableObjectNodeTextureFromFloats::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 26 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureFromFloats::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523221)

<a id="sym-523225"></a>

## UCustomizableObjectNodeTextureFromFloats::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 27 · prototype

```
UE_API FText UCustomizableObjectNodeTextureFromFloats::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523222)

<a id="sym-523226"></a>

## UCustomizableObjectNodeTextureFromFloats::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 30 · prototype

```
UE_API void UCustomizableObjectNodeTextureFromFloats::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523219)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523227"></a>

## UCustomizableObjectNodeTextureFromFloats::RPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 32 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromFloats::RPin() const
```

AST · строки 32–35

```
34 Возвращает FindPin(TEXT("R"))
```

<a id="sym-523228"></a>

## UCustomizableObjectNodeTextureFromFloats::GPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 37 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromFloats::GPin() const
```

AST · строки 37–40

```
39 Возвращает FindPin(TEXT("G"))
```

<a id="sym-523229"></a>

## UCustomizableObjectNodeTextureFromFloats::BPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 42 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromFloats::BPin() const
```

AST · строки 42–45

```
44 Возвращает FindPin(TEXT("B"))
```

<a id="sym-523230"></a>

## UCustomizableObjectNodeTextureFromFloats::APin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureFromFloats.h, строка 47 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureFromFloats::APin() const
```

AST · строки 47–50

```
49 Возвращает FindPin(TEXT("A"))
```

<a id="sym-523231"></a>

## UCustomizableObjectNodeTextureInterpolate::UCustomizableObjectNodeTextureInterpolate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.cpp, строка 14 · function

```
UCustomizableObjectNodeTextureInterpolate::UCustomizableObjectNodeTextureInterpolate()
```

AST · строки 14–18

```
15 Инициализирует — : Super()
17 Записывает в NumTargets значение 2
```

<a id="sym-523232"></a>

## UCustomizableObjectNodeTextureInterpolate::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.cpp, строка 21 · function

```
void UCustomizableObjectNodeTextureInterpolate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–30

```
23 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
24 Если ( PropertyThatChanged && PropertyThatChanged->GetName() == TEXT("NumTargets") )
26   Вызывает ReconstructNode()
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-523233"></a>

## UCustomizableObjectNodeTextureInterpolate::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.cpp, строка 33 · function

```
void UCustomizableObjectNodeTextureInterpolate::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 33–46

```
35 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
37 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Texture, TEXT("Texture"), LOCTEXT("Texture", "Texture"))
39 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Float, TEXT("Factor"), LOCTEXT("Factor", "Factor"))
41 Цикл — for ( int LayerIndex = 0; LayerIndex < NumTargets; ++LayerIndex )
43   Объявляет — FString PinName = FString::Printf(TEXT("Target %d"), LayerIndex);
44   Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Texture, FName(*PinName), FText::FromString(PinName))
```

<a id="sym-523234"></a>

## UCustomizableObjectNodeTextureInterpolate::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.cpp, строка 49 · function

```
FText UCustomizableObjectNodeTextureInterpolate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Interpolate", "Texture Interpolate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("Texture_Interpolate", "Texture Interpolate")
```

<a id="sym-523235"></a>

## UCustomizableObjectNodeTextureInterpolate::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.cpp, строка 55 · function

```
FLinearColor UCustomizableObjectNodeTextureInterpolate::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523236"></a>

## UCustomizableObjectNodeTextureInterpolate::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.cpp, строка 61 · function

```
FText UCustomizableObjectNodeTextureInterpolate::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Interpolate_Tooltip", "Changes between textures gradually, allowing to fully apply one texture, the next one, or any proportion between them.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("Texture_Interpolate_Tooltip", "Changes between textures gradually, allowing to fully apply one texture, the next one, or any proportion between them.")
```

<a id="sym-523237"></a>

## UCustomizableObjectNodeTextureInterpolate::UCustomizableObjectNodeTextureInterpolate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 24 · prototype

```
UE_API UCustomizableObjectNodeTextureInterpolate::UCustomizableObjectNodeTextureInterpolate()
```

[Разбор связанной реализации](symbols-0524.md#sym-523231)

<a id="sym-523238"></a>

## UCustomizableObjectNodeTextureInterpolate::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 27 · prototype

```
UE_API void UCustomizableObjectNodeTextureInterpolate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523232)

Комментарий исходника

```
UObject interface.
```

<a id="sym-523239"></a>

## UCustomizableObjectNodeTextureInterpolate::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 30 · prototype

```
UE_API FText UCustomizableObjectNodeTextureInterpolate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523234)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523240"></a>

## UCustomizableObjectNodeTextureInterpolate::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 31 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureInterpolate::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523235)

<a id="sym-523241"></a>

## UCustomizableObjectNodeTextureInterpolate::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 32 · prototype

```
UE_API FText UCustomizableObjectNodeTextureInterpolate::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523236)

<a id="sym-523242"></a>

## UCustomizableObjectNodeTextureInterpolate::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 35 · prototype

```
UE_API void UCustomizableObjectNodeTextureInterpolate::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523233)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523243"></a>

## UCustomizableObjectNodeTextureInterpolate::FactorPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 37 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureInterpolate::FactorPin() const
```

AST · строки 37–40

```
39 Возвращает FindPin(TEXT("Factor"))
```

<a id="sym-523244"></a>

## UCustomizableObjectNodeTextureInterpolate::Targets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 42 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureInterpolate::Targets(int32 Index) const
```

AST · строки 42–45

```
44 Возвращает FindPin(FString::Printf(TEXT("Target %d"), Index))
```

<a id="sym-523245"></a>

## UCustomizableObjectNodeTextureInterpolate::GetNumTargets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInterpolate.h, строка 47 · function

```
int32 UCustomizableObjectNodeTextureInterpolate::GetNumTargets() const
```

AST · строки 47–60

```
49 Объявляет — int32 Count = 0;
51 Перебор — for (UEdGraphPin* Pin : GetAllNonOrphanPins())
53   Если (Pin->GetName().StartsWith(TEXT("Target ")))
55     Операция — Count++
59 Возвращает Count
```

<a id="sym-523246"></a>

## UCustomizableObjectNodeTextureInvert::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureInvert::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–22

```
17 Объявляет — UEdGraphPin* OutputPin = CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture);
18 Записывает в OutputPin->bDefaultValueIsIgnored значение true
20 Объявляет — UEdGraphPin* ImagePin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture);
21 Записывает в BaseImagePinReference значение FEdGraphPinReference(ImagePin)
```

<a id="sym-523247"></a>

## UCustomizableObjectNodeTextureInvert::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.cpp, строка 25 · function

```
void UCustomizableObjectNodeTextureInvert::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 25–66

```
27 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
29 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PinsNamesImageToTexture)
31   Записывает в BaseImagePinReference значение FEdGraphPinReference(FindPin(TEXT("Base Image")))
33 Иначе
33   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
35     Объявляет — bool Replaced = false;
36     Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
38       Записывает в TexturePin->PinName значение TEXT("Texture")
39       Записывает в Replaced значение true
42     Если (UEdGraphPin* TexturePin = FindPin(TEXT("Base Image")))
44       Записывает в TexturePin->PinName значение TEXT("Base Texture")
45       Записывает в Replaced значение true
48     Если (Replaced)
50       Вызывает UCustomizableObjectNode::ReconstructNode()
53   Иначе
53     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
55       Если (UEdGraphPin* InputTexturePin = FindPin(TEXT("Base Texture"), EGPD_Input))
57         Записывает в InputTexturePin->PinName значение TEXT("Texture")
58         Записывает в InputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
61       Если (UEdGraphPin* OutputTexturePin = FindPin(TEXT("Texture"), EGPD_Output))
63         Записывает в OutputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
```

<a id="sym-523248"></a>

## UCustomizableObjectNodeTextureInvert::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.cpp, строка 69 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureInvert::GetBaseImagePin() const
```

Возвращает результат BaseImagePinReference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает BaseImagePinReference.Get()
```

<a id="sym-523249"></a>

## UCustomizableObjectNodeTextureInvert::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.cpp, строка 75 · function

```
FText UCustomizableObjectNodeTextureInvert::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Invert", "Texture Invert". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("Texture_Invert", "Texture Invert")
```

<a id="sym-523250"></a>

## UCustomizableObjectNodeTextureInvert::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.cpp, строка 81 · function

```
FLinearColor UCustomizableObjectNodeTextureInvert::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523251"></a>

## UCustomizableObjectNodeTextureInvert::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.cpp, строка 87 · function

```
FText UCustomizableObjectNodeTextureInvert::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Invert_Tooltip", "Inverts the colors of a base texture.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает LOCTEXT("Texture_Invert_Tooltip", "Inverts the colors of a base texture.")
```

<a id="sym-523252"></a>

## UCustomizableObjectNodeTextureInvert::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.h, строка 23 · prototype

```
UE_API FText UCustomizableObjectNodeTextureInvert::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523249)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-523253"></a>

## UCustomizableObjectNodeTextureInvert::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.h, строка 24 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureInvert::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523250)

<a id="sym-523254"></a>

## UCustomizableObjectNodeTextureInvert::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeTextureInvert::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523251)

<a id="sym-523255"></a>

## UCustomizableObjectNodeTextureInvert::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.h, строка 28 · prototype

```
UE_API void UCustomizableObjectNodeTextureInvert::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523246)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523256"></a>

## UCustomizableObjectNodeTextureInvert::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.h, строка 29 · prototype

```
UE_API void UCustomizableObjectNodeTextureInvert::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523247)

<a id="sym-523257"></a>

## UCustomizableObjectNodeTextureInvert::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureInvert.h, строка 32 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureInvert::GetBaseImagePin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523248)

Комментарий исходника

```
Own interface
```

<a id="sym-523258"></a>

## UCustomizableObjectNodeTextureLayer::UCustomizableObjectNodeTextureLayer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 20 · function

```
UCustomizableObjectNodeTextureLayer::UCustomizableObjectNodeTextureLayer()
```

AST · строки 20–24

```
21 Инициализирует — : Super()
23 Вызывает Layers.Add(FCustomizableObjectTextureLayer())
```

<a id="sym-523259"></a>

## UCustomizableObjectNodeTextureLayer::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 27 · function

```
void UCustomizableObjectNodeTextureLayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 27–37

```
29 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
30 Если (PropertyThatChanged && PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectNodeTextureLayer, Layers))
33   Вызывает ReconstructNode()
36 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-523260"></a>

## UCustomizableObjectNodeTextureLayer::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 40 · function

```
void UCustomizableObjectNodeTextureLayer::Serialize(FArchive & Ar)
```

AST · строки 40–50

```
42 Вызывает Super::Serialize(Ar)
44 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
46 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PinsNamesImageToTexture)
48   Записывает в OutputPinReference значение FEdGraphPinReference(FindPin(TEXT("Image")))
```

<a id="sym-523261"></a>

## UCustomizableObjectNodeTextureLayer::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 53 · function

```
void UCustomizableObjectNodeTextureLayer::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 53–81

```
55 Записывает в OutputPinReference значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Texture"), LOCTEXT("Texture", "Texture"))
57 Записывает в BasePin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, TEXT("Base"), LOCTEXT("Base", "Base"))
59 Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
61   Объявляет — FCustomizableObjectTextureLayer& CurrentLayerData = Layers[LayerIndex];
65   Объявляет — FName NewLayerPinType = UEdGraphSchema_CustomizableObject::PC_Texture;
68   Объявляет — const FEdGraphPinReference LayerPinReference = CurrentLayerData.LayerPin;
69   Если (const UEdGraphPin* LayerPin = LayerPinReference.Get())
71     Записывает в NewLayerPinType значение LayerPin->PinType.PinCategory
74   Объявляет — const FText LayerPinName = FText::Format(LOCTEXT("Texture_Layer_LayerPinName", "Layer {0}"), LayerIndex);
75   Записывает в CurrentLayerData.LayerPin значение CustomCreatePin(EGPD_Input, NewLayerPinType, *LayerPinName.ToString(), LayerPinName)
78   Объявляет — const FText MaskPinName = FText::Format(LOCTEXT("Texture_Layer_MaskPinName", "Mask {0}"), LayerIndex);
79   Записывает в CurrentLayerData.MaskPin значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture, *MaskPinName.ToString(), MaskPinName)
```

<a id="sym-523262"></a>

## UCustomizableObjectNodeTextureLayer::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 84 · function

```
void UCustomizableObjectNodeTextureLayer::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST с фрагментами · строки 84–150

```
86 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
88 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
90   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
92     Записывает в TexturePin->PinName значение TEXT("Texture")
93     Вызывает UCustomizableObjectNode::ReconstructNode()
97 Иначе
97   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::TextureLayerNodePinCaching)
100     Записывает в BasePin значение FindPin(TEXT("Base"), EEdGraphPinDirection::EGPD_Input)
101     Вызывает check(BasePin.Get())
104     Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
106       Объявляет — FCustomizableObjectTextureLayer& CurrentLayer = Layers[LayerIndex];
108       Объявляет — const FString LayerPinName = FString::Printf(TEXT("Layer %d "), LayerIndex);
109       Записывает в CurrentLayer.LayerPin значение FindPin(LayerPinName, EGPD_Input)
110       Вызывает check(CurrentLayer.LayerPin.Get())
112       Объявляет — const FString MaskPinName = FString::Printf(TEXT("Mask %d "), LayerIndex);
113       Записывает в CurrentLayer.MaskPin значение FindPin(MaskPinName, EGPD_Input)
114       Вызывает check(CurrentLayer.MaskPin.Get())
118   Иначе
118     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::TextureLayerNodeExplicitLayerTypePins)
120       Объявляет — bool bNodeWasModified = false;
123       Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
125         Объявляет — FCustomizableObjectTextureLayer& CurrentLayer = Layers[LayerIndex];
127         Объявляет — UEdGraphPin* LayerPin = CurrentLayer.LayerPin.Get();
128         Вызывает check(LayerPin)
129         Вызывает check(LayerPin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture)
132         Если (LayerPin->LinkedTo.IsEmpty())
134           Переходит к следующей итерации — continue;
137         Объявляет — const UEdGraphPin* ConnectedNodePin = LayerPin->LinkedTo[0];
138         Записывает в LayerPin->PinType значение ConnectedNodePin->PinType
140         Записывает в bNodeWasModified значение true
143       Если (bNodeWasModified)
145         Объявляет — UEdGraph* Graph = GetGraph();
146         Вызывает check(Graph) Graph->NotifyNodeChanged(this)
```

<a id="sym-523263"></a>

## UCustomizableObjectNodeTextureLayer::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 153 · function

```
TArray<FName> UCustomizableObjectNodeTextureLayer::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

AST · строки 153–173

```
156 Объявляет — const int32 LayerCount = Layers.Num();
157 Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerCount; ++LayerIndex)
159   Объявляет — const UEdGraphPin* LayerPin = this->GetLayerPin(LayerIndex);
160   Вызывает check(LayerPin)
162   Объявляет — const FEdGraphPinReference LayerRef = LayerPin;
163   Если (LayerRef == FEdGraphPinReference(&Pin))
165     Возвращает { UEdGraphSchema_CustomizableObject::PC_Texture, UEdGraphSchema_CustomizableObject::PC_Color, }
172 Возвращает Super::GetPinAllowedTypes(Pin)
```

<a id="sym-523264"></a>

## UCustomizableObjectNodeTextureLayer::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 176 · function

```
FText UCustomizableObjectNodeTextureLayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Layer", "Texture Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает LOCTEXT("Texture_Layer", "Texture Layer")
```

<a id="sym-523265"></a>

## UCustomizableObjectNodeTextureLayer::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 182 · function

```
FLinearColor UCustomizableObjectNodeTextureLayer::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523266"></a>

## UCustomizableObjectNodeTextureLayer::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.cpp, строка 188 · function

```
FText UCustomizableObjectNodeTextureLayer::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Layer_Tooltip", "Combines multiple textures into one.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает LOCTEXT("Texture_Layer_Tooltip", "Combines multiple textures into one.")
```

<a id="sym-523267"></a>

## FCustomizableObjectTextureLayer::FCustomizableObjectTextureLayer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 39 · function

```
GENERATED_USTRUCT_BODY () FCustomizableObjectTextureLayer::FCustomizableObjectTextureLayer()
```

Выполняет присваивание Effect из COTLE_SOFTLIGHT. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в Effect значение COTLE_SOFTLIGHT
```

<a id="sym-523268"></a>

## UCustomizableObjectNodeTextureLayer::UCustomizableObjectNodeTextureLayer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 61 · prototype

```
UCustomizableObjectNodeTextureLayer::UCustomizableObjectNodeTextureLayer()
```

[Разбор связанной реализации](symbols-0524.md#sym-523258)

<a id="sym-523269"></a>

## UCustomizableObjectNodeTextureLayer::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 64 · prototype

```
void UCustomizableObjectNodeTextureLayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523259)

Комментарий исходника

```
UObject interface.
```

<a id="sym-523270"></a>

## UCustomizableObjectNodeTextureLayer::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 65 · prototype

```
void UCustomizableObjectNodeTextureLayer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0524.md#sym-523260)

<a id="sym-523271"></a>

## UCustomizableObjectNodeTextureLayer::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 68 · prototype

```
FText UCustomizableObjectNodeTextureLayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523264)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523272"></a>

## UCustomizableObjectNodeTextureLayer::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 69 · prototype

```
FLinearColor UCustomizableObjectNodeTextureLayer::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523265)

<a id="sym-523273"></a>

## UCustomizableObjectNodeTextureLayer::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 70 · prototype

```
FText UCustomizableObjectNodeTextureLayer::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523266)

<a id="sym-523274"></a>

## UCustomizableObjectNodeTextureLayer::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 73 · prototype

```
void UCustomizableObjectNodeTextureLayer::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523261)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523275"></a>

## UCustomizableObjectNodeTextureLayer::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 74 · prototype

```
void UCustomizableObjectNodeTextureLayer::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523262)

<a id="sym-523276"></a>

## UCustomizableObjectNodeTextureLayer::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 75 · prototype

```
TArray<FName> UCustomizableObjectNodeTextureLayer::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523263)

<a id="sym-523277"></a>

## UCustomizableObjectNodeTextureLayer::GetLayerPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 77 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureLayer::GetLayerPin(int32 Index) const
```

AST · строки 77–85

```
79 Если (Layers.IsValidIndex(Index))
81   Возвращает Layers[Index].LayerPin.Get()
84 Возвращает nullptr
```

<a id="sym-523278"></a>

## UCustomizableObjectNodeTextureLayer::GetMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 87 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureLayer::GetMaskPin(int32 Index) const
```

AST · строки 87–95

```
89 Если (Layers.IsValidIndex(Index))
91   Возвращает Layers[Index].MaskPin.Get()
94 Возвращает nullptr
```

<a id="sym-523279"></a>

## UCustomizableObjectNodeTextureLayer::GetNumLayers

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureLayer.h, строка 98 · function

```
int32 UCustomizableObjectNodeTextureLayer::GetNumLayers() const
```

AST · строки 98–113

```
100 Объявляет — int32 Count = 0;
102 Перебор — for (const FCustomizableObjectTextureLayer& LayerObject : Layers)
104   Объявляет — const UEdGraphPin* LayerPin = LayerObject.LayerPin.Get();
105   Вызывает check(LayerPin)
106   Если (!LayerPin->bOrphanedPin)
108     Операция — Count++
112 Возвращает Count
```

<a id="sym-523280"></a>

## UCustomizableObjectNodeTextureParameter::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureParameter.cpp, строка 16 · function

```
void UCustomizableObjectNodeTextureParameter::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 16–21

```
18 Вызывает Super::AllocateDefaultPins(RemapPins)
20 Записывает в PassthroughPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture_Object)
```

<a id="sym-523281"></a>

## UCustomizableObjectNodeTextureParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureParameter.cpp, строка 24 · function

```
void UCustomizableObjectNodeTextureParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 24–58

```
26 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
28 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeTextureParameterDefaultToReferenceValue)
30   Записывает в ReferenceValue значение DefaultValue
31   Записывает в DefaultValue значение {}
33 Иначе
33   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
35     Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
37       Записывает в Pin->PinName значение TEXT("Texture")
38       Записывает в Pin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
41   Иначе
41     Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::NodeTextureParameterPassthroughPin)
43       Если (!PassthroughPin.Get())
45         Записывает в PassthroughPin значение CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
48     Иначе
48       Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::PassthroughParameter)
50         Перебор — for (UEdGraphPin* Pin : Pins)
52           Если (Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough)
54             Записывает в Pin->PinType.PinCategory значение UEdGraphSchema_CustomizableObject::PC_Texture_Object
```

<a id="sym-523282"></a>

## UCustomizableObjectNodeTextureParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureParameter.cpp, строка 61 · function

```
FName UCustomizableObjectNodeTextureParameter::GetCategory() const
```

AST · строки 61–64

```
63 Возвращает UEdGraphSchema_CustomizableObject::PC_Texture
```

<a id="sym-523283"></a>

## UCustomizableObjectNodeTextureParameter::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureParameter.h, строка 44 · prototype

```
void UCustomizableObjectNodeTextureParameter::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523280)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523284"></a>

## UCustomizableObjectNodeTextureParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureParameter.h, строка 45 · prototype

```
void UCustomizableObjectNodeTextureParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523281)

<a id="sym-523285"></a>

## UCustomizableObjectNodeTextureParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureParameter.h, строка 48 · prototype

```
FName UCustomizableObjectNodeTextureParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523282)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-523286"></a>

## UCustomizableObjectNodeTextureProject::UCustomizableObjectNodeTextureProject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 15 · function

```
UCustomizableObjectNodeTextureProject::UCustomizableObjectNodeTextureProject()
```

AST · строки 15–19

```
16 Инициализирует — : Super()
18 Записывает в Textures значение 1
```

<a id="sym-523287"></a>

## UCustomizableObjectNodeTextureProject::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 22 · function

```
void UCustomizableObjectNodeTextureProject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22–31

```
24 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
25 Если ( PropertyThatChanged && PropertyThatChanged->GetName() == TEXT("Textures") )
27   Вызывает ReconstructNode()
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-523288"></a>

## UCustomizableObjectNodeTextureProject::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 34 · function

```
void UCustomizableObjectNodeTextureProject::Serialize(FArchive & Ar)
```

AST · строки 34–73

```
36 Вызывает Super::Serialize(Ar)
38 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
40 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PinsNamesImageToTexture)
43   Объявляет — uint32 TexturePinsCount = 0;
44   Объявляет — uint32 OutputPinsCount = 0;
46   Объявляет — TArray<UEdGraphPin*> NonOrphanPins = GetAllNonOrphanPins();
48   Перебор — for (const UEdGraphPin* Pin : NonOrphanPins)
50     Если (Pin->GetName().StartsWith(TEXT("Image ")) && Pin->Direction == EGPD_Input)
52       Операция — TexturePinsCount++
54     Иначе
54       Если (Pin->GetName().StartsWith(TEXT("Image ")) && Pin->Direction == EGPD_Output)
56         Операция — OutputPinsCount++
60   Вызывает TexturePinsReferences.SetNum(OutputPinsCount)
61   Цикл — for (uint32 Index = 0; Index < TexturePinsCount; ++Index)
63     Вызывает TexturePinsReferences.Add(FEdGraphPinReference(FindPin(FString::Printf(TEXT("Image %d "), Index), EGPD_Input)))
66   Вызывает OutputPinsReferences.SetNum(TexturePinsCount)
67   Цикл — for (uint32 Index = 0; Index < TexturePinsCount; ++Index)
69     Вызывает OutputPinsReferences.Add(FEdGraphPinReference(FindPin(FString::Printf(TEXT("Image %d "), Index), EGPD_Output)))
```

<a id="sym-523289"></a>

## UCustomizableObjectNodeTextureProject::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 76 · function

```
void UCustomizableObjectNodeTextureProject::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 76–107

```
78 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
80 Вызывает TexturePinsReferences.Reset(0)
81 Вызывает OutputPinsReferences.Reset(0)
83 Цикл — for ( uint32 LayerIndex = 0; LayerIndex < Textures; ++LayerIndex )
85   Объявляет — FString PinName = FString::Printf(TEXT("Texture %u"), LayerIndex);
86   Объявляет — UEdGraphPin* TexturePin = CustomCreatePin(EGPD_Input, Schema->PC_Texture, FName(*PinName), FText::FromString(PinName));
88   Вызывает TexturePinsReferences.Add(FEdGraphPinReference(TexturePin))
90   Записывает в PinName значение FString::Printf(TEXT("Texture %u"), LayerIndex)
91   Объявляет — UEdGraphPin* OutputPin = CustomCreatePin(EGPD_Output, Schema->PC_Texture, FName(*PinName), FText::FromString(PinName));
93   Вызывает OutputPinsReferences.Add(FEdGraphPinReference(OutputPin))
96 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Mesh, TEXT("Mesh"), LOCTEXT("Mesh", "Mesh"))
98 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Texture, TEXT("Mesh Mask"), LOCTEXT("MeshMask", "Mesh Mask"))
100 Объявляет — UEdGraphPin* AngleFadeStartPin = CustomCreatePin(EGPD_Input, Schema->PC_Float, TEXT("Fade Start Angle"), LOCTEXT("FadeStartAngle", "Fade Start Angle"));
101 Записывает в AngleFadeStartPin->DefaultValue значение "90"
103 Объявляет — UEdGraphPin* AngleFadeEndPin = CustomCreatePin(EGPD_Input, Schema->PC_Float, TEXT("Fade End Angle"), LOCTEXT("FadeEndAngle", "Fade End Angle"));
104 Записывает в AngleFadeEndPin->DefaultValue значение "95"
106 Вызывает CustomCreatePin(EGPD_Input, Schema->PC_Projector, TEXT("Projector"), LOCTEXT("Projector", "Projector"))
```

<a id="sym-523290"></a>

## UCustomizableObjectNodeTextureProject::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 110 · function

```
void UCustomizableObjectNodeTextureProject::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 110–137

```
112 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
114 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
116   Объявляет — TArray<UEdGraphPin*> AllPins = GetAllPins();
117   Объявляет — uint32 TexturePinsCount = 0;
118   Объявляет — uint32 OutputPinsCount = 0;
120   Перебор — for (UEdGraphPin* Pin : AllPins)
122     Если (Pin && Pin->GetName().StartsWith(TEXT("Image ")))
123       Если (Pin->Direction == EGPD_Input)
125         Записывает в Pin->PinName значение FName(*FString::Printf(TEXT("Texture %d"), TexturePinsCount))
126         Операция — TexturePinsCount++
128       Иначе
128         Если (Pin->Direction == EGPD_Output)
130           Записывает в Pin->PinName значение FName(*FString::Printf(TEXT("Texture %d"), OutputPinsCount))
131           Операция — OutputPinsCount++
135   Вызывает UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-523291"></a>

## UCustomizableObjectNodeTextureProject::TexturePins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 140 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::TexturePins(int32 Index) const
```

AST · строки 140–143

```
142 Возвращает TexturePinsReferences[Index].Get()
```

<a id="sym-523292"></a>

## UCustomizableObjectNodeTextureProject::OutputPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 146 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::OutputPins(int32 Index) const
```

AST · строки 146–149

```
148 Возвращает OutputPinsReferences[Index].Get()
```

<a id="sym-523293"></a>

## UCustomizableObjectNodeTextureProject::GetNumTextures

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 152 · function

```
int32 UCustomizableObjectNodeTextureProject::GetNumTextures() const
```

Возвращает результат TexturePinsReferences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TexturePinsReferences.Num()
```

<a id="sym-523294"></a>

## UCustomizableObjectNodeTextureProject::GetNumOutputs

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 157 · function

```
int32 UCustomizableObjectNodeTextureProject::GetNumOutputs() const
```

Возвращает результат OutputPinsReferences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает OutputPinsReferences.Num()
```

<a id="sym-523295"></a>

## UCustomizableObjectNodeTextureProject::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 163 · function

```
FText UCustomizableObjectNodeTextureProject::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Project", "Texture Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает LOCTEXT("Texture_Project", "Texture Project")
```

<a id="sym-523296"></a>

## UCustomizableObjectNodeTextureProject::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 169 · function

```
FLinearColor UCustomizableObjectNodeTextureProject::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523297"></a>

## UCustomizableObjectNodeTextureProject::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.cpp, строка 175 · function

```
FText UCustomizableObjectNodeTextureProject::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Project_Tooltip", "Projects one or more textures on a mesh. Transforms a flat image to a layed out version usable as texture for the input mesh. This node does not modify the mesh section or material.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–179

```
177 Возвращает LOCTEXT("Texture_Project_Tooltip", "Projects one or more textures on a mesh. Transforms a flat image to a layed out version usable as texture for the input mesh. This node does not modify the mesh section or material.")
```

<a id="sym-523298"></a>

## UCustomizableObjectNodeTextureProject::UCustomizableObjectNodeTextureProject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 41 · prototype

```
UE_API UCustomizableObjectNodeTextureProject::UCustomizableObjectNodeTextureProject()
```

[Разбор связанной реализации](symbols-0524.md#sym-523286)

<a id="sym-523299"></a>

## UCustomizableObjectNodeTextureProject::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 82 · prototype

```
UE_API void UCustomizableObjectNodeTextureProject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523287)

Комментарий исходника

```
UObject interface.
```

<a id="sym-523300"></a>

## UCustomizableObjectNodeTextureProject::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 83 · prototype

```
UE_API void UCustomizableObjectNodeTextureProject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0524.md#sym-523288)

<a id="sym-523301"></a>

## UCustomizableObjectNodeTextureProject::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 86 · prototype

```
UE_API FText UCustomizableObjectNodeTextureProject::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523295)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523302"></a>

## UCustomizableObjectNodeTextureProject::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 87 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureProject::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523296)

<a id="sym-523303"></a>

## UCustomizableObjectNodeTextureProject::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 88 · prototype

```
UE_API FText UCustomizableObjectNodeTextureProject::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523297)

<a id="sym-523304"></a>

## UCustomizableObjectNodeTextureProject::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 91 · prototype

```
UE_API void UCustomizableObjectNodeTextureProject::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523289)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523305"></a>

## UCustomizableObjectNodeTextureProject::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 92 · prototype

```
UE_API void UCustomizableObjectNodeTextureProject::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523290)

<a id="sym-523306"></a>

## UCustomizableObjectNodeTextureProject::MeshPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 94 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::MeshPin() const
```

AST · строки 94–97

```
96 Возвращает FindPin(TEXT("Mesh"))
```

<a id="sym-523307"></a>

## UCustomizableObjectNodeTextureProject::MeshMaskPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 99 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::MeshMaskPin() const
```

AST · строки 99–102

```
101 Возвращает FindPin(TEXT("Mesh Mask"))
```

<a id="sym-523308"></a>

## UCustomizableObjectNodeTextureProject::AngleFadeStartPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 104 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::AngleFadeStartPin() const
```

AST · строки 104–107

```
106 Возвращает FindPin(TEXT("Fade Start Angle"))
```

<a id="sym-523309"></a>

## UCustomizableObjectNodeTextureProject::AngleFadeEndPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 109 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::AngleFadeEndPin() const
```

AST · строки 109–112

```
111 Возвращает FindPin(TEXT("Fade End Angle"))
```

<a id="sym-523310"></a>

## UCustomizableObjectNodeTextureProject::ProjectorPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 114 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureProject::ProjectorPin() const
```

AST · строки 114–117

```
116 Возвращает FindPin(TEXT("Projector"))
```

<a id="sym-523311"></a>

## UCustomizableObjectNodeTextureProject::TexturePins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 119 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureProject::TexturePins(int32 Index) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523291)

<a id="sym-523312"></a>

## UCustomizableObjectNodeTextureProject::OutputPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 121 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureProject::OutputPins(int32 Index) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523292)

<a id="sym-523313"></a>

## UCustomizableObjectNodeTextureProject::GetNumTextures

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 123 · prototype

```
UE_API int32 UCustomizableObjectNodeTextureProject::GetNumTextures() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523293)

<a id="sym-523314"></a>

## UCustomizableObjectNodeTextureProject::GetNumOutputs

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureProject.h, строка 125 · prototype

```
UE_API int32 UCustomizableObjectNodeTextureProject::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523294)

<a id="sym-523315"></a>

## UCustomizableObjectNodeTextureSample::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.cpp, строка 16 · function

```
void UCustomizableObjectNodeTextureSample::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 16–25

```
19 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Color)
22 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture)
23 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("X"), LOCTEXT("X", "X"))
24 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Y"), LOCTEXT("Y", "Y"))
```

<a id="sym-523316"></a>

## UCustomizableObjectNodeTextureSample::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.cpp, строка 27 · function

```
void UCustomizableObjectNodeTextureSample::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 27–43

```
29 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
31 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
33   Если (UEdGraphPin* ColorOutput = FindPin(TEXT("Color"), EGPD_Output))
35     Записывает в ColorOutput->PinFriendlyName значение LOCTEXT("Color_Pin_Category", "Color")
35     Операция — ;
38   Если (UEdGraphPin* ImageInput = FindPin(TEXT("Texture"), EGPD_Input))
40     Записывает в ImageInput->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
```

<a id="sym-523317"></a>

## UCustomizableObjectNodeTextureSample::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.cpp, строка 46 · function

```
FText UCustomizableObjectNodeTextureSample::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Sample_Texture", "Color Sample Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("Sample_Texture", "Color Sample Texture")
```

<a id="sym-523318"></a>

## UCustomizableObjectNodeTextureSample::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.cpp, строка 52 · function

```
FLinearColor UCustomizableObjectNodeTextureSample::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Color)
```

<a id="sym-523319"></a>

## UCustomizableObjectNodeTextureSample::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.cpp, строка 58 · function

```
FText UCustomizableObjectNodeTextureSample::GetTooltipText() const
```

AST · строки 58–61

```
60 Возвращает LOCTEXT("Texture_Sample_Tooltip","Get the color found in a texture at the targeted X and Y position (from 0.0 to 1.0, both included).")
```

<a id="sym-523320"></a>

## UCustomizableObjectNodeTextureSample::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 27 · prototype

```
UE_API FText UCustomizableObjectNodeTextureSample::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523317)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523321"></a>

## UCustomizableObjectNodeTextureSample::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 28 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureSample::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523318)

<a id="sym-523322"></a>

## UCustomizableObjectNodeTextureSample::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 29 · prototype

```
UE_API FText UCustomizableObjectNodeTextureSample::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523319)

<a id="sym-523323"></a>

## UCustomizableObjectNodeTextureSample::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 32 · prototype

```
UE_API void UCustomizableObjectNodeTextureSample::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523315)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523324"></a>

## UCustomizableObjectNodeTextureSample::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 33 · prototype

```
UE_API void UCustomizableObjectNodeTextureSample::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523316)

<a id="sym-523325"></a>

## UCustomizableObjectNodeTextureSample::TexturePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 35 · function

```
const UEdGraphPin * UCustomizableObjectNodeTextureSample::TexturePin() const
```

AST · строки 35–39

```
37 Объявляет — const FName PinName = UEdGraphSchema_CustomizableObject::GetPinCategoryName(UEdGraphSchema_CustomizableObject::PC_Texture);
38 Возвращает FindPin(PinName)
```

<a id="sym-523326"></a>

## UCustomizableObjectNodeTextureSample::XPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 41 · function

```
const UEdGraphPin * UCustomizableObjectNodeTextureSample::XPin() const
```

AST · строки 41–44

```
43 Возвращает FindPin(TEXT("X"))
```

<a id="sym-523327"></a>

## UCustomizableObjectNodeTextureSample::YPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSample.h, строка 46 · function

```
const UEdGraphPin * UCustomizableObjectNodeTextureSample::YPin() const
```

AST · строки 46–49

```
48 Возвращает FindPin(TEXT("Y"))
```

<a id="sym-523328"></a>

## UCustomizableObjectNodeTextureSaturate::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 15 · function

```
void UCustomizableObjectNodeTextureSaturate::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 15–22

```
17 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture)
19 Записывает в BaseImagePinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture)
21 Записывает в FactorPinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Factor"), LOCTEXT("Factor", "Factor"))
```

<a id="sym-523329"></a>

## UCustomizableObjectNodeTextureSaturate::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 25 · function

```
void UCustomizableObjectNodeTextureSaturate::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 25–42

```
27 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
29 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
31   Если (UEdGraphPin* InputTexturePin = FindPin(TEXT("Base Texture"), EGPD_Input))
33     Записывает в InputTexturePin->PinName значение TEXT("Texture")
34     Записывает в InputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
37   Если (UEdGraphPin* OutputTexturePin = FindPin(TEXT("Texture"), EGPD_Output))
39     Записывает в OutputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
```

<a id="sym-523330"></a>

## UCustomizableObjectNodeTextureSaturate::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 45 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureSaturate::GetBaseImagePin() const
```

Возвращает результат BaseImagePinReference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает BaseImagePinReference.Get()
```

<a id="sym-523331"></a>

## UCustomizableObjectNodeTextureSaturate::GetFactorPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 51 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureSaturate::GetFactorPin() const
```

Возвращает результат FactorPinReference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FactorPinReference.Get()
```

<a id="sym-523332"></a>

## UCustomizableObjectNodeTextureSaturate::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 57 · function

```
FText UCustomizableObjectNodeTextureSaturate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Saturate", "Texture Saturate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("Texture_Saturate", "Texture Saturate")
```

<a id="sym-523333"></a>

## UCustomizableObjectNodeTextureSaturate::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 63 · function

```
FLinearColor UCustomizableObjectNodeTextureSaturate::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523334"></a>

## UCustomizableObjectNodeTextureSaturate::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.cpp, строка 69 · function

```
FText UCustomizableObjectNodeTextureSaturate::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Saturate_Tooltip", "Get the provided texture with its saturation adjusted based on the numerical input provided where 1 equals to full saturation and 0 to no saturation.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("Texture_Saturate_Tooltip", "Get the provided texture with its saturation adjusted based on the numerical input provided where 1 equals to full saturation and 0 to no saturation.")
```

<a id="sym-523335"></a>

## UCustomizableObjectNodeTextureSaturate::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 23 · prototype

```
UE_API FText UCustomizableObjectNodeTextureSaturate::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523332)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523336"></a>

## UCustomizableObjectNodeTextureSaturate::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 24 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureSaturate::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523333)

<a id="sym-523337"></a>

## UCustomizableObjectNodeTextureSaturate::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 25 · prototype

```
UE_API FText UCustomizableObjectNodeTextureSaturate::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523334)

<a id="sym-523338"></a>

## UCustomizableObjectNodeTextureSaturate::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 28 · prototype

```
UE_API void UCustomizableObjectNodeTextureSaturate::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523328)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523339"></a>

## UCustomizableObjectNodeTextureSaturate::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 29 · prototype

```
UE_API void UCustomizableObjectNodeTextureSaturate::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523329)

<a id="sym-523340"></a>

## UCustomizableObjectNodeTextureSaturate::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 31 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureSaturate::GetBaseImagePin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523330)

<a id="sym-523341"></a>

## UCustomizableObjectNodeTextureSaturate::GetFactorPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSaturate.h, строка 32 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureSaturate::GetFactorPin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523331)

<a id="sym-523342"></a>

## UCustomizableObjectNodeTextureSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSwitch.cpp, строка 13 · function

```
void UCustomizableObjectNodeTextureSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 13–27

```
15 Записывает в PinType значение UEdGraphSchema_CustomizableObject::PC_Texture
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
19 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
21   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
23     Записывает в TexturePin->PinName значение TEXT("Texture")
24     Вызывает UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-523343"></a>

## UCustomizableObjectNodeTextureSwitch::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureSwitch.h, строка 20 · prototype

```
void UCustomizableObjectNodeTextureSwitch::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523342)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523344"></a>

## UCustomizableObjectNodeTextureToChannels::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 16 · function

```
void UCustomizableObjectNodeTextureToChannels::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-523345"></a>

## UCustomizableObjectNodeTextureToChannels::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 22 · function

```
void UCustomizableObjectNodeTextureToChannels::Serialize(FArchive & Ar)
```

AST · строки 22–32

```
24 Вызывает Super::Serialize(Ar)
26 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
28 Если (Ar.CustomVer(FCustomizableObjectCustomVersion::GUID) < FCustomizableObjectCustomVersion::PinsNamesImageToTexture)
30   Записывает в InputPinReference значение FEdGraphPinReference(FindPin(TEXT("Image")))
```

<a id="sym-523346"></a>

## UCustomizableObjectNodeTextureToChannels::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 35 · function

```
void UCustomizableObjectNodeTextureToChannels::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 35–48

```
37 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
39 Записывает в InputPinReference значение CustomCreatePin(EGPD_Input, Schema->PC_Texture, TEXT("Texture"), LOCTEXT("Texture", "Texture"))
41 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Texture, TEXT("R"), LOCTEXT("R", "R"))
43 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Texture, TEXT("G"), LOCTEXT("G", "G"))
45 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Texture, TEXT("B"), LOCTEXT("B", "B"))
47 Вызывает CustomCreatePin(EGPD_Output, Schema->PC_Texture, TEXT("A"), LOCTEXT("A", "A"))
```

<a id="sym-523347"></a>

## UCustomizableObjectNodeTextureToChannels::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 51 · function

```
void UCustomizableObjectNodeTextureToChannels::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 51–62

```
53 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
55 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::FixPinsNamesImageToTexture2)
57   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Image")))
58     Записывает в TexturePin->PinName значение TEXT("Texture")
59     Вызывает UCustomizableObjectNode::ReconstructNode()
```

<a id="sym-523348"></a>

## UCustomizableObjectNodeTextureToChannels::InputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 65 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureToChannels::InputPin() const
```

Возвращает результат InputPinReference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает InputPinReference.Get()
```

<a id="sym-523349"></a>

## UCustomizableObjectNodeTextureToChannels::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 71 · function

```
FText UCustomizableObjectNodeTextureToChannels::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_To_Channels", "Texture Break". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("Texture_To_Channels", "Texture Break")
```

<a id="sym-523350"></a>

## UCustomizableObjectNodeTextureToChannels::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 77 · function

```
FLinearColor UCustomizableObjectNodeTextureToChannels::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523351"></a>

## UCustomizableObjectNodeTextureToChannels::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.cpp, строка 83 · function

```
FText UCustomizableObjectNodeTextureToChannels::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_To_Channels_Tooltip", "Get the red, green, blue and alpha channels of a texture as four separate grayscale textures.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("Texture_To_Channels_Tooltip", "Get the red, green, blue and alpha channels of a texture as four separate grayscale textures.")
```

<a id="sym-523352"></a>

## UCustomizableObjectNodeTextureToChannels::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 26 · prototype

```
UE_API void UCustomizableObjectNodeTextureToChannels::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523344)

Комментарий исходника

```
UObject interface.
```

<a id="sym-523353"></a>

## UCustomizableObjectNodeTextureToChannels::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 27 · prototype

```
UE_API void UCustomizableObjectNodeTextureToChannels::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0524.md#sym-523345)

<a id="sym-523354"></a>

## UCustomizableObjectNodeTextureToChannels::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 30 · prototype

```
UE_API FText UCustomizableObjectNodeTextureToChannels::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523349)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523355"></a>

## UCustomizableObjectNodeTextureToChannels::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 31 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureToChannels::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523350)

<a id="sym-523356"></a>

## UCustomizableObjectNodeTextureToChannels::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 32 · prototype

```
UE_API FText UCustomizableObjectNodeTextureToChannels::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523351)

<a id="sym-523357"></a>

## UCustomizableObjectNodeTextureToChannels::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 35 · prototype

```
UE_API void UCustomizableObjectNodeTextureToChannels::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523346)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523358"></a>

## UCustomizableObjectNodeTextureToChannels::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 36 · prototype

```
UE_API void UCustomizableObjectNodeTextureToChannels::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523347)

<a id="sym-523359"></a>

## UCustomizableObjectNodeTextureToChannels::InputPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 38 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureToChannels::InputPin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523348)

<a id="sym-523360"></a>

## UCustomizableObjectNodeTextureToChannels::RPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 40 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureToChannels::RPin() const
```

AST · строки 40–43

```
42 Возвращает FindPin(TEXT("R"))
```

<a id="sym-523361"></a>

## UCustomizableObjectNodeTextureToChannels::GPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 45 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureToChannels::GPin() const
```

AST · строки 45–48

```
47 Возвращает FindPin(TEXT("G"))
```

<a id="sym-523362"></a>

## UCustomizableObjectNodeTextureToChannels::BPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 50 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureToChannels::BPin() const
```

AST · строки 50–53

```
52 Возвращает FindPin(TEXT("B"))
```

<a id="sym-523363"></a>

## UCustomizableObjectNodeTextureToChannels::APin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureToChannels.h, строка 55 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureToChannels::APin() const
```

AST · строки 55–58

```
57 Возвращает FindPin(TEXT("A"))
```

<a id="sym-523364"></a>

## UCustomizableObjectNodeTextureTransform::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.cpp, строка 14 · function

```
void UCustomizableObjectNodeTextureTransform::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 14–25

```
16 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Texture)
18 Записывает в BaseImagePinReference значение CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Texture)
20 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Offset X"), LOCTEXT("OffsetX", "Offset X"))
21 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Offset Y"), LOCTEXT("OffsetY", "Offset Y"))
22 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Scale X"), LOCTEXT("ScaleX", "Scale X"))
23 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Scale Y"), LOCTEXT("ScaleY", "Scale Y"))
24 Вызывает CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_Float, TEXT("Rotation"), LOCTEXT("Rotation", "Rotation"))
```

<a id="sym-523365"></a>

## UCustomizableObjectNodeTextureTransform::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.cpp, строка 27 · function

```
void UCustomizableObjectNodeTextureTransform::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 27–44

```
29 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
31 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
33   Если (UEdGraphPin* InputTexturePin = FindPin(TEXT("Base Texture"), EGPD_Input))
35     Записывает в InputTexturePin->PinName значение TEXT("Texture")
36     Записывает в InputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
39   Если (UEdGraphPin* OutputTexturePin = FindPin(TEXT("Texture"), EGPD_Output))
41     Записывает в OutputTexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
```

<a id="sym-523366"></a>

## UCustomizableObjectNodeTextureTransform::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.cpp, строка 46 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetBaseImagePin() const
```

Возвращает результат BaseImagePinReference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает BaseImagePinReference.Get()
```

<a id="sym-523367"></a>

## UCustomizableObjectNodeTextureTransform::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.cpp, строка 51 · function

```
FText UCustomizableObjectNodeTextureTransform::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Transform", "Texture Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("Texture_Transform", "Texture Transform")
```

<a id="sym-523368"></a>

## UCustomizableObjectNodeTextureTransform::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.cpp, строка 56 · function

```
FLinearColor UCustomizableObjectNodeTextureTransform::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523369"></a>

## UCustomizableObjectNodeTextureTransform::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.cpp, строка 61 · function

```
FText UCustomizableObjectNodeTextureTransform::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Transform_Tooltip", "Applies a linear transform, rotation and scale around the center of the image plus translation, " "to the content of Base Texture. Rotation is in the range [0 .. 1], 1 being full rotation, offset " "and scale are in output image normalized coordinates with origin at the center of the image. " "If Keep Aspect Ratio is set, an scaling factor preserving aspect ratio will be used as identity.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–68

```
63 Возвращает LOCTEXT("Texture_Transform_Tooltip", "Applies a linear transform, rotation and scale around the center of the image plus translation, " "to the content of Base Texture. Rotation is in the range [0 .. 1], 1 being full rotation, offset " "and scale are in output image normalized coordinates with origin at the center of the image. " "If Keep Aspect Ratio is set, an scaling factor preserving aspect ratio will be used as identity.")
```

<a id="sym-523370"></a>

## UCustomizableObjectNodeTextureTransform::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 53 · prototype

```
UE_API FText UCustomizableObjectNodeTextureTransform::GetNodeTitle(ENodeTitleType::Type TittleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523367)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523371"></a>

## UCustomizableObjectNodeTextureTransform::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 54 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureTransform::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523368)

<a id="sym-523372"></a>

## UCustomizableObjectNodeTextureTransform::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 55 · prototype

```
UE_API FText UCustomizableObjectNodeTextureTransform::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523369)

<a id="sym-523373"></a>

## UCustomizableObjectNodeTextureTransform::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 59 · prototype

```
UE_API void UCustomizableObjectNodeTextureTransform::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523364)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523374"></a>

## UCustomizableObjectNodeTextureTransform::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 60 · prototype

```
UE_API void UCustomizableObjectNodeTextureTransform::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523365)

<a id="sym-523375"></a>

## UCustomizableObjectNodeTextureTransform::GetBaseImagePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 62 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetBaseImagePin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523366)

<a id="sym-523376"></a>

## UCustomizableObjectNodeTextureTransform::GetOffsetXPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 64 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetOffsetXPin() const
```

AST · строки 64–67

```
66 Возвращает FindPin(TEXT("Offset X"))
```

<a id="sym-523377"></a>

## UCustomizableObjectNodeTextureTransform::GetOffsetYPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 69 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetOffsetYPin() const
```

AST · строки 69–72

```
71 Возвращает FindPin(TEXT("Offset Y"))
```

<a id="sym-523378"></a>

## UCustomizableObjectNodeTextureTransform::GetScaleXPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 74 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetScaleXPin() const
```

AST · строки 74–77

```
76 Возвращает FindPin(TEXT("Scale X"))
```

<a id="sym-523379"></a>

## UCustomizableObjectNodeTextureTransform::GetScaleYPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 79 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetScaleYPin() const
```

AST · строки 79–82

```
81 Возвращает FindPin(TEXT("Scale Y"))
```

<a id="sym-523380"></a>

## UCustomizableObjectNodeTextureTransform::GetRotationPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureTransform.h, строка 84 · function

```
UEdGraphPin * UCustomizableObjectNodeTextureTransform::GetRotationPin() const
```

AST · строки 84–87

```
86 Возвращает FindPin(TEXT("Rotation"))
```

<a id="sym-523381"></a>

## UCustomizableObjectNodeTextureVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.cpp, строка 15 · function

```
FName UCustomizableObjectNodeTextureVariation::GetCategory() const
```

AST · строки 15–18

```
17 Возвращает UEdGraphSchema_CustomizableObject::PC_Texture
```

<a id="sym-523382"></a>

## UCustomizableObjectNodeTextureVariation::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.cpp, строка 21 · function

```
void UCustomizableObjectNodeTextureVariation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–30

```
23 Объявляет — const FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
24 Если ( PropertyThatChanged )
26   Вызывает ReconstructNode()
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-523383"></a>

## UCustomizableObjectNodeTextureVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.cpp, строка 33 · function

```
void UCustomizableObjectNodeTextureVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 33–64

```
35 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
37 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName3)
39   Если (UEdGraphPin* TexturePin = FindPin(TEXT("Texture")))
41     Записывает в TexturePin->PinFriendlyName значение LOCTEXT("Image_Pin_Category", "Texture")
46 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::TextureVariationsToVariations)
48   Вызывает VariationsPins.SetNum(Variations_DEPRECATED.Num())
49   Вызывает VariationsData.SetNum(Variations_DEPRECATED.Num())
51   Цикл — for (int32 VariationIndex = 0; VariationIndex < Variations_DEPRECATED.Num(); ++VariationIndex)
53     Если (UEdGraphPin* VariationPin = FindPin(FString::Printf(TEXT("Variation %d"), VariationIndex)))
55       Записывает в VariationsPins[VariationIndex] значение VariationPin
56       Записывает в VariationsData[VariationIndex].Tag значение Variations_DEPRECATED[VariationIndex].Tag
58     Иначе
60       Вызывает check(false)
```

<a id="sym-523384"></a>

## UCustomizableObjectNodeTextureVariation::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.cpp, строка 67 · function

```
FText UCustomizableObjectNodeTextureVariation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Texture_Variation", "Texture Variation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("Texture_Variation", "Texture Variation")
```

<a id="sym-523385"></a>

## UCustomizableObjectNodeTextureVariation::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.cpp, строка 73 · function

```
FLinearColor UCustomizableObjectNodeTextureVariation::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Texture)
```

<a id="sym-523386"></a>

## UCustomizableObjectNodeTextureVariation::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.cpp, строка 79 · function

```
FText UCustomizableObjectNodeTextureVariation::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Texture_Variation_Tooltip", "Select a texture depending on what tags are active.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LOCTEXT("Texture_Variation_Tooltip", "Select a texture depending on what tags are active.")
```

<a id="sym-523387"></a>

## UCustomizableObjectNodeTextureVariation::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.h, строка 27 · prototype

```
UE_API void UCustomizableObjectNodeTextureVariation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523382)

Комментарий исходника

```
UObject interface.
```

<a id="sym-523388"></a>

## UCustomizableObjectNodeTextureVariation::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.h, строка 30 · prototype

```
UE_API FText UCustomizableObjectNodeTextureVariation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523384)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-523389"></a>

## UCustomizableObjectNodeTextureVariation::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.h, строка 31 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTextureVariation::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523385)

<a id="sym-523390"></a>

## UCustomizableObjectNodeTextureVariation::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.h, строка 32 · prototype

```
UE_API FText UCustomizableObjectNodeTextureVariation::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523386)

<a id="sym-523391"></a>

## UCustomizableObjectNodeTextureVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.h, строка 35 · prototype

```
UE_API void UCustomizableObjectNodeTextureVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523383)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523392"></a>

## UCustomizableObjectNodeTextureVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTextureVariation.h, строка 38 · prototype

```
UE_API FName UCustomizableObjectNodeTextureVariation::GetCategory() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523381)

Комментарий исходника

```
UCustomizableObjectNodeVariation interface
```

<a id="sym-523393"></a>

## SGraphNodeTransformConstant::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 20 · function

```
void SGraphNodeTransformConstant::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 20–25

```
22 Записывает в NodeTransformConstant значение Cast<UCustomizableObjectNodeTransformConstant>(InGraphNode)
24 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-523394"></a>

## SGraphNodeTransformConstant::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 28 · function

```
void SGraphNodeTransformConstant::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 28–52

```
31 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGraphNodeTransformConstant::OnExpressionPreviewChanged) .IsChecked(IsExpressionPreviewChecked()) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-523395"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 55 · function

```
void SGraphNodeTransformConstant::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 55–147

```
57 Объявляет — constexpr float TransformBoxMinWidth = 250.0f;
59 Операция — MainBox->AddSlot() .AutoHeight() .Padding(10.0f, 0.0f, 10.0f, 10.0f) [ SNew(SHorizontalBox) .Visibility(NodeTransformConstant->bCollapsed ? EVisibility::Collapsed : EVisibility::Visible) + SHorizontalBox::Slot() .MinWidth(TransformBoxMinWidth) [ SNew(SGridPanel) .FillColumn(1, 1) + SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Transform_Location", "Location")) ] + SGridPanel::Slot(1, 0) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Fill) [ SNew(SNumericVectorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .X_Lambda([Node=NodeTransformConstant]() { return Node->Value.GetLocation().X; }) .Y_Lambda([Node=NodeTransformConstant]() { return Node->Value.GetLocation().Y; }) .Z_Lambda([Node=NodeTransformConstant]() { return Node->Value.GetLocation().Z; }) .OnXChanged(this, &SGraphNodeTransformConstant::OnLocationChanged, ETextCommit::Default, EAxis::X) .OnYChanged(this, &SGraphNodeTransformConstant::OnLocationChanged, ETextCommit::Default, EAxis::Y) .OnZChanged(this, &SGraphNodeTransformConstant::OnLocationChanged, ETextCommit::Default, EAxis::Z) .OnXCommitted(this, &SGraphNodeTransformConstant::OnLocationChanged, EAxis::X) .OnYCommitted(this, &SGraphNodeTransformConstant::OnLocationChanged, EAxis::Y) .OnZCommitted(this, &SGraphNodeTransformConstant::OnLocationChanged, EAxis::Z) ] + SGridPanel::Slot(0, 1) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Transform_Rotation", "Rotation")) ] + SGridPanel::Slot(1, 1) .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SNumericRotatorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .Roll_Lambda([Node=NodeTransformConstant]() { return Node->Value.Rotator().Roll; }) .Pitch_Lambda([Node=NodeTransformConstant]() { return Node->Value.Rotator().Pitch; }) .Yaw_Lambda([Node=NodeTransformConstant]() { return Node->Value.Rotator().Yaw; }) .OnRollChanged(this, &SGraphNodeTransformConstant::OnRotationChanged, ETextCommit::Default, EAxis::X) .OnPitchChanged(this, &SGraphNodeTransformConstant::OnRotationChanged, ETextCommit::Default, EAxis::Y) .OnYawChanged(this, &SGraphNodeTransformConstant::OnRotationChanged, ETextCommit::Default, EAxis::Z) .OnRollCommitted(this, &SGraphNodeTransformConstant::OnRotationChanged, EAxis::X) .OnPitchCommitted(this, &SGraphNodeTransformConstant::OnRotationChanged, EAxis::Y) .OnYawCommitted(this, &SGraphNodeTransformConstant::OnRotationChanged, EAxis::Z) ] + SGridPanel::Slot(0, 2) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Transform_Scale", "Scale")) ] + SGridPanel::Slot(1, 2) .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SNumericVectorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .X_Lambda([Node=NodeTransformConstant]() { return Node->Value.GetScale3D().X; }) .Y_Lambda([Node=NodeTransformConstant]() { return Node->Value.GetScale3D().Y; }) .Z_Lambda([Node=NodeTransformConstant]() { return Node->Value.GetScale3D().Z; }) .OnXChanged(this, &SGraphNodeTransformConstant::OnScaleChanged, ETextCommit::Default, EAxis::X) .OnYChanged(this, &SGraphNodeTransformConstant::OnScaleChanged, ETextCommit::Default, EAxis::Y) .OnZChanged(this, &SGraphNodeTransformConstant::OnScaleChanged, ETextCommit::Default, EAxis::Z) .OnXCommitted(this, &SGraphNodeTransformConstant::OnScaleChanged, EAxis::X) .OnYCommitted(this, &SGraphNodeTransformConstant::OnScaleChanged, EAxis::Y) .OnZCommitted(this, &SGraphNodeTransformConstant::OnScaleChanged, EAxis::Z) ] ] ]
```

<a id="sym-523396"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 85 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0102()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [Node=NodeTransformConstant]
85 Возвращает Node->Value.GetLocation().X
```

<a id="sym-523397"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 86 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0202()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [Node=NodeTransformConstant]
86 Возвращает Node->Value.GetLocation().Y
```

<a id="sym-523398"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 87 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0302()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [Node=NodeTransformConstant]
87 Возвращает Node->Value.GetLocation().Z
```

<a id="sym-523399"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 110 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0402()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [Node=NodeTransformConstant]
110 Возвращает Node->Value.Rotator().Roll
```

<a id="sym-523400"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 111 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0502()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [Node=NodeTransformConstant]
111 Возвращает Node->Value.Rotator().Pitch
```

<a id="sym-523401"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 112 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0602()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [Node=NodeTransformConstant]
112 Возвращает Node->Value.Rotator().Yaw
```

<a id="sym-523402"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 135 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0702()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [Node=NodeTransformConstant]
135 Возвращает Node->Value.GetScale3D().X
```

<a id="sym-523403"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 136 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0802()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [Node=NodeTransformConstant]
136 Возвращает Node->Value.GetScale3D().Y
```

<a id="sym-523404"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 137 · function

```
SGraphNodeTransformConstant::CreateBelowPinControls::__anon757fb3ee0902()
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [Node=NodeTransformConstant]
137 Возвращает Node->Value.GetScale3D().Z
```

<a id="sym-523405"></a>

## SGraphNodeTransformConstant::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 150 · function

```
void SGraphNodeTransformConstant::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 150–154

```
152 Записывает в NodeTransformConstant->bCollapsed значение (NewCheckedState != ECheckBoxState::Checked)
153 Вызывает UpdateGraphNode()
```

<a id="sym-523406"></a>

## SGraphNodeTransformConstant::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 157 · function

```
ECheckBoxState SGraphNodeTransformConstant::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию NodeTransformConstant->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 157–160

```
159 Возвращает NodeTransformConstant->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-523407"></a>

## SGraphNodeTransformConstant::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 163 · function

```
const FSlateBrush * SGraphNodeTransformConstant::GetExpressionPreviewArrow() const
```

AST · строки 163–166

```
165 Возвращает FCustomizableObjectEditorStyle::Get().GetBrush(NodeTransformConstant->bCollapsed ? TEXT("Nodes.ArrowDown") : TEXT("Nodes.ArrowUp"))
```

<a id="sym-523408"></a>

## SGraphNodeTransformConstant::OnLocationChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 169 · function

```
void SGraphNodeTransformConstant::OnLocationChanged(double Value,ETextCommit::Type,EAxis::Type Axis)
```

AST · строки 169–179

```
171 Объявляет — FVector Location = NodeTransformConstant->Value.GetLocation();
172 Если (!FMath::IsNearlyEqualByULP(Value, Location.GetComponentForAxis(Axis)))
174   Вызывает Location.SetComponentForAxis(Axis, Value)
175   Вызывает NodeTransformConstant->Value.SetLocation(Location)
177   Операция — (void)NodeTransformConstant->MarkPackageDirty()
```

<a id="sym-523409"></a>

## SGraphNodeTransformConstant::OnRotationChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 182 · function

```
void SGraphNodeTransformConstant::OnRotationChanged(double Value,ETextCommit::Type,EAxis::Type Axis)
```

AST · строки 182–193

```
184 Объявляет — FRotator Rotation = NodeTransformConstant->Value.Rotator();
185 Вызывает Rotation.SetComponentForAxis(Axis, Value)
187 Если (!NodeTransformConstant->Value.Rotator().Equals(Rotation))
189   Вызывает NodeTransformConstant->Value.SetRotation(Rotation.Quaternion())
191   Операция — (void)NodeTransformConstant->MarkPackageDirty()
```

<a id="sym-523410"></a>

## SGraphNodeTransformConstant::OnScaleChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 196 · function

```
void SGraphNodeTransformConstant::OnScaleChanged(double Value,ETextCommit::Type,EAxis::Type Axis)
```

AST · строки 196–206

```
198 Объявляет — FVector Scale = NodeTransformConstant->Value.GetScale3D();
199 Если (!FMath::IsNearlyEqualByULP(Value, Scale.GetComponentForAxis(Axis)))
201   Вызывает Scale.SetComponentForAxis(Axis, Value)
202   Вызывает NodeTransformConstant->Value.SetScale3D(Scale)
204   Операция — (void)NodeTransformConstant->MarkPackageDirty()
```

<a id="sym-523411"></a>

## UCustomizableObjectNodeTransformConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 213 · function

```
FText UCustomizableObjectNodeTransformConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Transform_Constant", "Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает LOCTEXT("Transform_Constant", "Transform")
```

<a id="sym-523412"></a>

## UCustomizableObjectNodeTransformConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 219 · function

```
FLinearColor UCustomizableObjectNodeTransformConstant::GetNodeTitleColor() const
```

Возвращает результат UEdGraphSchema_CustomizableObject::GetPinTypeColor с аргументами UEdGraphSchema_CustomizableObject::PC_Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(UEdGraphSchema_CustomizableObject::PC_Transform)
```

<a id="sym-523413"></a>

## UCustomizableObjectNodeTransformConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 225 · function

```
FText UCustomizableObjectNodeTransformConstant::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Transform_Constant_Tooltip", "Define a constant transform value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает LOCTEXT("Transform_Constant_Tooltip", "Define a constant transform value.")
```

<a id="sym-523414"></a>

## UCustomizableObjectNodeTransformConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 231 · function

```
void UCustomizableObjectNodeTransformConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

Передаёт управление CustomCreatePin с аргументами EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Transform. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает CustomCreatePin(EGPD_Output, UEdGraphSchema_CustomizableObject::PC_Transform)
```

<a id="sym-523415"></a>

## UCustomizableObjectNodeTransformConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 237 · function

```
void UCustomizableObjectNodeTransformConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 237–249

```
239 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
241 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
243   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
245     Записывает в Pin->PinName значение TEXT("Transform")
246     Записывает в Pin->PinFriendlyName значение LOCTEXT("Transform_Pin_Category", "Transform")
```

<a id="sym-523416"></a>

## UCustomizableObjectNodeTransformConstant::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.cpp, строка 252 · function

```
TSharedPtr<SGraphNode> UCustomizableObjectNodeTransformConstant::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeTransformConstant, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает SNew(SGraphNodeTransformConstant, this)
```

<a id="sym-523417"></a>

## SGraphNodeTransformConstant::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 21 · function

```
SGraphNodeTransformConstant::SLATE_BEGIN_ARGS(SGraphNodeTransformConstant)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-523418"></a>

## SGraphNodeTransformConstant::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 22 · prototype

```
SGraphNodeTransformConstant::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523419"></a>

## SGraphNodeTransformConstant::SGraphNodeTransformConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 24 · prototype

```
SGraphNodeTransformConstant::SGraphNodeTransformConstant()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-523420"></a>

## SGraphNodeTransformConstant::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 27 · prototype

```
void SGraphNodeTransformConstant::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523393)

Комментарий исходника

```
Builds the SGraphNodeFloatConstant when needed
```

<a id="sym-523421"></a>

## SGraphNodeTransformConstant::SetDefaultTitleAreaWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 30 · prototype

```
void SGraphNodeTransformConstant::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0524.md#sym-523394)

Комментарий исходника

```
Overriden functions to build the SGraphNode widgets
```

<a id="sym-523422"></a>

## SGraphNodeTransformConstant::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 31 · prototype

```
void SGraphNodeTransformConstant::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0524.md#sym-523395)

<a id="sym-523423"></a>

## SGraphNodeTransformConstant::ShouldAllowCulling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 32 · function

```
bool SGraphNodeTransformConstant::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-523424"></a>

## SGraphNodeTransformConstant::OnExpressionPreviewChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 35 · prototype

```
void SGraphNodeTransformConstant::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0524.md#sym-523405)

Комментарий исходника

```
Callbacks for the widget
```

<a id="sym-523425"></a>

## SGraphNodeTransformConstant::IsExpressionPreviewChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 36 · prototype

```
ECheckBoxState SGraphNodeTransformConstant::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523406)

<a id="sym-523426"></a>

## SGraphNodeTransformConstant::GetExpressionPreviewArrow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 37 · prototype

```
const FSlateBrush * SGraphNodeTransformConstant::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523407)

<a id="sym-523427"></a>

## SGraphNodeTransformConstant::OnLocationChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 42 · prototype

```
void SGraphNodeTransformConstant::OnLocationChanged(double Value,ETextCommit::Type,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0524.md#sym-523408)

Комментарий исходника

```
Callback for when the location part of the transform changes.
```

<a id="sym-523428"></a>

## SGraphNodeTransformConstant::OnRotationChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 45 · prototype

```
void SGraphNodeTransformConstant::OnRotationChanged(double Value,ETextCommit::Type,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0524.md#sym-523409)

Комментарий исходника

```
Callback for when the rotation part of the transform changes.
```

<a id="sym-523429"></a>

## SGraphNodeTransformConstant::OnScaleChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 48 · prototype

```
void SGraphNodeTransformConstant::OnScaleChanged(double Value,ETextCommit::Type,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0524.md#sym-523410)

Комментарий исходника

```
Callback for when the scale part of the transform changes.
```

<a id="sym-523430"></a>

## UCustomizableObjectNodeTransformConstant::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 68 · prototype

```
UE_API FText UCustomizableObjectNodeTransformConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523411)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523431"></a>

## UCustomizableObjectNodeTransformConstant::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 69 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTransformConstant::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523412)

<a id="sym-523432"></a>

## UCustomizableObjectNodeTransformConstant::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 70 · prototype

```
UE_API FText UCustomizableObjectNodeTransformConstant::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523413)

<a id="sym-523433"></a>

## UCustomizableObjectNodeTransformConstant::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 74 · prototype

```
UE_API void UCustomizableObjectNodeTransformConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523414)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523434"></a>

## UCustomizableObjectNodeTransformConstant::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 75 · function

```
bool UCustomizableObjectNodeTransformConstant::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-523435"></a>

## UCustomizableObjectNodeTransformConstant::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 76 · prototype

```
UE_API void UCustomizableObjectNodeTransformConstant::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523415)

<a id="sym-523436"></a>

## UCustomizableObjectNodeTransformConstant::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformConstant.h, строка 79 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNodeTransformConstant::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0524.md#sym-523416)

Комментарий исходника

```
Creates the SGraph Node widget for the Color Editor
```

<a id="sym-523437"></a>

## UCustomizableObjectNodeTransformParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformParameter.cpp, строка 15 · function

```
void UCustomizableObjectNodeTransformParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 15–27

```
17 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
19 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::UpdatedNodesPinName2)
21   Если (UEdGraphPin* Pin = FindPin(TEXT("Value")))
23     Записывает в Pin->PinName значение TEXT("Transform")
24     Записывает в Pin->PinFriendlyName значение LOCTEXT("Transform_Pin_Category", "Transform")
```

<a id="sym-523438"></a>

## UCustomizableObjectNodeTransformParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformParameter.cpp, строка 30 · function

```
FName UCustomizableObjectNodeTransformParameter::GetCategory() const
```

AST · строки 30–33

```
32 Возвращает UEdGraphSchema_CustomizableObject::PC_Transform
```

<a id="sym-523439"></a>

## UCustomizableObjectNodeTransformParameter::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformParameter.h, строка 24 · prototype

```
UE_API void UCustomizableObjectNodeTransformParameter::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523437)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-523440"></a>

## UCustomizableObjectNodeTransformParameter::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTransformParameter.h, строка 27 · prototype

```
UE_API FName UCustomizableObjectNodeTransformParameter::GetCategory() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523438)

Комментарий исходника

```
CustomizableObjectNodeParameter interface
```

<a id="sym-523441"></a>

## UCustomizableObjectNodeTunnelRemapPins::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 12 · function

```
bool UCustomizableObjectNodeTunnelRemapPins::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

AST · строки 12–18

```
14 Объявляет — const UCustomizableObjectNodeTunnelPinData* PinDataOldPin = Cast<UCustomizableObjectNodeTunnelPinData>(Node.GetPinData(OldPin));
15 Объявляет — const UCustomizableObjectNodeTunnelPinData* PinDataNewPin = Cast<UCustomizableObjectNodeTunnelPinData>(Node.GetPinData(NewPin));
17 Возвращает PinDataOldPin->VariableId == PinDataNewPin->VariableId && OldPin.PinType.PinCategory == NewPin.PinType.PinCategory
```

<a id="sym-523442"></a>

## UCustomizableObjectNodeTunnelRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 21 · function

```
void UCustomizableObjectNodeTunnelRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 21–43

```
23 Перебор — for (UEdGraphPin* OldPin : OldPins)
25   Объявляет — bool bFound = false;
27   Перебор — for (UEdGraphPin* NewPin : NewPins)
29     Если (Equal(Node, *OldPin, *NewPin))
31       Записывает в bFound значение true
33       Вызывает PinsToRemap.Add(OldPin, NewPin)
34       Выходит из ближайшего цикла или switch — break;
38   Если (!bFound && OldPin->LinkedTo.Num())
40     Вызывает PinsToOrphan.Add(OldPin)
```

<a id="sym-523443"></a>

## UCustomizableObjectNodeTunnel::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 46 · function

```
UCustomizableObjectNodeTunnelRemapPins * UCustomizableObjectNodeTunnel::CreateRemapPinsDefault() const
```

AST · строки 46–49

```
48 Возвращает NewObject<UCustomizableObjectNodeTunnelRemapPins>()
```

<a id="sym-523444"></a>

## UCustomizableObjectNodeTunnel::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 52 · function

```
FText UCustomizableObjectNodeTunnel::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 52–62

```
54 Если (bIsInputNode)
56   Возвращает LOCTEXT("TunnelInput_Text", "Inputs")
58 Иначе
60   Возвращает LOCTEXT("TunnelOutput_Text", "Outputs")
```

<a id="sym-523445"></a>

## UCustomizableObjectNodeTunnel::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 65 · function

```
FText UCustomizableObjectNodeTunnel::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TunnelTooltipText", "Node Tunnel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает LOCTEXT("TunnelTooltipText", "Node Tunnel")
```

<a id="sym-523446"></a>

## UCustomizableObjectNodeTunnel::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 71 · function

```
FLinearColor UCustomizableObjectNodeTunnel::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.15f, 0.15f, 0.15f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FLinearColor(0.15f, 0.15f, 0.15f)
```

<a id="sym-523447"></a>

## UCustomizableObjectNodeTunnel::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 77 · function

```
bool UCustomizableObjectNodeTunnel::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-523448"></a>

## UCustomizableObjectNodeTunnel::CanDuplicateNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 83 · function

```
bool UCustomizableObjectNodeTunnel::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-523449"></a>

## UCustomizableObjectNodeTunnel::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.cpp, строка 89 · function

```
void UCustomizableObjectNodeTunnel::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 89–104

```
91 Перебор — for (const UCustomizableObjectMacroInputOutput* Variable : ParentMacro->InputOutputs)
93   Объявляет — ECOMacroIOType NodeType = bIsInputNode ? ECOMacroIOType::COMVT_Input : ECOMacroIOType::COMVT_Output;
94   Объявляет — EEdGraphPinDirection PinDirection = bIsInputNode ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input;
96   Если (Variable->Type == NodeType)
98     Объявляет — UCustomizableObjectNodeTunnelPinData* PinData = NewObject<UCustomizableObjectNodeTunnelPinData>(this);
99     Записывает в PinData->VariableId значение Variable->UniqueId
101     Вызывает CustomCreatePin(PinDirection, Variable->PinCategoryType, Variable->Name, FText::FromName(Variable->Name), PinData)
```

<a id="sym-523450"></a>

## UCustomizableObjectNodeTunnelRemapPins::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 36 · prototype

```
bool UCustomizableObjectNodeTunnelRemapPins::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523441)

Комментарий исходника

```
Specific method to decide when two pins are equal
```

<a id="sym-523451"></a>

## UCustomizableObjectNodeTunnelRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 39 · prototype

```
void UCustomizableObjectNodeTunnelRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0524.md#sym-523442)

Комментарий исходника

```
Method to use in the RemapPins step of the node reconstruction process
```

<a id="sym-523452"></a>

## UCustomizableObjectNodeTunnel::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 62 · prototype

```
UE_API FText UCustomizableObjectNodeTunnel::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523444)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-523453"></a>

## UCustomizableObjectNodeTunnel::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 63 · prototype

```
UE_API FText UCustomizableObjectNodeTunnel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523445)

<a id="sym-523454"></a>

## UCustomizableObjectNodeTunnel::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 64 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeTunnel::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523446)

<a id="sym-523455"></a>

## UCustomizableObjectNodeTunnel::CanUserDeleteNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 65 · prototype

```
UE_API bool UCustomizableObjectNodeTunnel::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523447)

<a id="sym-523456"></a>

## UCustomizableObjectNodeTunnel::CanDuplicateNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 66 · prototype

```
UE_API bool UCustomizableObjectNodeTunnel::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523448)

<a id="sym-523457"></a>

## UCustomizableObjectNodeTunnel::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 70 · prototype

```
UE_API void UCustomizableObjectNodeTunnel::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523449)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523458"></a>

## UCustomizableObjectNodeTunnel::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeTunnel.h, строка 71 · prototype

```
UE_API UCustomizableObjectNodeTunnelRemapPins * UCustomizableObjectNodeTunnel::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523443)

<a id="sym-523459"></a>

## UCustomizableObjectNodeVariation::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 18 · function

```
void UCustomizableObjectNodeVariation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18–26

```
20 Если (PropertyChangedEvent.Property)
22   Вызывает ReconstructNode()
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-523460"></a>

## UCustomizableObjectNodeVariation::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 29 · function

```
void UCustomizableObjectNodeVariation::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 29–66

```
31 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
33 Объявляет — const FName Category = GetCategory();
34 Объявляет — const bool bIsInputPinArray = IsInputPinArray();
37 Вызывает CustomCreatePin(EGPD_Output, Category)
40 Вызывает VariationsPins.SetNum(VariationsData.Num())
41 Вызывает VariationTagPins.SetNum(VariationsData.Num())
43 Цикл — for (int32 VariationIndex = VariationsData.Num() - 1; VariationIndex >= 0; --VariationIndex)
45   Объявляет — const FName PinName = FName(FString::Printf( TEXT("Variation %d"), VariationIndex));
46   Объявляет — UEdGraphPin* VariationPin = CustomCreatePin(EGPD_Input, Category, PinName, FText::FromName(PinName));
47   Если (bIsInputPinArray)
49     Записывает в VariationPin->PinType.ContainerType значение EPinContainerType::Array
52   Записывает в VariationsPins[VariationIndex] значение VariationPin
54   Объявляет — const FText VariationTagSuffix = LOCTEXT("TagSuffix", " - Tag");
55   Объявляет — const FName TagPinName = FName(PinName.ToString() + VariationTagSuffix.ToString());
56   Объявляет — UEdGraphPin* VariationTagPin = CustomCreatePin(EGPD_Input, Schema->PC_String, TagPinName, FText::FromName(TagPinName));
58   Записывает в VariationTagPins[VariationIndex] значение VariationTagPin
61 Объявляет — UEdGraphPin* Pin = CustomCreatePin(EGPD_Input, Category, TEXT("Default"), LOCTEXT("Default", "Default"));
62 Если (bIsInputPinArray)
64   Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
```

<a id="sym-523461"></a>

## UCustomizableObjectNodeVariation::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 69 · function

```
bool UCustomizableObjectNodeVariation::CanRenamePin(const UEdGraphPin & Pin) const
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда UEdGraphSchema_CustomizableObject::PC_String.

AST · строки 69–72

```
71 Возвращает Pin.PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_String
```

<a id="sym-523462"></a>

## UCustomizableObjectNodeVariation::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 75 · function

```
FText UCustomizableObjectNodeVariation::GetPinEditableName(const UEdGraphPin & Pin) const
```

AST · строки 75–86

```
77 Цикл — for (int32 VariationIndex = 0; VariationIndex < GetNumVariations(); ++VariationIndex)
79   Если (VariationTagPin(VariationIndex) == &Pin)
81     Возвращает FText::FromString(GetVariationTag(VariationIndex))
85 Возвращает {}
```

<a id="sym-523463"></a>

## UCustomizableObjectNodeVariation::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 89 · function

```
void UCustomizableObjectNodeVariation::SetPinEditableName(const UEdGraphPin & Pin,const FText & InValue)
```

AST · строки 89–103

```
91 Цикл — for (int32 VariationIndex = 0; VariationIndex < GetNumVariations(); ++VariationIndex)
93   Если (VariationTagPin(VariationIndex) == &Pin && VariationsData.IsValidIndex(VariationIndex))
95     Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("UCustomizableObjectNodeVariation_SetVariationTagPinEditableNameTransaction", "Change Variation Tag PinName"));
96     Вызывает Modify()
98     Записывает в VariationsData[VariationIndex].Tag значение InValue.ToString()
99     Вызывает PinEditableNameChangedDelegate.Broadcast(Pin, InValue)
100     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-523464"></a>

## UCustomizableObjectNodeVariation::IsInputPinArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 106 · function

```
bool UCustomizableObjectNodeVariation::IsInputPinArray() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-523465"></a>

## UCustomizableObjectNodeVariation::GetNumVariations

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 112 · function

```
int32 UCustomizableObjectNodeVariation::GetNumVariations() const
```

Возвращает результат VariationsData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает VariationsData.Num()
```

<a id="sym-523466"></a>

## UCustomizableObjectNodeVariation::GetVariation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 118 · function

```
const FCustomizableObjectVariation & UCustomizableObjectNodeVariation::GetVariation(int32 Index) const
```

Возвращает результат индексирования VariationsData значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа VariationsData.

Границы Ctags · строки 118–121

```
120 Возвращает VariationsData[Index]
```

<a id="sym-523467"></a>

## UCustomizableObjectNodeVariation::GetVariationTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 124 · function

```
FString UCustomizableObjectNodeVariation::GetVariationTag(int32 Index,TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext) const
```

AST · строки 124–141

```
126 Если (const UEdGraphPin* TagPin = VariationTagPin(Index))
128   Если (const UEdGraphPin* ConnectedStringPin = FollowInputPin(*TagPin))
130     Если (const UEdGraphPin* SourceStringPin = GraphTraversal::FindIOPinSourceThroughMacroContext(*ConnectedStringPin, MacroContext))
132       Если (const UCustomizableObjectNodeStaticString* StringNode = Cast<UCustomizableObjectNodeStaticString>(SourceStringPin->GetOwningNode()))
134         Возвращает StringNode->Value
140 Возвращает GetVariation(Index).Tag
```

<a id="sym-523468"></a>

## UCustomizableObjectNodeVariation::DefaultPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 144 · function

```
UEdGraphPin * UCustomizableObjectNodeVariation::DefaultPin() const
```

AST · строки 144–147

```
146 Возвращает FindPin(TEXT("Default"))
```

<a id="sym-523469"></a>

## UCustomizableObjectNodeVariation::VariationPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 150 · function

```
UEdGraphPin * UCustomizableObjectNodeVariation::VariationPin(int32 Index) const
```

AST · строки 150–158

```
152 Если (VariationsPins.IsValidIndex(Index))
154   Возвращает VariationsPins[Index].Get()
157 Возвращает nullptr
```

<a id="sym-523470"></a>

## UCustomizableObjectNodeVariation::VariationTagPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 161 · function

```
UEdGraphPin * UCustomizableObjectNodeVariation::VariationTagPin(int32 Index) const
```

AST · строки 161–169

```
163 Если (VariationTagPins.IsValidIndex(Index))
165   Возвращает VariationTagPins[Index].Get()
168 Возвращает nullptr
```

<a id="sym-523471"></a>

## UCustomizableObjectNodeVariation::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 172 · function

```
FText UCustomizableObjectNodeVariation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 172–175

```
174 Возвращает FText::Format(LOCTEXT("Variation_Node_Title", "{0} Variation"), UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetCategory()))
```

<a id="sym-523472"></a>

## UCustomizableObjectNodeVariation::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 178 · function

```
FLinearColor UCustomizableObjectNodeVariation::GetNodeTitleColor() const
```

AST · строки 178–181

```
180 Возвращает UEdGraphSchema_CustomizableObject::GetPinTypeColor(GetCategory())
```

<a id="sym-523473"></a>

## UCustomizableObjectNodeVariation::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 184 · function

```
FText UCustomizableObjectNodeVariation::GetTooltipText() const
```

AST · строки 184–187

```
186 Возвращает FText::Format(LOCTEXT("Variation_Tooltip", "Select a {0} depending on what tags are active."), UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetCategory()))
```

<a id="sym-523474"></a>

## UCustomizableObjectNodeVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 190 · function

```
void UCustomizableObjectNodeVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST с фрагментами · строки 190–258

```
192 Вызывает Super::BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
194 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::EnableMutableMacrosNewVersion)
196   Если (VariationTagPins.IsEmpty())
198     Вызывает VariationTagPins.SetNum(VariationsData.Num())
200     Цикл — for (int32 VariationIndex = VariationsData.Num() - 1; VariationIndex >= 0; --VariationIndex)
202       Объявляет — const FName PinName = FName(FString::Printf(TEXT("Variation %d"), VariationIndex));
203       Объявляет — FText VariationTagSuffix = LOCTEXT("TagSuffix", " - Tag");
204       Объявляет — const FName TagPinName = FName(PinName.ToString() + VariationTagSuffix.ToString());
205       Объявляет — UEdGraphPin* VariationTagPin = CustomCreatePin(EGPD_Input, UEdGraphSchema_CustomizableObject::PC_String, TagPinName, FText::FromName(TagPinName));
206       Записывает в VariationTagPins[VariationIndex] значение VariationTagPin
210 Иначе
210   Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::WrongVariationNodeInputOrderAfterSerializationFix)
212     Объявляет — UCustomizableObjectNodeRemapPinsByName* Remapper = NewObject<UCustomizableObjectNodeRemapPinsByName>();
214     Вызывает FixupReconstructPins(Remapper, [](UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Action) { // Code extracted from AllocateDefaultPins UCustomizableObjectNodeVariation* CastedNode = Cast<UCustomizableObjectNodeVariation>(Node); check(CastedNode) const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>(); const FName Category = CastedNode->GetCategory(); const bool bIsInputPinArray = CastedNode->IsInputPinArray(); { CastedNode->CustomCreatePin(EGPD_Output, Category); } CastedNode->VariationsPins.SetNum(CastedNode->VariationsData.Num()); CastedNode->VariationTagPins.SetNum(CastedNode->VariationsData.Num()); for (int32 VariationIndex = CastedNode->VariationsData.Num() - 1; VariationIndex >= 0; --VariationIndex) { const FName PinName = FName(FString::Printf( TEXT("Variation %d"), VariationIndex)); UEdGraphPin* VariationPin = CastedNode->CustomCreatePin(EGPD_Input, Category, PinName, FText::FromName(PinName)); if (bIsInputPinArray) { VariationPin->PinType.ContainerType = EPinContainerType::Array; } CastedNode->VariationsPins[VariationIndex] = VariationPin; const FText VariationTagSuffix = LOCTEXT("TagSuffix", " - Tag"); const FName TagPinName = FName(PinName.ToString() + VariationTagSuffix.ToString()); UEdGraphPin* VariationTagPin = CastedNode->CustomCreatePin(EGPD_Input, Schema->PC_String, TagPinName, FText::FromName(TagPinName)); CastedNode->VariationTagPins[VariationIndex] = VariationTagPin; } UEdGraphPin* Pin = CastedNode->CustomCreatePin(EGPD_Input, Category, TEXT("Default"), LOCTEXT("Default", "Default")); if (bIsInputPinArray) { Pin->PinType.ContainerType = EPinContainerType::Array; } })
```

<a id="sym-523475"></a>

## UCustomizableObjectNodeVariation::BackwardsCompatibleFixup::__anona5bb96950102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.cpp, строка 215 · function

```
UCustomizableObjectNodeVariation::BackwardsCompatibleFixup::__anona5bb96950102(UCustomizableObjectNode* Node, UCustomizableObjectNodeRemapPins* Action)
```

Лямбда AST с фрагментами · строки 215–256

```
214 Захват лямбды — []
218 Объявляет — UCustomizableObjectNodeVariation* CastedNode = Cast<UCustomizableObjectNodeVariation>(Node);
219 Фрагмент с неоднозначным синтаксисом — check(CastedNode) const
221 Объявляет — UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
223 Объявляет — const FName Category = CastedNode->GetCategory();
224 Объявляет — const bool bIsInputPinArray = CastedNode->IsInputPinArray();
227 Вызывает CastedNode->CustomCreatePin(EGPD_Output, Category)
230 Вызывает CastedNode->VariationsPins.SetNum(CastedNode->VariationsData.Num())
231 Вызывает CastedNode->VariationTagPins.SetNum(CastedNode->VariationsData.Num())
233 Цикл — for (int32 VariationIndex = CastedNode->VariationsData.Num() - 1; VariationIndex >= 0; --VariationIndex)
235   Объявляет — const FName PinName = FName(FString::Printf( TEXT("Variation %d"), VariationIndex));
236   Объявляет — UEdGraphPin* VariationPin = CastedNode->CustomCreatePin(EGPD_Input, Category, PinName, FText::FromName(PinName));
237   Если (bIsInputPinArray)
239     Записывает в VariationPin->PinType.ContainerType значение EPinContainerType::Array
242   Записывает в CastedNode->VariationsPins[VariationIndex] значение VariationPin
244   Объявляет — const FText VariationTagSuffix = LOCTEXT("TagSuffix", " - Tag");
245   Объявляет — const FName TagPinName = FName(PinName.ToString() + VariationTagSuffix.ToString());
246   Объявляет — UEdGraphPin* VariationTagPin = CastedNode->CustomCreatePin(EGPD_Input, Schema->PC_String, TagPinName, FText::FromName(TagPinName));
248   Записывает в CastedNode->VariationTagPins[VariationIndex] значение VariationTagPin
251 Объявляет — UEdGraphPin* Pin = CastedNode->CustomCreatePin(EGPD_Input, Category, TEXT("Default"), LOCTEXT("Default", "Default"));
252 Если (bIsInputPinArray)
254   Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
```

<a id="sym-523476"></a>

## FCustomizableObjectVariation::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 25 · prototype

```
FCustomizableObjectVariation::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-523477"></a>

## UCustomizableObjectNodeVariation::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 39 · prototype

```
UE_API void UCustomizableObjectNodeVariation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523459)

Комментарий исходника

```
UObject interface.
```

<a id="sym-523478"></a>

## UCustomizableObjectNodeVariation::GetNodeTitle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 42 · prototype

```
UE_API FText UCustomizableObjectNodeVariation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523471)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-523479"></a>

## UCustomizableObjectNodeVariation::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 43 · prototype

```
UE_API FLinearColor UCustomizableObjectNodeVariation::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523472)

<a id="sym-523480"></a>

## UCustomizableObjectNodeVariation::GetTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 44 · prototype

```
UE_API FText UCustomizableObjectNodeVariation::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523473)

<a id="sym-523481"></a>

## UCustomizableObjectNodeVariation::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 47 · prototype

```
UE_API void UCustomizableObjectNodeVariation::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0524.md#sym-523474)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-523482"></a>

## UCustomizableObjectNodeVariation::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 48 · prototype

```
UE_API void UCustomizableObjectNodeVariation::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0524.md#sym-523460)

<a id="sym-523483"></a>

## UCustomizableObjectNodeVariation::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 49 · prototype

```
UE_API bool UCustomizableObjectNodeVariation::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523461)

<a id="sym-523484"></a>

## UCustomizableObjectNodeVariation::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 50 · prototype

```
UE_API FText UCustomizableObjectNodeVariation::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523462)

<a id="sym-523485"></a>

## UCustomizableObjectNodeVariation::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 51 · prototype

```
UE_API void UCustomizableObjectNodeVariation::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0524.md#sym-523463)

<a id="sym-523486"></a>

## UCustomizableObjectNodeVariation::GetCategory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 55 · prototype

```
FName UCustomizableObjectNodeVariation::GetCategory() const
```

Явное объявление · строки 55–55

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-523487"></a>

## UCustomizableObjectNodeVariation::IsInputPinArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 58 · prototype

```
UE_API bool UCustomizableObjectNodeVariation::IsInputPinArray() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523464)

Комментарий исходника

```
Return true if all inputs pins should be array.
```

<a id="sym-523488"></a>

## UCustomizableObjectNodeVariation::GetNumVariations

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 61 · prototype

```
UE_API int32 UCustomizableObjectNodeVariation::GetNumVariations() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523465)

Комментарий исходника

```
Return the number of variations (input pins excluding the Default Pin).
```

<a id="sym-523489"></a>

## UCustomizableObjectNodeVariation::GetVariation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 64 · prototype

```
UE_API const FCustomizableObjectVariation & UCustomizableObjectNodeVariation::GetVariation(int32 Index) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523466)

Комментарий исходника

```
Get the variation at the given index.
```

<a id="sym-523490"></a>

## UCustomizableObjectNodeVariation::GetVariationTag

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 67 · prototype

```
UE_API FString UCustomizableObjectNodeVariation::GetVariationTag(int32 Index,TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523467)

Комментарий исходника

```
Get the variation tag at the given index
```

<a id="sym-523491"></a>

## UCustomizableObjectNodeVariation::DefaultPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 70 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeVariation::DefaultPin() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523468)

Комментарий исходника

```
Get the Default Input Pin.
```

<a id="sym-523492"></a>

## UCustomizableObjectNodeVariation::VariationPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 73 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeVariation::VariationPin(int32 Index) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523469)

Комментарий исходника

```
Get the Variation Input Pin.
```

<a id="sym-523493"></a>

## UCustomizableObjectNodeVariation::VariationTagPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/CustomizableObjectNodeVariation.h, строка 76 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNodeVariation::VariationTagPin(int32 Index) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523470)

Комментарий исходника

```
Get the Variation Tag Input Pin
```

<a id="sym-523494"></a>

## FExternalTypeTypeIdentifier::IsPropertyTypeCustomized

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/ExternalTypeCustomization.cpp, строка 13 · function

```
bool FExternalTypeTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 13–16

```
15 Возвращает InPropertyHandle.HasMetaData(TEXT("MutableExternalType"))
```

<a id="sym-523495"></a>

## FExternalTypeCustomization::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/ExternalTypeCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FExternalTypeCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FExternalTypeCustomization())
```

<a id="sym-523496"></a>

## FExternalTypeCustomization::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/ExternalTypeCustomization.cpp, строка 23 · function

```
void FExternalTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 23–39

```
26 Вызывает PropertyHandle->SetInstanceMetaData(UE::StructUtils::Metadata::StructTypeConstName, TEXT(""))
28 Вызывает FInstancedStructDetails::CustomizeHeader(PropertyHandle, HeaderRow, CustomizationUtils)
31 Вызывает HeaderRow.OverrideResetToDefault(FResetToDefaultOverride::Create(TAttribute<bool>(false), false))
34 Операция — HeaderRow.ValueContent() .VAlign(VAlign_Center) [ SNew(SBox) ]
```

<a id="sym-523497"></a>

## FExternalTypeTypeIdentifier::IsPropertyTypeCustomized

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/ExternalTypeCustomization.h, строка 14 · prototype

```
bool FExternalTypeTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523494)

<a id="sym-523498"></a>

## FExternalTypeCustomization::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/ExternalTypeCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FExternalTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0524.md#sym-523495)

<a id="sym-523499"></a>

## FExternalTypeCustomization::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/ExternalTypeCustomization.h, строка 22 · prototype

```
void FExternalTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0524.md#sym-523496)

<a id="sym-523500"></a>

## SCONodeSkeletalMeshSection::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSection.cpp, строка 12 · function

```
void SCONodeSkeletalMeshSection::Construct(const FArguments & InArgs,UCONodeSkeletalMeshSection * InGraphNode)
```

Передаёт управление SCustomizableObjectNode::Construct с аргументами {}, InGraphNode. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает SCustomizableObjectNode::Construct({}, InGraphNode)
```

<a id="sym-523501"></a>

## SCONodeSkeletalMeshSection::CreatePinWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSection.cpp, строка 18 · function

```
TSharedPtr<SGraphPin> SCONodeSkeletalMeshSection::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 18–27

```
20 Если ((Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture || Pin->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture_Passthrough) && Pin->Direction == EGPD_Input)
23   Возвращает SNew(SCONodeSkeletalMeshSectionPinImage, Pin)
26 Возвращает SGraphNode::CreatePinWidget(Pin)
```

<a id="sym-523502"></a>

## SCONodeSkeletalMeshSection::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSection.h, строка 17 · function

```
SCONodeSkeletalMeshSection::SLATE_BEGIN_ARGS(SCONodeSkeletalMeshSection)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-523503"></a>

## SCONodeSkeletalMeshSection::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSection.h, строка 18 · prototype

```
SCONodeSkeletalMeshSection::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523504"></a>

## SCONodeSkeletalMeshSection::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSection.h, строка 20 · prototype

```
void SCONodeSkeletalMeshSection::Construct(const FArguments & InArgs,UCONodeSkeletalMeshSection * InGraphNode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523500)

<a id="sym-523505"></a>

## SCONodeSkeletalMeshSection::CreatePinWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSection.h, строка 23 · prototype

```
TSharedPtr<SGraphPin> SCONodeSkeletalMeshSection::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523501)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-523506"></a>

## SCONodeSkeletalMeshSectionPinImage::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSectionPinImage.cpp, строка 19 · function

```
void SCONodeSkeletalMeshSectionPinImage::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 19–28

```
21 Вызывает SCustomizableObjectNodePin::Construct(SCustomizableObjectNodePin::FArguments(), InGraphPinObj)
24 Объявляет — TSharedPtr<IToolTip> TooltipWidget = SNew(SToolTip) .Text(this, &SCONodeSkeletalMeshSectionPinImage::GetPinTooltipText);
27 Вызывает SetToolTip(TooltipWidget)
```

<a id="sym-523507"></a>

## SCONodeSkeletalMeshSectionPinImage::GetPinTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSectionPinImage.cpp, строка 31 · function

```
FText SCONodeSkeletalMeshSectionPinImage::GetPinTooltipText() const
```

AST · строки 31–46

```
33 Если (GraphPinObj->bOrphanedPin)
35   Возвращает LOCTEXT("PinModeMutableOrpahan", "Pin not disapearing due to being connected or having a property modified.")
38 Если (GraphPinObj->PinType.PinCategory == UEdGraphSchema_CustomizableObject::PC_Texture)
40   Возвращает LOCTEXT("PinModeMutableTooltip", "Texture Parameter goes through Mutable.")
42 Иначе
44   Возвращает LOCTEXT("PinModePassthroughTooltip", "Texture Parameter is ignored by Mutable.")
```

<a id="sym-523508"></a>

## SCONodeSkeletalMeshSectionPinImage::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSectionPinImage.h, строка 18 · function

```
SCONodeSkeletalMeshSectionPinImage::SLATE_BEGIN_ARGS(SCONodeSkeletalMeshSectionPinImage)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-523509"></a>

## SCONodeSkeletalMeshSectionPinImage::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSectionPinImage.h, строка 19 · prototype

```
SCONodeSkeletalMeshSectionPinImage::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523510"></a>

## SCONodeSkeletalMeshSectionPinImage::GetPinTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCONodeSkeletalMeshSectionPinImage.h, строка 25 · prototype

```
FText SCONodeSkeletalMeshSectionPinImage::GetPinTooltipText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523507)

Комментарий исходника

```
Return pin tool tip.
```

<a id="sym-523511"></a>

## SCustomizableObjectNode::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 17 · function

```
void SCustomizableObjectNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 17–22

```
19 Записывает в GraphNode значение InGraphNode
21 Вызывает UpdateGraphNode()
```

<a id="sym-523512"></a>

## SCustomizableObjectNode::CreatePinWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 25 · function

```
TSharedPtr<SGraphPin> SCustomizableObjectNode::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 25–30

```
27 Вызывает check(Pin->GetOwningNode())
29 Возвращает SNew(SCustomizableObjectNodePin, Pin)
```

<a id="sym-523513"></a>

## SCustomizableObjectNode::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 33 · function

```
void SCustomizableObjectNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 33–75

```
35 Вызывает SGraphNode::CreateBelowPinControls(MainBox)
37 Если (const UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(GraphNode))
39   Если (Node->IsExperimental())
41     Операция — MainBox->AddSlot() .Padding(FMargin(0.0, 2.0, 0.0, 0.0)) .AutoHeight() [ SNew(SErrorText) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")) .ErrorText(LOCTEXT("SCONode_Experimental", "EXPERIMENTAL")) ]
51   Если (Node->IsDeprecated())
53     Операция — MainBox->AddSlot() .Padding(FMargin(0.0, 2.0, 0.0, 0.0)) .AutoHeight() [ SNew(SErrorText) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")) .ErrorText(LOCTEXT("SCONode_Deprecated", "DEPRECATED")) ]
63   Если (!Node->IsLoaded())
65     Операция — MainBox->AddSlot() .Padding(FMargin(0.0, 2.0, 0.0, 0.0)) .AutoHeight() [ SNew(SErrorText) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.BackgroundColor")) .ErrorText(LOCTEXT("SCONodeExternal_NotLoaded", "NOT LOADED")) ]
```

<a id="sym-523514"></a>

## SCustomizableObjectNode::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 78 · function

```
FSlateColor SCustomizableObjectNode::GetNodeTitleColor() const
```

AST · строки 78–92

```
80 Объявляет — FLinearColor ReturnTitleColor = GetNodeObj()->GetNodeTitleColor();
82 Если (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || GraphNode->IsNodeUnrelated())
84   Обновляет ReturnTitleColor операцией *= с FLinearColor(0.5f, 0.5f, 0.5f, 0.4f)
86 Иначе
88   Записывает в ReturnTitleColor.A значение FadeCurve.GetLerp()
91 Возвращает ReturnTitleColor
```

<a id="sym-523515"></a>

## SCustomizableObjectNode::CreateInputSideAddButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 95 · function

```
void SCustomizableObjectNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 95–121

```
97 Вызывает SGraphNode::CreateInputSideAddButton(OutputBox)
99 Если (const UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(GraphNode))
101   Если (Node->GetAddPinButtonNodeSide() == EAddPinNodeButtonLocation::INPUT)
103     Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("SequencerNode", "SequencerNodeAddPinButton", "Add pin"), NSLOCTEXT("SequencerNode", "SequencerNodeAddPinButton_ToolTip", "Add new pin"), false);
108     Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
109     Обновляет AddPinPadding.Top операцией += с 6.0f
111     Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-523516"></a>

## SCustomizableObjectNode::CreateOutputSideAddButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 124 · function

```
void SCustomizableObjectNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 124–149

```
126 Вызывает SGraphNode::CreateOutputSideAddButton(OutputBox)
128 Если (const UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(GraphNode))
130   Если (Node->GetAddPinButtonNodeSide() == EAddPinNodeButtonLocation::OUTPUT)
132     Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("SequencerNode", "SequencerNodeAddPinButton", "Add pin"), NSLOCTEXT("SequencerNode", "SequencerNodeAddPinButton_ToolTip", "Add new pin"));
136     Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
137     Обновляет AddPinPadding.Top операцией += с 6.0f
139     Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-523517"></a>

## SCustomizableObjectNode::OnAddPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.cpp, строка 152 · function

```
FReply SCustomizableObjectNode::OnAddPin()
```

AST · строки 152–161

```
154 Если (UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(GraphNode))
156   Вызывает Node->AddPinFromUI()
157   Возвращает FReply::Handled()
160 Возвращает FReply::Unhandled()
```

<a id="sym-523518"></a>

## SCustomizableObjectNode::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 15 · function

```
SCustomizableObjectNode::SLATE_BEGIN_ARGS(SCustomizableObjectNode)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-523519"></a>

## SCustomizableObjectNode::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 16 · prototype

```
SCustomizableObjectNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523520"></a>

## SCustomizableObjectNode::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 18 · prototype

```
void SCustomizableObjectNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523511)

<a id="sym-523521"></a>

## SCustomizableObjectNode::CreatePinWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 21 · prototype

```
TSharedPtr<SGraphPin> SCustomizableObjectNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523512)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-523522"></a>

## SCustomizableObjectNode::CreateBelowPinControls

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 22 · prototype

```
void SCustomizableObjectNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0524.md#sym-523513)

<a id="sym-523523"></a>

## SCustomizableObjectNode::GetNodeTitleColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 23 · prototype

```
FSlateColor SCustomizableObjectNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523514)

<a id="sym-523524"></a>

## SCustomizableObjectNode::CreateInputSideAddButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 26 · prototype

```
void SCustomizableObjectNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0524.md#sym-523515)

<a id="sym-523525"></a>

## SCustomizableObjectNode::CreateOutputSideAddButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 27 · prototype

```
void SCustomizableObjectNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0524.md#sym-523516)

<a id="sym-523526"></a>

## SCustomizableObjectNode::OnAddPin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNode.h, строка 28 · prototype

```
FReply SCustomizableObjectNode::OnAddPin()
```

[Разбор связанной реализации](symbols-0524.md#sym-523517)

<a id="sym-523527"></a>

## SCustomizableObjectNodePin::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 11 · function

```
void SCustomizableObjectNodePin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 11–46

```
13 Объявляет — const SGraphPin::FArguments SGraphPinArguments = SGraphPin::FArguments();
14 Вызывает SGraphPin::Construct(SGraphPinArguments, InGraphPinObj)
18 Если (InGraphPinObj->Direction == EEdGraphPinDirection::EGPD_Output)
20   Записывает в ValueWidget значение GetDefaultValueWidget()
22   Если (ValueWidget != SNullWidget::NullWidget)
24     Объявляет — TSharedPtr<SBox> ValueBox;
25     Операция — LabelAndValue->AddSlot() .Padding(FMargin(SGraphPinArguments._SideToSideMargin, 0.0f, 0, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(ValueBox, SBox) .Padding(0.0f) [ ValueWidget.ToSharedRef() ] ]
36     Если (!DoesWidgetHandleSettingEditingEnabled())
38       Вызывает ValueBox->SetEnabled(TAttribute<bool>(this, &SGraphPin::IsEditingEnabled))
44 Записывает в PassThroughImageConnected значение UE_MUTABLE_GET_BRUSH(TEXT("Graph.ExecPin.Connected"))
45 Записывает в PassThroughImageDisconnected значение UE_MUTABLE_GET_BRUSH(TEXT("Graph.ExecPin.Disconnected"))
```

<a id="sym-523528"></a>

## SCustomizableObjectNodePin::GetDefaultValueWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 49 · function

```
TSharedRef<SWidget> SCustomizableObjectNodePin::GetDefaultValueWidget()
```

AST · строки 49–78

```
51 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
52 Если (GraphPin && !GraphPin->IsPendingKill())
54   Объявляет — UCustomizableObjectNode* Node = CastChecked<UCustomizableObjectNode>(GetPinObj()->GetOwningNode());
55   Если (Node && Node->CanRenamePin(*GraphPin))
57     Выбор ветви — switch (Node->GetEditablePinNameVisibilityPolicy(*GraphPin))
59       Ветка EEditablePinNameBoxVisibilityPolicy::ALWAYS_VISIBLE
61         Возвращает SNew(SEditableTextBox) .Text(this, &SCustomizableObjectNodePin::GetNodeStringValue) .OnTextCommitted(this, &SCustomizableObjectNodePin::OnTextCommited) .Visibility(EVisibility::Visible)
66       Ветка EEditablePinNameBoxVisibilityPolicy::HIDE_IF_LINKED
68         Возвращает SNew(SEditableTextBox) .Text(this, &SCustomizableObjectNodePin::GetNodeStringValue) .OnTextCommitted(this, &SCustomizableObjectNodePin::OnTextCommited) .Visibility(this, &SCustomizableObjectNodePin::GetHideIfLinkedWidgetVisibility)
77 Возвращает SGraphPin::GetDefaultValueWidget()
```

<a id="sym-523529"></a>

## SCustomizableObjectNodePin::GetPinIcon

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 81 · function

```
const FSlateBrush * SCustomizableObjectNodePin::GetPinIcon() const
```

AST · строки 81–93

```
83 Если (UEdGraphSchema_CustomizableObject::IsPassthrough(GraphPinObj->PinType.PinCategory))
85   Возвращает GraphPinObj->LinkedTo.Num() ? PassThroughImageConnected : PassThroughImageDisconnected
89 Иначе
91   Возвращает SGraphPin::GetPinIcon()
```

<a id="sym-523530"></a>

## SCustomizableObjectNodePin::GetPinColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 96 · function

```
FSlateColor SCustomizableObjectNodePin::GetPinColor() const
```

AST · строки 96–125

```
98 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
99 Если (GraphPin && !GraphPin->IsPendingKill())
101   Если (bIsDiffHighlighted)
103     Возвращает FSlateColor(FLinearColor(0.9f, 0.2f, 0.15f))
105   Если (GraphPin->bOrphanedPin)
107     Возвращает FSlateColor(FLinearColor::Red)
110   Объявляет — UCustomizableObjectNode* Node = CastChecked<UCustomizableObjectNode>(GetPinObj()->GetOwningNode());
111   Если (Node)
113     Объявляет — const FLinearColor Color = Node->GetPinColor(*GraphPin);
115     Если (!Node->IsNodeEnabled() || Node->IsDisplayAsDisabledForced() || !IsEditingEnabled() || Node->IsNodeUnrelated())
117       Возвращает Color * FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
120     Возвращает Color * PinColorModifier
124 Возвращает FLinearColor::White
```

<a id="sym-523531"></a>

## SCustomizableObjectNodePin::GetNodeStringValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 128 · function

```
FText SCustomizableObjectNodePin::GetNodeStringValue() const
```

AST · строки 128–141

```
130 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
131 Если (GraphPin && !GraphPin->IsPendingKill())
133   Объявляет — UCustomizableObjectNode* Node = CastChecked<UCustomizableObjectNode>(GetPinObj()->GetOwningNode());
134   Если (Node)
136     Возвращает Node->GetPinEditableName(*GraphPin)
140 Возвращает {}
```

<a id="sym-523532"></a>

## SCustomizableObjectNodePin::OnTextCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 144 · function

```
void SCustomizableObjectNodePin::OnTextCommited(const FText & InValue,ETextCommit::Type InCommitInfo)
```

AST · строки 144–155

```
146 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
147 Если (GraphPin && !GraphPin->IsPendingKill())
149   Объявляет — UCustomizableObjectNode* Node = CastChecked<UCustomizableObjectNode>(GetPinObj()->GetOwningNode());
150   Если (Node)
152     Вызывает Node->SetPinEditableName(*GraphPin, InValue)
```

<a id="sym-523533"></a>

## SCustomizableObjectNodePin::GetHideIfLinkedWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.cpp, строка 158 · function

```
EVisibility SCustomizableObjectNodePin::GetHideIfLinkedWidgetVisibility() const
```

AST · строки 158–161

```
160 Возвращает GraphPinObj->LinkedTo.Num() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-523534"></a>

## SCustomizableObjectNodePin::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 16 · function

```
SCustomizableObjectNodePin::SLATE_BEGIN_ARGS(SCustomizableObjectNodePin)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-523535"></a>

## SCustomizableObjectNodePin::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 17 · prototype

```
SCustomizableObjectNodePin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523536"></a>

## SCustomizableObjectNodePin::GetDefaultValueWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 22 · prototype

```
TSharedRef<SWidget> SCustomizableObjectNodePin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0524.md#sym-523528)

Комментарий исходника

```
SGraphPin interface
```

<a id="sym-523537"></a>

## SCustomizableObjectNodePin::GetPinIcon

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 23 · prototype

```
const FSlateBrush * SCustomizableObjectNodePin::GetPinIcon() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523529)

<a id="sym-523538"></a>

## SCustomizableObjectNodePin::GetPinColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 24 · prototype

```
FSlateColor SCustomizableObjectNodePin::GetPinColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523530)

<a id="sym-523539"></a>

## SCustomizableObjectNodePin::GetNodeStringValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 27 · prototype

```
FText SCustomizableObjectNodePin::GetNodeStringValue() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523531)

<a id="sym-523540"></a>

## SCustomizableObjectNodePin::OnTextCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 29 · prototype

```
void SCustomizableObjectNodePin::OnTextCommited(const FText & InValue,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523532)

<a id="sym-523541"></a>

## SCustomizableObjectNodePin::GetHideIfLinkedWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodePin.h, строка 31 · prototype

```
EVisibility SCustomizableObjectNodePin::GetHideIfLinkedWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523533)

<a id="sym-523542"></a>

## SCustomizableObjectNodeReroute::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroute.cpp, строка 8 · function

```
void SCustomizableObjectNodeReroute::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

Передаёт управление SGraphNodeKnot::Construct с аргументами {}, InGraphNode. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает SGraphNodeKnot::Construct({}, InGraphNode)
```

<a id="sym-523543"></a>

## SCustomizableObjectNodeReroute::CreatePinWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroute.cpp, строка 14 · function

```
TSharedPtr<SGraphPin> SCustomizableObjectNodeReroute::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SCustomizableObjectNodeReroutePin, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает SNew(SCustomizableObjectNodeReroutePin, Pin)
```

<a id="sym-523544"></a>

## SCustomizableObjectNodeReroute::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroute.h, строка 16 · function

```
SCustomizableObjectNodeReroute::SLATE_BEGIN_ARGS(SGraphNodeKnot)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-523545"></a>

## SCustomizableObjectNodeReroute::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroute.h, строка 17 · prototype

```
SCustomizableObjectNodeReroute::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523546"></a>

## SCustomizableObjectNodeReroute::CreatePinWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroute.h, строка 22 · prototype

```
TSharedPtr<SGraphPin> SCustomizableObjectNodeReroute::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523543)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-523547"></a>

## SCustomizableObjectNodeReroutePin::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroutePin.cpp, строка 9 · function

```
void SCustomizableObjectNodeReroutePin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 9–16

```
11 Вызывает SGraphPinKnot::Construct({}, InPin)
14 Записывает в PassThroughImageConnected значение UE_MUTABLE_GET_BRUSH(TEXT("Graph.ExecPin.Connected"))
15 Записывает в PassThroughImageDisconnected значение UE_MUTABLE_GET_BRUSH(TEXT("Graph.ExecPin.Disconnected"))
```

<a id="sym-523548"></a>

## SCustomizableObjectNodeReroutePin::GetPinIcon

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroutePin.cpp, строка 19 · function

```
const FSlateBrush * SCustomizableObjectNodeReroutePin::GetPinIcon() const
```

AST · строки 19–31

```
21 Если (UEdGraphSchema_CustomizableObject::IsPassthrough(GraphPinObj->PinType.PinCategory))
23   Возвращает GraphPinObj->LinkedTo.Num() ? PassThroughImageConnected : PassThroughImageDisconnected
27 Иначе
29   Возвращает SGraphPin::GetPinIcon()
```

<a id="sym-523549"></a>

## SCustomizableObjectNodeReroutePin::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroutePin.h, строка 12 · function

```
SCustomizableObjectNodeReroutePin::SLATE_BEGIN_ARGS(SCustomizableObjectNodeReroutePin)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-523550"></a>

## SCustomizableObjectNodeReroutePin::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroutePin.h, строка 13 · prototype

```
SCustomizableObjectNodeReroutePin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523551"></a>

## SCustomizableObjectNodeReroutePin::GetPinIcon

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Nodes/SCustomizableObjectNodeReroutePin.h, строка 19 · prototype

```
const FSlateBrush * SCustomizableObjectNodeReroutePin::GetPinIcon() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523548)

Комментарий исходника

```
SGraphPin interface
```

<a id="sym-523552"></a>

## UE::Mutable::Private::FPassthroughObjectFactory::Add

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PassthroughObjectFactory.cpp, строка 8 · function

```
PASSTHROUGH_ID UE::Mutable::Private::FPassthroughObjectFactory::Add(UObject & Object,bool bDuplicate)
```

AST · строки 8–33

```
10 Объявляет — TSoftObjectPtr<UObject> SoftObjectPtr(&Object);
12 Объявляет — PASSTHROUGH_ID Id = GetPassthroughId(SoftObjectPtr);
13 Цикл с условием — while (TSoftObjectPtr<UObject>* PassthroughObject = PassthroughObjects.Find(Id))
15   Если (*PassthroughObject == &Object)
17     Возвращает Id
19   Иначе
21     Операция — ++Id
25 Вызывает PassthroughObjects.Add(Id, SoftObjectPtr)
27 Если (bDuplicate)
29   Вызывает DuplicateObjects.Add(Id)
32 Возвращает Id
```

<a id="sym-523553"></a>

## UE::Mutable::Private::FPassthroughObjectFactory::GetAll

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PassthroughObjectFactory.cpp, строка 36 · function

```
TMap<PASSTHROUGH_ID,TSoftObjectPtr<UObject>> & UE::Mutable::Private::FPassthroughObjectFactory::GetAll()
```

Границы Ctags · строки 36–39

```
38 Возвращает PassthroughObjects
```

<a id="sym-523554"></a>

## UE::Mutable::Private::FPassthroughObjectFactory::GetDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PassthroughObjectFactory.cpp, строка 42 · function

```
TArray<PASSTHROUGH_ID> & UE::Mutable::Private::FPassthroughObjectFactory::GetDuplicate()
```

Границы Ctags · строки 42–45

```
44 Возвращает DuplicateObjects
```

<a id="sym-523555"></a>

## UE::Mutable::Private::FPassthroughObjectFactory::Add

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PassthroughObjectFactory.h, строка 12 · prototype

```
PASSTHROUGH_ID UE::Mutable::Private::FPassthroughObjectFactory::Add(UObject & Object,bool bDuplicate)
```

[Разбор связанной реализации](symbols-0524.md#sym-523552)

<a id="sym-523556"></a>

## UE::Mutable::Private::FPassthroughObjectFactory::GetAll

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PassthroughObjectFactory.h, строка 14 · prototype

```
TMap<PASSTHROUGH_ID,TSoftObjectPtr<UObject>> & UE::Mutable::Private::FPassthroughObjectFactory::GetAll()
```

[Разбор связанной реализации](symbols-0524.md#sym-523553)

<a id="sym-523557"></a>

## UE::Mutable::Private::FPassthroughObjectFactory::GetDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PassthroughObjectFactory.h, строка 16 · prototype

```
TArray<PASSTHROUGH_ID> & UE::Mutable::Private::FPassthroughObjectFactory::GetDuplicate()
```

[Разбор связанной реализации](symbols-0524.md#sym-523554)

<a id="sym-523558"></a>

## SPinViewer::GetPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 30 · function

```
FText SPinViewer::GetPinName(const UEdGraphPin & Pin)
```

AST · строки 30–44

```
32 Объявляет — FString PinComposedName;
34 Если (!Pin.PinFriendlyName.IsEmpty())
36   Записывает в PinComposedName значение Pin.PinFriendlyName.ToString()
38 Иначе
40   Записывает в PinComposedName значение Pin.PinName.ToString()
43 Возвращает FText::FromString(PinComposedName)
```

<a id="sym-523559"></a>

## SortPinsByNameAsc

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 48 · function

```
bool SortPinsByNameAsc(const TSharedPtr<FEdGraphPinReference> & PinReferenceA,const TSharedPtr<FEdGraphPinReference> & PinReferenceB)
```

AST · строки 48–54

```
50 Объявляет — const FText PinNameA = SPinViewer::GetPinName(*PinReferenceA->Get());
51 Объявляет — const FText PinNameB = SPinViewer::GetPinName(*PinReferenceB->Get());
53 Возвращает PinNameA.CompareTo(PinNameB, ETextComparisonLevel::Default) < 0
```

<a id="sym-523560"></a>

## SortPinsByNameDesc

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 56 · function

```
bool SortPinsByNameDesc(const TSharedPtr<FEdGraphPinReference> & PinReferenceA,const TSharedPtr<FEdGraphPinReference> & PinReferenceB)
```

AST · строки 56–62

```
58 Объявляет — const FText PinNameA = SPinViewer::GetPinName(*PinReferenceA->Get());
59 Объявляет — const FText PinNameB = SPinViewer::GetPinName(*PinReferenceB->Get());
61 Возвращает PinNameA.CompareTo(PinNameB, ETextComparisonLevel::Default) >= 0
```

<a id="sym-523561"></a>

## Sort

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 66 · function

```
void Sort(const FName & Method,const EColumnSortMode::Type & SortMode,TArray<TSharedPtr<FEdGraphPinReference>> & Pins)
```

AST · строки 66–200

```
68 Если (Method == SPinViewer::COLUMN_NAME || SortMode == EColumnSortMode::None )
70   Если (SortMode == EColumnSortMode::Descending)
72     Вызывает Pins.Sort(&SortPinsByNameDesc)
74   Иначе
76     Вызывает Pins.Sort(&SortPinsByNameAsc)
79 Иначе
79   Если (Method == SPinViewer::COLUMN_TYPE)
81     Если (SortMode == EColumnSortMode::Descending)
83       Вызывает Pins.Sort([](const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB) { if (PinReferenceA->Get()->PinType.PinCategory == PinReferenceB->Get()->PinType.PinCategory) { return SortPinsByNameDesc(PinReferenceA, PinReferenceB); } else if (PinReferenceA->Get()->PinType.PinCategory.FastLess(PinReferenceB->Get()->PinType.PinCategory)) { return false; } else { return true; } })
99     Иначе
101       Вызывает Pins.Sort([](const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB) { if (PinReferenceA->Get()->PinType.PinCategory == PinReferenceB->Get()->PinType.PinCategory) { return SortPinsByNameAsc(PinReferenceA, PinReferenceB); } else if (PinReferenceA->Get()->PinType.PinCategory.FastLess(PinReferenceB->Get()->PinType.PinCategory)) { return true; } else { return false; } })
118   Иначе
118     Если (Method == SPinViewer::COLUMN_SUBTYPE)
120       Если (SortMode == EColumnSortMode::Descending)
122         Вызывает Pins.Sort([](const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB) { if (PinReferenceA->Get()->PinType.PinSubCategory == PinReferenceB->Get()->PinType.PinSubCategory) { return SortPinsByNameDesc(PinReferenceA, PinReferenceB); } else if (PinReferenceA->Get()->PinType.PinSubCategory.FastLess(PinReferenceB->Get()->PinType.PinSubCategory)) { return false; } else { return true; } })
138       Иначе
140         Вызывает Pins.Sort([](const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB) { if (PinReferenceA->Get()->PinType.PinSubCategory == PinReferenceB->Get()->PinType.PinSubCategory) { return SortPinsByNameAsc(PinReferenceA, PinReferenceB); } else if (PinReferenceA->Get()->PinType.PinSubCategory.FastLess(PinReferenceB->Get()->PinType.PinSubCategory)) { return true; } else { return false; } })
157     Иначе
157       Если (Method == SPinViewer::COLUMN_VISIBILITY)
159         Если (SortMode == EColumnSortMode::Descending)
161           Вызывает Pins.Sort([](const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB) { if (PinReferenceA->Get()->bHidden == PinReferenceB->Get()->bHidden) { return SortPinsByNameDesc(PinReferenceA, PinReferenceB); } else if (PinReferenceA->Get()->bHidden < PinReferenceB->Get()->bHidden) { return true; } else { return false; } })
177         Иначе
179           Вызывает Pins.Sort([](const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB) { if (PinReferenceA->Get()->bHidden == PinReferenceB->Get()->bHidden) { return SortPinsByNameAsc(PinReferenceA, PinReferenceB); } else if (PinReferenceA->Get()->bHidden < PinReferenceB->Get()->bHidden) { return false; } else { return true; } })
196       Иначе
198         Вызывает check(false)
```

<a id="sym-523562"></a>

## Sort::__anonaf9de9a50102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 84 · function

```
Sort::__anonaf9de9a50102(const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB)
```

Лямбда AST · строки 84–97

```
83 Захват лямбды — []
85 Если (PinReferenceA->Get()->PinType.PinCategory == PinReferenceB->Get()->PinType.PinCategory)
87   Возвращает SortPinsByNameDesc(PinReferenceA, PinReferenceB)
89 Иначе
89   Если (PinReferenceA->Get()->PinType.PinCategory.FastLess(PinReferenceB->Get()->PinType.PinCategory))
91     Возвращает false
93   Иначе
95     Возвращает true
```

<a id="sym-523563"></a>

## Sort::__anonaf9de9a50202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 102 · function

```
Sort::__anonaf9de9a50202(const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB)
```

Лямбда AST · строки 102–115

```
101 Захват лямбды — []
103 Если (PinReferenceA->Get()->PinType.PinCategory == PinReferenceB->Get()->PinType.PinCategory)
105   Возвращает SortPinsByNameAsc(PinReferenceA, PinReferenceB)
107 Иначе
107   Если (PinReferenceA->Get()->PinType.PinCategory.FastLess(PinReferenceB->Get()->PinType.PinCategory))
109     Возвращает true
111   Иначе
113     Возвращает false
```

<a id="sym-523564"></a>

## Sort::__anonaf9de9a50302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 123 · function

```
Sort::__anonaf9de9a50302(const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB)
```

Лямбда AST · строки 123–136

```
122 Захват лямбды — []
124 Если (PinReferenceA->Get()->PinType.PinSubCategory == PinReferenceB->Get()->PinType.PinSubCategory)
126   Возвращает SortPinsByNameDesc(PinReferenceA, PinReferenceB)
128 Иначе
128   Если (PinReferenceA->Get()->PinType.PinSubCategory.FastLess(PinReferenceB->Get()->PinType.PinSubCategory))
130     Возвращает false
132   Иначе
134     Возвращает true
```

<a id="sym-523565"></a>

## Sort::__anonaf9de9a50402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 141 · function

```
Sort::__anonaf9de9a50402(const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB)
```

Лямбда AST · строки 141–154

```
140 Захват лямбды — []
142 Если (PinReferenceA->Get()->PinType.PinSubCategory == PinReferenceB->Get()->PinType.PinSubCategory)
144   Возвращает SortPinsByNameAsc(PinReferenceA, PinReferenceB)
146 Иначе
146   Если (PinReferenceA->Get()->PinType.PinSubCategory.FastLess(PinReferenceB->Get()->PinType.PinSubCategory))
148     Возвращает true
150   Иначе
152     Возвращает false
```

<a id="sym-523566"></a>

## Sort::__anonaf9de9a50502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 162 · function

```
Sort::__anonaf9de9a50502(const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB)
```

Лямбда AST · строки 162–175

```
161 Захват лямбды — []
163 Если (PinReferenceA->Get()->bHidden == PinReferenceB->Get()->bHidden)
165   Возвращает SortPinsByNameDesc(PinReferenceA, PinReferenceB)
167 Иначе
167   Если (PinReferenceA->Get()->bHidden < PinReferenceB->Get()->bHidden)
169     Возвращает true
171   Иначе
173     Возвращает false
```

<a id="sym-523567"></a>

## Sort::__anonaf9de9a50602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 180 · function

```
Sort::__anonaf9de9a50602(const TSharedPtr<FEdGraphPinReference>& PinReferenceA, const TSharedPtr<FEdGraphPinReference>& PinReferenceB)
```

Лямбда AST · строки 180–193

```
179 Захват лямбды — []
181 Если (PinReferenceA->Get()->bHidden == PinReferenceB->Get()->bHidden)
183   Возвращает SortPinsByNameAsc(PinReferenceA, PinReferenceB)
185 Иначе
185   Если (PinReferenceA->Get()->bHidden < PinReferenceB->Get()->bHidden)
187     Возвращает false
189   Иначе
191     Возвращает true
```

<a id="sym-523568"></a>

## SPinViewer::GeneratePinInfoList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 203 · function

```
void SPinViewer::GeneratePinInfoList()
```

AST · строки 203–215

```
205 Вызывает PinReferences.Reset()
206 Перебор — for (UEdGraphPin* Pin : Node->GetAllPins())
208   Если (CurrentFilter.IsEmpty() || GetPinName(*Pin).ToString().Contains(CurrentFilter))
210     Вызывает PinReferences.Add(MakeShareable(new FEdGraphPinReference(Pin)))
214 Вызывает Sort(CurrentSortColumn, SortMode, PinReferences)
```

<a id="sym-523569"></a>

## SPinViewer::PinsRemapped

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 218 · function

```
void SPinViewer::PinsRemapped(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

AST · строки 218–227

```
220 Перебор — for (const TTuple<UEdGraphPin*, UEdGraphPin*>& Pair : PinsToRemap)
222   Если (const EVisibility* Result = AdditionalWidgetVisibility.Find(Pair.Key->PinId))
224     Вызывает AdditionalWidgetVisibility.Add(Pair.Value->PinId, *Result)
```

<a id="sym-523570"></a>

## SPinViewer::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 230 · function

```
void SPinViewer::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 230–323

```
232 Записывает в Node значение TStrongObjectPtr<UCustomizableObjectNode>{InArgs._Node}
233 Вызывает check(Node) Node->RemapPinsDelegate.AddSP(this, &SPinViewer::PinsRemapped)
236 Вызывает Node->NodeConnectionListChangedDelegate.AddSP(this, &SPinViewer::UpdateWidget)
237 Вызывает Node->PinEditableNameChangedDelegate.AddSP(this, &SPinViewer::OnPinEditableNameChange)
238 Вызывает GeneratePinInfoList()
240 Записывает в Graph значение TStrongObjectPtr(Node->GetGraph())
241 Если (Graph)
244   Вызывает Graph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &SPinViewer::OnGraphChanged))
247 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f,5.0f,0.0f,0.0f) .AutoHeight() [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SPinViewer::OnFilterTextChanged) ] + SVerticalBox::Slot() .Padding(0.0f,5.0f,0.0f,5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("Text","Show All")) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("ShowAllTooltip","Show all pins")) .OnClicked(this, &SPinViewer::OnShowAllPressed) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("HideAllText", "Hide All")) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("ShowLinkedTooltip", "Hide all non connected pins")) .OnClicked(this, &SPinViewer::OnHideAllPressed) ] ] +SVerticalBox::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FEdGraphPinReference>>) .ListItemsSource(&PinReferences) .OnGenerateRow(this, &SPinViewer::GenerateNodePinRow) .SelectionMode(ESelectionMode::None) .IsFocusable(false) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(COLUMN_NAME) .DefaultLabel(LOCTEXT("PinNameLabel", "Name")) .SortMode(this, &SPinViewer::GetColumnSortMode, COLUMN_NAME) .OnSort(this, &SPinViewer::SortListView) .FillWidth(0.5) + SHeaderRow::Column(COLUMN_TYPE) .DefaultLabel(LOCTEXT("TypeLabel", "Type")) .SortMode(this, &SPinViewer::GetColumnSortMode, COLUMN_TYPE) .OnSort(this, &SPinViewer::SortListView) .FillWidth(0.20) // todo: since it is not the norm having a pin with a SubCategory set, maybe hide this column is no pin has a subcategory set. + SHeaderRow::Column(COLUMN_SUBTYPE) .DefaultLabel(LOCTEXT("SubTypeLabel", "Subtype")) .SortMode(this, &SPinViewer::GetColumnSortMode, COLUMN_SUBTYPE) .OnSort(this, &SPinViewer::SortListView) .FillWidth(0.20) + SHeaderRow::Column(COLUMN_VISIBILITY) .DefaultLabel(LOCTEXT("VisibilityLabel", "Visibility")) .SortMode(this, &SPinViewer::GetColumnSortMode, COLUMN_VISIBILITY) .OnSort(this, &SPinViewer::SortListView) .FillWidth(0.10) ) ] ]
322 Вызывает ListView->SetIsRightClickScrollingEnabled(false)
```

<a id="sym-523571"></a>

## SPinViewer::UpdateWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 326 · function

```
void SPinViewer::UpdateWidget()
```

AST · строки 326–330

```
328 Вызывает GeneratePinInfoList()
329 Вызывает ListView->RequestListRefresh()
```

<a id="sym-523572"></a>

## SPinViewer::OnPinEditableNameChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 333 · function

```
void SPinViewer::OnPinEditableNameChange(const UEdGraphPin & EdGraphPin,FText Text)
```

Передаёт управление UpdateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 333–337

```
336 Вызывает UpdateWidget()
```

<a id="sym-523573"></a>

## SPinViewer::OnGraphChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 340 · function

```
void SPinViewer::OnGraphChanged(const FEdGraphEditAction & EdGraphEditAction)
```

AST · строки 340–346

```
342 Если (EdGraphEditAction.Action == GRAPHACTION_EditNode && EdGraphEditAction.Nodes.Contains(Node.Get()))
344   Вызывает UpdateWidget()
```

<a id="sym-523574"></a>

## SPinViewer::GenerateNodePinRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 349 · function

```
TSharedRef<ITableRow> SPinViewer::GenerateNodePinRow(TSharedPtr<FEdGraphPinReference> PinReference,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 349–354

```
351 Возвращает SNew(SPinViewerListRow, OwnerTable) .PinViewer(this) .PinReference(*PinReference)
```

<a id="sym-523575"></a>

## SPinViewer::OnFilterTextChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 357 · function

```
void SPinViewer::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 357–361

```
359 Записывает в CurrentFilter значение SearchText.ToString()
360 Вызывает UpdateWidget()
```

<a id="sym-523576"></a>

## SPinViewer::OnShowAllPressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 364 · function

```
FReply SPinViewer::OnShowAllPressed() const
```

AST · строки 364–368

```
366 Вызывает Node->SetPinHidden(Node->GetAllNonOrphanPins(), false)
367 Возвращает FReply::Handled()
```

<a id="sym-523577"></a>

## SPinViewer::OnHideAllPressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 371 · function

```
FReply SPinViewer::OnHideAllPressed() const
```

AST · строки 371–375

```
373 Вызывает Node->SetPinHidden(Node->GetAllNonOrphanPins(), true)
374 Возвращает FReply::Handled()
```

<a id="sym-523578"></a>

## SPinViewer::SortListView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 378 · function

```
void SPinViewer::SortListView(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 378–383

```
380 Записывает в CurrentSortColumn значение ColumnId
381 Записывает в SortMode значение NewSortMode
382 Вызывает UpdateWidget()
```

<a id="sym-523579"></a>

## SPinViewer::GetColumnSortMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.cpp, строка 386 · function

```
EColumnSortMode::Type SPinViewer::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 386–394

```
388 Если (CurrentSortColumn != ColumnId)
390   Возвращает EColumnSortMode::None
393 Возвращает SortMode
```

<a id="sym-523580"></a>

## SPinViewer::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 30 · function

```
SPinViewer::SLATE_BEGIN_ARGS(SPinViewer)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-523581"></a>

## SPinViewer::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 31 · prototype

```
SPinViewer::SLATE_ARGUMENT(UCustomizableObjectNode *,Node)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523582"></a>

## SPinViewer::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 39 · prototype

```
void SPinViewer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0524.md#sym-523570)

<a id="sym-523583"></a>

## SPinViewer::UpdateWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 42 · prototype

```
void SPinViewer::UpdateWidget()
```

[Разбор связанной реализации](symbols-0524.md#sym-523571)

Комментарий исходника

```
Regenerate the list contents and update the widget.
```

<a id="sym-523584"></a>

## SPinViewer::OnGraphChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 45 · prototype

```
void SPinViewer::OnGraphChanged(const FEdGraphEditAction & EdGraphEditAction)
```

[Разбор связанной реализации](symbols-0524.md#sym-523573)

Комментарий исходника

```
Callback executed each time a graph node does change.
```

<a id="sym-523585"></a>

## SPinViewer::GenerateNodePinRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 48 · prototype

```
TSharedRef<ITableRow> SPinViewer::GenerateNodePinRow(TSharedPtr<FEdGraphPinReference> PinReference,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0524.md#sym-523574)

Комментарий исходника

```
Callback to Generate a Node Material Pin row
```

<a id="sym-523586"></a>

## SPinViewer::OnFilterTextChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 51 · prototype

```
void SPinViewer::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0524.md#sym-523575)

Комментарий исходника

```
SearchBox callback.
```

<a id="sym-523587"></a>

## SPinViewer::OnShowAllPressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 54 · prototype

```
FReply SPinViewer::OnShowAllPressed() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523576)

Комментарий исходника

```
Buttons callbacks.
```

<a id="sym-523588"></a>

## SPinViewer::OnHideAllPressed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 55 · prototype

```
FReply SPinViewer::OnHideAllPressed() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523577)

<a id="sym-523589"></a>

## SPinViewer::SortListView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 59 · prototype

```
void SPinViewer::SortListView(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523578)

Комментарий исходника

```
Sets the sorting method to be applied
```

<a id="sym-523590"></a>

## SPinViewer::GetColumnSortMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 60 · prototype

```
EColumnSortMode::Type SPinViewer::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523579)

<a id="sym-523591"></a>

## SPinViewer::GetPinName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 63 · prototype

```
FText SPinViewer::GetPinName(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0524.md#sym-523558)

Комментарий исходника

```
Get the pin name which is actually displayed.
```

<a id="sym-523592"></a>

## SPinViewer::OnPinEditableNameChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 66 · prototype

```
void SPinViewer::OnPinEditableNameChange(const UEdGraphPin & EdGraphPin,FText Text)
```

[Разбор связанной реализации](symbols-0524.md#sym-523572)

Комментарий исходника

```
Callback method invoked each time a pin of the node we keep a reference of does get the Editable Name changed.
```

<a id="sym-523593"></a>

## SPinViewer::GeneratePinInfoList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 70 · prototype

```
void SPinViewer::GeneratePinInfoList()
```

[Разбор связанной реализации](symbols-0524.md#sym-523568)

Комментарий исходника

```
Regenerate the list contents.
```

<a id="sym-523594"></a>

## SPinViewer::PinsRemapped

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewer.h, строка 72 · prototype

```
void SPinViewer::PinsRemapped(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

[Разбор связанной реализации](symbols-0524.md#sym-523569)

<a id="sym-523595"></a>

## SPinViewerDetailRowIndent::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerDetailRowIndent.cpp, строка 13 · function

```
void SPinViewerDetailRowIndent::Construct(const FArguments & InArgs,TSharedRef<SWidget> DetailsRow)
```

AST · строки 13–22

```
15 Записывает в Row значение DetailsRow
17 Операция — ChildSlot [ SNew(SBox) .WidthOverride(16.0f) ]
```

<a id="sym-523596"></a>

## SPinViewerDetailRowIndent::OnPaint

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerDetailRowIndent.cpp, строка 25 · function

```
int32 SPinViewerDetailRowIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 25–51

```
28 Объявляет — const FSlateBrush* BackgroundBrush = FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle");
29 Объявляет — const FSlateBrush* DropShadowBrush = FAppStyle::Get().GetBrush("DetailsView.ArrayDropShadow");
31 Объявляет — const TSharedPtr<SWidget> RowPtr = Row.Pin();
32 Объявляет — const FSlateColor BackgroundColor = GetRowBackgroundColor(0, RowPtr.IsValid() && RowPtr->IsHovered());
34 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(16, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform()), BackgroundBrush, ESlateDrawEffect::None, BackgroundColor.GetColor(InWidgetStyle) )
43 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(16, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform()), DropShadowBrush )
50 Возвращает LayerId + 1
```

<a id="sym-523597"></a>

## SPinViewerDetailRowIndent::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerDetailRowIndent.h, строка 22 · function

```
SPinViewerDetailRowIndent::SLATE_BEGIN_ARGS(SPinViewerDetailRowIndent)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-523598"></a>

## SPinViewerDetailRowIndent::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerDetailRowIndent.h, строка 23 · prototype

```
SPinViewerDetailRowIndent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523599"></a>

## SPinViewerDetailRowIndent::OnPaint

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerDetailRowIndent.h, строка 28 · prototype

```
int32 SPinViewerDetailRowIndent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523596)

<a id="sym-523600"></a>

## SPinViewerListRow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 25 · function

```
void SPinViewerListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST с фрагментами · строки 25–42

```
27 Записывает в PinViewer значение InArgs._PinViewer
28 Записывает в PinReference значение InArgs._PinReference
30 Если (UCustomizableObjectNode* OwningNode = Cast<UCustomizableObjectNode>(PinReference.Get()->GetOwningNode()))
32   Записывает в PinOwner значение MakeWeakObjectPtr(OwningNode)
34 Иначе
36   Вызывает checkNoEntry()
39 Записывает в PinId значение PinReference.Get()->PinId
41 Вызывает SMutableExpandableTableRow<TSharedPtr<FEdGraphPinReference>>::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-523601"></a>

## SPinViewerListRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 45 · function

```
TSharedRef<SWidget> SPinViewerListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 45–148

```
47 Объявляет — const UEdGraphPin* Pin = PinReference.Get();
49 Если (ColumnName == SPinViewer::COLUMN_NAME)
51   Объявляет — const TSharedRef<STextBlock> PinNameTextBlock = SNew(STextBlock) .Text(SPinViewer::GetPinName(*Pin));
54   Если (Pin->bOrphanedPin)
56     Вызывает PinNameTextBlock->SetColorAndOpacity(FLinearColor::Red)
59   Если (TStrongObjectPtr<UCustomizableObjectNode> PinnedPinOwner = PinOwner.Pin())
61     Если (PinnedPinOwner->CanRenamePin(*Pin))
63       Возвращает SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(4).VAlign(VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(VAlign_Center) [ PinNameTextBlock ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0) .AutoWidth() [ SNew(SEditableTextBox) .OnTextCommitted(this, &SPinViewerListRow::OnEditableNameCommited) .Text(this, &SPinViewerListRow::GetEditableName) ] ]
89     Иначе
91       Возвращает SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(4).VAlign(VAlign_Center) [ PinNameTextBlock ]
100 Иначе
100   Если (ColumnName == SPinViewer::COLUMN_TYPE)
102     Если (TStrongObjectPtr<UCustomizableObjectNode> PinnedPinOwner = PinOwner.Pin())
104       Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SMutablePinTypeSelector) .PinReference(PinReference) ]
117   Иначе
117     Если (ColumnName == SPinViewer::COLUMN_SUBTYPE)
119       Если (TStrongObjectPtr<UCustomizableObjectNode> PinnedPinOwner = PinOwner.Pin())
121         Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SMutablePinSubTypeSelector) .PinReference(PinReference) ]
134     Иначе
134       Если (ColumnName == SPinViewer::COLUMN_VISIBILITY)
136         Возвращает SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(4).VAlign(VAlign_Center).HAlign(HAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SPinViewerListRow::OnPinVisibilityCheckStateChanged) .IsChecked(this, &SPinViewerListRow::IsVisibilityChecked) .IsEnabled(PinViewer->Node->CanPinBeHidden(*Pin)) ]
147 Возвращает SNullWidget::NullWidget
```

<a id="sym-523602"></a>

## SPinViewerListRow::GenerateAdditionalWidgetForRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 151 · function

```
TSharedPtr<SWidget> SPinViewerListRow::GenerateAdditionalWidgetForRow()
```

AST · строки 151–154

```
153 Возвращает PinViewer->Node->CustomizePinDetails(*PinReference.Get())
```

<a id="sym-523603"></a>

## SPinViewerListRow::GetAdditionalWidgetDefaultVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 157 · function

```
EVisibility SPinViewerListRow::GetAdditionalWidgetDefaultVisibility() const
```

AST · строки 157–167

```
159 Если (const EVisibility* Result = PinViewer->AdditionalWidgetVisibility.Find(PinId))
161   Возвращает *Result
163 Иначе
165   Возвращает EVisibility::Collapsed
```

<a id="sym-523604"></a>

## SPinViewerListRow::SetAdditionalWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 170 · function

```
void SPinViewerListRow::SetAdditionalWidgetVisibility(const EVisibility InVisibility)
```

AST · строки 170–175

```
172 Вызывает SMutableExpandableTableRow<TSharedPtr<FEdGraphPinReference, ESPMode::ThreadSafe>>::SetAdditionalWidgetVisibility(InVisibility)
174 Вызывает PinViewer->AdditionalWidgetVisibility.Add(PinId, InVisibility)
```

<a id="sym-523605"></a>

## SPinViewerListRow::OnPinVisibilityCheckStateChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 178 · function

```
void SPinViewerListRow::OnPinVisibilityCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 178–181

```
180 Вызывает PinViewer->Node->SetPinHidden(*PinReference.Get(), NewRadioState == ECheckBoxState::Unchecked)
```

<a id="sym-523606"></a>

## SPinViewerListRow::IsVisibilityChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 184 · function

```
ECheckBoxState SPinViewerListRow::IsVisibilityChecked() const
```

AST · строки 184–187

```
186 Возвращает PinReference.Get()->bHidden ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-523607"></a>

## SPinViewerListRow::OnEditableNameCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 190 · function

```
void SPinViewerListRow::OnEditableNameCommited(const FText & NewPinEditableName,ETextCommit::Type Arg) const
```

AST · строки 190–199

```
192 Если (TStrongObjectPtr<UCustomizableObjectNode> PinnedOwner = PinOwner.Pin())
194   Если (const UEdGraphPin* Pin = PinReference.Get())
196     Вызывает PinnedOwner->SetPinEditableName(*Pin, NewPinEditableName)
```

<a id="sym-523608"></a>

## SPinViewerListRow::GetEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 202 · function

```
FText SPinViewerListRow::GetEditableName() const
```

AST · строки 202–213

```
204 Если (TStrongObjectPtr<UCustomizableObjectNode> PinnedOwner = PinOwner.Pin())
206   Если (const UEdGraphPin* Pin = PinReference.Get())
208     Возвращает PinnedOwner->GetPinEditableName(*Pin)
212 Возвращает {}
```

<a id="sym-523609"></a>

## SPinViewerListRow::GetInitiallySelectedPinType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 216 · function

```
FName SPinViewerListRow::GetInitiallySelectedPinType() const
```

AST · строки 216–226

```
218 Если (UEdGraphPin* PinPointer = PinReference.Get())
220   Возвращает PinPointer->PinType.PinCategory
222 Иначе
224   Возвращает NAME_Name
```

<a id="sym-523610"></a>

## SPinViewerListRow::GetInitiallySelectedPinSubType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.cpp, строка 229 · function

```
FName SPinViewerListRow::GetInitiallySelectedPinSubType() const
```

AST · строки 229–239

```
231 Если (UEdGraphPin* PinPointer = PinReference.Get())
233   Возвращает PinPointer->PinType.PinSubCategory
235 Иначе
237   Возвращает NAME_Name
```

<a id="sym-523611"></a>

## SPinViewerListRow::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 19 · function

```
SPinViewerListRow::SLATE_BEGIN_ARGS(SPinViewerListRow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-523612"></a>

## SPinViewerListRow::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 20 · prototype

```
SPinViewerListRow::SLATE_ARGUMENT(SPinViewer *,PinViewer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523613"></a>

## SPinViewerListRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 27 · prototype

```
TSharedRef<SWidget> SPinViewerListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0524.md#sym-523601)

Комментарий исходника

```
SPinViewerMultiColumnTableRow interface
```

<a id="sym-523614"></a>

## SPinViewerListRow::GenerateAdditionalWidgetForRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 28 · prototype

```
TSharedPtr<SWidget> SPinViewerListRow::GenerateAdditionalWidgetForRow()
```

[Разбор связанной реализации](symbols-0524.md#sym-523602)

<a id="sym-523615"></a>

## SPinViewerListRow::GetAdditionalWidgetDefaultVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 29 · prototype

```
EVisibility SPinViewerListRow::GetAdditionalWidgetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523603)

<a id="sym-523616"></a>

## SPinViewerListRow::SetAdditionalWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 30 · prototype

```
void SPinViewerListRow::SetAdditionalWidgetVisibility(EVisibility Visibility)
```

[Разбор связанной реализации](symbols-0524.md#sym-523604)

<a id="sym-523617"></a>

## SPinViewerListRow::OnPinVisibilityCheckStateChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 34 · prototype

```
void SPinViewerListRow::OnPinVisibilityCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0524.md#sym-523605)

Комментарий исходника

```
CheckBox callback.
```

<a id="sym-523618"></a>

## SPinViewerListRow::IsVisibilityChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 37 · prototype

```
ECheckBoxState SPinViewerListRow::IsVisibilityChecked() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523606)

Комментарий исходника

```
Returns the state of the check box in function of the visibility of the pin
```

<a id="sym-523619"></a>

## SPinViewerListRow::OnEditableNameCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 39 · prototype

```
void SPinViewerListRow::OnEditableNameCommited(const FText & NewPinEditableName,ETextCommit::Type Arg) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523607)

<a id="sym-523620"></a>

## SPinViewerListRow::GetEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 40 · prototype

```
FText SPinViewerListRow::GetEditableName() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523608)

<a id="sym-523621"></a>

## SPinViewerListRow::GetInitiallySelectedPinType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 45 · prototype

```
FName SPinViewerListRow::GetInitiallySelectedPinType() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523609)

<a id="sym-523622"></a>

## SPinViewerListRow::GetInitiallySelectedPinSubType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerListRow.h, строка 46 · prototype

```
FName SPinViewerListRow::GetInitiallySelectedPinSubType() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523610)

<a id="sym-523623"></a>

## SPinViewerPinDetails::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.cpp, строка 15 · function

```
void SPinViewerPinDetails::Construct(const FArguments & InArgs)
```

AST · строки 15–34

```
17 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SPinViewerPinDetails::GetBackgroundColor) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SPinViewerDetailRowIndent, SharedThis(this)) ] +SHorizontalBox::Slot() [ SAssignNew(VerticalBox, SVerticalBox) ] ])
```

<a id="sym-523624"></a>

## SPinViewerPinDetails::AddRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.cpp, строка 37 · function

```
TSharedPtr<SWidget> SPinViewerPinDetails::AddRow(const FText & Text,TSharedRef<SWidget> Widget,const FText * Tooltip)
```

AST · строки 37–91

```
39 Объявляет — TSharedPtr<SWidget> Root;
40 Объявляет — TSharedPtr<STextBlock> TextBlock;
42 Операция — VerticalBox->AddSlot() .AutoHeight() [ SAssignNew(Root, SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SPinViewerPinDetails::GetBackgroundColor) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) +SSplitter::Slot() .Resizable(false) .SizeRule(SSplitter::ESizeRule::FractionOfParent) [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("NoBorder")) .VAlign(VAlign_Center) .Padding(FMargin(16, 0, 0, 0)) [ SAssignNew(TextBlock, STextBlock) .Text(Text) ] ] +SSplitter::Slot() [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("NoBorder")) .Padding(FMargin(4, 2, 0, 2)) [ Widget ] ] ] ] ]
85 Если (Tooltip)
87   Вызывает TextBlock->SetToolTipText(*Tooltip)
90 Возвращает Root
```

<a id="sym-523625"></a>

## SPinViewerPinDetails::GetBackgroundColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.cpp, строка 94 · function

```
FSlateColor SPinViewerPinDetails::GetBackgroundColor() const
```

AST · строки 94–97

```
96 Возвращает GetRowBackgroundColor(0, this->IsHovered())
```

<a id="sym-523626"></a>

## SPinViewerPinDetails::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.h, строка 17 · function

```
SPinViewerPinDetails::SLATE_BEGIN_ARGS(SPinViewerPinDetails)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-523627"></a>

## SPinViewerPinDetails::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.h, строка 18 · prototype

```
SPinViewerPinDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523628"></a>

## SPinViewerPinDetails::AddRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.h, строка 29 · prototype

```
TSharedPtr<SWidget> SPinViewerPinDetails::AddRow(const FText & Text,TSharedRef<SWidget> Widget,const FText * Tooltip=nullptr)
```

[Разбор связанной реализации](symbols-0524.md#sym-523624)

Комментарий исходника

```
Adds a new property row.

@param Text Property title.
@param Widget Property widget.
@param Tooltip Optional property tooltip.
@return Row widget.
```

<a id="sym-523629"></a>

## SPinViewerPinDetails::GetBackgroundColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/PinViewer/SPinViewerPinDetails.h, строка 36 · prototype

```
FSlateColor SPinViewerPinDetails::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523625)

Комментарий исходника

```
Returns custom details background color.
```

<a id="sym-523630"></a>

## UCustomizableObjectNodeRemapPinsByName::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByName.cpp, строка 11 · function

```
bool UCustomizableObjectNodeRemapPinsByName::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

AST · строки 11–16

```
13 Возвращает Helper_GetPinName(&OldPin) == Helper_GetPinName(&NewPin) && OldPin.PinType == NewPin.PinType && OldPin.Direction == NewPin.Direction
```

<a id="sym-523631"></a>

## UCustomizableObjectNodeRemapPinsByName::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByName.cpp, строка 19 · function

```
void UCustomizableObjectNodeRemapPinsByName::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 19–41

```
21 Перебор — for (UEdGraphPin* OldPin : OldPins)
23   Объявляет — bool bFound = false;
25   Перебор — for (UEdGraphPin* NewPin : NewPins)
27     Если (Equal(Node, *OldPin, *NewPin))
29       Записывает в bFound значение true
31       Вызывает PinsToRemap.Add(OldPin, NewPin)
32       Выходит из ближайшего цикла или switch — break;
36   Если (!bFound && OldPin->LinkedTo.Num())
38     Вызывает PinsToOrphan.Add(OldPin)
```

<a id="sym-523632"></a>

## UCustomizableObjectNodeRemapPinsByName::Equal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByName.h, строка 26 · prototype

```
bool UCustomizableObjectNodeRemapPinsByName::Equal(const UCustomizableObjectNode & Node,const UEdGraphPin & OldPin,const UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523630)

<a id="sym-523633"></a>

## UCustomizableObjectNodeRemapPinsByName::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByName.h, строка 28 · prototype

```
void UCustomizableObjectNodeRemapPinsByName::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0524.md#sym-523631)

<a id="sym-523634"></a>

## UCustomizableObjectNodeRemapPinsByNameDefaultPin::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByNameDefaultPin.cpp, строка 10 · function

```
void UCustomizableObjectNodeRemapPinsByNameDefaultPin::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 10–46

```
12 Если (DefaultPin)
14   Вызывает check(DefaultPin->Direction == EGPD_Output)
18   Перебор — for (UEdGraphPin* Pin : OldPins)
20     Если (Pin->LinkedTo.Num() && Pin != DefaultPin)
22       Вызывает PinsToOrphan.Add(Pin)
27   Объявляет — UEdGraphPin* FirstMeshPin = nullptr;
28   Перебор — for (UEdGraphPin* Pin : NewPins)
30     Если (Pin->Direction == EGPD_Output && Pin->PinType == DefaultPin->PinType)
32       Записывает в FirstMeshPin значение Pin
33       Выходит из ближайшего цикла или switch — break;
37   Если (FirstMeshPin)
39     Вызывает PinsToRemap.Add(DefaultPin, FirstMeshPin)
42 Иначе
44   Вызывает Super::RemapPins(Node, OldPins, NewPins, PinsToRemap, PinsToOrphan)
```

<a id="sym-523635"></a>

## UCustomizableObjectNodeRemapPinsByNameDefaultPin::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByNameDefaultPin.h, строка 24 · prototype

```
void UCustomizableObjectNodeRemapPinsByNameDefaultPin::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0524.md#sym-523634)

<a id="sym-523636"></a>

## RemapPinsInternal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByPosition.cpp, строка 11 · function

```
void RemapPinsInternal(const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan,EEdGraphPinDirection Direction)
```

AST · строки 11–47

```
13 Объявляет — uint64 NewPinsIndex = 0;
14 Объявляет — uint64 OldPinsIndex = 0;
15 Цикл с условием — while (NewPinsIndex < NewPins.Num() && OldPinsIndex < OldPins.Num())
17   Объявляет — UEdGraphPin* const NewPin = NewPins[NewPinsIndex];
18   Объявляет — UEdGraphPin* const OldPin = OldPins[OldPinsIndex];
20   Если (NewPin->Direction == Direction)
22     Если (OldPin->Direction == Direction)
24       Вызывает PinsToRemap.Add(OldPin, NewPin)
25       Операция — ++NewPinsIndex
28     Операция — ++OldPinsIndex
30   Иначе
32     Операция — ++NewPinsIndex
37 Цикл с условием — while (OldPinsIndex < OldPins.Num())
39   Объявляет — UEdGraphPin* const OldPin = OldPins[OldPinsIndex];
40   Если (OldPin->Direction == Direction && OldPin->LinkedTo.Num())
42     Вызывает PinsToOrphan.Add(OldPins[OldPinsIndex])
45   Операция — ++OldPinsIndex
```

<a id="sym-523637"></a>

## UCustomizableObjectNodeRemapPinsByPosition::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByPosition.cpp, строка 50 · function

```
void UCustomizableObjectNodeRemapPinsByPosition::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

AST · строки 50–54

```
52 Вызывает RemapPinsInternal(OldPins, NewPins, PinsToRemap, PinsToOrphan, EGPD_Input)
53 Вызывает RemapPinsInternal(OldPins, NewPins, PinsToRemap, PinsToOrphan, EGPD_Output)
```

<a id="sym-523638"></a>

## UCustomizableObjectNodeRemapPinsByPosition::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/RemapPins/CustomizableObjectNodeRemapPinsByPosition.h, строка 26 · prototype

```
void UCustomizableObjectNodeRemapPinsByPosition::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

[Разбор связанной реализации](symbols-0524.md#sym-523637)

<a id="sym-523639"></a>

## SLevelSelectWindow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 24 · function

```
void SLevelSelectWindow::Construct(const FArguments & InArgs)
```

AST · строки 24–90

```
26 Записывает в ProfileAddedSuccessfully значение false
28 Записывает в CustomizableObjectEditor значение InArgs._CustomizableObjectEditor.Get()
29 Записывает в DefaultSettings значение InArgs._DefaultSettings.Get()
31 Объявляет — FAssetPickerConfig AssetPickerConfig;
32 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("World")))
33 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &SLevelSelectWindow::OnLevelAssetSelected)
34 Записывает в AssetPickerConfig.ThumbnailScale значение 0.4f
35 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
37 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SNewProfileWindow_Title_1", "Select a level asset with UObjects corresponding the the filled names")) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SLevelSelectWindow::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SLevelSelectWindow::OnButtonClick, EAppReturnType::Cancel) ] ] ] )
```

<a id="sym-523640"></a>

## SLevelSelectWindow::OnButtonClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 93 · function

```
FReply SLevelSelectWindow::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 93–130

```
95 Записывает в UserResponse значение ButtonID
97 Объявляет — bool Result = true;
99 Если (UserResponse == EAppReturnType::Ok)
101   Если (LevelAssetData.AssetClassPath != FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("World")))
103     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("PostProcessNameValueMissing", "Please select a Level asset"))
104     Возвращает FReply::Handled()
107   Записывает в LevelAssetPath значение LevelAssetData.GetObjectPathString()
109   Записывает в Result значение LevelProfileManage::LoadProfileUObjectNames(LevelAssetPath, ArrayDirectionalLightName, ArrayPostProcessName, ArraySkyLightName)
111   Если (Result)
113     Объявляет — TSharedRef<SUObjectSelecWindow> UObjectSelectDialog = SNew(SUObjectSelecWindow) .LevelAssetPath(LevelAssetPath) .LevelSelectWindow(this) .CustomizableObjectEditor(CustomizableObjectEditor) .DefaultSettings(DefaultSettings);
120     Вызывает UObjectSelectDialog->ShowModal()
124 Если ((UserResponse == EAppReturnType::Cancel) || ProfileAddedSuccessfully)
126   Вызывает RequestDestroyWindow()
129 Возвращает FReply::Handled()
```

<a id="sym-523641"></a>

## SLevelSelectWindow::OnLevelAssetSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 133 · function

```
void SLevelSelectWindow::OnLevelAssetSelected(const FAssetData & AssetData)
```

Выполняет присваивание LevelAssetData из AssetData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в LevelAssetData значение AssetData
```

<a id="sym-523642"></a>

## SLevelSelectWindow::ShowModal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 139 · function

```
EAppReturnType::Type SLevelSelectWindow::ShowModal()
```

AST · строки 139–143

```
141 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
142 Возвращает UserResponse
```

<a id="sym-523643"></a>

## SLevelSelectWindow::SetProfileAddedSuccessfully

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 146 · function

```
void SLevelSelectWindow::SetProfileAddedSuccessfully(bool Value)
```

Выполняет присваивание ProfileAddedSuccessfully из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в ProfileAddedSuccessfully значение Value
```

<a id="sym-523644"></a>

## SUObjectSelecWindow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 152 · function

```
void SUObjectSelecWindow::Construct(const FArguments & InArgs)
```

AST · строки 152–344

```
154 Записывает в UserResponse значение EAppReturnType::Cancel
155 Записывает в LevelAssetPath значение InArgs._LevelAssetPath.Get()
156 Записывает в LevelSelectWindow значение InArgs._LevelSelectWindow.Get()
157 Записывает в CustomizableObjectEditor значение InArgs._CustomizableObjectEditor.Get()
158 Записывает в DefaultSettings значение InArgs._DefaultSettings.Get()
160 Объявляет — TArray<FString> ArrayDirectionalLight;
161 Объявляет — TArray<FString> ArrayPostProcess;
162 Объявляет — TArray<FString> ArraySkyLight;
164 Объявляет — int DirectionalLightProfileValueIndex = -1;
165 Объявляет — int PostProcessVolumeProfileValueIndex = -1;
166 Объявляет — int SkyLightProfileValueIndex = -1;
168 Объявляет — TSharedPtr<FString> InitiallySelectedDirectionalLightItem = nullptr;
169 Объявляет — TSharedPtr<FString> InitiallySelectedPostProcessItem = nullptr;
170 Объявляет — TSharedPtr<FString> InitiallySelectedSkyLightItem = nullptr;
172 Вызывает LevelProfileManage::LoadProfileUObjectNames(LevelAssetPath, ArrayDirectionalLight, ArrayPostProcess, ArraySkyLight)
177 Цикл — for (int32 i = 0; i < ArrayDirectionalLight.Num(); ++i)
179   Вызывает ArrayDirectionalLightName.Add(MakeShareable(new FString(ArrayDirectionalLight[i])))
182 Цикл — for (int32 i = 0; i < ArrayPostProcess.Num(); ++i)
184   Вызывает ArrayPostProcessName.Add(MakeShareable(new FString(ArrayPostProcess[i])))
187 Цикл — for (int32 i = 0; i < ArraySkyLight.Num(); ++i)
189   Вызывает ArraySkyLightName.Add(MakeShareable(new FString(ArraySkyLight[i])))
192 Если (ArrayDirectionalLightName.Num() > 0)
194   Записывает в InitiallySelectedDirectionalLightItem значение ArrayDirectionalLightName[0]
197 Если (ArrayPostProcessName.Num() > 0)
199   Записывает в InitiallySelectedPostProcessItem значение ArrayPostProcessName[0]
202 Если (ArraySkyLightName.Num() > 0)
204   Записывает в InitiallySelectedSkyLightItem значение ArraySkyLightName[0]
207 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SNewProfileWindow_Title_2", "Select a level asset with UObjects corresponding the the filled names")) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("ProfileName", "Profile Name")) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(ProfileName, SEditableTextBox) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .MinDesiredWidth(30.f) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("DirectionalLightName", "Directional Light Scene Element Name")) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(DirectionalLight, STextComboBox) .OptionsSource(&ArrayDirectionalLightName) .InitiallySelectedItem(InitiallySelectedDirectionalLightItem) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("PostProcessName", "Post Process Scene Element Name")) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(PostProcess, STextComboBox) .OptionsSource(&ArrayPostProcessName) .InitiallySelectedItem(InitiallySelectedPostProcessItem) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("SkyLightName", "Sky Light Scene Element Name")) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(SkyLight, STextComboBox) .OptionsSource(&ArraySkyLightName) .InitiallySelectedItem(InitiallySelectedSkyLightItem) ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SUObjectSelecWindow::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SUObjectSelecWindow::OnButtonClick, EAppReturnType::Cancel) ] ] ] )
```

<a id="sym-523645"></a>

## SUObjectSelecWindow::ShowModal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 347 · function

```
EAppReturnType::Type SUObjectSelecWindow::ShowModal()
```

AST · строки 347–351

```
349 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
350 Возвращает UserResponse
```

<a id="sym-523646"></a>

## SUObjectSelecWindow::OnButtonClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 354 · function

```
FReply SUObjectSelecWindow::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 354–404

```
356 Записывает в UserResponse значение ButtonID
358 Объявляет — bool Result = true;
360 Если (UserResponse == EAppReturnType::Ok)
363   Объявляет — FString ProfileNameValue = ProfileName->GetText().ToString();
364   Объявляет — FString DirectionalLightValue = *DirectionalLight->GetSelectedItem().Get();
365   Объявляет — FString PostProcessVolumeValue = *PostProcess->GetSelectedItem().Get();
366   Объявляет — FString SkyLightNameValue = *SkyLight->GetSelectedItem().Get();
368   Если (ProfileNameValue.IsEmpty())
370     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ProfileNameEmpty", "Profile name is blank, please enter a profile name"))
371     Записывает в Result значение false
373   Иначе
373     Если (LevelProfileManage::ProfileNameExist(DefaultSettings->Profiles, ProfileNameValue))
375       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ProfileNameAlreadyExists", "Profile name already exists, please enter a new profile name"))
376       Записывает в Result значение false
378     Иначе
380       Объявляет — FPreviewSceneProfile PreviewSceneProfile;
382       Записывает в Result значение LevelProfileManage::FillPreviewSceneProfile(ProfileNameValue, LevelAssetPath, DirectionalLightValue, PostProcessVolumeValue, SkyLightNameValue, PreviewSceneProfile)
389       Вызывает CustomizableObjectEditor.Pin()->GetAdvancedPreviewSettings()->AddProfileToEditor(PreviewSceneProfile)
391       Если (LevelSelectWindow != nullptr)
393         Вызывает LevelSelectWindow->SetProfileAddedSuccessfully(true)
398 Если (Result)
400   Вызывает RequestDestroyWindow()
403 Возвращает FReply::Handled()
```

<a id="sym-523647"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::SCustomizableObjectEditorAdvancedPreviewSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 407 · function

```
SCustomizableObjectEditorAdvancedPreviewSettings::SCustomizableObjectEditorAdvancedPreviewSettings()
```

AST · строки 407–412

```
409 Записывает в AdditionalSettings значение nullptr
410 Записывает в DetailCustomizations значение TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo>()
411 Записывает в PropertyTypeCustomizations значение TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo>()
```

<a id="sym-523648"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 415 · function

```
void SCustomizableObjectEditorAdvancedPreviewSettings::Construct(const FArguments & InArgs,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

AST · строки 415–463

```
417 Объявляет — SAdvancedPreviewDetailsTab::FArguments ParentArgs;
418 Вызывает ParentArgs.AdditionalSettings( InArgs._CustomSettings )
419 Вызывает SAdvancedPreviewDetailsTab::Construct(ParentArgs, InPreviewScene)
421 Записывает в CustomizableObjectEditor значение InArgs._CustomizableObjectEditor.Get()
423 Если (CustomizableObjectEditor.Pin()->ShowProfileManagementOptions())
425   Объявляет — TSharedRef< SWidget > ActualContent = ChildSlot.GetWidget();
426   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ ActualContent ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(STextBlock) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 12, "Regular")) .Text(LOCTEXT("LevelPreviewSettings", "Profile from Level Asset")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &SCustomizableObjectEditorAdvancedPreviewSettings::ShowAddProfileWindow) .Text(LOCTEXT("AddProfile", "Add new Profile")) .ToolTipText(LOCTEXT("AddProfileToolTip", "Add new Profile reading information from an existing level")) ] ] ] ]
```

<a id="sym-523649"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::ShowAddProfileWindow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 466 · function

```
FReply SCustomizableObjectEditorAdvancedPreviewSettings::ShowAddProfileWindow()
```

AST · строки 466–475

```
468 Объявляет — TSharedRef<SLevelSelectWindow> LevelSelectWindow = SNew(SLevelSelectWindow) .CustomizableObjectEditor(CustomizableObjectEditor) .DefaultSettings(DefaultSettings);
473 Вызывает LevelSelectWindow->ShowModal()
474 Возвращает FReply::Handled()
```

<a id="sym-523650"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::LoadProfileEnvironment

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 478 · function

```
void SCustomizableObjectEditorAdvancedPreviewSettings::LoadProfileEnvironment()
```

AST · строки 478–497

```
480 Цикл — for (int32 i = 0; i < DefaultSettings->Profiles.Num(); ++i)
482   Если (!DefaultSettings->Profiles[i].EnvironmentCubeMapPath.IsEmpty())
484     Объявляет — UObject* LoadedObject = nullptr;
485     Записывает в LoadedObject значение UE::Mutable::Private::LoadObject<UObject>(nullptr, *DefaultSettings->Profiles[i].EnvironmentCubeMapPath)
486     Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(LoadedObject))
488       Записывает в LoadedObject значение Redirector->DestinationObject
491     Если (LoadedObject)
493       Записывает в DefaultSettings->Profiles[i].EnvironmentCubeMap значение CastChecked<UTextureCube>(LoadedObject)
```

<a id="sym-523651"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::AddProfileToEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.cpp, строка 500 · function

```
void SCustomizableObjectEditorAdvancedPreviewSettings::AddProfileToEditor(const FPreviewSceneProfile & PreviewSceneProfile)
```

AST · строки 500–506

```
502 Вызывает DefaultSettings->Profiles.Add(PreviewSceneProfile)
503 Вызывает DefaultSettings->PostEditChange()
504 Вызывает Refresh()
505 Вызывает ProfileComboBox->SetSelectedItem(ProfileNames.Last())
```

<a id="sym-523652"></a>

## SLevelSelectWindow::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 24 · function

```
SLevelSelectWindow::SLATE_BEGIN_ARGS(SLevelSelectWindow)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-523653"></a>

## SLevelSelectWindow::SLATE_ATTRIBUTE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 25 · function

```
SLevelSelectWindow::SLATE_ATTRIBUTE(TWeakPtr<ICustomizableObjectInstanceEditor>,CustomizableObjectEditor)
```

Границы Ctags · строки 25–32

```
31 Пустое тело функции.
```

<a id="sym-523654"></a>

## SLevelSelectWindow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 34 · prototype

```
void SLevelSelectWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0524.md#sym-523639)

<a id="sym-523655"></a>

## SLevelSelectWindow::ShowModal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 37 · prototype

```
EAppReturnType::Type SLevelSelectWindow::ShowModal()
```

[Разбор связанной реализации](symbols-0524.md#sym-523642)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-523656"></a>

## SLevelSelectWindow::SetProfileAddedSuccessfully

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 39 · prototype

```
void SLevelSelectWindow::SetProfileAddedSuccessfully(bool Value)
```

[Разбор связанной реализации](symbols-0524.md#sym-523643)

<a id="sym-523657"></a>

## SLevelSelectWindow::OnButtonClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 42 · prototype

```
FReply SLevelSelectWindow::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0524.md#sym-523640)

<a id="sym-523658"></a>

## SLevelSelectWindow::OnLevelAssetSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 45 · prototype

```
void SLevelSelectWindow::OnLevelAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0524.md#sym-523641)

Комментарий исходника

```
Callback for when the user selects an asset in the asset picker widget
```

<a id="sym-523659"></a>

## SUObjectSelecWindow::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 65 · function

```
SUObjectSelecWindow::SLATE_BEGIN_ARGS(SUObjectSelecWindow)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-523660"></a>

## SUObjectSelecWindow::SLATE_ATTRIBUTE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 66 · prototype

```
SUObjectSelecWindow::SLATE_ATTRIBUTE(FString,LevelAssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-523661"></a>

## SUObjectSelecWindow::ShowModal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 75 · prototype

```
EAppReturnType::Type SUObjectSelecWindow::ShowModal()
```

[Разбор связанной реализации](symbols-0524.md#sym-523645)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-523662"></a>

## SUObjectSelecWindow::OnButtonClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 78 · prototype

```
FReply SUObjectSelecWindow::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0524.md#sym-523646)

<a id="sym-523663"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 101 · function

```
SCustomizableObjectEditorAdvancedPreviewSettings::SLATE_BEGIN_ARGS(SCustomizableObjectEditorAdvancedPreviewSettings)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-523664"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 102 · prototype

```
SCustomizableObjectEditorAdvancedPreviewSettings::SLATE_ARGUMENT(UCustomSettings *,CustomSettings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523665"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 108 · prototype

```
void SCustomizableObjectEditorAdvancedPreviewSettings::Construct(const FArguments & InArgs,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0524.md#sym-523648)

<a id="sym-523666"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::ShowAddProfileWindow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 110 · prototype

```
FReply SCustomizableObjectEditorAdvancedPreviewSettings::ShowAddProfileWindow()
```

[Разбор связанной реализации](symbols-0524.md#sym-523649)

<a id="sym-523667"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::AddProfileToEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 113 · prototype

```
void SCustomizableObjectEditorAdvancedPreviewSettings::AddProfileToEditor(const FPreviewSceneProfile & PreviewSceneProfile)
```

[Разбор связанной реализации](symbols-0524.md#sym-523651)

Комментарий исходника

```
Applies the preview scene profile to the LevelProfileProfile profile used to applyt this kind of profiles
```

<a id="sym-523668"></a>

## SCustomizableObjectEditorAdvancedPreviewSettings::LoadProfileEnvironment

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorAdvancedPreviewSettings.h, строка 116 · prototype

```
void SCustomizableObjectEditorAdvancedPreviewSettings::LoadProfileEnvironment()
```

[Разбор связанной реализации](symbols-0524.md#sym-523650)

Комментарий исходника

```
Load the environment map of each prodile in DefaultSettings::Profiles since default constructor loads a predetermined environment
```

<a id="sym-523669"></a>

## SCustomizableObjectEditorTagExplorer::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 34 · function

```
void SCustomizableObjectEditorTagExplorer::Construct(const FArguments & InArgs)
```

AST · строки 34–112

```
36 Записывает в CustomizableObjectEditorPtr значение InArgs._CustomizableObjectEditor
38 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 2.0f, 0, 0) [ SNew(STextBlock).Text(FText::FromString("Selected Tag:")) ] + SHorizontalBox::Slot() .Padding(5.0f, 0, 0, 0) [ SAssignNew(TagComboBox, SComboButton) .OnGetMenuContent(this, &SCustomizableObjectEditorTagExplorer::OnGetTagsMenuContent) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SCustomizableObjectEditorTagExplorer::GetCurrentItemLabel) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton).Text(LOCTEXT("CopyToClipboard", "Copy to Clipboard")).OnClicked(this, &SCustomizableObjectEditorTagExplorer::CopyTagToClipboard) .ToolTipText(LOCTEXT("CopyToClipboardToolTip", "Copy tag name to clipboard.")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(STextBlock).Text(FText::FromString("Used in:")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(ListViewWidget, SListView<TWeakObjectPtr<UCustomizableObjectNode>>) .ListItemsSource(&Nodes) .OnGenerateRow(this, &SCustomizableObjectEditorTagExplorer::OnGenerateTableRow) .OnSelectionChanged(this, &SCustomizableObjectEditorTagExplorer::OnTagTableSelectionChanged) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(COLUMN_OBJECT) .DefaultLabel(LOCTEXT("CustomizableObject_ColumnName", "Customizable Object")) .FillWidth(0.5f) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .HAlignCell(EHorizontalAlignment::HAlign_Left) .SortMode(this, &SCustomizableObjectEditorTagExplorer::GetColumnSortMode, COLUMN_OBJECT) .OnSort(this, &SCustomizableObjectEditorTagExplorer::SortListView) + SHeaderRow::Column(COLUMN_TYPE) .DefaultLabel(LOCTEXT("NodeType_ColumnName", "Node Type")) .FillWidth(0.5f) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .HAlignCell(EHorizontalAlignment::HAlign_Left) .SortMode(this, &SCustomizableObjectEditorTagExplorer::GetColumnSortMode, COLUMN_TYPE) .OnSort(this, &SCustomizableObjectEditorTagExplorer::SortListView) ) ] ]
```

<a id="sym-523670"></a>

## SCustomizableObjectEditorTagExplorer::OnGetTagsMenuContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 115 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorTagExplorer::OnGetTagsMenuContent()
```

AST · строки 115–150

```
117 Вызывает NodeTags.Empty()
119 Если (UCustomizableObject* CustomizableObject = CustomizableObjectEditorPtr->GetCustomizableObject())
121   Объявляет — TArray<FString> Tags;
122   Объявляет — TSet<UCustomizableObject*> CustomizableObjectTree;
124   Вызывает GraphTraversal::GetAllObjectsInGraph(CustomizableObject, CustomizableObjectTree)
126   Перебор — for (const UCustomizableObject* CustObject : CustomizableObjectTree)
128     Если (CustObject)
130       Вызывает FillTagInformation(*CustObject, Tags)
134   Если (Tags.Num())
136     Объявляет — FMenuBuilder MenuBuilder(true, NULL);
138     Цикл — for (int32 TagIndex = 0; TagIndex < Tags.Num(); ++TagIndex)
140       Объявляет — FText TagText = FText::FromString(Tags[TagIndex]);
141       Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SCustomizableObjectEditorTagExplorer::OnComboBoxSelectionChanged, Tags[TagIndex]));
142       Вызывает MenuBuilder.AddMenuEntry(TagText, FText::GetEmpty(), FSlateIcon(), Action)
145     Возвращает MenuBuilder.MakeWidget()
149 Возвращает SNullWidget::NullWidget
```

<a id="sym-523671"></a>

## SCustomizableObjectEditorTagExplorer::FillTagInformation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 153 · function

```
void SCustomizableObjectEditorTagExplorer::FillTagInformation(const UCustomizableObject & Object,TArray<FString> & Tags)
```

AST · строки 153–198

```
155 Если (Object.GetPrivate()->GetSource())
157   Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Object.GetPrivate()->GetSource()->Nodes)
160     Если (UCustomizableObjectNode* TypedNodeMat = Cast<UCustomizableObjectNode>(Node))
162       Объявляет — const TArray<FString> MaterialTags = TypedNodeMat->GetEnableTags();
164       Если (MaterialTags.Num())
166         Перебор — for (const FString& CurrentTag : MaterialTags)
168           Вызывает NodeTags.Add(CurrentTag, TypedNodeMat)
169           Вызывает Tags.AddUnique(CurrentTag)
177     Если (UCONodeSkeletalMeshSectionVariation* TypedNodeVariations = Cast<UCONodeSkeletalMeshSectionVariation>(Node))
179       Цикл — for (int32 i = 0; i < TypedNodeVariations->GetNumVariations(); ++i)
181         Объявляет — const FString& VariationTag = TypedNodeVariations->GetVariation(i).Tag;
182         Вызывает NodeTags.Add(VariationTag, TypedNodeVariations)
183         Вызывает Tags.AddUnique(VariationTag)
187     Если (UCustomizableObjectNodeModifierBase* TypedNodeModifier = Cast<UCustomizableObjectNodeModifierBase>(Node))
189       Объявляет — const TArray<FString>& RequiredTags = TypedNodeModifier->RequiredTags;
190       Перебор — for (const FString& CurrentTag : RequiredTags)
192         Вызывает NodeTags.Add(CurrentTag, TypedNodeModifier)
193         Вызывает Tags.AddUnique(CurrentTag)
```

<a id="sym-523672"></a>

## SCustomizableObjectEditorTagExplorer::MakeComboButtonItemWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 201 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorTagExplorer::MakeComboButtonItemWidget(TSharedPtr<FString> StringItem)
```

AST · строки 201–204

```
203 Возвращает SNew(STextBlock).Text(FText::FromString(*StringItem))
```

<a id="sym-523673"></a>

## SCustomizableObjectEditorTagExplorer::GetCurrentItemLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 207 · function

```
FText SCustomizableObjectEditorTagExplorer::GetCurrentItemLabel() const
```

AST · строки 207–215

```
209 Если (!SelectedTag.IsEmpty())
211   Возвращает FText::FromString(*SelectedTag)
214 Возвращает LOCTEXT("InvalidComboEntryText", "None")
```

<a id="sym-523674"></a>

## SCustomizableObjectEditorTagExplorer::CopyTagToClipboard

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 218 · function

```
FReply SCustomizableObjectEditorTagExplorer::CopyTagToClipboard()
```

AST · строки 218–226

```
220 Если (!SelectedTag.IsEmpty())
222   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedTag)
225 Возвращает FReply::Handled()
```

<a id="sym-523675"></a>

## SCustomizableObjectEditorTagExplorer::OnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 229 · function

```
void SCustomizableObjectEditorTagExplorer::OnComboBoxSelectionChanged(const FString NewValue)
```

AST · строки 229–253

```
231 Записывает в SelectedTag значение NewValue
233 Если (!NewValue.IsEmpty())
235   Объявляет — TArray<UCustomizableObjectNode*> AllNodes;
236   Вызывает NodeTags.MultiFind(NewValue, AllNodes, false)
238   Вызывает Nodes.Empty()
240   Перебор — for (UCustomizableObjectNode* Node : AllNodes)
242     Если (Node)
244       Вызывает Nodes.Add(MakeWeakObjectPtr(Node))
249 Если (ListViewWidget.IsValid())
251   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-523676"></a>

## SCustomizableObjectEditorTagExplorer::OnGenerateTableRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 256 · function

```
TSharedRef<ITableRow> SCustomizableObjectEditorTagExplorer::OnGenerateTableRow(TWeakObjectPtr<UCustomizableObjectNode> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 256–259

```
258 Возвращает SNew(STagExplorerTableRow, OwnerTable).CustomizableObjectNode(Node)
```

<a id="sym-523677"></a>

## SCustomizableObjectEditorTagExplorer::OnTagTableSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 262 · function

```
void SCustomizableObjectEditorTagExplorer::OnTagTableSelectionChanged(TWeakObjectPtr<UCustomizableObjectNode> Entry,ESelectInfo::Type SelectInfo) const
```

AST · строки 262–281

```
264 Если (Entry.IsValid())
266   Объявляет — UObject* Object = Entry->GetCustomizableObjectGraph()->GetOuter();
269   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
272   Объявляет — TSharedPtr<FCustomizableObjectGraphEditorToolkit> Editor = Entry->GetGraphEditor();
273   Вызывает Editor->SelectNode(Entry.Get())
275   Если (ListViewWidget.IsValid())
277     Вызывает ListViewWidget->ClearSelection()
278     Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-523678"></a>

## SCustomizableObjectEditorTagExplorer::SortListView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 284 · function

```
void SCustomizableObjectEditorTagExplorer::SortListView(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type NewSortMode)
```

AST · строки 284–325

```
286 Записывает в CurrentSortColumn значение ColumnId
287 Записывает в SortMode значение NewSortMode
289 Если (ColumnId == SCustomizableObjectEditorTagExplorer::COLUMN_OBJECT)
291   Вызывает Nodes.Sort([&](const TWeakObjectPtr<UCustomizableObjectNode>& NodeA, const TWeakObjectPtr<UCustomizableObjectNode>& NodeB) { if (NodeA.IsValid() && NodeB.IsValid()) { FString NameA = GetNameSafe(NodeA->GetOutermostObject()); FString NameB = GetNameSafe(NodeB->GetOutermostObject()); return NewSortMode == EColumnSortMode::Ascending ? NameA < NameB : NameA > NameB; } return NodeA.IsValid(); })
304 Иначе
304   Если (ColumnId == SCustomizableObjectEditorTagExplorer::COLUMN_TYPE)
306     Вызывает Nodes.Sort([&](const TWeakObjectPtr<UCustomizableObjectNode>& NodeA, const TWeakObjectPtr<UCustomizableObjectNode>& NodeB) { if (NodeA.IsValid() && NodeB.IsValid()) { const FString NodeTypeA = NodeA->GetNodeTitle(ENodeTitleType::ListView).ToString(); const FString NodeTypeB = NodeB->GetNodeTitle(ENodeTitleType::ListView).ToString(); return NewSortMode == EColumnSortMode::Ascending ? NodeTypeA < NodeTypeB : NodeTypeA > NodeTypeB; } return NodeA.IsValid(); })
319   Иначе
321     Вызывает check(false)
324 Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-523679"></a>

## SCustomizableObjectEditorTagExplorer::SortListView::__anon6b0b94810102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 292 · function

```
SCustomizableObjectEditorTagExplorer::SortListView::__anon6b0b94810102(const TWeakObjectPtr<UCustomizableObjectNode>& NodeA, const TWeakObjectPtr<UCustomizableObjectNode>& NodeB)
```

Лямбда AST · строки 292–302

```
291 Захват лямбды — [&]
293 Если (NodeA.IsValid() && NodeB.IsValid())
295   Объявляет — FString NameA = GetNameSafe(NodeA->GetOutermostObject());
296   Объявляет — FString NameB = GetNameSafe(NodeB->GetOutermostObject());
298   Возвращает NewSortMode == EColumnSortMode::Ascending ? NameA < NameB : NameA > NameB
301 Возвращает NodeA.IsValid()
```

<a id="sym-523680"></a>

## SCustomizableObjectEditorTagExplorer::SortListView::__anon6b0b94810202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 307 · function

```
SCustomizableObjectEditorTagExplorer::SortListView::__anon6b0b94810202(const TWeakObjectPtr<UCustomizableObjectNode>& NodeA, const TWeakObjectPtr<UCustomizableObjectNode>& NodeB)
```

Лямбда AST · строки 307–317

```
306 Захват лямбды — [&]
308 Если (NodeA.IsValid() && NodeB.IsValid())
310   Объявляет — const FString NodeTypeA = NodeA->GetNodeTitle(ENodeTitleType::ListView).ToString();
311   Объявляет — const FString NodeTypeB = NodeB->GetNodeTitle(ENodeTitleType::ListView).ToString();
313   Возвращает NewSortMode == EColumnSortMode::Ascending ? NodeTypeA < NodeTypeB : NodeTypeA > NodeTypeB
316 Возвращает NodeA.IsValid()
```

<a id="sym-523681"></a>

## SCustomizableObjectEditorTagExplorer::GetColumnSortMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 328 · function

```
EColumnSortMode::Type SCustomizableObjectEditorTagExplorer::GetColumnSortMode(const FName ColumnName) const
```

AST · строки 328–336

```
330 Если (CurrentSortColumn != ColumnName)
332   Возвращает EColumnSortMode::None
335 Возвращает SortMode
```

<a id="sym-523682"></a>

## STagExplorerTableRow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 339 · function

```
void STagExplorerTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 339–344

```
341 Записывает в Node значение InArgs._CustomizableObjectNode
343 Вызывает SMultiColumnTableRow<TWeakObjectPtr<UCustomizableObjectNode> >::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-523683"></a>

## STagExplorerTableRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.cpp, строка 347 · function

```
TSharedRef<SWidget> STagExplorerTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 347–375

```
349 Если (InColumnName == SCustomizableObjectEditorTagExplorer::COLUMN_OBJECT)
351   Если (Node.IsValid())
353     Если (UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(Node->GetOutermostObject()))
355       Возвращает SNew(SBox).Padding(5.0f,0.0f,0.0f,0.0f) [ SNew(STextBlock).Text(FText::FromString(CustomizableObject->GetName())) ]
363 Иначе
363   Если (InColumnName == SCustomizableObjectEditorTagExplorer::COLUMN_TYPE)
365     Если (Node.IsValid())
367       Возвращает SNew(SBox).Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock).Text(Node->GetNodeTitle(ENodeTitleType::ListView)) ]
374 Возвращает SNullWidget::NullWidget
```

<a id="sym-523684"></a>

## STagExplorerTableRow::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 26 · function

```
STagExplorerTableRow::SLATE_BEGIN_ARGS(STagExplorerTableRow)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-523685"></a>

## STagExplorerTableRow::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 27 · prototype

```
STagExplorerTableRow::SLATE_ARGUMENT(TWeakObjectPtr<UCustomizableObjectNode>,CustomizableObjectNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523686"></a>

## STagExplorerTableRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 32 · prototype

```
TSharedRef<SWidget> STagExplorerTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0524.md#sym-523683)

<a id="sym-523687"></a>

## SCustomizableObjectEditorTagExplorer::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 46 · function

```
SCustomizableObjectEditorTagExplorer::SLATE_BEGIN_ARGS(SCustomizableObjectEditorTagExplorer)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-523688"></a>

## SCustomizableObjectEditorTagExplorer::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 47 · prototype

```
SCustomizableObjectEditorTagExplorer::SLATE_ARGUMENT(FCustomizableObjectEditor *,CustomizableObjectEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523689"></a>

## SCustomizableObjectEditorTagExplorer::OnGetTagsMenuContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 58 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorTagExplorer::OnGetTagsMenuContent()
```

[Разбор связанной реализации](symbols-0524.md#sym-523670)

Комментарий исходника

```
Callback to fill the combobox options
```

<a id="sym-523690"></a>

## SCustomizableObjectEditorTagExplorer::FillTagInformation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 61 · prototype

```
void SCustomizableObjectEditorTagExplorer::FillTagInformation(const UCustomizableObject & Object,TArray<FString> & Tags)
```

[Разбор связанной реализации](symbols-0524.md#sym-523671)

Комментарий исходника

```
Fills a list with all the tags found in the nodes of a graph
```

<a id="sym-523691"></a>

## SCustomizableObjectEditorTagExplorer::MakeComboButtonItemWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 64 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorTagExplorer::MakeComboButtonItemWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-0524.md#sym-523672)

Комментарий исходника

```
Generates the combobox with all the tags
```

<a id="sym-523692"></a>

## SCustomizableObjectEditorTagExplorer::GetCurrentItemLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 67 · prototype

```
FText SCustomizableObjectEditorTagExplorer::GetCurrentItemLabel() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523673)

Комментарий исходника

```
Generates the text of the tags combobox
```

<a id="sym-523693"></a>

## SCustomizableObjectEditorTagExplorer::CopyTagToClipboard

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 70 · prototype

```
FReply SCustomizableObjectEditorTagExplorer::CopyTagToClipboard()
```

[Разбор связанной реализации](symbols-0524.md#sym-523674)

Комментарий исходника

```
Copies the tag name to the clipboard
```

<a id="sym-523694"></a>

## SCustomizableObjectEditorTagExplorer::OnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 73 · prototype

```
void SCustomizableObjectEditorTagExplorer::OnComboBoxSelectionChanged(const FString NewValue)
```

[Разбор связанной реализации](symbols-0524.md#sym-523675)

Комментарий исходника

```
OnSelectionChanged callback of the tags combobox
```

<a id="sym-523695"></a>

## SCustomizableObjectEditorTagExplorer::OnGenerateTableRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 76 · prototype

```
TSharedRef<ITableRow> SCustomizableObjectEditorTagExplorer::OnGenerateTableRow(TWeakObjectPtr<UCustomizableObjectNode> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0524.md#sym-523676)

Комментарий исходника

```
Tags table callbacks
```

<a id="sym-523696"></a>

## SCustomizableObjectEditorTagExplorer::OnTagTableSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 77 · prototype

```
void SCustomizableObjectEditorTagExplorer::OnTagTableSelectionChanged(TWeakObjectPtr<UCustomizableObjectNode> Entry,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523677)

<a id="sym-523697"></a>

## SCustomizableObjectEditorTagExplorer::SortListView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 80 · prototype

```
void SCustomizableObjectEditorTagExplorer::SortListView(const EColumnSortPriority::Type SortPriority,const FName & ColumnName,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523678)

Комментарий исходника

```
Sorts the content of the list view alphabetically
```

<a id="sym-523698"></a>

## SCustomizableObjectEditorTagExplorer::GetColumnSortMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTagExplorer.h, строка 83 · prototype

```
EColumnSortMode::Type SCustomizableObjectEditorTagExplorer::GetColumnSortMode(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523681)

Комментарий исходника

```
Returns the sorting mode of the specified column
```

<a id="sym-523699"></a>

## SCustomizableObjecEditorTextureAnalyzer::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 33 · function

```
void SCustomizableObjecEditorTextureAnalyzer::Construct(const FArguments & InArgs)
```

AST · строки 33–74

```
35 Записывает в CustomizableObjectEditor значение InArgs._CustomizableObjectEditor
36 Записывает в CustomizableObjectInstanceEditor значение InArgs._CustomizableObjectInstanceEditor
38 Записывает в TotalSizeTextures значение SNew(STextBlock)
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() .Padding(1.0f, 5.0f, 0.0f, 10.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 5.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("RefreshTable", "Refresh Table")) .OnClicked(this, &SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable) .Visibility(CustomizableObjectEditor || CustomizableObjectInstanceEditor ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 10.0f, 0.0f, 0.0f) [ TotalSizeTextures.ToSharedRef() ] ] + SVerticalBox::Slot() [ BuildTextureAnalyzerTable() ] ]
```

<a id="sym-523700"></a>

## SCustomizableObjecEditorTextureAnalyzer::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 77 · function

```
void SCustomizableObjecEditorTextureAnalyzer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 77–83

```
79 Перебор — for (auto& i : TabTextures)
81   Вызывает Collector.AddReferencedObject(i)
```

<a id="sym-523701"></a>

## SCustomizableObjecEditorTextureAnalyzer::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 85 · function

```
void SCustomizableObjecEditorTextureAnalyzer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 85–96

```
87 Если (TextureAnalyzerTable.IsValid())
89   Если (TextureAnalyzerTable->GetLastClickedCell().IsValid() && TextureAnalyzerTable->GetLastClickedCell()->InEditMode())
91     Вызывает OnTextureTableSelectionChanged(TextureAnalyzerTable->GetLastClickedCell())
95 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-523702"></a>

## SCustomizableObjecEditorTextureAnalyzer::BuildTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 99 · function

```
TSharedRef<SWidget> SCustomizableObjecEditorTextureAnalyzer::BuildTextureAnalyzerTable()
```

AST · строки 99–115

```
101 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
103 Записывает в TextureAnalyzerTable значение PropertyEditorModule.CreatePropertyTable()
104 Вызывает TextureAnalyzerTable->SetIsUserAllowedToChangeRoot(false)
105 Вызывает TextureAnalyzerTable->SetSelectionMode(ESelectionMode::Single)
106 Вызывает TextureAnalyzerTable->SetSelectionUnit(EPropertyTableSelectionUnit::Cell)
107 Вызывает TextureAnalyzerTable->SetShowObjectName(false)
109 Если (TextureAnalyzerTable.IsValid())
111   Вызывает FillTextureAnalyzerTable()
114 Возвращает PropertyEditorModule.CreatePropertyTableWidget(TextureAnalyzerTable.ToSharedRef())
```

<a id="sym-523703"></a>

## SCustomizableObjecEditorTextureAnalyzer::FillTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 118 · function

```
void SCustomizableObjecEditorTextureAnalyzer::FillTextureAnalyzerTable(UCustomizableObjectInstance * PreviewInstance)
```

AST с фрагментами · строки 118–178

```
120 Вызывает TabTextures.Empty()
122 Объявляет — uint32 TotalSize = 0;
124 Если (!PreviewInstance)
126   Если (CustomizableObjectEditor)
128     Записывает в PreviewInstance значение CustomizableObjectEditor->GetPreviewInstance()
131   Если (CustomizableObjectInstanceEditor)
133     Записывает в PreviewInstance значение CustomizableObjectInstanceEditor->GetPreviewInstance()
137 Если (PreviewInstance && PreviewInstance->HasAnySkeletalMesh())
139   Объявляет — const UCustomizableObject* CustomizableObject = PreviewInstance->GetCustomizableObject();
140   Вызывает check(CustomizableObject)
142   Перебор — for (const TObjectPtr<UTexture>& GeneratedTexture : PreviewInstance->GetPrivate()->Textures)
144     Объявляет — UTexture2D* Texture = Cast<UTexture2D>(GeneratedTexture);
145     Если (!Texture || !Texture->HasAllFlags(EObjectFlags::RF_Transient))
147       Переходит к следующей итерации — continue;
151     Объявляет — UCustomizableObjectEditorTextureStats* Entry = NewObject<UCustomizableObjectEditorTextureStats>();
152     Вызывает TabTextures.Add(Entry)
155     Записывает в Entry->Texture значение Texture
156     Записывает в Entry->TextureName значение Texture->GetName()
157     Записывает в Entry->ResolutionX значение Texture->GetSizeX()
158     Записывает в Entry->ResolutionY значение Texture->GetSizeY()
159     Записывает в Entry->LODBias значение Texture->GetCachedLODBias()
160     Объявляет — uint32 TextureSize = Texture->CalcTextureMemorySizeEnum(TMC_AllMips);
161     Записывает в Entry->Size значение TextureSize / 1024.0f
162     Записывает в Entry->Format значение Texture->GetPixelFormat()
163     Записывает в Entry->IsStreamed значение Texture->IsCurrentlyVirtualTextured() ? "Virtual Streamed" : (!Texture->IsStreamable() ? "Not Streamed" : "Streamed")
164     Записывает в Entry->LODGroup значение Texture->LODGroup
167     Обновляет TotalSize операцией += с TextureSize
170   Вызывает TextureAnalyzerTable->SetObjects(ObjectPtrDecay(TabTextures))
174 Если (TotalSizeTextures.IsValid())
176   Вызывает TotalSizeTextures->SetText(FText::FromString(FString::Printf(TEXT("Total Size (All LODs, only Mutable): %.2f Mb "), TotalSize / (1024.0 * 1024.0))))
```

<a id="sym-523704"></a>

## SCustomizableObjecEditorTextureAnalyzer::OnTextureTableSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 181 · function

```
void SCustomizableObjecEditorTextureAnalyzer::OnTextureTableSelectionChanged(TSharedPtr<class IPropertyTableCell> Cell)
```

AST · строки 181–196

```
183 Объявляет — FString SelectedColumn = Cell->GetColumn()->GetDisplayName().ToString();
185 Если (UCustomizableObjectEditorTextureStats* Current = Cast<UCustomizableObjectEditorTextureStats>(Cell->GetObject().Get()))
188   Если ((SelectedColumn == "Texture") && Current->Texture)
190     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Current->Texture)
195 Вызывает Cell->ExitEditMode()
```

<a id="sym-523705"></a>

## SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 199 · function

```
FReply SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable()
```

Возвращает результат RefreshTextureAnalyzerTable с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает RefreshTextureAnalyzerTable(nullptr)
```

<a id="sym-523706"></a>

## SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.cpp, строка 204 · function

```
FReply SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable(UCustomizableObjectInstance * PreviewInstance)
```

AST · строки 204–209

```
206 Вызывает FillTextureAnalyzerTable(PreviewInstance)
208 Возвращает FReply::Handled()
```

<a id="sym-523707"></a>

## SCustomizableObjecEditorTextureAnalyzer::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 74 · function

```
SCustomizableObjecEditorTextureAnalyzer::SLATE_BEGIN_ARGS(SCustomizableObjecEditorTextureAnalyzer)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-523708"></a>

## SCustomizableObjecEditorTextureAnalyzer::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 75 · prototype

```
SCustomizableObjecEditorTextureAnalyzer::SLATE_ARGUMENT(FCustomizableObjectEditor *,CustomizableObjectEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523709"></a>

## SCustomizableObjecEditorTextureAnalyzer::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 82 · prototype

```
void SCustomizableObjecEditorTextureAnalyzer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0524.md#sym-523700)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-523710"></a>

## SCustomizableObjecEditorTextureAnalyzer::GetReferencerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 83 · function

```
FString SCustomizableObjecEditorTextureAnalyzer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SCustomizableObjecEditorTextureAnalyzer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("SCustomizableObjecEditorTextureAnalyzer")
```

<a id="sym-523711"></a>

## SCustomizableObjecEditorTextureAnalyzer::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 88 · prototype

```
void SCustomizableObjecEditorTextureAnalyzer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0524.md#sym-523701)

<a id="sym-523712"></a>

## SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 91 · prototype

```
FReply SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable()
```

[Разбор связанной реализации](symbols-0524.md#sym-523705)

Комментарий исходника

```
Force the Update of the Texture Analyzer Table information
```

<a id="sym-523713"></a>

## SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 93 · prototype

```
FReply SCustomizableObjecEditorTextureAnalyzer::RefreshTextureAnalyzerTable(UCustomizableObjectInstance * PreviewInstance)
```

[Разбор связанной реализации](symbols-0524.md#sym-523706)

Комментарий исходника

```
Force the Update of the Texture Analyzer Table information and provides the instance to be analyzed
```

<a id="sym-523714"></a>

## SCustomizableObjecEditorTextureAnalyzer::BuildTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 98 · prototype

```
TSharedRef<SWidget> SCustomizableObjecEditorTextureAnalyzer::BuildTextureAnalyzerTable()
```

[Разбор связанной реализации](symbols-0524.md#sym-523702)

Комментарий исходника

```
Build the Texture Analyzer table with the information of the textures
```

<a id="sym-523715"></a>

## SCustomizableObjecEditorTextureAnalyzer::FillTextureAnalyzerTable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 101 · prototype

```
void SCustomizableObjecEditorTextureAnalyzer::FillTextureAnalyzerTable(UCustomizableObjectInstance * PreviewInstance=nullptr)
```

[Разбор связанной реализации](symbols-0524.md#sym-523703)

Комментарий исходника

```
Generate the information of the Texture Analyzer Table
```

<a id="sym-523716"></a>

## SCustomizableObjecEditorTextureAnalyzer::OnTextureTableSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTextureAnalyzer.h, строка 104 · prototype

```
void SCustomizableObjecEditorTextureAnalyzer::OnTextureTableSelectionChanged(TSharedPtr<class IPropertyTableCell> Cell)
```

[Разбор связанной реализации](symbols-0524.md#sym-523704)

Комментарий исходника

```
Callback for a Texture Analyzer Table Cell selection
```

<a id="sym-523717"></a>

## SCustomizableObjectEditorTransformViewportToolbar::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTransformViewportToolbar.cpp, строка 10 · function

```
void SCustomizableObjectEditorTransformViewportToolbar::Construct(const FArguments & InArgs)
```

AST · строки 10–19

```
12 Записывает в Viewport значение InArgs._Viewport
13 Записывает в ViewportTapBody значение InArgs._ViewportTapBody
15 Объявляет — const FCustomizableObjectEditorViewportLODCommands& ViewportLODMenuCommands = FCustomizableObjectEditorViewportLODCommands::Get();
16 Записывает в UICommandList значение MakeShareable(new FUICommandList)
18 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-523718"></a>

## SCustomizableObjectEditorTransformViewportToolbar::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTransformViewportToolbar.h, строка 11 · function

```
SCustomizableObjectEditorTransformViewportToolbar::SLATE_BEGIN_ARGS(SCustomizableObjectEditorTransformViewportToolbar)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-523719"></a>

## SCustomizableObjectEditorTransformViewportToolbar::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorTransformViewportToolbar.h, строка 12 · prototype

```
SCustomizableObjectEditorTransformViewportToolbar::SLATE_ARGUMENT(TSharedPtr<class SEditorViewport>,Viewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523720"></a>

## SCustomizableObjectEditorViewport::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 44 · function

```
void SCustomizableObjectEditorViewport::Construct(const FArguments & InArgs,const TWeakPtr<FCustomizableObjectPreviewScene> & PreviewScene,const TWeakPtr<SCustomizableObjectEditorViewportTabBody> & TabBody,const TWeakPtr<ICustomizableObjectInstanceEditor> & Editor)
```

AST · строки 44–60

```
49 Записывает в PreviewScenePtr значение PreviewScene
50 Записывает в TabBodyPtr значение TabBody
51 Записывает в WeakEditor значение Editor
53 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("Persona.Viewport")) )
59 Вызывает Client->VisibilityDelegate.BindSP(this, &SCustomizableObjectEditorViewport::IsVisible)
```

<a id="sym-523721"></a>

## SCustomizableObjectEditorViewport::MakeEditorViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 62 · function

```
TSharedRef<FEditorViewportClient> SCustomizableObjectEditorViewport::MakeEditorViewportClient()
```

AST · строки 62–78

```
64 Объявляет — FEditorModeTools* ModeTools = nullptr;
65 Если (TSharedPtr<ICustomizableObjectInstanceEditor> Editor = TabBodyPtr.Pin()->WeakEditor.Pin())
67   Записывает в ModeTools значение Editor->GetEditorModeTools()
70 Записывает в LevelViewportClient значение MakeShareable(new FCustomizableObjectEditorViewportClient(TabBodyPtr.Pin()->WeakEditor, ModeTools, PreviewScenePtr.Pin().Get(), SharedThis(this)))
72 Записывает в LevelViewportClient->ViewportType значение LVT_Perspective
73 Записывает в LevelViewportClient->bSetListenerPosition значение false
74 Вызывает LevelViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
75 Вызывает LevelViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
77 Возвращает LevelViewportClient.ToSharedRef()
```

<a id="sym-523722"></a>

## SCustomizableObjectEditorViewport::GetSceneViewport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 81 · function

```
TSharedPtr<FSceneViewport> & SCustomizableObjectEditorViewport::GetSceneViewport()
```

Границы Ctags · строки 81–84

```
83 Возвращает SceneViewport
```

<a id="sym-523723"></a>

## SCustomizableObjectEditorViewport::PopulateViewportOverlays

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 87 · function

```
void SCustomizableObjectEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 87–135

```
89 Объявляет — FTextBlockStyle NormalTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
90 Объявляет — FTextBlockStyle CompileOverlayText = FTextBlockStyle(NormalTextStyle).SetFontSize(18);
92 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SCustomizableObjectEditorViewportToolBar, TabBodyPtr.Pin(), SharedThis(this)).Cursor(EMouseCursor::Default) ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(4.0, 16.0, 0.0, 0.0) [ SNew(STextBlock) .Text(this, &SCustomizableObjectEditorViewport::GetWarningText) .Visibility(this, &SCustomizableObjectEditorViewport::GetWarningTextVisibility) .ColorAndOpacity(FLinearColor::Yellow) ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(4.0, 16.0, 0.0, 0.0) [ SNew(STextBlock) .Text(this, &SCustomizableObjectEditorViewport::GetMeshInfoText) .Visibility(this, &SCustomizableObjectEditorViewport::GetMeshInfoTextVisibility) .ColorAndOpacity(FLinearColor::White) ] ]
123 Операция — Overlay->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Visibility(this, &SCustomizableObjectEditorViewport::GetShowCompileErrorOverlay) .Text_Raw(this, &SCustomizableObjectEditorViewport::GetCompileErrorOverlayText) .TextStyle(&CompileOverlayText) .ColorAndOpacity(FLinearColor::White) .ShadowOffset(FVector2D(1.5, 1.5)) .ShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)) ]
```

<a id="sym-523724"></a>

## SCustomizableObjectEditorViewport::GetShowCompileErrorOverlay

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 138 · function

```
EVisibility SCustomizableObjectEditorViewport::GetShowCompileErrorOverlay() const
```

AST · строки 138–141

```
140 Возвращает GetCompileErrorOverlayText().IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-523725"></a>

## SCustomizableObjectEditorViewport::GetCompileErrorOverlayText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 144 · function

```
FText SCustomizableObjectEditorViewport::GetCompileErrorOverlayText() const
```

AST · строки 144–222

```
146 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = WeakEditor.Pin();
147 Если (!Editor)
149   Возвращает {}
152 Объявляет — const UObject* EditingObject = Editor->GetObjectBeingEdited();
154 Объявляет — const UCustomizableObject* Object = nullptr;
155 Объявляет — const UCustomizableObjectInstance* Instance = nullptr;
157 Если (auto* CastObject = Cast<UCustomizableObject>(EditingObject))
159   Записывает в Object значение CastObject
160   Записывает в Instance значение Editor->GetPreviewInstance()
162 Иначе
162   Если (auto* CastInstance = Cast<UCustomizableObjectInstance>(EditingObject))
164     Записывает в Object значение CastInstance->GetCustomizableObject()
165     Записывает в Instance значение CastInstance
167   Иначе
169     Вызывает check(false)
172 Если (!Object)
174   Возвращает LOCTEXT("NoPreviewInstance", "No Customizable Object")
177 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
178 Если (AssetRegistryModule.Get().IsGathering())
180   Возвращает LOCTEXT("LoadingAssetRegistry", "Loading Asset Registry...")
183 Если (Object->GetPrivate()->Status.Get() == FCustomizableObjectStatusTypes::EState::Loading)
185   Возвращает LOCTEXT("Loading", "Loading...")
188 Объявляет — ICustomizableObjectEditorModule& Module = ICustomizableObjectEditorModule::GetChecked();
189 Если (Module.IsCompiling(*Object))
191   Возвращает LOCTEXT("Compiling", "Compiling...")
194 Если (!Instance)
196   Возвращает LOCTEXT("EmptyPreview", "Empty Preview")
199 Объявляет — const UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
201 Если (System->IsUpdating(Instance))
203   Возвращает LOCTEXT("Updating", "Updating...")
206 Если (Object->GetPrivate()->CompilationResult == ECompilationResultPrivate::Errors)
208   Возвращает LOCTEXT("ErrorCompiling", "Error Compiling")
211 Если (Instance->GetPrivate()->SkeletalMeshStatus == ESkeletalMeshStatus::Error)
213   Возвращает LOCTEXT("ErrorUpdating", "Error Updating")
216 Если (!Instance->HasAnySkeletalMesh())
218   Возвращает LOCTEXT("EmptyPreview", "Empty Preview")
221 Возвращает {}
```

<a id="sym-523726"></a>

## SCustomizableObjectEditorViewport::GetWarningText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 225 · function

```
FText SCustomizableObjectEditorViewport::GetWarningText() const
```

AST · строки 225–242

```
227 Если (const UCustomizableObjectInstance* Instance = WeakEditor.Pin()->GetPreviewInstance())
229   Если (const UCustomizableObject* Object = Instance->GetCustomizableObject())
231     Если (const UModelResources* ModelResources = Object->GetPrivate()->GetModelResources())
233       Если (!ModelResources->bIsCompiledWithOptimization)
235         Возвращает LOCTEXT("CompiledWithoutOptimization", "Compiled without maximum optimization. Updates will be slower!")
241 Возвращает {}
```

<a id="sym-523727"></a>

## SCustomizableObjectEditorViewport::GetWarningTextVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 245 · function

```
EVisibility SCustomizableObjectEditorViewport::GetWarningTextVisibility() const
```

AST · строки 245–248

```
247 Возвращает !GetWarningText().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523728"></a>

## SCustomizableObjectEditorViewport::GetMeshInfoText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 251 · function

```
FText SCustomizableObjectEditorViewport::GetMeshInfoText() const
```

Возвращает результат LevelViewportClient->GetMeshInfoText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает LevelViewportClient->GetMeshInfoText()
```

<a id="sym-523729"></a>

## SCustomizableObjectEditorViewport::GetMeshInfoTextVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 257 · function

```
EVisibility SCustomizableObjectEditorViewport::GetMeshInfoTextVisibility() const
```

AST · строки 257–260

```
259 Возвращает LevelViewportClient->IsShowingMeshInfo() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523730"></a>

## SCustomizableObjectEditorViewport::OnUndoRedo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 263 · function

```
void SCustomizableObjectEditorViewport::OnUndoRedo()
```

Передаёт управление LevelViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-523731"></a>

## SCustomizableObjectEditorViewportTabBody::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 272 · function

```
void SCustomizableObjectEditorViewportTabBody::Construct(const FArguments & InArgs)
```

AST · строки 272–311

```
274 Записывает в UICommandList значение MakeShareable(new FUICommandList)
276 Записывает в WeakEditor значение InArgs._CustomizableObjectEditor
278 Вызывает FCustomizableObjectEditorViewportMenuCommands::Register()
279 Вызывает FCustomizableObjectEditorViewportLODCommands::Register()
281 Объявляет — FPreviewScene::ConstructionValues SceneConstructValues;
282 Записывает в SceneConstructValues.bShouldSimulatePhysics значение true
284 Записывает в PreviewScenePtr значение MakeShareable(new FCustomizableObjectPreviewScene(SceneConstructValues))
286 Записывает в ViewportWidget значение SNew(SCustomizableObjectEditorViewport, PreviewScenePtr.ToSharedRef(), SharedThis(this), WeakEditor)
288 Записывает в LevelViewportClient значение StaticCastSharedPtr<FCustomizableObjectEditorViewportClient>(ViewportWidget->GetViewportClient())
290 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ BuildToolBar() ] +SVerticalBox::Slot() .FillHeight(1) [ ViewportWidget.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ScrubPanel, SMutableScrubPanel, LevelViewportClient.ToSharedRef()) ] ]
310 Вызывает BindCommands()
```

<a id="sym-523732"></a>

## SCustomizableObjectEditorViewportTabBody::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 314 · function

```
void SCustomizableObjectEditorViewportTabBody::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 314–351

```
316 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
319 Вызывает PreviewScenePtr->GetWorld()->Tick(LEVELTICK_All, InDeltaTime)
321 Объявляет — const TMap<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& PreviewSkeletalMeshComponents = LevelViewportClient->GetPreviewMeshComponents();
324 Если (PreviewSkeletalMeshComponents.Num()>0)
326   Вызывает MaterialNames.Empty()
328   Перебор — for (TPair<FName,TWeakObjectPtr<UDebugSkelMeshComponent>> Entry : PreviewSkeletalMeshComponents)
330     Если (!Entry.Value.IsValid())
332       Переходит к следующей итерации — continue;
335     Объявляет — const TArray<UMaterialInterface*> Materials = Entry.Value->GetMaterials();
336     Перебор — for (UMaterialInterface* m : Materials)
338       Если (m)
340         Объявляет — const UMaterial* BaseMaterial = m->GetBaseMaterial();
341         Вызывает MaterialNames.Add(MakeShareable(new FString(BaseMaterial->GetName())))
346 Иначе
348   Вызывает MaterialNames.Empty()
```

<a id="sym-523733"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 354 · function

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & ClipPlainNode) const
```

AST · строки 354–358

```
356 Вызывает SetTransformWidgetVisibility(EVisibility::Visible)
357 Вызывает LevelViewportClient->ShowGizmoClipMorph(ClipPlainNode)
```

<a id="sym-523734"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 361 · function

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoClipMorph() const
```

AST · строки 361–365

```
363 Вызывает SetTransformWidgetVisibility(EVisibility::Hidden)
364 Вызывает LevelViewportClient->HideGizmoClipMorph()
```

<a id="sym-523735"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 368 · function

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMesh(UCustomizableObjectNode & Node,FTransform * Transform,UObject & ClipMesh,int32 LODIndex,int32 SectionIndex,int32 MaterialSlotIndex) const
```

AST · строки 368–372

```
370 Вызывает SetTransformWidgetVisibility(EVisibility::Visible)
371 Вызывает LevelViewportClient->ShowGizmoClipMesh(Node, Transform, ClipMesh, LODIndex, SectionIndex, MaterialSlotIndex)
```

<a id="sym-523736"></a>

## SCustomizableObjectEditorViewportTabBody::SetTransformWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 375 · function

```
void SCustomizableObjectEditorViewportTabBody::SetTransformWidgetVisibility(const EVisibility NewVisibilityState) const
```

AST · строки 375–381

```
377 Если (const TSharedPtr<SWidget> Toolbar = ViewportToolbarTransformWidget.Pin())
379   Вызывает Toolbar->SetVisibility(NewVisibilityState)
```

<a id="sym-523737"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 384 · function

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoClipMesh() const
```

AST · строки 384–389

```
386 Вызывает SetTransformWidgetVisibility(EVisibility::Hidden)
388 Вызывает LevelViewportClient->HideGizmoClipMesh()
```

<a id="sym-523738"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 392 · function

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoProjector(const FWidgetLocationDelegate & WidgetLocationDelegate,const FOnWidgetLocationChangedDelegate & OnWidgetLocationChangedDelegate,const FWidgetDirectionDelegate & WidgetDirectionDelegate,const FOnWidgetDirectionChangedDelegate & OnWidgetDirectionChangedDelegate,const FWidgetUpDelegate & WidgetUpDelegate,const FOnWidgetUpChangedDelegate & OnWidgetUpChangedDelegate,const FWidgetScaleDelegate & WidgetScaleDelegate,const FOnWidgetScaleChangedDelegate & OnWidgetScaleChangedDelegate,const FWidgetAngleDelegate & WidgetAngleDelegate,const FProjectorTypeDelegate & ProjectorTypeDelegate,const FWidgetColorDelegate & WidgetColorDelegate,const FWidgetTrackingStartedDelegate & WidgetTrackingStartedDelegate) const
```

AST · строки 392–412

```
402 Вызывает SetTransformWidgetVisibility(EVisibility::Visible)
404 Вызывает LevelViewportClient->ShowGizmoProjector(WidgetLocationDelegate, OnWidgetLocationChangedDelegate, WidgetDirectionDelegate, OnWidgetDirectionChangedDelegate, WidgetUpDelegate, OnWidgetUpChangedDelegate, WidgetScaleDelegate, OnWidgetScaleChangedDelegate, WidgetAngleDelegate, ProjectorTypeDelegate, WidgetColorDelegate, WidgetTrackingStartedDelegate)
```

<a id="sym-523739"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 415 · function

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoProjector() const
```

AST · строки 415–420

```
417 Вызывает SetTransformWidgetVisibility(EVisibility::Hidden)
419 Вызывает LevelViewportClient->HideGizmoProjector()
```

<a id="sym-523740"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 423 · function

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoLight(ULightComponent & SelectedLight) const
```

AST · строки 423–428

```
425 Вызывает SetTransformWidgetVisibility(EVisibility::Visible)
427 Вызывает LevelViewportClient->ShowGizmoLight(SelectedLight)
```

<a id="sym-523741"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 431 · function

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoLight() const
```

AST · строки 431–436

```
433 Вызывает SetTransformWidgetVisibility(EVisibility::Hidden)
435 Вызывает LevelViewportClient->HideGizmoLight()
```

<a id="sym-523742"></a>

## SCustomizableObjectEditorViewportTabBody::CreatePreviewActor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 439 · function

```
void SCustomizableObjectEditorViewportTabBody::CreatePreviewActor(const TWeakObjectPtr<UCustomizableObjectInstance> & InInstance)
```

AST · строки 439–444

```
441 Вызывает LevelViewportClient->CreatePreviewActor(InInstance)
443 Записывает в LODSelection значение 0
```

<a id="sym-523743"></a>

## SCustomizableObjectEditorViewportTabBody::IsVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 447 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает ViewportWidget.IsValid()
```

<a id="sym-523744"></a>

## SCustomizableObjectEditorViewportTabBody::OnSetPlaybackSpeed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 453 · function

```
void SCustomizableObjectEditorViewportTabBody::OnSetPlaybackSpeed(int32 PlaybackSpeedMode)
```

AST · строки 453–456

```
455 Вызывает LevelViewportClient->SetPlaybackSpeedMode(static_cast<EMutableAnimationPlaybackSpeeds::Type>(PlaybackSpeedMode))
```

<a id="sym-523745"></a>

## SCustomizableObjectEditorViewportTabBody::IsPlaybackSpeedSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 459 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsPlaybackSpeedSelected(int32 PlaybackSpeedMode)
```

AST · строки 459–462

```
461 Возвращает PlaybackSpeedMode == LevelViewportClient->GetPlaybackSpeedMode()
```

<a id="sym-523746"></a>

## SCustomizableObjectEditorViewportTabBody::BindCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 465 · function

```
void SCustomizableObjectEditorViewportTabBody::BindCommands()
```

AST · строки 465–680

```
467 Объявляет — FUICommandList& CommandList = *UICommandList;
469 Объявляет — const FCustomizableObjectEditorViewportCommands& Commands = FCustomizableObjectEditorViewportCommands::Get();
472 Объявляет — TSharedRef<FCustomizableObjectEditorViewportClient> EditorViewportClientRef = LevelViewportClient.ToSharedRef();
474 Вызывает CommandList.MapAction( Commands.SetCameraLock, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetCameraLock ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsCameraLocked ) )
480 Вызывает CommandList.MapAction( Commands.SetDrawUVs, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetDrawUVOverlay ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsSetDrawUVOverlayChecked ) )
486 Вызывает CommandList.MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::UpdateShowGridFromButton), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsShowGridChecked ) )
492 Вызывает CommandList.MapAction( Commands.SetShowSky, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::UpdateShowSkyFromButton), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsShowSkyChecked))
498 Вызывает CommandList.MapAction( Commands.SetShowBounds, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetShowBounds ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsSetShowBoundsChecked ) )
504 Вызывает CommandList.MapAction( Commands.SetShowCollision, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetShowCollision ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsSetShowCollisionChecked ) )
511 Вызывает CommandList.MapAction( Commands.BakeInstance, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::BakeInstance), FCanExecuteAction(), FIsActionChecked())
518 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EMutableAnimationPlaybackSpeeds::NumPlaybackSpeeds); ++Index)
520   Вызывает CommandList.MapAction( Commands.PlaybackSpeedCommands[Index], FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::OnSetPlaybackSpeed, Index), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsPlaybackSpeedSelected, Index))
528 Объявляет — const FCustomizableObjectEditorViewportLODCommands& ViewportLODMenuCommands = FCustomizableObjectEditorViewportLODCommands::Get();
531 Вызывает CommandList.MapAction( ViewportLODMenuCommands.LODAuto, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::OnSetLODModel, 0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsLODModelSelected, 0))
538 Вызывает CommandList.MapAction( ViewportLODMenuCommands.LOD0, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::OnSetLODModel, 1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsLODModelSelected, 1))
544 Вызывает CommandList.MapAction( ViewportLODMenuCommands.TranslateMode, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged, UE::Widget::WM_Translate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState, UE::Widget::WM_Translate))
550 Вызывает CommandList.MapAction( ViewportLODMenuCommands.RotateMode, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged, UE::Widget::WM_Rotate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState, UE::Widget::WM_Rotate))
556 Вызывает CommandList.MapAction( ViewportLODMenuCommands.ScaleMode, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged, UE::Widget::WM_Scale), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState, UE::Widget::WM_Scale))
562 Вызывает CommandList.MapAction( ViewportLODMenuCommands.RotationGridSnap, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::RotationGridSnapClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::RotationGridSnapIsChecked) )
569 Вызывает CommandList.MapAction( ViewportLODMenuCommands.HighResScreenshot, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::OnTakeHighResScreenshot), FCanExecuteAction() )
576 Вызывает CommandList.MapAction( ViewportLODMenuCommands.OrbitalCamera, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::SetCameraMode, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsCameraModeActive,0) )
584 Вызывает CommandList.MapAction( ViewportLODMenuCommands.FreeCamera, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::SetCameraMode, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsCameraModeActive,1) )
592 Вызывает CommandList.MapAction( ViewportLODMenuCommands.ShowBones, FExecuteAction::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::SetShowBones), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::IsShowingBones) )
599 Объявляет — const FEditorViewportCommands& ViewportCommands = FEditorViewportCommands::Get();
602 Вызывает CommandList.MapAction( ViewportCommands.Perspective, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_Perspective), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_Perspective))
608 Вызывает CommandList.MapAction( ViewportCommands.Front, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_OrthoNegativeYZ), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_OrthoNegativeYZ))
614 Вызывает CommandList.MapAction( ViewportCommands.Left, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_OrthoNegativeXZ), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_OrthoNegativeXZ))
620 Вызывает CommandList.MapAction( ViewportCommands.Top, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_OrthoXY), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_OrthoXY))
626 Вызывает CommandList.MapAction( ViewportCommands.Back, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_OrthoYZ), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_OrthoYZ))
632 Вызывает CommandList.MapAction( ViewportCommands.Right, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_OrthoXZ), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_OrthoXZ))
638 Вызывает CommandList.MapAction( ViewportCommands.Bottom, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::SetViewportType, LVT_OrthoNegativeXY), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsActiveViewportType, LVT_OrthoNegativeXY))
643 Вызывает CommandList.MapAction( Commands.ShowDisplayInfo, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::OnShowDisplayInfo), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsShowingMeshInfo))
649 Вызывает CommandList.MapAction( Commands.EnableClothSimulation, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::OnEnableClothSimulation), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsClothSimulationEnabled))
655 Вызывает CommandList.MapAction( Commands.DebugDrawPhysMeshWired, FExecuteAction::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::OnDebugDrawPhysMeshWired), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsDebugDrawPhysMeshWired))
661 Вызывает CommandList.MapAction( Commands.SetShowNormals, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::ToggleShowNormals), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsSetShowNormalsChecked))
667 Вызывает CommandList.MapAction( Commands.SetShowTangents, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::ToggleShowTangents), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsSetShowTangentsChecked))
673 Вызывает CommandList.MapAction( Commands.SetShowBinormals, FExecuteAction::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::ToggleShowBinormals), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FCustomizableObjectEditorViewportClient::IsSetShowBinormalsChecked))
```

<a id="sym-523747"></a>

## SCustomizableObjectEditorViewportTabBody::OnTakeHighResScreenshot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 683 · function

```
void SCustomizableObjectEditorViewportTabBody::OnTakeHighResScreenshot()
```

AST · строки 683–691

```
686 Объявляет — TMap<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Comps = LevelViewportClient->GetPreviewMeshComponents();
687 Если (!Comps.IsEmpty())
689   Записывает в CustomizableObjectHighresScreenshot значение SCustomizableObjectHighresScreenshot::OpenDialog(ViewportWidget->GetSceneViewport(), LevelViewportClient, Comps.FindArbitraryElement()->Value.Get(), PreviewScenePtr)
```

<a id="sym-523748"></a>

## SCustomizableObjectEditorViewportTabBody::SetCameraMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 694 · function

```
void SCustomizableObjectEditorViewportTabBody::SetCameraMode(bool Value)
```

Передаёт управление LevelViewportClient->SetCameraMode с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает LevelViewportClient->SetCameraMode(Value)
```

<a id="sym-523749"></a>

## SCustomizableObjectEditorViewportTabBody::IsCameraModeActive

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 700 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsCameraModeActive(int Value)
```

AST · строки 700–704

```
702 Объявляет — bool IsOrbitalCemareaActive = LevelViewportClient->IsOrbitalCameraActive();
703 Возвращает (Value == 0) ? IsOrbitalCemareaActive : !IsOrbitalCemareaActive
```

<a id="sym-523750"></a>

## SCustomizableObjectEditorViewportTabBody::SetDrawDefaultUVMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 707 · function

```
void SCustomizableObjectEditorViewportTabBody::SetDrawDefaultUVMaterial()
```

AST · строки 707–728

```
709 Вызывает GenerateUVSectionOptions()
710 Вызывает GenerateUVChannelOptions()
712 Если (!SelectedUVSection || !SelectedUVChannel)
715   Вызывает LevelViewportClient->SetDrawUV(NAME_None, -1, -1, -1)
717 Иначе
719   Объявляет — const int32 SectionOptionIndex = UVSectionOptionString.IndexOfByKey(SelectedUVSection);
720   Вызывает check(SectionOptionIndex != INDEX_NONE)
721   Объявляет — const FSection& Section = UVSectionOption[SectionOptionIndex];
723   Объявляет — const int32 UVIndex = UVChannelOptionString.IndexOfByKey(SelectedUVChannel);
724   Вызывает check(UVIndex != INDEX_NONE)
726   Вызывает LevelViewportClient->SetDrawUV(Section.ComponentName, Section.LODIndex, Section.SectionIndex, UVIndex)
```

<a id="sym-523751"></a>

## SCustomizableObjectEditorViewportTabBody::SetShowBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 731 · function

```
void SCustomizableObjectEditorViewportTabBody::SetShowBones()
```

Передаёт управление LevelViewportClient->SetShowBones без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает LevelViewportClient->SetShowBones()
```

<a id="sym-523752"></a>

## SCustomizableObjectEditorViewportTabBody::IsShowingBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 737 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsShowingBones()
```

Возвращает результат LevelViewportClient->IsShowingBones без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает LevelViewportClient->IsShowingBones()
```

<a id="sym-523753"></a>

## SCustomizableObjectEditorViewportTabBody::BuildToolBar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 743 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportTabBody::BuildToolBar()
```

AST · строки 743–770

```
745 Объявляет — FSlimHorizontalToolBarBuilder CommandToolbarBuilder(UICommandList, FMultiBoxCustomization::None);
747 Вызывает CommandToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportCommands::Get().SetShowGrid)
748 Вызывает CommandToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportCommands::Get().SetShowSky)
750 Вызывает CommandToolbarBuilder.BeginSection("Material UVs")
752 Вызывает CommandToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportCommands::Get().SetDrawUVs)
754 Вызывает CommandToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SCustomizableObjectEditorViewportTabBody::GenerateUVMaterialOptionsMenuContent), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(), true)
762 Вызывает CommandToolbarBuilder.EndSection()
765 Вызывает CommandToolbarBuilder.BeginSection("Utilities")
766 Вызывает CommandToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportCommands::Get().BakeInstance)
767 Вызывает CommandToolbarBuilder.EndSection()
769 Возвращает CommandToolbarBuilder.MakeWidget()
```

<a id="sym-523754"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVMaterialOptionsMenuContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 773 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportTabBody::GenerateUVMaterialOptionsMenuContent()
```

AST · строки 773–802

```
775 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
776 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
777 Вызывает MenuBuilder.BeginSection("ShowUV")
780 Вызывает GenerateUVSectionOptions()
782 Записывает в UVSectionOptionCombo значение SNew(STextComboBox) .OptionsSource(&UVSectionOptionString) .InitiallySelectedItem(SelectedUVSection) .OnSelectionChanged(this, &SCustomizableObjectEditorViewportTabBody::OnSectionChanged)
788 Вызывает GenerateUVChannelOptions()
790 Записывает в UVChannelOptionCombo значение SNew(STextComboBox) .OptionsSource(&UVChannelOptionString) .InitiallySelectedItem(SelectedUVChannel) .OnSelectionChanged(this, &SCustomizableObjectEditorViewportTabBody::OnUVChannelChanged)
795 Вызывает MenuBuilder.AddWidget(UVSectionOptionCombo.ToSharedRef(), FText::FromString(TEXT("Section")))
796 Вызывает MenuBuilder.AddWidget(UVChannelOptionCombo.ToSharedRef(), FText::FromString(TEXT("UV Channel")))
799 Вызывает MenuBuilder.EndSection()
801 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-523755"></a>

## SCustomizableObjectEditorViewportTabBody::ShowStateTestData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 805 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportTabBody::ShowStateTestData()
```

AST · строки 805–818

```
807 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
808 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
810 Вызывает MenuBuilder.BeginSection("Objects to include")
812 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorViewportCommands::Get().StateChangeShowData)
813 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorViewportCommands::Get().StateChangeShowGeometryData)
815 Вызывает MenuBuilder.EndSection()
817 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-523756"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 821 · function

```
void SCustomizableObjectEditorViewportTabBody::GenerateUVSectionOptions()
```

AST с фрагментами · строки 821–886

```
823 Операция — ON_SCOPE_EXIT { if (UVSectionOptionCombo) { UVSectionOptionCombo->RefreshOptions(); UVSectionOptionCombo->SetSelectedItem(SelectedUVSection); } }
832 Вызывает UVSectionOptionString.Empty()
833 Вызывает UVSectionOption.Empty()
835 Объявляет — TMap<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Comps = LevelViewportClient->GetPreviewMeshComponents();
836 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : Comps)
838   Объявляет — const TWeakObjectPtr<UDebugSkelMeshComponent>& PreviewSkeletalMeshComponent = Entry.Value;
840   Если (PreviewSkeletalMeshComponent.IsValid() && PreviewSkeletalMeshComponent->GetSkinnedAsset() != nullptr && PreviewSkeletalMeshComponent->GetSkinnedAsset()->GetResourceForRendering() != nullptr)
842     Объявляет — const TArray<UMaterialInterface*> Materials = PreviewSkeletalMeshComponent->GetMaterials();
843     Объявляет — const FSkeletalMeshRenderData* MeshRes = PreviewSkeletalMeshComponent->GetSkinnedAsset()->GetResourceForRendering();
844     Цикл — for (int32 LODIndex = 0; LODIndex < MeshRes->LODRenderData.Num(); ++LODIndex)
846       Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshRes->LODRenderData[LODIndex].RenderSections.Num(); ++SectionIndex)
848         Объявляет — const FSkelMeshRenderSection& Section = MeshRes->LODRenderData[LODIndex].RenderSections[SectionIndex];
850         Объявляет — FString BaseMaterialName = FString::Printf(TEXT("Section %i"), SectionIndex);
852         Если (Materials.IsValidIndex(Section.MaterialIndex))
854           Если (UMaterialInterface* MaterialInterface = Materials[Section.MaterialIndex])
856             Если (const UMaterial* BaseMaterial = MaterialInterface->GetBaseMaterial())
858               Обновляет BaseMaterialName операцией += с " - " + BaseMaterial->GetName()
863         Вызывает UVSectionOptionString.Add(MakeShared<FString>(BaseMaterialName))
865         Объявляет — FSection SectionOption;
866         Записывает в SectionOption.ComponentName значение Entry.Key
867         Записывает в SectionOption.SectionIndex значение SectionIndex
868         Записывает в SectionOption.LODIndex значение LODIndex
870         Вызывает UVSectionOption.Add(SectionOption)
876 Если (SelectedUVSection)
878   Если (const TSharedPtr<FString>* Result = UVSectionOptionString.FindByPredicate([this](const TSharedPtr<FString>& Other){ return *SelectedUVSection == *Other; }))
880     Записывает в SelectedUVSection значение *Result
881     Завершает вызов без значения
885 Записывает в SelectedUVSection значение UVSectionOptionString.IsEmpty() ? nullptr : UVSectionOptionString[0]
```

<a id="sym-523757"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVSectionOptions::__anon403c0e340102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 878 · function

```
SCustomizableObjectEditorViewportTabBody::GenerateUVSectionOptions::__anon403c0e340102(const TSharedPtr<FString>& Other)
```

Лямбда AST · строки 878–878

```
878 Захват лямбды — [this]
878 Возвращает *SelectedUVSection == *Other
```

<a id="sym-523758"></a>

## SCustomizableObjectEditorViewportTabBody::OnSectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 889 · function

```
void SCustomizableObjectEditorViewportTabBody::OnSectionChanged(TSharedPtr<FString> Selected,ESelectInfo::Type SelectInfo)
```

AST · строки 889–920

```
891 Записывает в SelectedUVSection значение Selected
894 Вызывает GenerateUVChannelOptions()
897 Записывает в SelectedUVChannel значение UVChannelOptionString.IsEmpty() ? nullptr : UVChannelOptionString[0]
898 Вызывает UVChannelOptionCombo->SetSelectedItem(SelectedUVChannel)
900 Если (!LevelViewportClient)
902   Завершает вызов без значения
905 Если (SelectedUVSection)
907   Объявляет — const int32 SectionOptionIndex = UVSectionOptionString.IndexOfByKey(SelectedUVSection);
908   Вызывает check(SectionOptionIndex != INDEX_NONE)
909   Объявляет — const FSection& Section = UVSectionOption[SectionOptionIndex];
911   Объявляет — const int32 UVIndex = UVChannelOptionString.IndexOfByKey(SelectedUVChannel);
912   Вызывает check(UVIndex != INDEX_NONE)
914   Вызывает LevelViewportClient->SetDrawUV(Section.ComponentName, Section.LODIndex, Section.SectionIndex, UVIndex)
916 Иначе
918   Вызывает LevelViewportClient->SetDrawUV(NAME_None, -1, -1, -1)
```

<a id="sym-523759"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVChannelOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 923 · function

```
void SCustomizableObjectEditorViewportTabBody::GenerateUVChannelOptions()
```

AST с фрагментами · строки 923–971

```
925 Операция — ON_SCOPE_EXIT { if (UVChannelOptionCombo) { UVChannelOptionCombo->RefreshOptions(); UVChannelOptionCombo->SetSelectedItem(SelectedUVChannel); } }
934 Вызывает UVChannelOptionString.Empty()
936 Если (!SelectedUVSection)
938   Записывает в SelectedUVChannel значение nullptr
939   Завершает вызов без значения
942 Объявляет — const int32 Index = UVSectionOptionString.IndexOfByKey(SelectedUVSection);
943 Вызывает check(Index != INDEX_NONE)
944 Объявляет — const FSection& Section = UVSectionOption[Index];
946 Объявляет — TMap<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Comps = LevelViewportClient->GetPreviewMeshComponents();
947 Объявляет — const TWeakObjectPtr<UDebugSkelMeshComponent>* PreviewSkeletalMeshComponent = Comps.Find(Section.ComponentName);
949 Если (PreviewSkeletalMeshComponent && PreviewSkeletalMeshComponent->IsValid() && (*PreviewSkeletalMeshComponent)->GetSkinnedAsset() != nullptr && (*PreviewSkeletalMeshComponent)->GetSkinnedAsset()->GetResourceForRendering() != nullptr)
952   Объявляет — const FSkeletalMeshRenderData* MeshRes = (*PreviewSkeletalMeshComponent)->GetSkinnedAsset()->GetResourceForRendering();
954   Объявляет — const int32 UVChannels = MeshRes->LODRenderData[Section.LODIndex].GetNumTexCoords();
955   Цикл — for (int32 UVChan = 0; UVChan < UVChannels; ++UVChan)
957     Вызывает UVChannelOptionString.Add(MakeShareable(new FString(FString::FromInt(UVChan))))
961 Если (SelectedUVChannel)
963   Если (const TSharedPtr<FString>* Result = UVChannelOptionString.FindByPredicate([this](const TSharedPtr<FString>& Other) { return *SelectedUVChannel == *Other; }))
965     Записывает в SelectedUVChannel значение *Result
966     Завершает вызов без значения
970 Записывает в SelectedUVChannel значение UVChannelOptionString.IsEmpty() ? nullptr : UVChannelOptionString[0]
```

<a id="sym-523760"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVChannelOptions::__anon403c0e340202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 963 · function

```
SCustomizableObjectEditorViewportTabBody::GenerateUVChannelOptions::__anon403c0e340202(const TSharedPtr<FString>& Other)
```

Лямбда AST · строки 963–963

```
963 Захват лямбды — [this]
963 Возвращает *SelectedUVChannel == *Other
```

<a id="sym-523761"></a>

## SCustomizableObjectEditorViewportTabBody::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 974 · function

```
void SCustomizableObjectEditorViewportTabBody::OnUVChannelChanged(TSharedPtr<FString> Selected,ESelectInfo::Type SelectInfo)
```

AST · строки 974–998

```
976 Записывает в SelectedUVChannel значение Selected
978 Если (!LevelViewportClient)
980   Завершает вызов без значения
983 Если (SelectedUVChannel)
985   Объявляет — const int32 SectionOptionIndex = UVSectionOptionString.IndexOfByKey(SelectedUVSection);
986   Вызывает check(SectionOptionIndex != INDEX_NONE)
987   Объявляет — const FSection& Section = UVSectionOption[SectionOptionIndex];
989   Объявляет — const int32 UVIndex = UVChannelOptionString.IndexOfByKey(SelectedUVChannel);
990   Вызывает check(UVIndex != INDEX_NONE)
992   Вызывает LevelViewportClient->SetDrawUV(Section.ComponentName, Section.LODIndex, Section.SectionIndex, UVIndex)
994 Иначе
996   Вызывает LevelViewportClient->SetDrawUV(NAME_None, -1, -1, -1)
```

<a id="sym-523762"></a>

## SCustomizableObjectEditorViewportTabBody::OnDrop

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1001 · function

```
FReply SCustomizableObjectEditorViewportTabBody::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1001–1019

```
1003 Если (FAssetDragDropOp* DragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>().Get())
1005   Если (DragDropOp->GetAssets().Num())
1008     Объявляет — UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(UE::Mutable::Private::LoadObject(DragDropOp->GetAssets()[0]));
1009     Если (AnimationAsset)
1011       Вызывает FObjectEditorUtils::SetPropertyValue(WeakEditor.Pin()->GetCustomSettings(), GET_MEMBER_NAME_CHECKED(UCustomSettings, Animation), AnimationAsset)
1013       Возвращает FReply::Handled()
1018 Возвращает FReply::Unhandled()
```

<a id="sym-523763"></a>

## SCustomizableObjectEditorViewportTabBody::GetLODModelCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1022 · function

```
int32 SCustomizableObjectEditorViewportTabBody::GetLODModelCount() const
```

AST · строки 1022–1037

```
1024 Объявляет — int32 LODModelCount = 0;
1026 Объявляет — TMap<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Comps = LevelViewportClient->GetPreviewMeshComponents();
1027 Перебор — for (const TPair<FName,TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : Comps)
1029   Если (Entry.Value.IsValid() && Entry.Value->GetSkinnedAsset())
1031     Объявляет — const TIndirectArray<FSkeletalMeshLODRenderData>& LODModels = Entry.Value->GetSkinnedAsset()->GetResourceForRendering()->LODRenderData;
1032     Записывает в LODModelCount значение FMath::Max(LODModelCount, LODModels.Num())
1036 Возвращает LODModelCount
```

<a id="sym-523764"></a>

## SCustomizableObjectEditorViewportTabBody::IsLODModelSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1039 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsLODModelSelected(int32 LODSelectionType) const
```

Результат определяет оператор == для левого операнда LODSelection и правого операнда LODSelectionType.

AST · строки 1039–1042

```
1041 Возвращает LODSelection == LODSelectionType
```

<a id="sym-523765"></a>

## SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1045 · function

```
void SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged(const UE::Widget::EWidgetMode Mode)
```

AST · строки 1045–1048

```
1047 Вызывает GetViewportClient()->SetWidgetMode(Mode)
```

<a id="sym-523766"></a>

## SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1051 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState(const UE::Widget::EWidgetMode Mode) const
```

AST · строки 1051–1054

```
1053 Возвращает GetViewportClient()->GetWidgetMode() == Mode
```

<a id="sym-523767"></a>

## SCustomizableObjectEditorViewportTabBody::RotationGridSnapClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1057 · function

```
void SCustomizableObjectEditorViewportTabBody::RotationGridSnapClicked()
```

AST · строки 1057–1060

```
1059 Вызывает GUnrealEd->Exec(GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("MODE ROTGRID=%d"), !GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled ? 1 : 0))
```

<a id="sym-523768"></a>

## SCustomizableObjectEditorViewportTabBody::RotationGridSnapIsChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1063 · function

```
bool SCustomizableObjectEditorViewportTabBody::RotationGridSnapIsChecked() const
```

AST · строки 1063–1066

```
1065 Возвращает GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled
```

<a id="sym-523769"></a>

## SCustomizableObjectEditorViewportTabBody::SetRotationGridSize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1069 · function

```
void SCustomizableObjectEditorViewportTabBody::SetRotationGridSize(int32 InIndex,ERotationGridMode InGridMode)
```

Передаёт управление GEditor->SetRotGridSize с аргументами InIndex, InGridMode. Сам вызов записан как отдельная инструкция.

AST · строки 1069–1072

```
1071 Вызывает GEditor->SetRotGridSize(InIndex, InGridMode)
```

<a id="sym-523770"></a>

## SCustomizableObjectEditorViewportTabBody::IsRotationGridSizeChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1075 · function

```
bool SCustomizableObjectEditorViewportTabBody::IsRotationGridSizeChecked(int32 GridSizeIndex,ERotationGridMode GridMode)
```

AST · строки 1075–1079

```
1077 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
1078 Возвращает (ViewportSettings->CurrentRotGridSize == GridSizeIndex) && (ViewportSettings->CurrentRotGridMode == GridMode)
```

<a id="sym-523771"></a>

## SCustomizableObjectEditorViewportTabBody::OnSetLODModel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1082 · function

```
void SCustomizableObjectEditorViewportTabBody::OnSetLODModel(int32 LODSelectionType)
```

AST · строки 1082–1094

```
1084 Записывает в LODSelection значение LODSelectionType
1086 Объявляет — TMap<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Comps = LevelViewportClient->GetPreviewMeshComponents();
1087 Перебор — for (const TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : Comps)
1089   Если (Entry.Value.IsValid())
1091     Вызывает Entry.Value.Get()->SetForcedLOD(LODSelection)
```

<a id="sym-523772"></a>

## SCustomizableObjectEditorViewportTabBody::GetPreviewScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1097 · function

```
TSharedPtr<FCustomizableObjectPreviewScene> SCustomizableObjectEditorViewportTabBody::GetPreviewScene() const
```

AST · строки 1097–1100

```
1099 Возвращает PreviewScenePtr
```

<a id="sym-523773"></a>

## SCustomizableObjectEditorViewportTabBody::GetViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1103 · function

```
TSharedPtr<FCustomizableObjectEditorViewportClient> SCustomizableObjectEditorViewportTabBody::GetViewportClient() const
```

AST · строки 1103–1106

```
1105 Возвращает LevelViewportClient
```

<a id="sym-523774"></a>

## SCustomizableObjectEditorViewportTabBody::SetViewportToolbarTransformWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1109 · function

```
void SCustomizableObjectEditorViewportTabBody::SetViewportToolbarTransformWidget(TWeakPtr<class SWidget> InTransformWidget)
```

Выполняет присваивание ViewportToolbarTransformWidget из InTransformWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1109–1112

```
1111 Записывает в ViewportToolbarTransformWidget значение InTransformWidget
```

<a id="sym-523775"></a>

## SCustomizableObjectEditorViewportTabBody::SetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.cpp, строка 1115 · function

```
void SCustomizableObjectEditorViewportTabBody::SetCustomizableObject(UCustomizableObject * CustomizableObjectParameter)
```

Передаёт управление LevelViewportClient->SetCustomizableObject с аргументами CustomizableObjectParameter. Сам вызов записан как отдельная инструкция.

AST · строки 1115–1118

```
1117 Вызывает LevelViewportClient->SetCustomizableObject(CustomizableObjectParameter)
```

<a id="sym-523776"></a>

## SCustomizableObjectEditorViewport::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 44 · function

```
SCustomizableObjectEditorViewport::SLATE_BEGIN_ARGS(SCustomizableObjectEditorViewport)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-523777"></a>

## SCustomizableObjectEditorViewport::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 45 · prototype

```
SCustomizableObjectEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523778"></a>

## SCustomizableObjectEditorViewport::MakeEditorViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 53 · prototype

```
TSharedRef<FEditorViewportClient> SCustomizableObjectEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0524.md#sym-523721)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-523779"></a>

## SCustomizableObjectEditorViewport::PopulateViewportOverlays

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 54 · prototype

```
void SCustomizableObjectEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0524.md#sym-523723)

<a id="sym-523780"></a>

## SCustomizableObjectEditorViewport::GetSceneViewport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 57 · prototype

```
TSharedPtr<FSceneViewport> & SCustomizableObjectEditorViewport::GetSceneViewport()
```

[Разбор связанной реализации](symbols-0524.md#sym-523722)

<a id="sym-523781"></a>

## SCustomizableObjectEditorViewport::OnUndoRedo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 61 · prototype

```
void SCustomizableObjectEditorViewport::OnUndoRedo()
```

[Разбор связанной реализации](symbols-0524.md#sym-523730)

Комментарий исходника

```
Handle undo/redo by refreshing the viewport
```

<a id="sym-523782"></a>

## SCustomizableObjectEditorViewport::GetShowCompileErrorOverlay

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 63 · prototype

```
EVisibility SCustomizableObjectEditorViewport::GetShowCompileErrorOverlay() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523724)

<a id="sym-523783"></a>

## SCustomizableObjectEditorViewport::GetCompileErrorOverlayText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 65 · prototype

```
FText SCustomizableObjectEditorViewport::GetCompileErrorOverlayText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523725)

<a id="sym-523784"></a>

## SCustomizableObjectEditorViewport::GetWarningText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 67 · prototype

```
FText SCustomizableObjectEditorViewport::GetWarningText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523726)

<a id="sym-523785"></a>

## SCustomizableObjectEditorViewport::GetWarningTextVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 69 · prototype

```
EVisibility SCustomizableObjectEditorViewport::GetWarningTextVisibility() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523727)

<a id="sym-523786"></a>

## SCustomizableObjectEditorViewport::GetMeshInfoText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 71 · prototype

```
FText SCustomizableObjectEditorViewport::GetMeshInfoText() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523728)

<a id="sym-523787"></a>

## SCustomizableObjectEditorViewport::GetMeshInfoTextVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 73 · prototype

```
EVisibility SCustomizableObjectEditorViewport::GetMeshInfoTextVisibility() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523729)

<a id="sym-523788"></a>

## SCustomizableObjectEditorViewportTabBody::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 97 · function

```
SCustomizableObjectEditorViewportTabBody::SLATE_BEGIN_ARGS(SCustomizableObjectEditorViewportTabBody)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-523789"></a>

## SCustomizableObjectEditorViewportTabBody::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 98 · prototype

```
SCustomizableObjectEditorViewportTabBody::SLATE_ARGUMENT(TWeakPtr<class ICustomizableObjectInstanceEditor>,CustomizableObjectEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-523790"></a>

## SCustomizableObjectEditorViewportTabBody::OnDrop

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 103 · prototype

```
FReply SCustomizableObjectEditorViewportTabBody::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0524.md#sym-523762)

<a id="sym-523791"></a>

## SCustomizableObjectEditorViewportTabBody::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 106 · prototype

```
void SCustomizableObjectEditorViewportTabBody::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0524.md#sym-523732)

Комментарий исходника

```
SWidget interface
```

<a id="sym-523792"></a>

## SCustomizableObjectEditorViewportTabBody::GetCommandList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 112 · function

```
const TSharedPtr<FUICommandList> & SCustomizableObjectEditorViewportTabBody::GetCommandList() const
```

Границы Ctags · строки 112–112

```
112 Возвращает UICommandList
```

<a id="sym-523793"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 115 · prototype

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & ClipPlainNode) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523733)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523794"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 118 · prototype

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoClipMorph() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523734)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523795"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 121 · prototype

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoClipMesh(UCustomizableObjectNode & Node,FTransform * Transform,UObject & ClipMesh,int32 LODIndex,int32 SectionIndex,int32 MaterialSlotIndex) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523735)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523796"></a>

## SCustomizableObjectEditorViewportTabBody::SetTransformWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 123 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetTransformWidgetVisibility(const EVisibility NewVisibilityState) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523736)

<a id="sym-523797"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 126 · prototype

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoClipMesh() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523737)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523798"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 129 · prototype

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoProjector(const FWidgetLocationDelegate & WidgetLocationDelegate,const FOnWidgetLocationChangedDelegate & OnWidgetLocationChangedDelegate,const FWidgetDirectionDelegate & WidgetDirectionDelegate,const FOnWidgetDirectionChangedDelegate & OnWidgetDirectionChangedDelegate,const FWidgetUpDelegate & WidgetUpDelegate,const FOnWidgetUpChangedDelegate & OnWidgetUpChangedDelegate,const FWidgetScaleDelegate & WidgetScaleDelegate,const FOnWidgetScaleChangedDelegate & OnWidgetScaleChangedDelegate,const FWidgetAngleDelegate & WidgetAngleDelegate,const FProjectorTypeDelegate & ProjectorTypeDelegate,const FWidgetColorDelegate & WidgetColorDelegate,const FWidgetTrackingStartedDelegate & WidgetTrackingStartedDelegate) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523738)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523799"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 140 · prototype

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoProjector() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523739)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523800"></a>

## SCustomizableObjectEditorViewportTabBody::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 143 · prototype

```
void SCustomizableObjectEditorViewportTabBody::ShowGizmoLight(ULightComponent & SelectedLight) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523740)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523801"></a>

## SCustomizableObjectEditorViewportTabBody::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 146 · prototype

```
void SCustomizableObjectEditorViewportTabBody::HideGizmoLight() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523741)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-523802"></a>

## SCustomizableObjectEditorViewportTabBody::BindCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 149 · prototype

```
void SCustomizableObjectEditorViewportTabBody::BindCommands()
```

[Разбор связанной реализации](symbols-0524.md#sym-523746)

Комментарий исходника

```
Binds commands associated with the viewport client.
```

<a id="sym-523803"></a>

## SCustomizableObjectEditorViewportTabBody::BuildToolBar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 150 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportTabBody::BuildToolBar()
```

[Разбор связанной реализации](symbols-0524.md#sym-523753)

<a id="sym-523804"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVMaterialOptionsMenuContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 152 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportTabBody::GenerateUVMaterialOptionsMenuContent()
```

[Разбор связанной реализации](symbols-0524.md#sym-523754)

<a id="sym-523805"></a>

## SCustomizableObjectEditorViewportTabBody::ShowStateTestData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 155 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportTabBody::ShowStateTestData()
```

[Разбор связанной реализации](symbols-0524.md#sym-523755)

Комментарий исходника

```
Callback to show / hide the state and runtime parameter test in the viewport
```

<a id="sym-523806"></a>

## SCustomizableObjectEditorViewportTabBody::CreatePreviewActor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 157 · prototype

```
void SCustomizableObjectEditorViewportTabBody::CreatePreviewActor(const TWeakObjectPtr<UCustomizableObjectInstance> & InInstance)
```

[Разбор связанной реализации](symbols-0524.md#sym-523742)

<a id="sym-523807"></a>

## SCustomizableObjectEditorViewportTabBody::GetLODModelCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 160 · prototype

```
int32 SCustomizableObjectEditorViewportTabBody::GetLODModelCount() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523763)

Комментарий исходника

```
Function to get the number of LOD models associated with the preview skeletal mesh
```

<a id="sym-523808"></a>

## SCustomizableObjectEditorViewportTabBody::IsLODModelSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 163 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsLODModelSelected(int32 LODSelectionType) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523764)

Комментарий исходника

```
LOD model selection checking function
```

<a id="sym-523809"></a>

## SCustomizableObjectEditorViewportTabBody::GetLODSelection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 164 · function

```
int32 SCustomizableObjectEditorViewportTabBody::GetLODSelection() const
```

AST · строки 164–164

```
164 Возвращает LODSelection
```

<a id="sym-523810"></a>

## SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 167 · prototype

```
void SCustomizableObjectEditorViewportTabBody::ProjectorCheckboxStateChanged(UE::Widget::EWidgetMode Mode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523765)

Комментарий исходника

```
Callback for when the projector checkbox changes
```

<a id="sym-523811"></a>

## SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 169 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsProjectorCheckboxState(UE::Widget::EWidgetMode Mode) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523766)

<a id="sym-523812"></a>

## SCustomizableObjectEditorViewportTabBody::RotationGridSnapClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 172 · prototype

```
void SCustomizableObjectEditorViewportTabBody::RotationGridSnapClicked()
```

[Разбор связанной реализации](symbols-0524.md#sym-523767)

Комментарий исходника

```
Called when the rotation grid snap is toggled off and on
```

<a id="sym-523813"></a>

## SCustomizableObjectEditorViewportTabBody::RotationGridSnapIsChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 175 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::RotationGridSnapIsChecked() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523768)

Комментарий исходника

```
Returns whether or not rotation grid snap is enabled
```

<a id="sym-523814"></a>

## SCustomizableObjectEditorViewportTabBody::SetRotationGridSize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 178 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetRotationGridSize(int32 InIndex,ERotationGridMode InGridMode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523769)

Комментарий исходника

```
Sets the rotation grid size
```

<a id="sym-523815"></a>

## SCustomizableObjectEditorViewportTabBody::IsRotationGridSizeChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 181 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsRotationGridSizeChecked(int32 GridSizeIndex,ERotationGridMode GridMode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523770)

Комментарий исходника

```
Checks to see if the specified rotation grid angle is the current rotation grid angle
```

<a id="sym-523816"></a>

## SCustomizableObjectEditorViewportTabBody::OnSetLODModel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 184 · prototype

```
void SCustomizableObjectEditorViewportTabBody::OnSetLODModel(int32 LODSelectionType)
```

[Разбор связанной реализации](symbols-0524.md#sym-523771)

Комментарий исходника

```
Function to set LOD model selection
```

<a id="sym-523817"></a>

## SCustomizableObjectEditorViewportTabBody::GetPreviewScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 187 · prototype

```
TSharedPtr<FCustomizableObjectPreviewScene> SCustomizableObjectEditorViewportTabBody::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523772)

Комментарий исходника

```
Getter of PreviewScenePtr
```

<a id="sym-523818"></a>

## SCustomizableObjectEditorViewportTabBody::GetViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 189 · prototype

```
TSharedPtr<FCustomizableObjectEditorViewportClient> SCustomizableObjectEditorViewportTabBody::GetViewportClient() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523773)

<a id="sym-523819"></a>

## SCustomizableObjectEditorViewportTabBody::SetViewportToolbarTransformWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 195 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetViewportToolbarTransformWidget(TWeakPtr<class SWidget> TransformWidget)
```

[Разбор связанной реализации](symbols-0524.md#sym-523774)

Комментарий исходника

```
void SetEditorTransformViewportToolbar(TWeakPtr<class SCustomizableObjectEditorTransformViewportToolbar> EditorTransformViewportToolbarParam);
```

<a id="sym-523820"></a>

## SCustomizableObjectEditorViewportTabBody::SetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 198 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetCustomizableObject(UCustomizableObject * CustomizableObjectParameter)
```

[Разбор связанной реализации](symbols-0524.md#sym-523775)

Комментарий исходника

```
Setter of CustomizableObject
```

<a id="sym-523821"></a>

## SCustomizableObjectEditorViewportTabBody::OnTakeHighResScreenshot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 201 · prototype

```
void SCustomizableObjectEditorViewportTabBody::OnTakeHighResScreenshot()
```

[Разбор связанной реализации](symbols-0524.md#sym-523747)

Комментарий исходника

```
Called to bring up the screenshot UI
```

<a id="sym-523822"></a>

## SCustomizableObjectEditorViewportTabBody::SetCameraMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 204 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetCameraMode(bool Value)
```

[Разбор связанной реализации](symbols-0524.md#sym-523748)

Комментарий исходника

```
Sets camera mode of the LevelViewportClient::bActivateOrbitalCamera
```

<a id="sym-523823"></a>

## SCustomizableObjectEditorViewportTabBody::IsCameraModeActive

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 207 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsCameraModeActive(int Value)
```

[Разбор связанной реализации](symbols-0524.md#sym-523749)

Комментарий исходника

```
Returns whether or not the a camera mode is active (Orbital or Free)
```

<a id="sym-523824"></a>

## SCustomizableObjectEditorViewportTabBody::SetDrawDefaultUVMaterial

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 211 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetDrawDefaultUVMaterial()
```

[Разбор связанной реализации](symbols-0524.md#sym-523750)

Комментарий исходника

```
Sets the first material of the instance as the default section to draw in the UVs Overlay (when there is no material selected in the combobox)
Param bIsCompilation: true if this function is called during a CO compilation, false when is called from an instance update
```

<a id="sym-523825"></a>

## SCustomizableObjectEditorViewportTabBody::SetShowBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 214 · prototype

```
void SCustomizableObjectEditorViewportTabBody::SetShowBones()
```

[Разбор связанной реализации](symbols-0524.md#sym-523751)

Комментарий исходника

```
Sets the bones visibility
```

<a id="sym-523826"></a>

## SCustomizableObjectEditorViewportTabBody::IsShowingBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 217 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsShowingBones()
```

[Разбор связанной реализации](symbols-0524.md#sym-523752)

Комментарий исходника

```
Returns true if the skeletal mesh bones are visible in the viewport
```

<a id="sym-523827"></a>

## SCustomizableObjectEditorViewportTabBody::IsVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 221 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsVisible() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523743)

Комментарий исходника

```
Determines the visibility of the viewport.
```

<a id="sym-523828"></a>

## SCustomizableObjectEditorViewportTabBody::OnSetPlaybackSpeed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 223 · prototype

```
void SCustomizableObjectEditorViewportTabBody::OnSetPlaybackSpeed(int32 PlaybackSpeedMode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523744)

<a id="sym-523829"></a>

## SCustomizableObjectEditorViewportTabBody::IsPlaybackSpeedSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 225 · prototype

```
bool SCustomizableObjectEditorViewportTabBody::IsPlaybackSpeedSelected(int32 PlaybackSpeedMode)
```

[Разбор связанной реализации](symbols-0524.md#sym-523745)

<a id="sym-523830"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVSectionOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 267 · prototype

```
void SCustomizableObjectEditorViewportTabBody::GenerateUVSectionOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523756)

Комментарий исходника

```
Generates the Combobox options for each UV Channel
```

<a id="sym-523831"></a>

## SCustomizableObjectEditorViewportTabBody::GenerateUVChannelOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 270 · prototype

```
void SCustomizableObjectEditorViewportTabBody::GenerateUVChannelOptions()
```

[Разбор связанной реализации](symbols-0524.md#sym-523759)

Комментарий исходника

```
Generates the Combobox options for each UV Channel
```

<a id="sym-523832"></a>

## SCustomizableObjectEditorViewportTabBody::OnSectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 282 · prototype

```
void SCustomizableObjectEditorViewportTabBody::OnSectionChanged(TSharedPtr<FString> Selected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523758)

Комментарий исходника

```
Slate callbacks to manage the material combo
```

<a id="sym-523833"></a>

## SCustomizableObjectEditorViewportTabBody::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewport.h, строка 283 · prototype

```
void SCustomizableObjectEditorViewportTabBody::OnUVChannelChanged(TSharedPtr<FString> Selected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0524.md#sym-523761)

<a id="sym-523834"></a>

## SCustomizableObjectEditorViewportToolBar::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 45 · function

```
void SCustomizableObjectEditorViewportToolBar::Construct(const FArguments & InArgs,TSharedPtr<SCustomizableObjectEditorViewportTabBody> InViewport,TSharedPtr<SEditorViewport> InRealViewport)
```

AST · строки 45–176

```
47 Записывает в Viewport значение InViewport
49 Объявляет — TSharedRef<SCustomizableObjectEditorViewportTabBody> ViewportRef = Viewport.Pin().ToSharedRef();
51 Записывает в WeakEditor значение ViewportRef->WeakEditor
53 Объявляет — TSharedRef<SHorizontalBox> LeftToolbar = SNew(SHorizontalBox) //// Camera Type (Perspective/Top/etc...) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Label(this, &SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabel) .LabelIcon(this, &SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabelIcon) .OnGetMenuContent(this, &SCustomizableObjectEditorViewportToolBar::GenerateViewportTypeMenu) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 2.0f)) [ SNew( SEditorViewportToolbarMenu ) .ParentToolBar( SharedThis( this ) ) .Cursor( EMouseCursor::Default ) .Image( "EditorViewportToolBar.MenuDropdown" ) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EditorViewportToolBar.MenuDropdown"))) .OnGetMenuContent( this, &SCustomizableObjectEditorViewportToolBar::GenerateOptionsMenu ) ] // View menu (lit, unlit, etc...) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SNew(SEditorViewportViewMenu, InRealViewport.ToSharedRef(), SharedThis(this)) ] // LOD menu + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ //LOD SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Label(this, &SCustomizableObjectEditorViewportToolBar::GetLODMenuLabel) .OnGetMenuContent(this, &SCustomizableObjectEditorViewportToolBar::GenerateLODMenu) ] // View Options Menu (Camera options, Bones...) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ //Show Bones SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Label(LOCTEXT("ViewOptionsMenuLabel","View Options")) .OnGetMenuContent(this, &SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu) ] // Character Menu +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ //Show Bones SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Label(LOCTEXT("CharacterMenuLabel","Character")) .OnGetMenuContent(this, &SCustomizableObjectEditorViewportToolBar::GenerateCharacterMenu) ] // Playback Menu + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SNew(SEditorViewportToolbarMenu) .ToolTipText(LOCTEXT("PlaybackSpeedMenuTooltip", "Playback Speed Options. Control the time dilation of the scene's update.")) .ParentToolBar(SharedThis(this)) .Label(this, &SCustomizableObjectEditorViewportToolBar::GetPlaybackMenuLabel) .LabelIcon(FAppStyle::GetBrush("AnimViewportMenu.PlayBackSpeed")) .OnGetMenuContent(this, &SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu) ];
136 Объявляет — TSharedRef<SWidget> RTSButtons = GenerateRTSButtons();
137 Вызывает ViewportRef->SetViewportToolbarTransformWidget(RTSButtons)
139 Операция — LeftToolbar->AddSlot() .AutoWidth() .Padding(2.0f, 2.0f) [ RTSButtons ]
146 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
148 Объявляет — FLinearColor ButtonColor1 = FLinearColor(0.1f, 0.1f, 0.1f, 1.0f);
149 Объявляет — FLinearColor ButtonColor2 = FLinearColor(0.2f, 0.2f, 0.2f, 0.75f);
150 Объявляет — FLinearColor TextColor1 = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
151 Объявляет — FLinearColor TextColor2 = FLinearColor(0.8f, 0.8f, 0.8f, 0.8f);
152 Объявляет — FSlateFontInfo Info = UE_MUTABLE_GET_FONTSTYLE("BoldFont");
153 Обновляет Info.Size операцией += с 26
155 Операция — ChildSlot [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("NoBorder")) .ForegroundColor(UE_MUTABLE_GET_SLATECOLOR(DefaultForegroundName)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ LeftToolbar ] ] ] ]
175 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-523835"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 179 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateViewMenu() const
```

AST · строки 179–187

```
181 Объявляет — const FCustomizableObjectEditorViewportMenuCommands& Actions = FCustomizableObjectEditorViewportMenuCommands::Get();
183 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
184 Объявляет — FMenuBuilder ViewMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList());
186 Возвращает ViewMenuBuilder.MakeWidget()
```

<a id="sym-523836"></a>

## SCustomizableObjectEditorViewportToolBar::GetLODMenuLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 190 · function

```
FText SCustomizableObjectEditorViewportToolBar::GetLODMenuLabel() const
```

AST · строки 190–204

```
192 Объявляет — FText Label = LOCTEXT("LODMenu_AutoLabel", "LOD Auto");
193 Если (Viewport.IsValid())
195   Объявляет — int32 LODSelectionType = Viewport.Pin()->GetLODSelection();
197   Если (LODSelectionType > 0)
199     Объявляет — FString TitleLabel = FString::Printf(TEXT("LOD %d"), LODSelectionType - 1);
200     Записывает в Label значение FText::FromString(TitleLabel)
203 Возвращает Label
```

<a id="sym-523837"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateRTSButtons

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 207 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateRTSButtons()
```

AST · строки 207–267

```
209 Объявляет — const FCustomizableObjectEditorViewportLODCommands& Actions = FCustomizableObjectEditorViewportLODCommands::Get();
211 Объявляет — TSharedPtr< FExtender > InExtenders;
212 Объявляет — FToolBarBuilder ToolbarBuilder(Viewport.Pin()->GetCommandList(), FMultiBoxCustomization::None, InExtenders);
215 Объявляет — FName ToolBarStyle = "EditorViewportToolBar";
216 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
217 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
220 Вызывает ToolbarBuilder.SetIsFocusable(false)
222 Вызывает ToolbarBuilder.BeginSection("Transform")
223 Вызывает ToolbarBuilder.BeginBlockGroup()
226 Объявляет — static FName TranslateModeName = FName(TEXT("TranslateMode"));
227 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportLODCommands::Get().TranslateMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), TranslateModeName)
230 Объявляет — static FName RotateModeName = FName(TEXT("RotateMode"));
231 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportLODCommands::Get().RotateMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), RotateModeName)
234 Объявляет — static FName ScaleModeName = FName(TEXT("ScaleMode"));
235 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorViewportLODCommands::Get().ScaleMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), ScaleModeName)
238 Вызывает ToolbarBuilder.EndBlockGroup()
239 Вызывает ToolbarBuilder.EndSection()
241 Вызывает ToolbarBuilder.BeginSection("RotationGridSnap")
244 Объявляет — FUICommandInfo* Command = FCustomizableObjectEditorViewportLODCommands::Get().RotationGridSnap.Get();
246 Объявляет — static FName RotationSnapName = FName(TEXT("RotationSnap"));
249 Вызывает ToolbarBuilder.AddWidget(SNew(SViewportToolBarComboMenu) .Cursor(EMouseCursor::Default) .IsChecked(this, &SCustomizableObjectEditorViewportToolBar::IsRotationGridSnapChecked) .OnCheckStateChanged(this, &SCustomizableObjectEditorViewportToolBar::HandleToggleRotationGridSnap) .Label(this, &SCustomizableObjectEditorViewportToolBar::GetRotationGridLabel) .OnGetMenuContent(this, &SCustomizableObjectEditorViewportToolBar::FillRotationGridSnapMenu) .ToggleButtonToolTip(Command->GetDescription()) .MenuButtonToolTip(LOCTEXT("RotationGridSnap_ToolTip", "Set the Rotation Grid Snap value")) .Icon(Command->GetIcon()) .ParentToolBar(SharedThis(this)) , RotationSnapName)
262 Вызывает ToolbarBuilder.EndSection()
264 Вызывает ToolbarBuilder.SetIsFocusable(true)
266 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-523838"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateLODMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 269 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateLODMenu() const
```

AST · строки 269–298

```
271 Объявляет — const FCustomizableObjectEditorViewportLODCommands& Actions = FCustomizableObjectEditorViewportLODCommands::Get();
273 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
274 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList());
277 Вызывает ShowMenuBuilder.BeginSection("AnimViewportPreviewLODs", LOCTEXT("ShowLOD_PreviewLabel", "Preview LODs"))
279 Вызывает ShowMenuBuilder.AddMenuEntry(Actions.LODAuto)
280 Вызывает ShowMenuBuilder.AddMenuEntry(Actions.LOD0)
282 Объявляет — int32 LODCount = Viewport.Pin()->GetLODModelCount();
283 Цикл — for (int32 LODId = 1; LODId < LODCount; ++LODId)
285   Объявляет — FString TitleLabel = FString::Printf(TEXT("LOD %d"), LODId);
287   Объявляет — FUIAction Action(FExecuteAction::CreateSP(Viewport.Pin().ToSharedRef(), &SCustomizableObjectEditorViewportTabBody::OnSetLODModel, LODId + 1), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.Pin().ToSharedRef(), &SCustomizableObjectEditorViewportTabBody::IsLODModelSelected, LODId + 1));
291   Вызывает ShowMenuBuilder.AddMenuEntry(FText::FromString(TitleLabel), FText::GetEmpty(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::RadioButton)
294 Вызывает ShowMenuBuilder.EndSection()
297 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-523839"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateCharacterMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 301 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateCharacterMenu() const
```

AST · строки 301–325

```
303 Объявляет — FMenuBuilder MenuBuilder(true, Viewport.Pin()->GetCommandList());
305 Вызывает MenuBuilder.BeginSection("Mesh", LOCTEXT("Mesh", "Mesh"))
306 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorViewportCommands::Get().ShowDisplayInfo)
313 Вызывает MenuBuilder.EndSection()
315 Вызывает MenuBuilder.BeginSection("Bones", LOCTEXT("Bones", "Bones"))
316 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorViewportLODCommands::Get().ShowBones)
317 Вызывает MenuBuilder.EndSection()
319 Вызывает MenuBuilder.BeginSection("Clothing", LOCTEXT("Clothing", "Clothing"))
320 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorViewportCommands::Get().EnableClothSimulation)
321 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorViewportCommands::Get().DebugDrawPhysMeshWired)
322 Вызывает MenuBuilder.EndSection()
324 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-523840"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewportTypeMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 328 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateViewportTypeMenu() const
```

AST · строки 328–346

```
330 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
331 Объявляет — FMenuBuilder CameraMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList());
334 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Perspective)
336 Вызывает CameraMenuBuilder.BeginSection("LevelViewportCameraType_Ortho", LOCTEXT("CameraTypeHeader_Ortho", "Orthographic"))
337 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Top)
338 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Bottom)
339 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Left)
340 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Right)
341 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Front)
342 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Back)
343 Вызывает CameraMenuBuilder.EndSection()
345 Возвращает CameraMenuBuilder.MakeWidget()
```

<a id="sym-523841"></a>

## SCusttomAnimationSpeedSetting::DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 352 · prototype

```
SCusttomAnimationSpeedSetting::DECLARE_DELEGATE_OneParam(FOnCustomSpeedChanged,float)
```

Явное объявление · строки 352–352

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomSpeedChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-523842"></a>

## SCusttomAnimationSpeedSetting::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 354 · function

```
SCusttomAnimationSpeedSetting::SLATE_BEGIN_ARGS(SCusttomAnimationSpeedSetting)
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-523843"></a>

## SCusttomAnimationSpeedSetting::SLATE_ATTRIBUTE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 355 · function

```
SCusttomAnimationSpeedSetting::SLATE_ATTRIBUTE(float,CustomSpeed)
```

Границы Ctags · строки 355–384

```
361 Записывает в CustomSpeed значение InArgs._CustomSpeed
362 Записывает в OnCustomSpeedChanged значение InArgs._OnCustomSpeedChanged
364 Операция — this->ChildSlot [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ToolTipText(LOCTEXT("AnimationCustomSpeed", "Set Custom Speed.")) .MinValue(0.f) .MaxSliderValue(10.f) .SupportDynamicSliderMaxValue(true) .Value(CustomSpeed) .OnValueChanged(OnCustomSpeedChanged) ] ] ]
```

<a id="sym-523844"></a>

## SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 392 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu() const
```

AST · строки 392–419

```
394 Объявляет — const FCustomizableObjectEditorViewportCommands& Actions = FCustomizableObjectEditorViewportCommands::Get();
396 Объявляет — FMenuBuilder InMenuBuilder(true, Viewport.Pin()->GetCommandList());
398 Вызывает InMenuBuilder.BeginSection("AnimViewportPlaybackSpeed", LOCTEXT("PlaybackMenu_SpeedLabel", "Playback Speed") )
400 Цикл — for(int32 PlaybackSpeedIndex = 0; PlaybackSpeedIndex < EMutableAnimationPlaybackSpeeds::NumPlaybackSpeeds; ++PlaybackSpeedIndex)
402   Вызывает InMenuBuilder.AddMenuEntry( Actions.PlaybackSpeedCommands[PlaybackSpeedIndex] )
405 Объявляет — TSharedPtr<SWidget> AnimSpeedWidget = SNew(SCusttomAnimationSpeedSetting) .CustomSpeed_Lambda([Viewport = Viewport]() { return Viewport.Pin()->GetViewportClient()->GetCustomAnimationSpeed(); }) .OnCustomSpeedChanged_Lambda([Viewport = Viewport](float CustomSpeed) { return Viewport.Pin()->GetViewportClient()->SetCustomAnimationSpeed(CustomSpeed); });
415 Вызывает InMenuBuilder.AddWidget(AnimSpeedWidget.ToSharedRef(), LOCTEXT("PlaybackMenu_Speed_Custom", "Custom Speed:"))
416 Вызывает InMenuBuilder.EndSection()
418 Возвращает InMenuBuilder.MakeWidget()
```

<a id="sym-523845"></a>

## SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu::__anon556f62070102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 407 · function

```
SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu::__anon556f62070102()
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [Viewport = Viewport]
408 Возвращает Viewport.Pin()->GetViewportClient()->GetCustomAnimationSpeed()
```

<a id="sym-523846"></a>

## SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu::__anon556f62070202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 411 · function

```
SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu::__anon556f62070202(float CustomSpeed)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [Viewport = Viewport]
412 Возвращает Viewport.Pin()->GetViewportClient()->SetCustomAnimationSpeed(CustomSpeed)
```

<a id="sym-523847"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 422 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu() const
```

AST · строки 422–467

```
424 Объявляет — const FCustomizableObjectEditorViewportLODCommands& Actions = FCustomizableObjectEditorViewportLODCommands::Get();
426 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
428 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList());
429 Вызывает ShowMenuBuilder.BeginSection("Camera", LOCTEXT("Camera", "Camera"))
431 Вызывает ShowMenuBuilder.AddMenuEntry(Actions.OrbitalCamera)
432 Вызывает ShowMenuBuilder.AddMenuEntry(Actions.FreeCamera)
434 Объявляет — TSharedPtr<SWidget> BoneSizeWidget = SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Left) .Padding(FMargin(20.0f, 5.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("OptionsMenu_CameraOptions_CameraSpeed_Text", "Camera Speed")) .Font(UE_MUTABLE_GET_FONTSTYLE(TEXT("MenuItem.Font"))) ] +SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Left) .Padding(FMargin(20.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).MinDesiredWidth(100.0f) [ UE::UnrealEd::CreateCameraSpeedWidget(Viewport.Pin()->GetViewportClient()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(STextBlock).Text_Lambda([this]() { return UE::UnrealEd::GetCameraSpeedLabel(Viewport.Pin()->GetViewportClient()); }) ] ];
462 Вызывает ShowMenuBuilder.AddWidget(BoneSizeWidget.ToSharedRef(), FText())
464 Вызывает ShowMenuBuilder.EndSection()
466 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-523848"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu::__anon556f62070302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 458 · function

```
SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu::__anon556f62070302()
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — [this]
458 Возвращает UE::UnrealEd::GetCameraSpeedLabel(Viewport.Pin()->GetViewportClient())
```

<a id="sym-523849"></a>

## SCustomizableObjectEditorViewportToolBar::GetPlaybackMenuLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 470 · function

```
FText SCustomizableObjectEditorViewportToolBar::GetPlaybackMenuLabel() const
```

AST · строки 470–491

```
472 Объявляет — FText Label = LOCTEXT("PlaybackError", "Error");
473 Если (Viewport.IsValid())
475   Цикл — for(int Index = 0; Index < EMutableAnimationPlaybackSpeeds::NumPlaybackSpeeds; ++Index)
477     Если (Viewport.Pin()->GetViewportClient()->GetPlaybackSpeedMode() == Index)
479       Объявляет — const int32 NumFractionalDigits = (Index == EMutableAnimationPlaybackSpeeds::Quarter || Index == EMutableAnimationPlaybackSpeeds::ThreeQuarters) ? 2 : 1;
481       Объявляет — const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(NumFractionalDigits) .SetMaximumFractionalDigits(NumFractionalDigits);
485       Записывает в Label значение FText::Format(LOCTEXT("AnimViewportPlaybackMenuLabel", "x{0}"), FText::AsNumber(EMutableAnimationPlaybackSpeeds::Values[Index], &FormatOptions))
490 Возвращает Label
```

<a id="sym-523850"></a>

## SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 494 · function

```
FText SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabel() const
```

AST · строки 494–535

```
496 Объявляет — FText Label = LOCTEXT("Viewport_Default", "Camera");
497 Объявляет — TSharedPtr< SCustomizableObjectEditorViewportTabBody > PinnedViewport(Viewport.Pin());
498 Если (PinnedViewport.IsValid())
500   Выбор ветви — switch (PinnedViewport->GetViewportClient()->ViewportType)
502     Ветка LVT_Perspective
503       Записывает в Label значение LOCTEXT("CameraMenuTitle_Perspective", "Perspective")
504       Выходит из ближайшего цикла или switch — break;
506     Ветка LVT_OrthoXY
507       Записывает в Label значение LOCTEXT("CameraMenuTitle_Top", "Top")
508       Выходит из ближайшего цикла или switch — break;
510     Ветка LVT_OrthoNegativeXZ
511       Записывает в Label значение LOCTEXT("CameraMenuTitle_Left", "Left")
512       Выходит из ближайшего цикла или switch — break;
514     Ветка LVT_OrthoNegativeYZ
515       Записывает в Label значение LOCTEXT("CameraMenuTitle_Front", "Front")
516       Выходит из ближайшего цикла или switch — break;
518     Ветка LVT_OrthoNegativeXY
519       Записывает в Label значение LOCTEXT("CameraMenuTitle_Bottom", "Bottom")
520       Выходит из ближайшего цикла или switch — break;
522     Ветка LVT_OrthoXZ
523       Записывает в Label значение LOCTEXT("CameraMenuTitle_Right", "Right")
524       Выходит из ближайшего цикла или switch — break;
526     Ветка LVT_OrthoYZ
527       Записывает в Label значение LOCTEXT("CameraMenuTitle_Back", "Back")
528       Выходит из ближайшего цикла или switch — break;
529     Ветка LVT_OrthoFreelook
530       Выходит из ближайшего цикла или switch — break;
534 Возвращает Label
```

<a id="sym-523851"></a>

## SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabelIcon

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 537 · function

```
const FSlateBrush * SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabelIcon() const
```

AST · строки 537–578

```
539 Объявляет — FName Icon = NAME_None;
540 Объявляет — TSharedPtr< SCustomizableObjectEditorViewportTabBody > PinnedViewport(Viewport.Pin());
541 Если (PinnedViewport.IsValid())
543   Выбор ветви — switch (PinnedViewport->GetViewportClient()->ViewportType)
545     Ветка LVT_Perspective
546       Записывает в Icon значение FName("EditorViewport.Perspective")
547       Выходит из ближайшего цикла или switch — break;
549     Ветка LVT_OrthoXY
550       Записывает в Icon значение FName("EditorViewport.Top")
551       Выходит из ближайшего цикла или switch — break;
553     Ветка LVT_OrthoYZ
554       Записывает в Icon значение FName("EditorViewport.Back")
555       Выходит из ближайшего цикла или switch — break;
557     Ветка LVT_OrthoXZ
558       Записывает в Icon значение FName("EditorViewport.Right")
559       Выходит из ближайшего цикла или switch — break;
561     Ветка LVT_OrthoNegativeXY
562       Записывает в Icon значение FName("EditorViewport.Bottom")
563       Выходит из ближайшего цикла или switch — break;
565     Ветка LVT_OrthoNegativeYZ
566       Записывает в Icon значение FName("EditorViewport.Front")
567       Выходит из ближайшего цикла или switch — break;
569     Ветка LVT_OrthoNegativeXZ
570       Записывает в Icon значение FName("EditorViewport.Left")
571       Выходит из ближайшего цикла или switch — break;
572     Ветка LVT_OrthoFreelook
573       Выходит из ближайшего цикла или switch — break;
577 Возвращает UE_MUTABLE_GET_BRUSH(Icon)
```

<a id="sym-523852"></a>

## SCustomizableObjectEditorViewportToolBar::OnGetFOVValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 580 · function

```
float SCustomizableObjectEditorViewportToolBar::OnGetFOVValue() const
```

AST · строки 580–583

```
582 Возвращает Viewport.Pin()->GetViewportClient()->ViewFOV
```

<a id="sym-523853"></a>

## SCustomizableObjectEditorViewportToolBar::OnFOVValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 586 · function

```
void SCustomizableObjectEditorViewportToolBar::OnFOVValueChanged(float NewValue) const
```

AST · строки 586–598

```
588 Объявляет — TSharedPtr<FCustomizableObjectEditorViewportClient> ViewportClient = Viewport.Pin()->GetViewportClient();
590 Записывает в ViewportClient->FOVAngle значение NewValue
592 Объявляет — FString EditorName("CustomizableObjectEditor");
593 Объявляет — int ViewportIndex=0;
594 Вызывает ViewportClient->ConfigOption->SetViewFOV(FName(*EditorName),NewValue,ViewportIndex)
596 Записывает в ViewportClient->ViewFOV значение NewValue
597 Вызывает ViewportClient->Invalidate()
```

<a id="sym-523854"></a>

## SCustomizableObjectEditorViewportToolBar::IsRotationGridSnapChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 601 · function

```
ECheckBoxState SCustomizableObjectEditorViewportToolBar::IsRotationGridSnapChecked() const
```

AST · строки 601–604

```
603 Возвращает GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-523855"></a>

## SCustomizableObjectEditorViewportToolBar::HandleToggleRotationGridSnap

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 607 · function

```
void SCustomizableObjectEditorViewportToolBar::HandleToggleRotationGridSnap(ECheckBoxState InState)
```

AST · строки 607–610

```
609 Вызывает GUnrealEd->Exec(GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("MODE ROTGRID=%d"), !GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled ? 1 : 0))
```

<a id="sym-523856"></a>

## SCustomizableObjectEditorViewportToolBar::GetRotationGridLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 613 · function

```
FText SCustomizableObjectEditorViewportToolBar::GetRotationGridLabel() const
```

AST · строки 613–616

```
615 Возвращает FText::Format(LOCTEXT("GridRotation - Number - DegreeSymbol", "{0}\u00b0"), FText::AsNumber(GEditor->GetRotGridSize().Pitch))
```

<a id="sym-523857"></a>

## SCustomizableObjectEditorViewportToolBar::FillRotationGridSnapMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 619 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::FillRotationGridSnapMenu()
```

AST · строки 619–632

```
621 Объявляет — UE::UnrealEd::FRotationGridCheckboxListExecuteActionDelegate ExecuteDelegate = UE::UnrealEd::FRotationGridCheckboxListExecuteActionDelegate::CreateStatic( &SCustomizableObjectEditorViewportTabBody::SetRotationGridSize );
626 Объявляет — UE::UnrealEd::FRotationGridCheckboxListIsCheckedDelegate IsCheckedDelegate = UE::UnrealEd::FRotationGridCheckboxListIsCheckedDelegate::CreateStatic( &SCustomizableObjectEditorViewportTabBody::IsRotationGridSizeChecked );
631 Возвращает UE::UnrealEd::CreateRotationGridSnapMenu(ExecuteDelegate, IsCheckedDelegate, Viewport.Pin()->GetCommandList())
```

<a id="sym-523858"></a>

## SCustomizableObjectEditorViewportToolBar::OnMenuClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 634 · function

```
FReply SCustomizableObjectEditorViewportToolBar::OnMenuClicked()
```

AST · строки 634–650

```
637 Если (MenuAnchor->ShouldOpenDueToClick())
639   Вызывает MenuAnchor->SetIsOpen(true)
640   Вызывает this->SetOpenMenu(MenuAnchor)
642 Иначе
644   Вызывает MenuAnchor->SetIsOpen(false)
645   Объявляет — TSharedPtr<SMenuAnchor> NullAnchor;
646   Вызывает this->SetOpenMenu(MenuAnchor)
649 Возвращает FReply::Handled()
```

<a id="sym-523859"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateOptionsMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 653 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateOptionsMenu() const
```

AST · строки 653–680

```
655 Объявляет — const FCustomizableObjectEditorViewportLODCommands& LevelViewportActions = FCustomizableObjectEditorViewportLODCommands::Get();
658 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
659 Объявляет — TArray<FLevelEditorModule::FLevelEditorMenuExtender> MenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportOptionsMenuExtenders();
661 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
662 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
664   Если (MenuExtenderDelegates[i].IsBound())
666     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute(Viewport.Pin()->GetCommandList().ToSharedRef()))
669 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
671 Объявляет — const bool bIsPerspective = Viewport.Pin()->GetViewportClient()->IsPerspective();
672 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
673 Объявляет — FMenuBuilder OptionsMenuBuilder( bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList(), MenuExtender );
675 Вызывает OptionsMenuBuilder.AddWidget( GenerateFOVMenu(), LOCTEXT("FOVAngle", "Field of View (H)") )
676 Вызывает OptionsMenuBuilder.AddMenuEntry( LevelViewportActions.HighResScreenshot )
679 Возвращает OptionsMenuBuilder.MakeWidget()
```

<a id="sym-523860"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateFOVMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.cpp, строка 683 · function

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateFOVMenu() const
```

AST · строки 683–704

```
685 Объявляет — const float FOVMin = 5.f;
686 Объявляет — const float FOVMax = 170.f;
688 Возвращает SNew( SBox ) .HAlign( HAlign_Right ) [ SNew( SBox ) .Padding( FMargin(4.0f, 0.0f, 0.0f, 0.0f) ) .WidthOverride( 100.0f ) [ SNew(SSpinBox<float>) .Font( UE_MUTABLE_GET_FONTSTYLE( TEXT( "MenuItem.Font" ) ) ) .MinValue(FOVMin) .MaxValue(FOVMax) .Value( this, &SCustomizableObjectEditorViewportToolBar::OnGetFOVValue ) .OnValueChanged( this, &SCustomizableObjectEditorViewportToolBar::OnFOVValueChanged ) ] ]
```

<a id="sym-523861"></a>

## SCustomizableObjectEditorViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 25 · function

```
SCustomizableObjectEditorViewportToolBar::SLATE_BEGIN_ARGS(SCustomizableObjectEditorViewportToolBar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-523862"></a>

## SCustomizableObjectEditorViewportToolBar::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 26 · prototype

```
SCustomizableObjectEditorViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523863"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 36 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateViewMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523835)

Комментарий исходника

```
Generates the toolbar view menu content

@return The widget containing the view menu content
```

<a id="sym-523864"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateRTSButtons

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 40 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateRTSButtons()
```

[Разбор связанной реализации](symbols-0524.md#sym-523837)

Комментарий исходника

```
Add the projector Rotation, traslation and scale buttons to viewport toolbar
```

<a id="sym-523865"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateLODMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 47 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateLODMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523838)

Комментарий исходника

```
Generates the toolbar LOD menu content

@return The widget containing the LOD menu content based on LOD model count
```

<a id="sym-523866"></a>

## SCustomizableObjectEditorViewportToolBar::GetLODMenuLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 54 · prototype

```
FText SCustomizableObjectEditorViewportToolBar::GetLODMenuLabel() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523836)

Комментарий исходника

```
Returns the label for the "LOD" tool bar menu, which changes depending on the current LOD selection

@return	Label to use for this LOD label
```

<a id="sym-523867"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateCharacterMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 61 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateCharacterMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523839)

Комментарий исходника

```
Generates the toolbar Character menu content

@return The widget containing the view menu content
```

<a id="sym-523868"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewportTypeMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 68 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateViewportTypeMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523840)

Комментарий исходника

```
Generates the toolbar viewport type menu content

@return The widget containing the viewport type menu content
```

<a id="sym-523869"></a>

## SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 75 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GeneratePlaybackMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523844)

Комментарий исходника

```
Generates the toolbar playback menu content

@return The widget containing the playback menu content
```

<a id="sym-523870"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 82 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateViewportOptionsMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523847)

Комментарий исходника

```
Generates the toolbar Options Mode menu content

@return The widget containing the Options menu content
```

<a id="sym-523871"></a>

## SCustomizableObjectEditorViewportToolBar::GetPlaybackMenuLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 89 · prototype

```
FText SCustomizableObjectEditorViewportToolBar::GetPlaybackMenuLabel() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523849)

Комментарий исходника

```
Returns the label for the Playback tool bar menu, which changes depending on the current playback speed

@return	Label to use for this Menu
```

<a id="sym-523872"></a>

## SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 96 · prototype

```
FText SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabel() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523850)

Комментарий исходника

```
Returns the label for the Viewport type tool bar menu, which changes depending on the current selected type

@return	Label to use for this Menu
```

<a id="sym-523873"></a>

## SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabelIcon

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 97 · prototype

```
const FSlateBrush * SCustomizableObjectEditorViewportToolBar::GetCameraMenuLabelIcon() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523851)

<a id="sym-523874"></a>

## SCustomizableObjectEditorViewportToolBar::OnGetFOVValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 100 · prototype

```
float SCustomizableObjectEditorViewportToolBar::OnGetFOVValue() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523852)

Комментарий исходника

```
Called by the FOV slider in the perspective viewport to get the FOV value
```

<a id="sym-523875"></a>

## SCustomizableObjectEditorViewportToolBar::OnFOVValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 102 · prototype

```
void SCustomizableObjectEditorViewportToolBar::OnFOVValueChanged(float NewValue) const
```

[Разбор связанной реализации](symbols-0524.md#sym-523853)

Комментарий исходника

```
Called when the FOV slider is adjusted in the perspective viewport
```

<a id="sym-523876"></a>

## SCustomizableObjectEditorViewportToolBar::IsRotationGridSnapChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 104 · prototype

```
ECheckBoxState SCustomizableObjectEditorViewportToolBar::IsRotationGridSnapChecked() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523854)

<a id="sym-523877"></a>

## SCustomizableObjectEditorViewportToolBar::HandleToggleRotationGridSnap

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 105 · prototype

```
void SCustomizableObjectEditorViewportToolBar::HandleToggleRotationGridSnap(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0524.md#sym-523855)

<a id="sym-523878"></a>

## SCustomizableObjectEditorViewportToolBar::GetRotationGridLabel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 106 · prototype

```
FText SCustomizableObjectEditorViewportToolBar::GetRotationGridLabel() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523856)

<a id="sym-523879"></a>

## SCustomizableObjectEditorViewportToolBar::FillRotationGridSnapMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 107 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::FillRotationGridSnapMenu()
```

[Разбор связанной реализации](symbols-0524.md#sym-523857)

<a id="sym-523880"></a>

## SCustomizableObjectEditorViewportToolBar::OnMenuClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 110 · prototype

```
FReply SCustomizableObjectEditorViewportToolBar::OnMenuClicked()
```

[Разбор связанной реализации](symbols-0524.md#sym-523858)

Комментарий исходника

```
Callback for drop-down menu with FOV and high resolution screenshot options currently
```

<a id="sym-523881"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateOptionsMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 113 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateOptionsMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523859)

Комментарий исходника

```
Generates drop-down menu with FOV and high resolution screenshot options currently
```

<a id="sym-523882"></a>

## SCustomizableObjectEditorViewportToolBar::GenerateFOVMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectEditorViewportToolBar.h, строка 116 · prototype

```
TSharedRef<SWidget> SCustomizableObjectEditorViewportToolBar::GenerateFOVMenu() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523860)

Комментарий исходника

```
Generates widgets for viewport camera FOV control
```

<a id="sym-523883"></a>

## SCustomizableObjectHighresScreenshot::SCustomizableObjectHighresScreenshot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 19 · function

```
SCustomizableObjectHighresScreenshot::SCustomizableObjectHighresScreenshot()
```

AST · строки 19–22

```
20 Инициализирует — : Config(GetHighResScreenshotConfig())
21 Пустое тело функции.
```

<a id="sym-523884"></a>

## SCustomizableObjectHighresScreenshot::~SCustomizableObjectHighresScreenshot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 25 · function

```
SCustomizableObjectHighresScreenshot::~SCustomizableObjectHighresScreenshot()
```

Передаёт управление Window.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Window.Reset()
```

<a id="sym-523885"></a>

## SCustomizableObjectHighresScreenshot::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 31 · function

```
void SCustomizableObjectHighresScreenshot::Construct(const FArguments & InArgs)
```

AST · строки 31–213

```
33 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5) [ SNew(SSplitter) .Orientation(Orient_Horizontal) +SSplitter::Slot() .Value(1) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( NSLOCTEXT("CustomizableObjectEditor", "ScreenshotSizeMultiplier", "Screenshot Size Multiplier") ) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( NSLOCTEXT("CustomizableObjectEditor", "IncludeBufferVisTargets", "Include Buffer Visualization Targets") ) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(HDRLabel, STextBlock) .Text(NSLOCTEXT("CustomizableObjectEditor", "CaptureHDR", "Write HDR format visualization targets")) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(Force128BitRenderingLabel, STextBlock) .Text(NSLOCTEXT("CustomizableObjectEditor", "Force128BitPipeline", "Force 128-bit buffers for rendering pipeline")) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( NSLOCTEXT("CustomizableObjectEditor", "UseCustomDepth", "Use custom depth as mask") ) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( NSLOCTEXT("CustomizableObjectEditor", "ShowHideBackground", "Show / hide background") ) ] ] +SSplitter::Slot() .Value(1) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew (SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew( SNumericEntryBox<float> ) .Value(this, &SCustomizableObjectHighresScreenshot::GetResolutionMultiplier) .OnValueCommitted(this, &SCustomizableObjectHighresScreenshot::OnResolutionMultiplierChanged) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(5,0,0,0) .FillWidth(3) [ SNew( SSlider ) .Value(this, &SCustomizableObjectHighresScreenshot::GetResolutionMultiplierSlider) .OnValueChanged(this, &SCustomizableObjectHighresScreenshot::OnResolutionMultiplierSliderChanged) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( SCheckBox ) .OnCheckStateChanged(this, &SCustomizableObjectHighresScreenshot::OnBufferVisualizationDumpEnabledChanged) .IsChecked(this, &SCustomizableObjectHighresScreenshot::GetBufferVisualizationDumpEnabled) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(HDRCheckBox, SCheckBox) .OnCheckStateChanged(this, &SCustomizableObjectHighresScreenshot::OnHDREnabledChanged) .IsChecked(this, &SCustomizableObjectHighresScreenshot::GetHDRCheckboxUIState) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(Force128BitRenderingCheckBox, SCheckBox) .OnCheckStateChanged(this, &SCustomizableObjectHighresScreenshot::OnForce128BitRenderingChanged) .IsChecked(this, &SCustomizableObjectHighresScreenshot::GetForce128BitRenderingCheckboxUIState) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew( SCheckBox ) .OnCheckStateChanged(this, &SCustomizableObjectHighresScreenshot::OnMaskEnabledChanged) .IsChecked(this, &SCustomizableObjectHighresScreenshot::GetMaskEnabled) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(ShowFloor, SCheckBox) .OnCheckStateChanged(this, &SCustomizableObjectHighresScreenshot::OnShowFloorChanged) .IsChecked(this, &SCustomizableObjectHighresScreenshot::GetShowFloorState) ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SImage) .Image(UE_MUTABLE_GET_BRUSH("WarningStripe")) ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage(UE_MUTABLE_GET_BRUSH("ToolPanel.GroupBorder")) [ SNew( STextBlock ) .Text( NSLOCTEXT("CustomizableObjectEditor", "CaptureWarningText", "Due to the high system requirements of a high resolution screenshot, very large multipliers might cause the graphics driver to become unresponsive and possibly crash. In these circumstances, please try using a lower multiplier") ) .AutoWrapText(true) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SImage) .Image(UE_MUTABLE_GET_BRUSH("WarningStripe")) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() // for padding +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew( SButton ) .ToolTipText( NSLOCTEXT("CustomizableObjectEditor", "ScreenshotCaptureTooltop", "Take a screenshot") ) .OnClicked( this, &SCustomizableObjectHighresScreenshot::OnCaptureClicked ) [ SNew(SImage) .Image(UE_MUTABLE_GET_BRUSH("ClassIcon.SceneCaptureComponent")) ] ] ] ] ]
205 Вызывает SetHDRUIEnableState(Config.bDumpBufferVisualizationTargets)
206 Вызывает SetForce128BitRenderingState(Config.bDumpBufferVisualizationTargets)
207 Записывает в bCaptureRegionControlsVisible значение false
208 Записывает в ExposureLogOffsetCached значение -1
209 Записывает в ExposureLogFixedCached значение false
210 Записывает в FloorVisibilityCached значение false
211 Записывает в GridVisibilityCached значение false
212 Записывает в SkeletalMeshComponent значение nullptr
```

<a id="sym-523886"></a>

## SCustomizableObjectHighresScreenshot::GetShowFloorState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 216 · function

```
ECheckBoxState SCustomizableObjectHighresScreenshot::GetShowFloorState() const
```

AST · строки 216–223

```
218 Если (LevelViewportClient.IsValid())
220   Возвращает (LevelViewportClient.Pin()->GetFloorVisibility() || LevelViewportClient.Pin()->GetEnvironmentMeshVisibility()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
222 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-523887"></a>

## SCustomizableObjectHighresScreenshot::OnMaskEnabledChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 226 · function

```
void SCustomizableObjectHighresScreenshot::OnMaskEnabledChanged(ECheckBoxState NewValue)
```

AST · строки 226–251

```
228 Записывает в Config.bMaskEnabled значение (NewValue == ECheckBoxState::Checked)
229 Объявляет — TSharedPtr<FSceneViewport> ConfigViewport = Config.TargetViewport.Pin();
230 Если (ConfigViewport.IsValid())
232   Если (SkeletalMeshComponent != nullptr)
234     Если (NewValue == ECheckBoxState::Checked)
236       Если (SkeletalMeshComponent->GetWorld() != nullptr)
238         Вызывает GEngine->Exec(SkeletalMeshComponent->GetWorld(), TEXT("r.CustomDepth 1"))
240       Вызывает SkeletalMeshComponent->SetRenderCustomDepth(true)
242     Иначе
244       Вызывает SkeletalMeshComponent->SetRenderCustomDepth(false)
248   Вызывает ConfigViewport->GetClient()->GetEngineShowFlags()->SetHighResScreenshotMask(Config.bMaskEnabled)
249   Вызывает ConfigViewport->Invalidate()
```

<a id="sym-523888"></a>

## SCustomizableObjectHighresScreenshot::OnShowFloorChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 254 · function

```
void SCustomizableObjectHighresScreenshot::OnShowFloorChanged(ECheckBoxState NewValue)
```

AST · строки 254–288

```
256 Если (LevelViewportClient.IsValid())
258   Если (NewValue == ECheckBoxState::Unchecked)
260     Записывает в ExposureLogOffsetCached значение LevelViewportClient.Pin()->ExposureSettings.FixedEV100
261     Записывает в LevelViewportClient.Pin()->ExposureSettings.FixedEV100 значение 0
263     Записывает в ExposureLogFixedCached значение LevelViewportClient.Pin()->ExposureSettings.bFixed
264     Записывает в LevelViewportClient.Pin()->ExposureSettings.bFixed значение true
265     Записывает в FloorVisibilityCached значение LevelViewportClient.Pin()->GetFloorVisibility()
266     Записывает в GridVisibilityCached значение LevelViewportClient.Pin()->GetGridVisibility()
267     Вызывает LevelViewportClient.Pin()->SetFloorVisibility(false)
268     Если (GridVisibilityCached)
270       Вызывает LevelViewportClient.Pin()->UpdateShowGrid(true)
273   Иначе
275     Если ((LevelViewportClient.Pin()->ExposureSettings.FixedEV100 == 0) && (LevelViewportClient.Pin()->ExposureSettings.bFixed == true))
278       Записывает в LevelViewportClient.Pin()->ExposureSettings.FixedEV100 значение ExposureLogOffsetCached
279       Записывает в LevelViewportClient.Pin()->ExposureSettings.bFixed значение ExposureLogFixedCached
282     Вызывает LevelViewportClient.Pin()->SetFloorVisibility(FloorVisibilityCached)
283     Вызывает LevelViewportClient.Pin()->UpdateShowGrid(true)
286   Вызывает LevelViewportClient.Pin()->SetEnvironmentMeshVisibility(NewValue == ECheckBoxState::Checked ? 1 : 0)
```

<a id="sym-523889"></a>

## SCustomizableObjectHighresScreenshot::RestoreViewportValues

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 291 · function

```
void SCustomizableObjectHighresScreenshot::RestoreViewportValues()
```

AST · строки 291–311

```
293 Если (LevelViewportClient.IsValid())
296   Если ((LevelViewportClient.Pin()->ExposureSettings.FixedEV100 == 0) && (LevelViewportClient.Pin()->ExposureSettings.bFixed == true) && (ExposureLogOffsetCached != -1))
300     Записывает в LevelViewportClient.Pin()->ExposureSettings.FixedEV100 значение ExposureLogOffsetCached
301     Записывает в LevelViewportClient.Pin()->ExposureSettings.bFixed значение ExposureLogFixedCached
305   Если (!LevelViewportClient.Pin()->GetEnvironmentMeshVisibility())
307     Вызывает LevelViewportClient.Pin()->UpdateShowGrid(false)
308     Вызывает LevelViewportClient.Pin()->SetEnvironmentMeshVisibility(1)
```

<a id="sym-523890"></a>

## SCustomizableObjectHighresScreenshot::WindowClosedHandler

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 314 · function

```
void SCustomizableObjectHighresScreenshot::WindowClosedHandler(const TSharedRef<SWindow> & InWindow)
```

AST · строки 314–337

```
316 Объявляет — FHighResScreenshotConfig& Config = GetHighResScreenshotConfig();
318 Если (CurrentDialog.IsValid())
320   Если (CurrentDialog.Pin()->GetConfig().bMaskEnabled)
322     Вызывает CurrentDialog.Pin()->OnMaskEnabledChanged(ECheckBoxState::Unchecked)
326 Если (CurrentDialog.IsValid() && CurrentDialog.Pin()->PreviewScenePtr.IsValid())
328   Записывает в CurrentDialog.Pin()->PreviewScenePtr->GetWorld()->WorldType значение EWorldType::EditorPreview
332 Записывает в Config.bDisplayCaptureRegion значение false
333 Вызывает Config.ChangeViewport(TWeakPtr<FSceneViewport>())
334 Вызывает CurrentDialog.Pin()->RestoreViewportValues()
335 Вызывает CurrentWindow.Reset()
336 Вызывает CurrentDialog.Reset()
```

<a id="sym-523891"></a>

## SCustomizableObjectHighresScreenshot::OpenDialog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 340 · function

```
TWeakPtr<class SWindow> SCustomizableObjectHighresScreenshot::OpenDialog(TSharedPtr<FSceneViewport> & InSceneViewport,TSharedPtr<FCustomizableObjectEditorViewportClient> & InLevelViewportClient,USkeletalMeshComponent * SkeletalMeshComponentParameter,TSharedPtr<FCustomizableObjectPreviewScene> InPreviewScenePtr)
```

AST · строки 340–420

```
346 Объявляет — FHighResScreenshotConfig& Config = GetHighResScreenshotConfig();
347 Объявляет — TSharedPtr<FSceneViewport> ConfigViewport = Config.TargetViewport.Pin();
348 Объявляет — TSharedPtr<SWindow> CurrentWindowPinned = CurrentWindow.Pin();
350 Объявляет — bool bInitializeDialog = false;
352 Если (CurrentWindowPinned.IsValid())
356   Если (InSceneViewport != ConfigViewport)
358     Записывает в bInitializeDialog значение true
361 Иначе
364   Объявляет — TSharedRef<SCustomizableObjectHighresScreenshot> Dialog = SNew(SCustomizableObjectHighresScreenshot);
365   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title( NSLOCTEXT("CustomizableObjectEditor", "HighResolutionScreenshot", "High Resolution Screenshot") ) .ClientSize(FVector2D(484,231)) .SupportsMinimize(false) .SupportsMaximize(false) .FocusWhenFirstShown(true) [ Dialog ];
375   Вызывает Window->SetOnWindowClosed(FOnWindowClosed::CreateStatic(&WindowClosedHandler))
376   Вызывает Dialog->SetWindow(Window)
377   Записывает в Dialog->LevelViewportClient значение TWeakPtr<FCustomizableObjectEditorViewportClient>(InLevelViewportClient)
378   Вызывает Dialog->SetSkeletalMeshComponent(SkeletalMeshComponentParameter)
380   Объявляет — TSharedPtr<SWindow> ParentWindow = FGlobalTabmanager::Get()->GetRootWindow();
382   Если (ParentWindow.IsValid())
384     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window, ParentWindow.ToSharedRef())
386   Иначе
388     Вызывает FSlateApplication::Get().AddWindow(Window)
391   Записывает в CurrentWindow значение TWeakPtr<SWindow>(Window)
392   Записывает в CurrentDialog значение TWeakPtr<SCustomizableObjectHighresScreenshot>(Dialog)
394   Записывает в Config.bDisplayCaptureRegion значение true
396   Записывает в bInitializeDialog значение true
398   Записывает в Dialog->PreviewScenePtr значение InPreviewScenePtr
400   Если (InPreviewScenePtr.IsValid())
402     Записывает в InPreviewScenePtr->GetWorld()->WorldType значение EWorldType::Editor
406 Если (bInitializeDialog)
408   Вызывает CurrentWindow.Pin()->BringToFront()
409   Вызывает Config.ChangeViewport(InSceneViewport)
412   Если (InSceneViewport.IsValid())
414     Записывает в bMaskVisualizationWasEnabled значение InSceneViewport->GetClient()->GetEngineShowFlags()->HighResScreenshotMask
415     Вызывает InSceneViewport->GetClient()->GetEngineShowFlags()->SetHighResScreenshotMask(Config.bMaskEnabled)
419 Возвращает CurrentWindow
```

<a id="sym-523892"></a>

## SCustomizableObjectHighresScreenshot::SetSkeletalMeshComponent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 423 · function

```
void SCustomizableObjectHighresScreenshot::SetSkeletalMeshComponent(USkeletalMeshComponent * SkeletalMeshComponentParameter)
```

Выполняет присваивание SkeletalMeshComponent из SkeletalMeshComponentParameter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–426

```
425 Записывает в SkeletalMeshComponent значение SkeletalMeshComponentParameter
```

<a id="sym-523893"></a>

## SCustomizableObjectHighresScreenshot::OnCaptureClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 429 · function

```
FReply SCustomizableObjectHighresScreenshot::OnCaptureClicked()
```

AST · строки 429–454

```
431 Если (!GIsHighResScreenshot)
433   Объявляет — TSharedPtr<FSceneViewport> ConfigViewport = Config.TargetViewport.Pin();
434   Если (ConfigViewport.IsValid())
436     Записывает в GScreenshotResolutionX значение ConfigViewport->GetSizeXY().X * Config.ResolutionMultiplier
437     Записывает в GScreenshotResolutionY значение ConfigViewport->GetSizeXY().Y * Config.ResolutionMultiplier
438     Объявляет — FIntRect ScaledCaptureRegion = Config.UnscaledCaptureRegion;
440     Если (ScaledCaptureRegion.Area() > 0)
442       Вызывает ScaledCaptureRegion.Clip(FIntRect(FIntPoint::ZeroValue, ConfigViewport->GetSizeXY()))
443       Обновляет ScaledCaptureRegion операцией *= с Config.ResolutionMultiplier
446     Записывает в Config.CaptureRegion значение ScaledCaptureRegion
449     Вызывает ConfigViewport->TakeHighResScreenShot()
453 Возвращает FReply::Handled()
```

<a id="sym-523894"></a>

## SCustomizableObjectHighresScreenshot::IsSetCameraSafeAreaCaptureRegionEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.cpp, строка 457 · function

```
bool SCustomizableObjectHighresScreenshot::IsSetCameraSafeAreaCaptureRegionEnabled() const
```

AST · строки 457–473

```
459 Если (Config.TargetViewport.IsValid())
461   Объявляет — FViewportClient* Client = Config.TargetViewport.Pin()->GetClient();
462   Если (Client)
464     Объявляет — FIntRect Rect;
465     Если (Client->OverrideHighResScreenshotCaptureRegion(Rect))
467       Возвращает true
472 Возвращает false
```

<a id="sym-523895"></a>

## SCustomizableObjectHighresScreenshot::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 17 · function

```
SCustomizableObjectHighresScreenshot::SLATE_BEGIN_ARGS(SCustomizableObjectHighresScreenshot)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-523896"></a>

## SCustomizableObjectHighresScreenshot::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 18 · prototype

```
SCustomizableObjectHighresScreenshot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-523897"></a>

## SCustomizableObjectHighresScreenshot::SCustomizableObjectHighresScreenshot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 22 · prototype

```
SCustomizableObjectHighresScreenshot::SCustomizableObjectHighresScreenshot()
```

[Разбор связанной реализации](symbols-0524.md#sym-523883)

<a id="sym-523898"></a>

## SCustomizableObjectHighresScreenshot::~SCustomizableObjectHighresScreenshot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 24 · prototype

```
SCustomizableObjectHighresScreenshot::~SCustomizableObjectHighresScreenshot()
```

[Разбор связанной реализации](symbols-0524.md#sym-523884)

<a id="sym-523899"></a>

## SCustomizableObjectHighresScreenshot::SetWindow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 26 · function

```
void SCustomizableObjectHighresScreenshot::SetWindow(TSharedPtr<SWindow> InWindow)
```

Выполняет присваивание Window из InWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в Window значение InWindow
```

<a id="sym-523900"></a>

## SCustomizableObjectHighresScreenshot::SetCaptureRegion

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 31 · function

```
void SCustomizableObjectHighresScreenshot::SetCaptureRegion(const FIntRect & InCaptureRegion)
```

AST · строки 31–39

```
33 Записывает в Config.UnscaledCaptureRegion значение InCaptureRegion
34 Объявляет — TSharedPtr<FSceneViewport> ConfigViewport = Config.TargetViewport.Pin();
35 Если (ConfigViewport.IsValid())
37   Вызывает ConfigViewport->Invalidate()
```

<a id="sym-523901"></a>

## SCustomizableObjectHighresScreenshot::GetConfig

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 41 · function

```
FHighResScreenshotConfig & SCustomizableObjectHighresScreenshot::GetConfig()
```

Границы Ctags · строки 41–44

```
43 Возвращает Config
```

<a id="sym-523902"></a>

## SCustomizableObjectHighresScreenshot::OpenDialog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 46 · prototype

```
TWeakPtr<class SWindow> SCustomizableObjectHighresScreenshot::OpenDialog(TSharedPtr<class FSceneViewport> & InSceneViewport,TSharedPtr<class FCustomizableObjectEditorViewportClient> & InLevelViewportClient,USkeletalMeshComponent * SkeletalMeshComponentParameter,TSharedPtr<class FCustomizableObjectPreviewScene> PreviewScenePtr)
```

[Разбор связанной реализации](symbols-0524.md#sym-523891)

<a id="sym-523903"></a>

## SCustomizableObjectHighresScreenshot::SetSkeletalMeshComponent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 52 · prototype

```
void SCustomizableObjectHighresScreenshot::SetSkeletalMeshComponent(USkeletalMeshComponent * SkeletalMeshComponentParameter)
```

[Разбор связанной реализации](symbols-0524.md#sym-523892)

<a id="sym-523904"></a>

## SCustomizableObjectHighresScreenshot::OnCaptureClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 58 · prototype

```
FReply SCustomizableObjectHighresScreenshot::OnCaptureClicked()
```

[Разбор связанной реализации](symbols-0524.md#sym-523893)

<a id="sym-523905"></a>

## SCustomizableObjectHighresScreenshot::IsSetCameraSafeAreaCaptureRegionEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 60 · prototype

```
bool SCustomizableObjectHighresScreenshot::IsSetCameraSafeAreaCaptureRegionEnabled() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523894)

<a id="sym-523906"></a>

## SCustomizableObjectHighresScreenshot::OnResolutionMultiplierChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 62 · function

```
void SCustomizableObjectHighresScreenshot::OnResolutionMultiplierChanged(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 62–67

```
64 Записывает в NewValue значение FMath::Clamp(NewValue, FHighResScreenshotConfig::MinResolutionMultipler, FHighResScreenshotConfig::MaxResolutionMultipler)
65 Записывает в Config.ResolutionMultiplier значение NewValue
66 Записывает в Config.ResolutionMultiplierScale значение (NewValue - FHighResScreenshotConfig::MinResolutionMultipler) / (FHighResScreenshotConfig::MaxResolutionMultipler - FHighResScreenshotConfig::MinResolutionMultipler)
```

<a id="sym-523907"></a>

## SCustomizableObjectHighresScreenshot::OnResolutionMultiplierSliderChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 69 · function

```
void SCustomizableObjectHighresScreenshot::OnResolutionMultiplierSliderChanged(float NewValue)
```

AST · строки 69–73

```
71 Записывает в Config.ResolutionMultiplierScale значение NewValue
72 Записывает в Config.ResolutionMultiplier значение FMath::RoundToFloat(FMath::Lerp(FHighResScreenshotConfig::MinResolutionMultipler, FHighResScreenshotConfig::MaxResolutionMultipler, NewValue))
```

<a id="sym-523908"></a>

## SCustomizableObjectHighresScreenshot::OnMaskEnabledChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 75 · prototype

```
void SCustomizableObjectHighresScreenshot::OnMaskEnabledChanged(ECheckBoxState NewValue)
```

[Разбор связанной реализации](symbols-0524.md#sym-523887)

<a id="sym-523909"></a>

## SCustomizableObjectHighresScreenshot::OnHDREnabledChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 77 · function

```
void SCustomizableObjectHighresScreenshot::OnHDREnabledChanged(ECheckBoxState NewValue)
```

AST · строки 77–85

```
79 Вызывает Config.SetHDRCapture(NewValue == ECheckBoxState::Checked)
80 Объявляет — TSharedPtr<FSceneViewport> ConfigViewport = Config.TargetViewport.Pin();
81 Если (ConfigViewport.IsValid())
83   Вызывает ConfigViewport->Invalidate()
```

<a id="sym-523910"></a>

## SCustomizableObjectHighresScreenshot::OnShowFloorChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 87 · prototype

```
void SCustomizableObjectHighresScreenshot::OnShowFloorChanged(ECheckBoxState NewValue)
```

[Разбор связанной реализации](symbols-0524.md#sym-523888)

<a id="sym-523911"></a>

## SCustomizableObjectHighresScreenshot::OnForce128BitRenderingChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 89 · function

```
void SCustomizableObjectHighresScreenshot::OnForce128BitRenderingChanged(ECheckBoxState NewValue)
```

AST · строки 89–97

```
91 Вызывает Config.SetForce128BitRendering(NewValue == ECheckBoxState::Checked)
92 Объявляет — TSharedPtr<FSceneViewport> ConfigViewport = Config.TargetViewport.Pin();
93 Если (ConfigViewport.IsValid())
95   Вызывает ConfigViewport->Invalidate()
```

<a id="sym-523912"></a>

## SCustomizableObjectHighresScreenshot::OnBufferVisualizationDumpEnabledChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 99 · function

```
void SCustomizableObjectHighresScreenshot::OnBufferVisualizationDumpEnabledChanged(ECheckBoxState NewValue)
```

AST · строки 99–105

```
101 Объявляет — bool bEnabled = (NewValue == ECheckBoxState::Checked);
102 Записывает в Config.bDumpBufferVisualizationTargets значение bEnabled
103 Вызывает SetHDRUIEnableState(bEnabled)
104 Вызывает SetForce128BitRenderingState(bEnabled)
```

<a id="sym-523913"></a>

## SCustomizableObjectHighresScreenshot::GetSpecifyCaptureRegionVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 107 · function

```
EVisibility SCustomizableObjectHighresScreenshot::GetSpecifyCaptureRegionVisibility() const
```

Выбирает возвращаемое выражение по условию bCaptureRegionControlsVisible. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::Visible.

AST · строки 107–110

```
109 Возвращает bCaptureRegionControlsVisible ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-523914"></a>

## SCustomizableObjectHighresScreenshot::GetCaptureRegionControlsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 112 · function

```
EVisibility SCustomizableObjectHighresScreenshot::GetCaptureRegionControlsVisibility() const
```

Выбирает возвращаемое выражение по условию bCaptureRegionControlsVisible. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 112–115

```
114 Возвращает bCaptureRegionControlsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-523915"></a>

## SCustomizableObjectHighresScreenshot::SetCaptureRegionControlsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 117 · function

```
void SCustomizableObjectHighresScreenshot::SetCaptureRegionControlsVisibility(bool bVisible)
```

Выполняет присваивание bCaptureRegionControlsVisible из bVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в bCaptureRegionControlsVisible значение bVisible
```

<a id="sym-523916"></a>

## SCustomizableObjectHighresScreenshot::GetResolutionMultiplier

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 122 · function

```
TOptional<float> SCustomizableObjectHighresScreenshot::GetResolutionMultiplier() const
```

AST · строки 122–125

```
124 Возвращает TOptional<float>(Config.ResolutionMultiplier)
```

<a id="sym-523917"></a>

## SCustomizableObjectHighresScreenshot::GetResolutionMultiplierSlider

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 127 · function

```
float SCustomizableObjectHighresScreenshot::GetResolutionMultiplierSlider() const
```

AST · строки 127–130

```
129 Возвращает Config.ResolutionMultiplierScale
```

<a id="sym-523918"></a>

## SCustomizableObjectHighresScreenshot::GetMaskEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 132 · function

```
ECheckBoxState SCustomizableObjectHighresScreenshot::GetMaskEnabled() const
```

Выбирает возвращаемое выражение по условию Config.bMaskEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 132–135

```
134 Возвращает Config.bMaskEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-523919"></a>

## SCustomizableObjectHighresScreenshot::GetHDRCheckboxUIState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 137 · function

```
ECheckBoxState SCustomizableObjectHighresScreenshot::GetHDRCheckboxUIState() const
```

Выбирает возвращаемое выражение по условию Config.bCaptureHDR. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 137–140

```
139 Возвращает Config.bCaptureHDR ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-523920"></a>

## SCustomizableObjectHighresScreenshot::GetShowFloorState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 142 · prototype

```
ECheckBoxState SCustomizableObjectHighresScreenshot::GetShowFloorState() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523886)

<a id="sym-523921"></a>

## SCustomizableObjectHighresScreenshot::GetForce128BitRenderingCheckboxUIState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 144 · function

```
ECheckBoxState SCustomizableObjectHighresScreenshot::GetForce128BitRenderingCheckboxUIState() const
```

Выбирает возвращаемое выражение по условию Config.bForce128BitRendering. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 144–147

```
146 Возвращает Config.bForce128BitRendering ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-523922"></a>

## SCustomizableObjectHighresScreenshot::GetBufferVisualizationDumpEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 149 · function

```
ECheckBoxState SCustomizableObjectHighresScreenshot::GetBufferVisualizationDumpEnabled() const
```

Выбирает возвращаемое выражение по условию Config.bDumpBufferVisualizationTargets. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 149–152

```
151 Возвращает Config.bDumpBufferVisualizationTargets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-523923"></a>

## SCustomizableObjectHighresScreenshot::SetHDRUIEnableState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 154 · function

```
void SCustomizableObjectHighresScreenshot::SetHDRUIEnableState(bool bEnable)
```

AST · строки 154–158

```
156 Вызывает HDRCheckBox->SetEnabled(bEnable)
157 Вызывает HDRLabel->SetEnabled(bEnable)
```

<a id="sym-523924"></a>

## SCustomizableObjectHighresScreenshot::SetForce128BitRenderingState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 160 · function

```
void SCustomizableObjectHighresScreenshot::SetForce128BitRenderingState(bool bEnable)
```

AST · строки 160–164

```
162 Вызывает Force128BitRenderingCheckBox->SetEnabled(bEnable)
163 Вызывает Force128BitRenderingLabel->SetEnabled(bEnable)
```

<a id="sym-523925"></a>

## SCustomizableObjectHighresScreenshot::RestoreViewportValues

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 166 · prototype

```
void SCustomizableObjectHighresScreenshot::RestoreViewportValues()
```

[Разбор связанной реализации](symbols-0524.md#sym-523889)

<a id="sym-523926"></a>

## SCustomizableObjectHighresScreenshot::WindowClosedHandler

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectHighresScreenshot.h, строка 168 · prototype

```
void SCustomizableObjectHighresScreenshot::WindowClosedHandler(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0524.md#sym-523890)

<a id="sym-523927"></a>

## FLayoutEditorCommands::FLayoutEditorCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 37 · function

```
FLayoutEditorCommands::FLayoutEditorCommands()
```

AST · строки 37–45

```
37 Инициализирует — : TCommands<FLayoutEditorCommands> ( "LayoutEditorCommands", // Context name for fast lookup NSLOCTEXT( "CustomizableObjectEditor", "LayoutEditorCommands", "Layout Editor" ), // Localized context name for displaying NAME_None, // Parent FCustomizableObjectEditorStyle::GetStyleSetName() )
44 Пустое тело функции.
```

<a id="sym-523928"></a>

## FLayoutEditorCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 55 · function

```
void FLayoutEditorCommands::RegisterCommands()
```

AST · строки 55–60

```
57 Вызывает UI_COMMAND( AddBlock, "Add Block", "Add a new block to the layout.", EUserInterfaceActionType::Button, FInputChord() )
58 Вызывает UI_COMMAND( RemoveBlock, "Remove Block", "Remove a block from the layout.", EUserInterfaceActionType::Button, FInputChord() )
59 Вызывает UI_COMMAND(ConsolidateBlocks, "Consolidate Blocks", "Convert automatic blocks into user blocks.", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-523929"></a>

## FCustomizableObjectLayoutEditorDetailsBuilder::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 64 · function

```
void FCustomizableObjectLayoutEditorDetailsBuilder::CustomizeDetails(IDetailLayoutBuilder & DetailsBuilder)
```

AST · строки 64–405

```
66 Объявляет — TWeakObjectPtr<UObject> Node = nullptr;
68 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailsBuilder.GetDetailsViewSharedPtr();
69 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
71   Записывает в Node значение DetailsView->GetSelectedObjects()[0].Get()
75 Объявляет — IDetailCategoryBuilder& LayoutCategory = DetailsBuilder.EditCategory("Layout Editor");
77 Если (!Node.IsValid())
79   Операция — LayoutCategory.AddCustomRow(LOCTEXT("LayoutEditor_MissingNode", "NodeNotFound")) [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_MissingNodeText", "Node not found")) ]
84   Завершает вызов без значения
87 Если (!LayoutEditor)
89   Вызывает check(false)
90   Завершает вызов без значения
93 Если (bShowLayoutSelector)
95   Вызывает LayoutCategory.AddCustomRow(LOCTEXT("LayoutEditor_MeshSectionRow", "Mesh Section Selector")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_MeshSectionText", "Mesh Section: ")) .ToolTipText(LOCTEXT("LayoutEditor_MeshSectionTooltip", "Select the mesh section to visualize.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) [ SAssignNew(LayoutEditor->MeshSectionComboBox, STextComboBox) .OptionsSource(&LayoutEditor->MeshSectionNames) .InitiallySelectedItem(LayoutEditor->MeshSectionNames[0]) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnMeshSectionChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // TODO UE-223305: Get the tooltip text from a function //+ SHorizontalBox::Slot() //.FillWidth(0.1f) //[ // SNew(SBox) // .HAlign(EHorizontalAlignment::HAlign_Center) // .VAlign(EVerticalAlignment::VAlign_Center) // .Content() // [ // SNew(SImage) // .Image(UE_MUTABLE_GET_BRUSH(TEXT("Icons.Info"))) // .ToolTipText(FText(LOCTEXT("LaytoutEditor_MeshNoteTooltip", "Note:" // "\nAs all meshes of a Data Table column share the same layout, the UVs shown" // "\nin the editor are from the Default Skeletal Mesh of the Structure."))) // ] //] ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnResetSelection)))
137   Операция — LayoutCategory.AddCustomRow(LOCTEXT("LayoutEditor_UVChannelRow", "UV Channel Selector")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_UVChannelText", "UV Channel")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(LayoutEditor->UVChannelComboBox, STextComboBox) .InitiallySelectedItem(LayoutEditor->UVChannels[0]) .OptionsSource(&LayoutEditor->UVChannels) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnUVChannelChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
154 Объявляет — IDetailGroup* BaseLayoutOptionsGroup = &LayoutCategory.AddGroup(TEXT("LayoutEditor_OptionsGroupRow"), LOCTEXT("LayoutEditor_OptionsGroupRow", "Layout Options"), false, true);
155 Объявляет — IDetailGroup* LayoutOptionsGroup = BaseLayoutOptionsGroup;
157 Операция — BaseLayoutOptionsGroup->HeaderRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::LayoutOptionsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_OptionsGroupText", "Layout Options")) .ToolTipText(LOCTEXT("LayoutEditor_OptionsGroupTooltip", "Selects the packing strategy in case of a layout merge.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
167 Если (bShowPackagingStrategy)
170   Записывает в LayoutOptionsGroup значение &LayoutOptionsGroup->AddGroup(TEXT("LayoutEditor_LayoutStrategyGroup"), LOCTEXT("LayoutEditor_LayoutStrategyGroup", "Layout Strategy Group"), true)
171   Операция — LayoutOptionsGroup->HeaderRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::LayoutOptionsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_LayoutStrategyText", "Layout Strategy:")) .ToolTipText(LOCTEXT("LayoutEditor_LayoutStrategyTooltip", "Selects the packing strategy in case of a layout merge.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(LayoutEditor->StrategyComboBox, SSearchableComboBox) .OptionsSource(&LayoutEditor->LayoutPackingStrategies) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnPackagingStrategyChanged) .OnGenerateWidget(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GenerateLayoutPackagingStrategyComboBox) .ToolTipText(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetLayoutPackagingStrategyToolTip) [ SNew(STextBlock) .Text(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetLayoutPackagingStrategyName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
196 Если (bShowAutomaticGenerationSettings)
198   Операция — LayoutOptionsGroup->AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::AutoBlocksStrategyVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_AutoBlockStrategyText", "Automatic Blocks Strategy:")) .ToolTipText(LOCTEXT("AutoBlockStrategyTooltip", "Selects the strategy to create layout blocks from unassigned UVs.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(LayoutEditor->AutoBlocksComboBox, SSearchableComboBox) .InitiallySelectedItem(LayoutEditor->AutoBlocksStrategies[0]) .OptionsSource(&LayoutEditor->AutoBlocksStrategies) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnAutoBlocksChanged) .OnGenerateWidget(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GenerateAutoBlocksComboBox) .ToolTipText(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetAutoBlocksTooltip) [ SNew(STextBlock) .Text(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetAutoBlocksName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
223   Операция — LayoutOptionsGroup->AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::AutoBlocksMergeStrategyVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_AutoBlockMergeStrategyText", "Automatic Blocks Merge Strategy:")) .ToolTipText(LOCTEXT("LayoutEditor_AutoBlockMergeStrategyTooltip", "Selects the strategy to merge blocks during automatic generation.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(LayoutEditor->AutoBlocksMergeComboBox, SSearchableComboBox) .InitiallySelectedItem(LayoutEditor->AutoBlocksMergeStrategies[0]) .OptionsSource(&LayoutEditor->AutoBlocksMergeStrategies) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnAutoBlocksMergeChanged) .OnGenerateWidget(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GenerateAutoBlocksMergeComboBox) .ToolTipText(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetAutoBlocksMergeTooltip) [ SNew(STextBlock) .Text(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetAutoBlocksMergeName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
249 Если (bShowGridSize)
251   Операция — LayoutOptionsGroup->AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GridSizeVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_GridSizeText", "Grid Size:")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) [ SAssignNew(LayoutEditor->GridSizeXComboBox, STextComboBox) .InitiallySelectedItem(LayoutEditor->LayoutGridSizes[0]) .OptionsSource(&LayoutEditor->LayoutGridSizes) .OnComboBoxOpening(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnOpenGridSizeComboBox) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnGridSizeChanged, true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .FillWidth(0.5f) [ SAssignNew(LayoutEditor->GridSizeYComboBox, STextComboBox) .InitiallySelectedItem(LayoutEditor->LayoutGridSizes[0]) .OptionsSource(&LayoutEditor->LayoutGridSizes) .OnComboBoxOpening(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnOpenGridSizeComboBox) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnGridSizeChanged, false) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
285 Если (bShowMaxGridSize)
287   Операция — LayoutOptionsGroup->AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::FixedStrategyOptionsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_MaxGridSizeText", "Max Grid Size:")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(LayoutEditor->MaxGridSizeComboBox, STextComboBox) .InitiallySelectedItem(LayoutEditor->MaxLayoutGridSizes[0]) .OptionsSource(&LayoutEditor->MaxLayoutGridSizes) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnMaxGridSizeChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
305 Если (bShowReductionMethods)
309   Операция — LayoutOptionsGroup->AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::FixedStrategyOptionsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_ReductionMethodText", "Reduction Method:")) .ToolTipText(LOCTEXT("LayoutEditor_ReductionMethodTooltip", "Select how blocks will be reduced in case that they do not fit in the layout.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(LayoutEditor->ReductionMethodComboBox, SSearchableComboBox) .InitiallySelectedItem(LayoutEditor->BlockReductionMethods[0]) .OptionsSource(&LayoutEditor->BlockReductionMethods) .OnSelectionChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnReductionMethodChanged) .OnGenerateWidget(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GenerateReductionMethodComboBox) .ToolTipText(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetLayoutReductionMethodTooltip) [ SNew(STextBlock) .Text(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::GetLayoutReductionMethodName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
334 Если (bShowWarningSettings)
337   Объявляет — IDetailGroup* IgnoreWarningsGroup = &LayoutCategory.AddGroup(TEXT("LayoutEditor_IgnoreWarningsGroup"), LOCTEXT("LayoutEditor_IgnoreWarningsGroup", "Ignore Unassigned Vertives Warning group"), false, true);
338   Операция — IgnoreWarningsGroup->HeaderRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::WarningOptionsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_IgnoreLodsCheckBoxText", "Ignore Unassigned Vertices Warning:")) .ToolTipText(LOCTEXT("LayoutEditor_IgnoreLodsCheckBoxTooltip", "If true, warning message \"Source mesh has vertices not assigned to any layout block\" will be ignored." "\n Note:" "\n This warning can appear when a CO has more than one LOD using the same Layout Block node and these LODs have been generated using the automatic LOD generation." "\n (At high LODs, some vertices may have been displaced from their original position which means they could have been displaced outside their layout blocks.)" "\n Ignoring these warnings can cause some visual artifacts that may or may not be visually important at higher LODs.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnIgnoreErrorsCheckStateChanged) ]
360   Операция — IgnoreWarningsGroup->AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::WarningOptionsVisibility)) .NameContent() [ SAssignNew(LayoutEditor->LODSelectorTextWidget, STextBlock) .Text(LOCTEXT("LayoutEditor_IgnoreLodText", "First LOD to ignore")) .ToolTipText(LOCTEXT("LayoutEditor_IgnoreLodTooltip", "LOD from which vertex warning messages will be ignored.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(false) ] .ValueContent() [ SAssignNew(LayoutEditor->LODSelectorWidget, SSpinBox<int32>) //.Value_Lambda(0) .IsEnabled(false) .OnValueChanged(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::OnIgnoreErrorsLODBoxValueChanged) .MinValue(0) .Delta(1) .AlwaysUsesDeltaSnap(true) .MinDesiredWidth(40.0f) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
384 Объявляет — IDetailGroup& BlockEditorGroup = LayoutCategory.AddGroup(TEXT("LayoutEditor_BlockEditorGroup"), LOCTEXT("LayoutEditor_Layout", "Layout"), false, true);
385 Операция — BlockEditorGroup.HeaderRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::LayoutOptionsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutEditor_BlockEditorText", "Layout")) .ToolTipText(LOCTEXT("LayoutEditor_BlockEditorTooltip", "Selected editable layout.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
395 Операция — BlockEditorGroup.AddWidgetRow() .Visibility(TAttribute<EVisibility>(LayoutEditor.Get(), &SCustomizableObjectLayoutEditor::LayoutOptionsVisibility)) [ SNew(SBox) .HeightOverride(700.0f) .WidthOverride(700.0f) [ LayoutEditor.ToSharedRef() ] ]
```

<a id="sym-523930"></a>

## SCustomizableObjectLayoutEditor::SCustomizableObjectLayoutEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 408 · function

```
SCustomizableObjectLayoutEditor::SCustomizableObjectLayoutEditor()
```

AST · строки 408–410

```
408 Инициализирует — : UICommandList(new FUICommandList())
409 Пустое тело функции.
```

<a id="sym-523931"></a>

## SCustomizableObjectLayoutEditor::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 413 · function

```
void SCustomizableObjectLayoutEditor::Construct(const FArguments & InArgs)
```

AST · строки 413–528

```
415 Записывает в CurrentLayout значение nullptr
416 Записывает в Node значение InArgs._Node
417 Вызывает check(Node.Get())
419 Вызывает BindCommands()
421 Записывает в NothingSelectedString значение MakeShareable(new FString("- Nothing Selected -"))
423 Записывает в MeshSections значение InArgs._MeshSections.Get()
424 Записывает в OnPreUpdateLayoutDelegate значение InArgs._OnPreUpdateLayoutDelegate
427 Вызывает MeshSectionNames.Empty()
428 Вызывает MeshSectionNames.Add(NothingSelectedString)
430 Перебор — for (FLayoutEditorMeshSection& MeshSection : MeshSections)
432   Вызывает MeshSectionNames.Add(MeshSection.MeshName)
437 Вызывает UVChannels.Empty()
439 Объявляет — TSharedPtr<FString> CurrentUVChannel;
440 Цикл — for (int32 Index = 0; Index < 4; ++Index)
442   Вызывает UVChannels.Add(MakeShareable(new FString(FString::FromInt(Index))))
447 Вызывает LayoutPackingStrategies.Empty()
448 Вызывает LayoutPackingStrategiesOptions.Empty()
450 Вызывает LayoutPackingStrategies.Add(MakeShareable(new FString("Resizable")))
451 Вызывает LayoutPackingStrategiesOptions.Add({ ECustomizableObjectTextureLayoutPackingStrategy::Resizable, LOCTEXT("LayoutEditor_ResizableStrategyTooltip", "In a layout merge, Layout size will increase if blocks don't fit inside.") })
453 Вызывает LayoutPackingStrategies.Add(MakeShareable(new FString("Fixed")))
454 Вызывает LayoutPackingStrategiesOptions.Add({ ECustomizableObjectTextureLayoutPackingStrategy::Fixed,LOCTEXT("LayoutEditor_FixedStrategyTooltip", "In a layout merge, the layout will increase its size until the maximum layout grid size" "\nBlock sizes will be reduced if they don't fit inside the layout." "\nSet the reduction priority of each block to control which blocks are reduced first and how they are reduced.") })
458 Вызывает LayoutPackingStrategies.Add(MakeShareable(new FString("Overlay")))
459 Вызывает LayoutPackingStrategiesOptions.Add({ ECustomizableObjectTextureLayoutPackingStrategy::Overlay,LOCTEXT("LayoutEditor_OverlayStrategyTooltip", "In a layout merge, the layout will not be modified and blocks will be ignored." "\nExtend material nodes just add their layouts on top of the base one") })
464 Вызывает AutoBlocksStrategies.Empty()
465 Вызывает AutoBlocksStrategiesOptions.Empty()
467 Вызывает AutoBlocksStrategies.Add(MakeShareable(new FString("Rectangles")))
468 Вызывает AutoBlocksStrategiesOptions.Add( { ECustomizableObjectLayoutAutomaticBlocksStrategy::Rectangles , LOCTEXT("AutoBlockDetails_RectanglesStrategyTooltip", "Try to build rectangles splitting the UVs.") })
474 Вызывает AutoBlocksStrategies.Add(MakeShareable(new FString("UV islands")))
475 Вызывает AutoBlocksStrategiesOptions.Add( { ECustomizableObjectLayoutAutomaticBlocksStrategy::UVIslands, LOCTEXT("AutoBlockDetails_UVIslandsStrategyTooltip", "Try to build rectangles around each UV island, with a mask.") })
481 Вызывает AutoBlocksStrategies.Add(MakeShareable(new FString("Ignore (legacy)")))
482 Вызывает AutoBlocksStrategiesOptions.Add( { ECustomizableObjectLayoutAutomaticBlocksStrategy::Ignore, LOCTEXT("AutoBlockDetails_IgnoreStrategyTooltip", "Legacy behavior: assign to first block, or ignore if none.") })
490 Вызывает AutoBlocksMergeStrategies.Empty()
491 Вызывает AutoBlocksMergeStrategiesOptions.Empty()
493 Вызывает AutoBlocksMergeStrategies.Add(MakeShareable(new FString("Don't merge")))
494 Вызывает AutoBlocksMergeStrategiesOptions.Add( { ECustomizableObjectLayoutAutomaticBlocksMergeStrategy::DontMerge , LOCTEXT("AutoBlockMerge_DontMergeTooltip", "Don't merge and make each UV island a unique block.") })
500 Вызывает AutoBlocksMergeStrategies.Add(MakeShareable(new FString("Merge child blocks")))
501 Вызывает AutoBlocksMergeStrategiesOptions.Add( { ECustomizableObjectLayoutAutomaticBlocksMergeStrategy::MergeChildBlocks, LOCTEXT("AutoBlockMerge_ChildBlocksTooltip", "Merge the blocks that are already fully included in another block.") })
510 Вызывает LayoutGridSizes.Empty()
511 Вызывает MaxLayoutGridSizes.Empty()
513 Цикл — for (int32 Size = 1; Size <= MaxPossibleGridSize; Size *= 2)
515   Вызывает LayoutGridSizes.Add(MakeShareable(new FString(FString::FromInt(Size))))
516   Вызывает MaxLayoutGridSizes.Add(MakeShareable(new FString(FString::Printf(TEXT("%d x %d"), Size, Size))))
521 Вызывает BlockReductionMethods.Empty()
522 Вызывает BlockReductionMethods.Add(MakeShareable(new FString("Halve")))
523 Вызывает BlockReductionMethodsTooltips.Add(LOCTEXT("LayoutEditor_HalveRedMethodTooltip", "Blocks will be reduced by half each time."))
525 Вызывает BlockReductionMethods.Add(MakeShareable(new FString("Unitary")))
526 Вызывает BlockReductionMethodsTooltips.Add(LOCTEXT("LayoutEditor_UnitaryRedMethodTooltip", "Blocks will be reduced by one unit each time."))
```

<a id="sym-523932"></a>

## SCustomizableObjectLayoutEditor::SetLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 531 · function

```
void SCustomizableObjectLayoutEditor::SetLayout(UCustomizableObjectLayout * InLayout)
```

AST · строки 531–607

```
533 Если (!Node.IsValid())
535   Завершает вызов без значения
538 Записывает в CurrentLayout значение InLayout
540 Вызывает FillLayoutComboBoxOptions()
542 Объявляет — UCustomizableObjectLayout* LayoutForUVs = UVOverrideLayout ? UVOverrideLayout : CurrentLayout;
544 Объявляет — TArray<FVector2f> UVs;
545 Объявляет — TArray<FVector2f> UnassignedUVs;
546 Если (CurrentLayout)
548   Вызывает LayoutForUVs->GetUVs(UVs)
550   Записывает в UnassignedUVs значение TArray<FVector2f>()
552   Если (CurrentLayout->UnassignedUVs.Num())
554     Записывает в UnassignedUVs значение LayoutForUVs->UnassignedUVs[0]
559 Объявляет — bool bHadWidget = false;
560 Объявляет — SCustomizableObjectLayoutGrid::FPointOfView OldView;
561 Если (LayoutGridWidget)
563   Записывает в bHadWidget значение true
564   Записывает в OldView значение LayoutGridWidget->PointOfView
567 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f,2.0f,0.0f,0.0f ) .AutoHeight() [ BuildLayoutToolBar() ] + SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(LayoutGridWidget, SCustomizableObjectLayoutGrid) .Mode(this, &SCustomizableObjectLayoutEditor::GetGridMode) .GridSize(this, &SCustomizableObjectLayoutEditor::GetGridSize) .Blocks(this, &SCustomizableObjectLayoutEditor::GetBlocks) .UVLayout(UVs) .UnassignedUVLayoutVertices(UnassignedUVs) .SelectionColor(FColor(75, 106, 230, 155)) .OnBlockChanged(this, &SCustomizableObjectLayoutEditor::OnBlockChanged) .OnDeleteBlocks(this, &SCustomizableObjectLayoutEditor::OnRemoveBlock) .OnAddBlockAt(this, &SCustomizableObjectLayoutEditor::OnAddBlockAt) .OnSetBlockPriority(this, &SCustomizableObjectLayoutEditor::OnSetBlockPriority) .OnSetReduceBlockSymmetrically(this, &SCustomizableObjectLayoutEditor::OnSetBlockReductionSymmetry) .OnSetReduceBlockByTwo(this, &SCustomizableObjectLayoutEditor::OnSetBlockReductionByTwo) .OnSetBlockMask(this, &SCustomizableObjectLayoutEditor::OnSetBlockMask) ] ]
598 Если (CurrentLayout)
600   Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
603 Если (bHadWidget)
605   Записывает в LayoutGridWidget->PointOfView значение OldView
```

<a id="sym-523933"></a>

## SCustomizableObjectLayoutEditor::SetUVsOverride

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 610 · function

```
void SCustomizableObjectLayoutEditor::SetUVsOverride(UCustomizableObjectLayout * InUVOverrideLayout)
```

Выполняет присваивание UVOverrideLayout из InUVOverrideLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 610–613

```
612 Записывает в UVOverrideLayout значение InUVOverrideLayout
```

<a id="sym-523934"></a>

## SCustomizableObjectLayoutEditor::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 616 · function

```
void SCustomizableObjectLayoutEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  CurrentLayout . Сам вызов записан как отдельная инструкция.

AST · строки 616–619

```
618 Вызывает Collector.AddReferencedObject( CurrentLayout )
```

<a id="sym-523935"></a>

## SCustomizableObjectLayoutEditor::BuildLayoutToolBar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 622 · function

```
TSharedRef<SWidget> SCustomizableObjectLayoutEditor::BuildLayoutToolBar()
```

AST · строки 622–683

```
624 Объявляет — FSlimHorizontalToolBarBuilder LayoutToolbarBuilder(UICommandList, FMultiBoxCustomization::None, nullptr, true);
625 Вызывает LayoutToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
628 Объявляет — const ISlateStyle* const StyleSet = &FCoreStyle::Get();
629 Объявляет — const FName& StyleName = "ToolBar";
631 Если (CurrentLayout && CurrentLayout->PackingStrategy!=ECustomizableObjectTextureLayoutPackingStrategy::Overlay)
633   Вызывает LayoutToolbarBuilder.BeginSection("Blocks")
635   Вызывает LayoutToolbarBuilder.AddToolBarButton(FLayoutEditorCommands::Get().AddBlock)
636   Вызывает LayoutToolbarBuilder.AddToolBarButton(FLayoutEditorCommands::Get().RemoveBlock)
638   Объявляет — bool bCanConsolidate = !UVOverrideLayout;
641   Если (CurrentLayout->AutomaticBlocksStrategy != ECustomizableObjectLayoutAutomaticBlocksStrategy::Rectangles)
643     Записывает в bCanConsolidate значение false
646   Если (bCanConsolidate)
648     Вызывает LayoutToolbarBuilder.AddToolBarButton(FLayoutEditorCommands::Get().ConsolidateBlocks)
651   Вызывает LayoutToolbarBuilder.EndSection()
654 Вызывает LayoutToolbarBuilder.BeginSection("Info")
656 Вызывает LayoutToolbarBuilder.AddWidget ( SNew(SBox) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SImage) .Image(UE_MUTABLE_GET_BRUSH(TEXT("Icons.Info"))) .ToolTip(GenerateInfoToolTip()) ] )
668 Вызывает LayoutToolbarBuilder.EndSection()
670 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(4,0) [ SNew(SBorder) .Padding(2.0f) .BorderImage(UE_MUTABLE_GET_BRUSH("NoBorder")) .IsEnabled( FSlateApplication::Get().GetNormalExecutionAttribute() ) [ LayoutToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-523936"></a>

## SCustomizableObjectLayoutEditor::OnAddBlock

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 686 · function

```
void SCustomizableObjectLayoutEditor::OnAddBlock()
```

AST · строки 686–703

```
688 Если (CurrentLayout)
690   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnAddBlock", "Add Block"));
691   Вызывает CurrentLayout->Modify()
693   Объявляет — FCustomizableObjectLayoutBlock Block;
694   Вызывает CurrentLayout->Blocks.Add(Block)
696   Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
698   Если (LayoutGridWidget.IsValid())
700     Вызывает LayoutGridWidget->SetSelectedBlock(Block.Id)
```

<a id="sym-523937"></a>

## SCustomizableObjectLayoutEditor::OnAddBlockAt

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 706 · function

```
void SCustomizableObjectLayoutEditor::OnAddBlockAt(const FIntPoint Min,const FIntPoint Max)
```

AST · строки 706–718

```
708 Если (CurrentLayout)
710   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnAddBlockAt", "Add Block"));
711   Вызывает CurrentLayout->Modify()
713   Объявляет — FCustomizableObjectLayoutBlock block(Min,Max);
714   Вызывает CurrentLayout->Blocks.Add(block)
716   Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
```

<a id="sym-523938"></a>

## SCustomizableObjectLayoutEditor::OnRemoveBlock

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 721 · function

```
void SCustomizableObjectLayoutEditor::OnRemoveBlock()
```

AST · строки 721–742

```
723 Если (CurrentLayout)
725   Если (LayoutGridWidget.IsValid())
727     Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnRemoveBlock", "Remove Block"));
728     Вызывает CurrentLayout->Modify()
730     Объявляет — const TArray<FGuid>& Selected = LayoutGridWidget->GetSelectedBlocks();
731     Цикл — for (TArray<FCustomizableObjectLayoutBlock>::TIterator It = CurrentLayout->Blocks.CreateIterator(); It; ++It)
733       Если (Selected.Contains(It->Id))
735         Вызывает It.RemoveCurrent()
739     Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
```

<a id="sym-523939"></a>

## SCustomizableObjectLayoutEditor::OnMeshSectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 745 · function

```
void SCustomizableObjectLayoutEditor::OnMeshSectionChanged(TSharedPtr<FString> MeshSection,ESelectInfo::Type SelectInfo)
```

AST · строки 745–754

```
747 Если (!Node.IsValid())
749   Завершает вызов без значения
752 Объявляет — TSharedPtr<FString> UVChannel = UVChannelComboBox->GetSelectedItem();
753 Вызывает UpdateLayout(FindSelectedLayout(MeshSection, UVChannel))
```

<a id="sym-523940"></a>

## SCustomizableObjectLayoutEditor::OnUVChannelChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 757 · function

```
void SCustomizableObjectLayoutEditor::OnUVChannelChanged(TSharedPtr<FString> UVChannel,ESelectInfo::Type SelectInfo)
```

AST · строки 757–766

```
759 Если (!Node.IsValid())
761   Завершает вызов без значения
764 Объявляет — TSharedPtr<FString> MeshSection = MeshSectionComboBox->GetSelectedItem();
765 Вызывает UpdateLayout(FindSelectedLayout(MeshSection, UVChannel))
```

<a id="sym-523941"></a>

## SCustomizableObjectLayoutEditor::OnOpenGridSizeComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 769 · function

```
void SCustomizableObjectLayoutEditor::OnOpenGridSizeComboBox()
```

AST · строки 769–791

```
771 Если (!CurrentLayout)
773   Завершает вызов без значения
776 Объявляет — const int32 MaxGridSize = FixedStrategyOptionsVisibility() == EVisibility::Visible ? CurrentLayout->GetMaxGridSize().X : MaxPossibleGridSize;
777 Объявляет — const int32 NumOptions = FMath::CountTrailingZeros(MaxGridSize) + 1;
779 Вызывает LayoutGridSizes.SetNum(NumOptions)
781 Объявляет — int32 AuxIndex = 0;
782 Перебор — for (TSharedPtr<FString>& GridSizeString : LayoutGridSizes)
784   Если (!GridSizeString)
786     Записывает в GridSizeString значение MakeShareable(new FString(FString::FromInt(1 << AuxIndex)))
789   Операция — AuxIndex++
```

<a id="sym-523942"></a>

## SCustomizableObjectLayoutEditor::OnGridSizeChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 794 · function

```
void SCustomizableObjectLayoutEditor::OnGridSizeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo,bool bIsGridSizeX)
```

AST · строки 794–816

```
796 Если (!Node.IsValid() || !CurrentLayout)
798   Завершает вызов без значения
801 Объявляет — const int32 Size = 1 << LayoutGridSizes.Find(NewSelection);
803 Объявляет — FIntPoint GridSize = CurrentLayout->GetGridSize();
804 Записывает в GridSize.X значение bIsGridSizeX ? Size : GridSize.X
805 Записывает в GridSize.Y значение !bIsGridSizeX ? Size : GridSize.Y
807 Если (GridSize != CurrentLayout->GetGridSize())
809   Вызывает CurrentLayout->SetGridSize(GridSize)
811   Вызывает Node->Modify()
814   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523943"></a>

## SCustomizableObjectLayoutEditor::OnMaxGridSizeChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 819 · function

```
void SCustomizableObjectLayoutEditor::OnMaxGridSizeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 819–844

```
822 Если (!Node.IsValid() || !CurrentLayout)
824   Завершает вызов без значения
827 Объявляет — const int32 Size = 1 << MaxLayoutGridSizes.Find(NewSelection);
829 Если (CurrentLayout->GetMaxGridSize().X != Size || CurrentLayout->GetMaxGridSize().Y != Size)
831   Вызывает CurrentLayout->SetMaxGridSize(FIntPoint(Size))
834   Объявляет — FIntPoint GridSize = CurrentLayout->GetGridSize();
835   Записывает в GridSize.X значение FMath::Clamp(GridSize.X, 1, Size)
836   Записывает в GridSize.Y значение FMath::Clamp(GridSize.Y, 1, Size)
837   Вызывает CurrentLayout->SetGridSize(GridSize)
839   Вызывает Node->Modify()
842   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523944"></a>

## SCustomizableObjectLayoutEditor::OnAutoBlocksChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 847 · function

```
void SCustomizableObjectLayoutEditor::OnAutoBlocksChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 847–865

```
849 Если (!Node.IsValid() || !CurrentLayout)
851   Завершает вызов без значения
854 Объявляет — uint32 Selection = AutoBlocksStrategies.IndexOfByKey(NewSelection);
856 Если (CurrentLayout->AutomaticBlocksStrategy != AutoBlocksStrategiesOptions[Selection].Value)
858   Записывает в CurrentLayout->AutomaticBlocksStrategy значение AutoBlocksStrategiesOptions[Selection].Value
860   Вызывает Node->Modify()
863   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523945"></a>

## SCustomizableObjectLayoutEditor::OnAutoBlocksMergeChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 868 · function

```
void SCustomizableObjectLayoutEditor::OnAutoBlocksMergeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 868–886

```
870 Если (!Node.IsValid() || !CurrentLayout)
872   Завершает вызов без значения
875 Объявляет — uint32 Selection = AutoBlocksMergeStrategies.IndexOfByKey(NewSelection);
877 Если (CurrentLayout->AutomaticBlocksMergeStrategy != AutoBlocksMergeStrategiesOptions[Selection].Value)
879   Записывает в CurrentLayout->AutomaticBlocksMergeStrategy значение AutoBlocksMergeStrategiesOptions[Selection].Value
881   Вызывает Node->Modify()
884   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523946"></a>

## SCustomizableObjectLayoutEditor::OnReductionMethodChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 889 · function

```
void SCustomizableObjectLayoutEditor::OnReductionMethodChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 889–907

```
891 Если (!Node.IsValid() || !CurrentLayout)
893   Завершает вызов без значения
896 Объявляет — uint32 ReductionMethod = BlockReductionMethods.IndexOfByKey(NewSelection);
898 Если (CurrentLayout->BlockReductionMethod != (ECustomizableObjectLayoutBlockReductionMethod)ReductionMethod)
900   Записывает в CurrentLayout->BlockReductionMethod значение (ECustomizableObjectLayoutBlockReductionMethod)ReductionMethod
902   Вызывает Node->Modify()
905   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523947"></a>

## SCustomizableObjectLayoutEditor::OnPackagingStrategyChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 910 · function

```
void SCustomizableObjectLayoutEditor::OnPackagingStrategyChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 910–939

```
912 Если (!Node.IsValid() || !CurrentLayout)
914   Завершает вызов без значения
917 Объявляет — const uint32 Index = LayoutPackingStrategies.IndexOfByKey(NewSelection);
918 Если (CurrentLayout->PackingStrategy != LayoutPackingStrategiesOptions[Index].Value)
920   Записывает в CurrentLayout->PackingStrategy значение LayoutPackingStrategiesOptions[Index].Value
923   Если (CurrentLayout->PackingStrategy == ECustomizableObjectTextureLayoutPackingStrategy::Fixed)
926     Объявляет — const int32 MaxGridSize = CurrentLayout->GetMaxGridSize().X;
928     Объявляет — FIntPoint GridSize = CurrentLayout->GetGridSize();
929     Записывает в GridSize.X значение FMath::Clamp(GridSize.X, 1, MaxGridSize)
930     Записывает в GridSize.Y значение FMath::Clamp(GridSize.Y, 1, MaxGridSize)
931     Вызывает CurrentLayout->SetGridSize(GridSize)
934   Вызывает Node->Modify()
937   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523948"></a>

## SCustomizableObjectLayoutEditor::OnIgnoreErrorsCheckStateChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 942 · function

```
void SCustomizableObjectLayoutEditor::OnIgnoreErrorsCheckStateChanged(ECheckBoxState CheckedBoxState)
```

AST · строки 942–959

```
944 Если (!Node.IsValid() || !CurrentLayout)
946   Завершает вызов без значения
949 Объявляет — const bool bIsChecked = CheckedBoxState == ECheckBoxState::Checked;
950 Если (CurrentLayout->GetIgnoreVertexLayoutWarnings() != bIsChecked)
952   Вызывает CurrentLayout->SetIgnoreVertexLayoutWarnings(bIsChecked)
954   Вызывает Node->Modify()
957   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523949"></a>

## SCustomizableObjectLayoutEditor::OnIgnoreErrorsLODBoxValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 962 · function

```
void SCustomizableObjectLayoutEditor::OnIgnoreErrorsLODBoxValueChanged(int32 Value)
```

AST · строки 962–978

```
964 Если (!Node.IsValid() || !CurrentLayout)
966   Завершает вызов без значения
969 Если (CurrentLayout->GetFirstLODToIgnoreWarnings() != Value)
971   Вызывает CurrentLayout->SetIgnoreWarningsLOD(Value)
973   Вызывает Node->Modify()
976   Вызывает UpdateLayout(CurrentLayout)
```

<a id="sym-523950"></a>

## SCustomizableObjectLayoutEditor::OnResetSelection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 981 · function

```
void SCustomizableObjectLayoutEditor::OnResetSelection()
```

AST · строки 981–989

```
983 Если (MeshSectionComboBox.IsValid())
985   Вызывает MeshSectionComboBox->SetSelectedItem(NothingSelectedString)
988 Вызывает UpdateLayout(nullptr)
```

<a id="sym-523951"></a>

## SCustomizableObjectLayoutEditor::OnConsolidateBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 992 · function

```
void SCustomizableObjectLayoutEditor::OnConsolidateBlocks()
```

AST · строки 992–1003

```
994 Если (CurrentLayout)
996   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnConsolidateBlocks", "Consolidate Blocks"));
997   Вызывает CurrentLayout->Modify()
999   Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
1001   Вызывает CurrentLayout->ConsolidateAutomaticBlocks()
```

<a id="sym-523952"></a>

## SCustomizableObjectLayoutEditor::GetGridMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1006 · function

```
ELayoutGridMode SCustomizableObjectLayoutEditor::GetGridMode() const
```

AST · строки 1006–1014

```
1008 Если (CurrentLayout && CurrentLayout->PackingStrategy != ECustomizableObjectTextureLayoutPackingStrategy::Overlay)
1010   Возвращает ELayoutGridMode::ELGM_Edit
1013 Возвращает ELayoutGridMode::ELGM_ShowUVsOnly
```

<a id="sym-523953"></a>

## SCustomizableObjectLayoutEditor::GetGridSize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1017 · function

```
FIntPoint SCustomizableObjectLayoutEditor::GetGridSize() const
```

AST · строки 1017–1024

```
1019 Если (CurrentLayout)
1021   Возвращает CurrentLayout->GetGridSize()
1023 Возвращает FIntPoint(1)
```

<a id="sym-523954"></a>

## SCustomizableObjectLayoutEditor::OnBlockChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1027 · function

```
void SCustomizableObjectLayoutEditor::OnBlockChanged(FGuid BlockId,FIntRect Block)
```

AST · строки 1027–1047

```
1029 Если (CurrentLayout)
1031   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnBlockChanged", "Edit Block"));
1032   Вызывает CurrentLayout->Modify()
1034   Перебор — for (FCustomizableObjectLayoutBlock& B : CurrentLayout->Blocks)
1036     Если (B.Id == BlockId)
1038       Записывает в B.Min значение Block.Min
1039       Записывает в B.Max значение Block.Max
1041       Выходит из ближайшего цикла или switch — break;
1045   Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
```

<a id="sym-523955"></a>

## SCustomizableObjectLayoutEditor::OnSetBlockPriority

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1050 · function

```
void SCustomizableObjectLayoutEditor::OnSetBlockPriority(int32 InValue)
```

AST · строки 1050–1070

```
1052 Если (CurrentLayout)
1054   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnSetBlockPriority", "Change Block Priority"));
1055   Вызывает CurrentLayout->Modify()
1057   Если (LayoutGridWidget.IsValid())
1059     Объявляет — const TArray<FGuid>& SelectedBlocks = LayoutGridWidget->GetSelectedBlocks();
1061     Перебор — for (FCustomizableObjectLayoutBlock& Block : CurrentLayout->Blocks)
1063       Если (SelectedBlocks.Contains(Block.Id))
1065         Записывает в Block.Priority значение InValue
```

<a id="sym-523956"></a>

## SCustomizableObjectLayoutEditor::OnSetBlockReductionSymmetry

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1073 · function

```
void SCustomizableObjectLayoutEditor::OnSetBlockReductionSymmetry(bool bInValue)
```

AST · строки 1073–1093

```
1075 Если (CurrentLayout)
1077   Если (LayoutGridWidget.IsValid())
1079     Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnSetBlockReductionSymmetry", "Change Block Symetry"));
1080     Вызывает CurrentLayout->Modify()
1082     Объявляет — const TArray<FGuid>& SelectedBlocks = LayoutGridWidget->GetSelectedBlocks();
1084     Перебор — for (FCustomizableObjectLayoutBlock& Block : CurrentLayout->Blocks)
1086       Если (SelectedBlocks.Contains(Block.Id))
1088         Записывает в Block.bReduceBothAxes значение bInValue
```

<a id="sym-523957"></a>

## SCustomizableObjectLayoutEditor::OnSetBlockReductionByTwo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1096 · function

```
void SCustomizableObjectLayoutEditor::OnSetBlockReductionByTwo(bool bInValue)
```

AST · строки 1096–1116

```
1098 Если (CurrentLayout)
1100   Если (LayoutGridWidget.IsValid())
1102     Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnSetBlockReductionByTwo", "Change Block Reduction By Two"));
1103     Вызывает CurrentLayout->Modify()
1105     Объявляет — const TArray<FGuid>& SelectedBlocks = LayoutGridWidget->GetSelectedBlocks();
1107     Перебор — for (FCustomizableObjectLayoutBlock& Block : CurrentLayout->Blocks)
1109       Если (SelectedBlocks.Contains(Block.Id))
1111         Записывает в Block.bReduceByTwo значение bInValue
```

<a id="sym-523958"></a>

## SCustomizableObjectLayoutEditor::OnSetBlockMask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1119 · function

```
void SCustomizableObjectLayoutEditor::OnSetBlockMask(UTexture2D * InValue)
```

AST · строки 1119–1141

```
1121 Если (CurrentLayout)
1123   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnSetBlockMask", "Change Block Mask"));
1124   Вызывает CurrentLayout->Modify()
1126   Если (LayoutGridWidget.IsValid())
1128     Объявляет — const TArray<FGuid>& SelectedBlocks = LayoutGridWidget->GetSelectedBlocks();
1130     Перебор — for (FCustomizableObjectLayoutBlock& Block : CurrentLayout->Blocks)
1132       Если (SelectedBlocks.Contains(Block.Id))
1134         Записывает в Block.Mask значение InValue
1139   Вызывает CurrentLayout->GenerateAutomaticBlocksFromUVs()
```

<a id="sym-523959"></a>

## SCustomizableObjectLayoutEditor::UpdateLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1144 · function

```
void SCustomizableObjectLayoutEditor::UpdateLayout(UCustomizableObjectLayout * Layout)
```

AST · строки 1144–1149

```
1146 Вызывает OnPreUpdateLayoutDelegate.ExecuteIfBound()
1148 Вызывает SetLayout(Layout)
```

<a id="sym-523960"></a>

## SCustomizableObjectLayoutEditor::GetBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1152 · function

```
TArray<FCustomizableObjectLayoutBlock> SCustomizableObjectLayoutEditor::GetBlocks() const
```

AST · строки 1152–1163

```
1154 Объявляет — TArray<FCustomizableObjectLayoutBlock> Blocks;
1156 Если (CurrentLayout)
1158   Записывает в Blocks значение CurrentLayout->Blocks
1159   Вызывает Blocks.Append(CurrentLayout->AutomaticBlocks)
1162 Возвращает Blocks
```

<a id="sym-523961"></a>

## SCustomizableObjectLayoutEditor::BindCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1166 · function

```
void SCustomizableObjectLayoutEditor::BindCommands()
```

AST · строки 1166–1190

```
1169 Вызывает FLayoutEditorCommands::Register()
1171 Объявляет — const FLayoutEditorCommands& Commands = FLayoutEditorCommands::Get();
1173 Вызывает UICommandList->MapAction( Commands.AddBlock, FExecuteAction::CreateSP( this, &SCustomizableObjectLayoutEditor::OnAddBlock ), FCanExecuteAction(), FIsActionChecked() )
1179 Вызывает UICommandList->MapAction( Commands.RemoveBlock, FExecuteAction::CreateSP( this, &SCustomizableObjectLayoutEditor::OnRemoveBlock ), FCanExecuteAction(), FIsActionChecked() )
1185 Вызывает UICommandList->MapAction( Commands.ConsolidateBlocks, FExecuteAction::CreateSP(this, &SCustomizableObjectLayoutEditor::OnConsolidateBlocks), FCanExecuteAction(), FIsActionChecked())
```

<a id="sym-523962"></a>

## SCustomizableObjectLayoutEditor::GenerateInfoToolTip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1193 · function

```
TSharedPtr<IToolTip> SCustomizableObjectLayoutEditor::GenerateInfoToolTip() const
```

AST · строки 1193–1235

```
1195 Объявляет — TSharedPtr<SGridPanel> ToolTipWidget = SNew(SGridPanel);
1196 Объявляет — int32 SlotCount = 0;
1198 Объявляет — auto BuildShortcutAndTooltip = [ToolTipWidget, &SlotCount](const FText& Shortcut, const FText& Tooltip) { // Command Shortcut ToolTipWidget->AddSlot(0, SlotCount) [ SNew(STextBlock) .Text(Shortcut) ]; // Command Explanation ToolTipWidget->AddSlot(1, SlotCount) .Padding(15.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(Tooltip) ]; ++SlotCount; };
1219 Если (CurrentLayout && CurrentLayout->PackingStrategy != ECustomizableObjectTextureLayoutPackingStrategy::Overlay)
1221   Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_DuplicateBlocks", "CTRL + D"), LOCTEXT("Tooltip_DuplicateBlocks", "Duplicate selected block/s"))
1222   Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_CreateNewBlock", "CTRL + N"), LOCTEXT("Tooltip_CreateNewBlock", "Create new block"))
1223   Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_FillGridSize", "CTRL + F"), LOCTEXT("Tooltip_FillGridSize", "Resize selected block/s to grid size"))
1224   Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_DeleteSelectedBlock", "DEL"), LOCTEXT("Tooltip_DeleteSelectedBlock", "Delete selected block/s"))
1225   Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_SelectMultipleBlocksOneByOne", "SHIFT + L Click"), LOCTEXT("Tooltip_SelectMultipleBlocksOneByOne", "Select multiple blocks one by one"))
1226   Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_SelectMultipleBlocks", "L Click + Drag"), LOCTEXT("Tooltip_SelectMultipleBlocks", "Select blocks that intersect with the yellow rectangle"))
1228 Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_Pan", "M Click + Drag"), LOCTEXT("Tooltip_Pan", "Pan the UV view."))
1229 Вызывает BuildShortcutAndTooltip(LOCTEXT("ShortCut_Zoom", "M Wheel"), LOCTEXT("Tooltip_Zoom", "Zoom in and out the UV view."))
1231 Возвращает SNew(SToolTip) [ ToolTipWidget.ToSharedRef() ]
```

<a id="sym-523963"></a>

## SCustomizableObjectLayoutEditor::GenerateInfoToolTip::__anondcb23bf20102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1199 · function

```
SCustomizableObjectLayoutEditor::GenerateInfoToolTip::__anondcb23bf20102(const FText& Shortcut, const FText& Tooltip)
```

Лямбда AST · строки 1199–1216

```
1198 Захват лямбды — [ToolTipWidget, &SlotCount]
1201 Операция — ToolTipWidget->AddSlot(0, SlotCount) [ SNew(STextBlock) .Text(Shortcut) ]
1208 Операция — ToolTipWidget->AddSlot(1, SlotCount) .Padding(15.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(Tooltip) ]
1215 Операция — ++SlotCount
```

<a id="sym-523964"></a>

## SCustomizableObjectLayoutEditor::GenerateAutoBlocksComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1238 · function

```
TSharedRef<SWidget> SCustomizableObjectLayoutEditor::GenerateAutoBlocksComboBox(TSharedPtr<FString> InItem) const
```

AST · строки 1238–1261

```
1241 Вызывает check(AutoBlocksStrategies.Num() == AutoBlocksStrategiesOptions.Num())
1243 Объявляет — FText AutoBlocksName;
1244 Объявляет — FText AutoBlocksTooltip;
1246 Если (InItem.IsValid())
1248   Записывает в AutoBlocksName значение FText::FromString(*InItem.Get())
1249   Объявляет — int32 TooltipIndex = AutoBlocksStrategies.IndexOfByKey(InItem);
1251   Если (ensure(AutoBlocksStrategiesOptions.IsValidIndex(TooltipIndex)))
1253     Записывает в AutoBlocksTooltip значение AutoBlocksStrategiesOptions[TooltipIndex].Tooltip
1257 Возвращает SNew(STextBlock) .Text(AutoBlocksName) .ToolTipText(AutoBlocksTooltip) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-523965"></a>

## SCustomizableObjectLayoutEditor::GetAutoBlocksName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1264 · function

```
FText SCustomizableObjectLayoutEditor::GetAutoBlocksName() const
```

AST · строки 1264–1276

```
1266 Если (CurrentLayout)
1268   Объявляет — const uint32 ReductionIndex = (uint32)CurrentLayout->AutomaticBlocksStrategy;
1269   Если (ensure(AutoBlocksStrategies.IsValidIndex(ReductionIndex)))
1271     Возвращает FText::FromString(*AutoBlocksStrategies[ReductionIndex])
1275 Возвращает FText()
```

<a id="sym-523966"></a>

## SCustomizableObjectLayoutEditor::GetAutoBlocksTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1279 · function

```
FText SCustomizableObjectLayoutEditor::GetAutoBlocksTooltip() const
```

AST · строки 1279–1291

```
1281 Если (CurrentLayout)
1283   Объявляет — const uint32 ReductionIndex = (uint32)CurrentLayout->AutomaticBlocksStrategy;
1284   Если (ensure(AutoBlocksStrategiesOptions.IsValidIndex(ReductionIndex)))
1286     Возвращает AutoBlocksStrategiesOptions[ReductionIndex].Tooltip
1290 Возвращает FText()
```

<a id="sym-523967"></a>

## SCustomizableObjectLayoutEditor::GenerateAutoBlocksMergeComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1294 · function

```
TSharedRef<SWidget> SCustomizableObjectLayoutEditor::GenerateAutoBlocksMergeComboBox(TSharedPtr<FString> InItem) const
```

AST · строки 1294–1317

```
1297 Вызывает check(AutoBlocksMergeStrategies.Num() == AutoBlocksMergeStrategiesOptions.Num())
1299 Объявляет — FText AutoBlocksMergeName;
1300 Объявляет — FText AutoBlocksMergeTooltip;
1302 Если (InItem.IsValid())
1304   Записывает в AutoBlocksMergeName значение FText::FromString(*InItem.Get())
1305   Объявляет — int32 TooltipIndex = AutoBlocksMergeStrategies.IndexOfByKey(InItem);
1307   Если (ensure(AutoBlocksMergeStrategiesOptions.IsValidIndex(TooltipIndex)))
1309     Записывает в AutoBlocksMergeTooltip значение AutoBlocksMergeStrategiesOptions[TooltipIndex].Tooltip
1313 Возвращает SNew(STextBlock) .Text(AutoBlocksMergeName) .ToolTipText(AutoBlocksMergeTooltip) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-523968"></a>

## SCustomizableObjectLayoutEditor::GetAutoBlocksMergeName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1320 · function

```
FText SCustomizableObjectLayoutEditor::GetAutoBlocksMergeName() const
```

AST · строки 1320–1332

```
1322 Если (CurrentLayout)
1324   Объявляет — const uint32 AutoMergeIndex = (uint32)CurrentLayout->AutomaticBlocksMergeStrategy;
1325   Если (ensure(AutoBlocksMergeStrategies.IsValidIndex(AutoMergeIndex)))
1327     Возвращает FText::FromString(*AutoBlocksMergeStrategies[AutoMergeIndex])
1331 Возвращает FText()
```

<a id="sym-523969"></a>

## SCustomizableObjectLayoutEditor::GetAutoBlocksMergeTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1335 · function

```
FText SCustomizableObjectLayoutEditor::GetAutoBlocksMergeTooltip() const
```

AST · строки 1335–1347

```
1337 Если (CurrentLayout)
1339   Объявляет — const uint32 AutoMergeIndex = (uint32)CurrentLayout->AutomaticBlocksMergeStrategy;
1340   Если (ensure(AutoBlocksMergeStrategiesOptions.IsValidIndex(AutoMergeIndex)))
1342     Возвращает AutoBlocksMergeStrategiesOptions[AutoMergeIndex].Tooltip
1346 Возвращает FText()
```

<a id="sym-523970"></a>

## SCustomizableObjectLayoutEditor::GenerateReductionMethodComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1350 · function

```
TSharedRef<SWidget> SCustomizableObjectLayoutEditor::GenerateReductionMethodComboBox(TSharedPtr<FString> InItem) const
```

AST · строки 1350–1373

```
1353 Вызывает check(BlockReductionMethods.Num() == BlockReductionMethodsTooltips.Num())
1355 Объявляет — FText ReductionMethodName;
1356 Объявляет — FText ReductionMethodTooltip;
1358 Если (InItem.IsValid())
1360   Записывает в ReductionMethodName значение FText::FromString(*InItem.Get())
1361   Объявляет — int32 TooltipIndex = BlockReductionMethods.IndexOfByKey(InItem);
1363   Если (ensure(BlockReductionMethodsTooltips.IsValidIndex(TooltipIndex)))
1365     Записывает в ReductionMethodTooltip значение BlockReductionMethodsTooltips[TooltipIndex]
1369 Возвращает SNew(STextBlock) .Text(ReductionMethodName) .ToolTipText(ReductionMethodTooltip) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-523971"></a>

## SCustomizableObjectLayoutEditor::GetLayoutReductionMethodName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1376 · function

```
FText SCustomizableObjectLayoutEditor::GetLayoutReductionMethodName() const
```

AST · строки 1376–1388

```
1378 Если (CurrentLayout)
1380   Объявляет — const uint32 ReductionIndex = (uint32)CurrentLayout->BlockReductionMethod;
1381   Если (ensure(BlockReductionMethods.IsValidIndex(ReductionIndex)))
1383     Возвращает FText::FromString(*BlockReductionMethods[ReductionIndex])
1387 Возвращает FText()
```

<a id="sym-523972"></a>

## SCustomizableObjectLayoutEditor::GetLayoutReductionMethodTooltip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1391 · function

```
FText SCustomizableObjectLayoutEditor::GetLayoutReductionMethodTooltip() const
```

AST · строки 1391–1403

```
1393 Если (CurrentLayout)
1395   Объявляет — const uint32 ReductionIndex = (uint32)CurrentLayout->BlockReductionMethod;
1396   Если (ensure(BlockReductionMethods.IsValidIndex(ReductionIndex)))
1398     Возвращает BlockReductionMethodsTooltips[ReductionIndex]
1402 Возвращает FText()
```

<a id="sym-523973"></a>

## SCustomizableObjectLayoutEditor::GenerateLayoutPackagingStrategyComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1406 · function

```
TSharedRef<SWidget> SCustomizableObjectLayoutEditor::GenerateLayoutPackagingStrategyComboBox(TSharedPtr<FString> InItem) const
```

AST · строки 1406–1429

```
1409 Вызывает check(LayoutPackingStrategies.Num() == LayoutPackingStrategiesOptions.Num())
1411 Объявляет — FText StrategyTooltip;
1412 Объявляет — FText StrategyName;
1414 Если (InItem.IsValid())
1416   Записывает в StrategyName значение FText::FromString(*InItem.Get())
1417   Объявляет — int32 TooltipIndex = LayoutPackingStrategies.IndexOfByKey(InItem);
1419   Если (ensure(LayoutPackingStrategiesOptions.IsValidIndex(TooltipIndex)))
1421     Записывает в StrategyTooltip значение LayoutPackingStrategiesOptions[TooltipIndex].Tooltip
1425 Возвращает SNew(STextBlock) .Text(StrategyName) .ToolTipText(StrategyTooltip) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-523974"></a>

## SCustomizableObjectLayoutEditor::GetLayoutPackagingStrategyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1432 · function

```
FText SCustomizableObjectLayoutEditor::GetLayoutPackagingStrategyName() const
```

AST · строки 1432–1444

```
1434 Если (CurrentLayout)
1436   Объявляет — const uint32 StrategyIndex = (uint32)CurrentLayout->PackingStrategy;
1437   Если (ensure(LayoutPackingStrategies.IsValidIndex(StrategyIndex)))
1439     Возвращает FText::FromString(*LayoutPackingStrategies[StrategyIndex])
1443 Возвращает FText()
```

<a id="sym-523975"></a>

## SCustomizableObjectLayoutEditor::GetLayoutPackagingStrategyToolTip

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1447 · function

```
FText SCustomizableObjectLayoutEditor::GetLayoutPackagingStrategyToolTip() const
```

AST · строки 1447–1459

```
1449 Если (CurrentLayout)
1451   Объявляет — const uint32 StrategyIndex = (uint32)CurrentLayout->PackingStrategy;
1452   Если (ensure(LayoutPackingStrategiesOptions.IsValidIndex(StrategyIndex)))
1454     Возвращает LayoutPackingStrategiesOptions[StrategyIndex].Tooltip
1458 Возвращает FText()
```

<a id="sym-523976"></a>

## SCustomizableObjectLayoutEditor::FindSelectedLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1462 · function

```
UCustomizableObjectLayout * SCustomizableObjectLayoutEditor::FindSelectedLayout(TSharedPtr<FString> MeshSectionName,TSharedPtr<FString> UVChannel)
```

AST · строки 1462–1484

```
1464 Объявляет — const int32 Index = UVChannels.Find(UVChannel);
1466 Перебор — for (FLayoutEditorMeshSection& MeshSection : MeshSections)
1468   Если (MeshSection.MeshName != MeshSectionName)
1470     Переходит к следующей итерации — continue;
1473   Если (MeshSection.Layouts.IsValidIndex(Index))
1475     Возвращает MeshSection.Layouts[Index].Get()
1477   Иначе
1479     Возвращает nullptr
1483 Возвращает nullptr
```

<a id="sym-523977"></a>

## SCustomizableObjectLayoutEditor::FillLayoutComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1487 · function

```
void SCustomizableObjectLayoutEditor::FillLayoutComboBoxOptions()
```

AST · строки 1487–1564

```
1489 Если (CurrentLayout)
1492   Если (CurrentLayout->PackingStrategy == ECustomizableObjectTextureLayoutPackingStrategy::Fixed)
1494     Объявляет — const int32 MaxGridSize = CurrentLayout->GetMaxGridSize().GetMax();
1495     Вызывает LayoutGridSizes.Empty()
1497     Цикл — for (int32 Size = 1; Size <= MaxGridSize; Size *= 2)
1499       Вызывает LayoutGridSizes.Add(MakeShareable(new FString(FString::FromInt(Size))))
1502     Объявляет — FInt32Point GridSize = CurrentLayout->GetGridSize();
1503     Если (GridSize.X > MaxGridSize || GridSize.Y > MaxGridSize)
1505       Записывает в GridSize.X значение FMath::Clamp(GridSize.X, 1, MaxGridSize)
1506       Записывает в GridSize.Y значение FMath::Clamp(GridSize.Y, 1, MaxGridSize)
1507       Вызывает CurrentLayout->SetGridSize(GridSize)
1511   Если (StrategyComboBox)
1513     Объявляет — const uint32 StrategyIndex = (uint32)CurrentLayout->PackingStrategy;
1514     Вызывает StrategyComboBox->SetSelectedItem(LayoutPackingStrategies[StrategyIndex])
1517   Если (AutoBlocksComboBox)
1519     Объявляет — const uint32 AutoBlockIndex = (uint32)CurrentLayout->AutomaticBlocksStrategy;
1520     Вызывает AutoBlocksComboBox->SetSelectedItem(AutoBlocksStrategies[AutoBlockIndex])
1523   Если (AutoBlocksMergeComboBox)
1525     Объявляет — const uint32 AutoBlockMergeIndex = (uint32)CurrentLayout->AutomaticBlocksMergeStrategy;
1526     Вызывает AutoBlocksMergeComboBox->SetSelectedItem(AutoBlocksMergeStrategies[AutoBlockMergeIndex])
1529   Если (GridSizeXComboBox)
1531     Объявляет — const int32 Index = FMath::CountTrailingZeros(CurrentLayout->GetGridSize().X);
1532     Вызывает GridSizeXComboBox->SetSelectedItem(LayoutGridSizes[Index])
1535   Если (GridSizeYComboBox)
1537     Объявляет — const int32 Index = FMath::CountTrailingZeros(CurrentLayout->GetGridSize().Y);
1538     Вызывает GridSizeYComboBox->SetSelectedItem(LayoutGridSizes[Index])
1541   Если (MaxGridSizeComboBox)
1543     Объявляет — const int32 Index = FMath::CountTrailingZeros(CurrentLayout->GetMaxGridSize().X);
1544     Вызывает MaxGridSizeComboBox->SetSelectedItem(MaxLayoutGridSizes[Index])
1547   Если (ReductionMethodComboBox)
1549     Объявляет — const uint32 ReductionMethodIndex = (uint32)CurrentLayout->BlockReductionMethod;
1550     Вызывает ReductionMethodComboBox->SetSelectedItem(BlockReductionMethods[ReductionMethodIndex])
1553   Если (LODSelectorWidget)
1555     Вызывает LODSelectorWidget->SetEnabled(CurrentLayout->GetIgnoreVertexLayoutWarnings())
1556     Вызывает LODSelectorWidget->SetValue(CurrentLayout->GetFirstLODToIgnoreWarnings())
1559   Если (LODSelectorTextWidget)
1561     Вызывает LODSelectorTextWidget->SetEnabled(CurrentLayout->GetIgnoreVertexLayoutWarnings())
```

<a id="sym-523978"></a>

## SCustomizableObjectLayoutEditor::GridSizeVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1567 · function

```
EVisibility SCustomizableObjectLayoutEditor::GridSizeVisibility() const
```

AST · строки 1567–1570

```
1569 Возвращает CurrentLayout && CurrentLayout->PackingStrategy != ECustomizableObjectTextureLayoutPackingStrategy::Overlay ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523979"></a>

## SCustomizableObjectLayoutEditor::LayoutOptionsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1573 · function

```
EVisibility SCustomizableObjectLayoutEditor::LayoutOptionsVisibility() const
```

Выбирает возвращаемое выражение по условию CurrentLayout. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 1573–1576

```
1575 Возвращает CurrentLayout ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523980"></a>

## SCustomizableObjectLayoutEditor::AutoBlocksStrategyVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1579 · function

```
EVisibility SCustomizableObjectLayoutEditor::AutoBlocksStrategyVisibility() const
```

AST · строки 1579–1582

```
1581 Возвращает CurrentLayout && CurrentLayout->PackingStrategy != ECustomizableObjectTextureLayoutPackingStrategy::Overlay ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523981"></a>

## SCustomizableObjectLayoutEditor::AutoBlocksMergeStrategyVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1585 · function

```
EVisibility SCustomizableObjectLayoutEditor::AutoBlocksMergeStrategyVisibility() const
```

AST · строки 1585–1592

```
1587 Объявляет — const bool bIsVisible = CurrentLayout && CurrentLayout->PackingStrategy != ECustomizableObjectTextureLayoutPackingStrategy::Overlay && CurrentLayout->AutomaticBlocksStrategy == ECustomizableObjectLayoutAutomaticBlocksStrategy::UVIslands;
1591 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523982"></a>

## SCustomizableObjectLayoutEditor::FixedStrategyOptionsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1595 · function

```
EVisibility SCustomizableObjectLayoutEditor::FixedStrategyOptionsVisibility() const
```

AST · строки 1595–1598

```
1597 Возвращает CurrentLayout && CurrentLayout->PackingStrategy == ECustomizableObjectTextureLayoutPackingStrategy::Fixed ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523983"></a>

## SCustomizableObjectLayoutEditor::WarningOptionsVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.cpp, строка 1601 · function

```
EVisibility SCustomizableObjectLayoutEditor::WarningOptionsVisibility() const
```

AST · строки 1601–1604

```
1603 Возвращает CurrentLayout && CurrentLayout->PackingStrategy != ECustomizableObjectTextureLayoutPackingStrategy::Overlay ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-523984"></a>

## FCustomizableObjectLayoutEditorDetailsBuilder::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 39 · prototype

```
void FCustomizableObjectLayoutEditorDetailsBuilder::CustomizeDetails(IDetailLayoutBuilder & Details)
```

[Разбор связанной реализации](symbols-0524.md#sym-523929)

<a id="sym-523985"></a>

## SCustomizableObjectLayoutEditor::DECLARE_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 62 · prototype

```
SCustomizableObjectLayoutEditor::DECLARE_DELEGATE(FOnPreUpdateLayout)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreUpdateLayout). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-523986"></a>

## SCustomizableObjectLayoutEditor::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 64 · function

```
SCustomizableObjectLayoutEditor::SLATE_BEGIN_ARGS(SCustomizableObjectLayoutEditor)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-523987"></a>

## SCustomizableObjectLayoutEditor::SLATE_ATTRIBUTE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 65 · function

```
SCustomizableObjectLayoutEditor::SLATE_ATTRIBUTE(TArray<FLayoutEditorMeshSection>,MeshSections)
```

Текст тела в диапазоне Ctags · строки 65–66

```
66 Строка реализации — nullptr
```

<a id="sym-523988"></a>

## SCustomizableObjectLayoutEditor::SLATE_EVENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 67 · prototype

```
SCustomizableObjectLayoutEditor::SLATE_EVENT(FOnPreUpdateLayout,OnPreUpdateLayoutDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-523989"></a>

## SCustomizableObjectLayoutEditor::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 72 · prototype

```
void SCustomizableObjectLayoutEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0524.md#sym-523931)

<a id="sym-523990"></a>

## SCustomizableObjectLayoutEditor::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 75 · prototype

```
void SCustomizableObjectLayoutEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0524.md#sym-523934)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-523991"></a>

## SCustomizableObjectLayoutEditor::GetReferencerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 76 · function

```
FString SCustomizableObjectLayoutEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SCustomizableObjectLayoutEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает TEXT("SCustomizableObjectLayoutEditor")
```

<a id="sym-523992"></a>

## SCustomizableObjectLayoutEditor::BindCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 84 · prototype

```
void SCustomizableObjectLayoutEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0524.md#sym-523961)

Комментарий исходника

```
Binds commands associated with the viewport client.
```

<a id="sym-523993"></a>

## SCustomizableObjectLayoutEditor::SetLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 86 · prototype

```
void SCustomizableObjectLayoutEditor::SetLayout(UCustomizableObjectLayout * Layout)
```

[Разбор связанной реализации](symbols-0524.md#sym-523932)

<a id="sym-523994"></a>

## SCustomizableObjectLayoutEditor::SetUVsOverride

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 91 · prototype

```
void SCustomizableObjectLayoutEditor::SetUVsOverride(UCustomizableObjectLayout * UVOverrideLayout)
```

[Разбор связанной реализации](symbols-0524.md#sym-523933)

Комментарий исходника

```
UVOverrideLayout parameter can be speicifed to show different UVs in the widget instead of the ones in Layout.
```

<a id="sym-523995"></a>

## SCustomizableObjectLayoutEditor::UpdateLayout

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 93 · prototype

```
void SCustomizableObjectLayoutEditor::UpdateLayout(UCustomizableObjectLayout * Layout)
```

[Разбор связанной реализации](symbols-0524.md#sym-523959)

<a id="sym-523996"></a>

## SCustomizableObjectLayoutEditor::GetGridMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 181 · prototype

```
ELayoutGridMode SCustomizableObjectLayoutEditor::GetGridMode() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523952)

<a id="sym-523997"></a>

## SCustomizableObjectLayoutEditor::GetGridSize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 182 · prototype

```
FIntPoint SCustomizableObjectLayoutEditor::GetGridSize() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523953)

<a id="sym-523998"></a>

## SCustomizableObjectLayoutEditor::OnBlockChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 183 · prototype

```
void SCustomizableObjectLayoutEditor::OnBlockChanged(FGuid BlockId,FIntRect Block)
```

[Разбор связанной реализации](symbols-0524.md#sym-523954)

<a id="sym-523999"></a>

## SCustomizableObjectLayoutEditor::GetBlocks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 184 · prototype

```
TArray<FCustomizableObjectLayoutBlock> SCustomizableObjectLayoutEditor::GetBlocks() const
```

[Разбор связанной реализации](symbols-0524.md#sym-523960)

<a id="sym-524000"></a>

## SCustomizableObjectLayoutEditor::BuildLayoutToolBar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/SCustomizableObjectLayoutEditor.h, строка 187 · prototype

```
TSharedRef<SWidget> SCustomizableObjectLayoutEditor::BuildLayoutToolBar()
```

[Разбор связанной реализации](symbols-0524.md#sym-523935)

Комментарий исходника

```
Callbacks from the layout block editor.
```

